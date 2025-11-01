// src/serial_manager.rs
use std::mem::size_of;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rand::Rng;
use tauri::async_runtime;
use tokio::time;
use crate::config::{BAUD_RATE, VERSION};
use crate::driver::cmd;
use crate::driver::cmd::control::HandShakeSubPayload;
use crate::driver::serial_iocp::SerialDriver;
use crate::globals::{global_device_state, global_frame_manager};
use crate::command::file::{notify_device_connected, notify_device_disconnected};
use crate::driver::cmd::SubProtocol;

pub struct SerialManager;

impl SerialManager {
    /// 外部入口：处理设备插入
    /// timeout_secs: 超时时间（秒），在该时间内若 handshake_done 仍为 false 则自动 close
    pub fn handle_device_arrival(port_name: String) {
        // 只负责路由，不阻塞
        async_runtime::spawn(async move {
            // 先检查全局状态
            {
                match global_device_state().lock() {
                    Ok(mut state) => {
                        if state.online {
                            println!("设备已在线，忽略新的插入事件");
                            return;
                        }
                        // 标记正在连接（避免并发重复打开）
                        state.online = true;
                        state.com_code = port_name.clone();
                        state.handshake_done = false;
                    }
                    Err(_) => {
                        eprintln!("failed to lock global_device_state during arrival");
                        return;
                    }
                }
            }

            // 尝试打开串口
            let open_result = SerialDriver::open(&port_name, BAUD_RATE, Self::on_data);
            if let Err(e) = open_result {
                eprintln!("Error opening serial port {}: {:?}", port_name, e);
                // 恢复状态
                if let Ok(mut s) = global_device_state().lock() {
                    s.online = false;
                    s.com_code.clear();
                    s.handshake_done = false;
                }
                return;
            }

            println!("Serial opened: {}", port_name);

            // 启动握手任务（发送握手并注册回调）
            async_runtime::spawn(Self::do_handshake_and_register_callback());

            // 启动 watchdog：如果超时未 handshake_done，则自动 close
            // 这里默认超时 5 秒，可根据需要调整
            async_runtime::spawn(Self::start_watchdog(Duration::from_millis(500)));
        });
    }

    /// 外部入口：处理设备拔出
    pub fn handle_device_removal() {
        async_runtime::spawn(async move {
            // close 会修改 global_device_state
            Self::close().await;
        });
    }

    /// on_data 由 SerialDriver 回调（同步地被调用在 IO 线程/回调线程中）
    /// 我们在此处 spawn 异步任务来喂入 frame manager（保持非阻塞）
    fn on_data(msg_stream: Vec<u8>) {
        let message = msg_stream.clone();
        async_runtime::spawn(async move {
            global_frame_manager().feed(message);
            // 一直 decode 直到空
            loop {
                match global_frame_manager().decode() {
                    (_, 0) => break,
                    _ => continue,
                }
            }
        });
    }

    /// 执行握手并注册回调：回调在收到 HandShakeResp 时设置 handshake_done，并注销自已
    async fn do_handshake_and_register_callback() {
        let mut rng = rand::thread_rng();
        let new_num = rng.gen::<u32>();

        // 生成握手子负载并序列化
        let sub_payload = HandShakeSubPayload {
            random_number: new_num,
            version: VERSION,
        };
        let buf = bincode::serialize(&sub_payload).unwrap();

        // 获取 handshake instance & 注册回调（保持原来的 callback_registry 风格）
        let handshake_instance = <cmd::control::ControlProtocol as SubProtocol>::instance();

        // 用于在回调中注销自己的 closure（与原逻辑一致）
        let unlisten: Arc<Mutex<Option<Box<dyn FnOnce() + Send + Sync + 'static>>>> =
            Arc::new(Mutex::new(None));
        let unlisten_clone = unlisten.clone();

        // 创建回调
        let callback = Arc::new(move |payload: cmd::control::Payload| {
            match payload.ctrl {
                cmd::control::ControlEnum::HandShakeResp => {
                    if payload.sub_payload.len() == size_of::<HandShakeSubPayload>() {
                        // 重构解析方式，和你原来保持一致
                        let random_num = (payload.sub_payload[0] as u32)
                            | ((payload.sub_payload[1] as u32) << 8)
                            | ((payload.sub_payload[2] as u32) << 16)
                            | ((payload.sub_payload[3] as u32) << 24);
                        let version = (payload.sub_payload[4] as u32)
                            | ((payload.sub_payload[5] as u32) << 8)
                            | ((payload.sub_payload[6] as u32) << 16)
                            | ((payload.sub_payload[7] as u32) << 24);

                        if random_num == new_num && version == VERSION {
                            // 成功握手：设置全局状态
                            if let Ok(mut s) = global_device_state().lock() {
                                s.handshake_done = true;
                                println!("Handshake done (in callback)");

                                // 向前端发送握手成功
                                notify_device_connected();
                            } else {
                                eprintln!("无法锁定 global_device_state 来标记 handshake_done");
                            }

                            // 注销回调
                            if let Some(f) = unlisten_clone.lock().unwrap().take() {
                                f();
                            }
                        }
                    }
                }
                _ => {}
            }
        });

        // 注册回调并保存注销函数（保持原有 API）
        if let Ok(mut handshake) = handshake_instance.lock() {
            println!("handshake_instance 上锁");
            // 注册回调并将注销函数放到 unlisten 中
            if let Ok(mut u) = unlisten.lock() {
                *u = Some(handshake.callback_registry(callback));
            }

            // 填充 handshake.payload 并发送
            handshake.payload = cmd::control::Payload {
                ctrl: cmd::control::ControlEnum::HandShake,
                sub_payload_len: buf.len() as u16,
                sub_payload: buf,
            };

            let message = global_frame_manager().encode(&*handshake);
            SerialDriver::write_async(message);
            println!("handshake_instance 释放");
        } else {
            eprintln!("无法锁定 handshake_instance");
        }
    }

    /// watchdog：每秒检查一次 handshake_done / online，以便及时退出或在超时后 close

    async fn start_watchdog(timeout: Duration) {
        let mut interval = time::interval(Duration::from_millis(100));
        let mut elapsed = Duration::from_millis(0);

        loop {
            interval.tick().await;
            elapsed += Duration::from_millis(100);

            let (online, handshake_done) = {
                match global_device_state().lock() {
                    Ok(s) => (s.online, s.handshake_done),
                    Err(_) => {
                        eprintln!("watchdog: failed to lock global_device_state");
                        (false, false)
                    }
                }
            };

            if !online {
                println!("watchdog: device not online anymore, exit watchdog");
                return;
            }
            if handshake_done {
                println!("watchdog: handshake completed, exit watchdog");
                return;
            }

            if elapsed >= timeout {
                eprintln!(
                    "watchdog: handshake timeout ({:?}). closing serial.",
                    timeout
                );
                Self::close().await;
                return;
            }
        }
    }


    /// 关闭串口并重置全局状态
    async fn close() {
        // 关闭串口实际资源
        SerialDriver::close();

        // 更新 global_device_state
        match global_device_state().lock() {
            Ok(mut s) => {
                if s.handshake_done {
                    // 向前端发送握手失效通知
                    notify_device_disconnected();
                }
                s.online = false;
                s.handshake_done = false;
                s.com_code.clear();
            }
            Err(_) => {
                eprintln!("close: failed to lock global_device_state");
            }
        }

        println!("SerialManager: closed serial and reset state");
    }
}
