use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DEV_BROADCAST_HDR, DEV_BROADCAST_PORT_W,
};

use super::cmd;
use crate::config::{BAUD_RATE, VERSION};
use crate::driver::cmd::control::HandShakeSubPayload;
use crate::driver::cmd::subprotocol::SubProtocol;
use crate::driver::serial_iocp::SerialDriver;
use crate::globals::{global_device_state, global_frame_manager};
use rand::Rng;
use std::sync::{Arc, Mutex};

const WM_DEVICECHANGE: u32 = 0x0219;
const DBT_DEVICEARRIVAL: u32 = 0x8000;

const DBT_DEVICEREMOVECOMPLETE: u32 = 0x8004;

const DBT_DEVTYP_PORT: u32 = 0x0003;
/* 全局状态变量 */
/// OnceLock 确保单例
/// Arc 原子引用计数智能指针
/// Mutex 互斥锁

pub fn handle_message(_hwnd: HWND, _msg: u32, _wparam: WPARAM, _lparam: LPARAM) {
    println!("触发panic");
}

/* Windows 消息回调处理函数 */

pub extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // 捕获所有 panic，避免传播到 Windows 层
    let result = std::panic::catch_unwind(|| {
        // ✅ 在这里写你的逻辑
        handle_message(hwnd, msg, wparam, lparam)
    });

    unsafe {
        match msg {
            WM_DEVICECHANGE => {
                /* 如果是设备变动事件 */
                let event_type = wparam.0 as u32;
                if event_type == DBT_DEVICEARRIVAL {
                    /* 如果是设备加入 */
                    let hdr = lparam.0 as *const DEV_BROADCAST_HDR;
                    if !hdr.is_null() && (*hdr).dbch_devicetype == windows::Win32::UI::WindowsAndMessaging::DEV_BROADCAST_HDR_DEVICE_TYPE(DBT_DEVTYP_PORT) {
                        let port = hdr as *const DEV_BROADCAST_PORT_W;
                        /* 获取端口名称 */
                        let port_name = String::from_utf16_lossy(
                            std::slice::from_raw_parts(
                                (*port).dbcp_name.as_ptr(),
                                {
                                    let mut len = 0;
                                    let mut ptr = (*port).dbcp_name.as_ptr();
                                    while *ptr != 0 {
                                        len += 1;
                                        ptr = ptr.add(1); //指针向后移动一个u16
                                    }
                                    len
                                },
                            ),
                        );

                        if event_type == DBT_DEVICEARRIVAL {
                            /* 检测到设备插入后的业务逻辑 */

                            match global_device_state() {
                                Ok(mut device_guard) => {
                                    if device_guard.online == false {

                                        // 还没有串口打开
                                        device_guard.online = true;
                                        device_guard.com_code = port_name;


                                        let on_data = |msg_stream: Vec<u8>| {
                                            let message = msg_stream.clone();

                                            // 回调函数中创建一个异步线程进行解包
                                            tauri::async_runtime::spawn(async move {
                                                global_frame_manager().feed(message);

                                                // 一直循环直到buffer为空
                                                while match global_frame_manager().decode() {
                                                    (_, 0) => false,
                                                    _ =>
                                                        true
                                                    ,
                                                } {}
                                            });
                                        };

                                        // 异步线程
                                        // 异步发送握手帧
                                        tauri::async_runtime::spawn(async move {
                                            if let Ok(device_guard) = global_device_state() {
                                                let port_name = &device_guard.com_code;

                                                // 启用串口接收并且注册回调函数
                                                if let Ok(()) = SerialDriver::open(
                                                    port_name,
                                                    BAUD_RATE,
                                                    on_data,
                                                ) {
                                                    let mut rng = rand::thread_rng();
                                                    let new_num = rng.gen::<u32>();


                                                    // 握手帧组装
                                                    let handshake_instance = <cmd::control::ControlProtocol as SubProtocol>::instance();

                                                    // 创建指向注销函数的引用
                                                    let unlisten: Arc<Mutex<Option<Box<dyn FnOnce() + Send + Sync + 'static>>>> = Arc::new(Mutex::new(None));


                                                    // 在异步回调中使用Arc类型，需要clone
                                                    let unlisten_clone = unlisten.clone();


                                                    // 注册回调
                                                    let callback = Box::new(move |payload: cmd::control::Payload| {
                                                        match payload.ctrl {
                                                            cmd::control::ControlEnum::HandShakeResp => {
                                                                if payload.sub_payload.len() == size_of::<HandShakeSubPayload>() {
                                                                    let random_num = (payload.sub_payload[0] as u32) | (u32::from(payload.sub_payload[1] as u32) << 8) | (u32::from(payload.sub_payload[2] as u32) << 16) | (u32::from(payload.sub_payload[3] as u32) << 24);
                                                                    let version = payload.sub_payload[4] as u32 | (payload.sub_payload[5] as u32) << 8 | (payload.sub_payload[6] as u32) << 16 | (payload.sub_payload[7] as u32) << 24;

                                                                    if random_num == new_num && version == VERSION {
                                                                        if let Ok(mut device_guard) = global_device_state() {
                                                                            device_guard.handshake_done = true;
                                                                            println!("Handshake done");
                                                                        } else {
                                                                            println!("回调处理时候握手完成状态设置失败");
                                                                            return;
                                                                        }

                                                                        // 注销回调
                                                                        if let Some(f) = unlisten_clone.lock().unwrap().take() {
                                                                            f();
                                                                        }
                                                                    }
                                                                }
                                                            }

                                                            _ => {}
                                                        };
                                                    });




                                                    let sub_payload = HandShakeSubPayload { random_number: new_num, version: VERSION };

                                                    let buf = bincode::serialize(&sub_payload).unwrap();

                                                    // 先.lock().unwrap()取出Arc中的MutexGuard // 再通过解引用修改Arc<Mutex<T>>中的值
                                                    if let Ok(mut handshake) = handshake_instance.lock() {
                                                        if let Ok(mut f) = unlisten.lock() {
                                                            *f = Some(handshake.callback_registry(callback));
                                                        }


                                                        // 构造通信帧
                                                        handshake.payload = cmd::control::Payload { ctrl: cmd::control::ControlEnum::HandShake, sub_payload_len: buf.len() as u16, sub_payload: buf };

                                                        let message = global_frame_manager().encode(&*handshake);


                                                        let message_clone = message.clone();

                                                        SerialDriver::write_async(message_clone);
                                                    }

                                                } else {
                                                    eprintln!("Error opening serial port: {}", port_name);
                                                }
                                            } else {
                                                eprintln!("获取设备状态失败");
                                            }
                                        });
                                    } else {
                                        println!("已经是连线状态，不会再打开一个新串口");
                                    }
                                }

                                Err(_) => {
                                    eprintln!("failed to lock global_device_state; returning safe LRESULT");
                                    return LRESULT(0);
                                }
                            }
                        }
                    }
                } else if event_type == DBT_DEVICEREMOVECOMPLETE {
                    tauri::async_runtime::spawn(async move {
                        match global_device_state() {
                            Ok(mut device_guard) => {
                                if device_guard.online == true {
                                    SerialDriver::close();
                                    device_guard.online = false;
                                    device_guard.handshake_done = false;
                                    device_guard.com_code.clear();
                                } else {
                                    println!("设备未连线，因此拔出没有动作")
                                }
                            }
                            Err(_) => {
                                eprintln!(
                                    "failed to lock global_device_state; returning safe LRESULT"
                                );
                            }
                        }
                    });
                }
            }
            _ => {}
        };

        match result {
            Ok(_ret) => DefWindowProcW(hwnd, msg, wparam, lparam), // 正常返回
            Err(_) => {
                eprintln!("Panic caught in wnd_proc, preventing unwind across FFI boundary");
                return LRESULT(0); // 返回一个安全值，防止崩溃
            }
        };

        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}
