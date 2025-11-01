// src/wnd_proc.rs
use crate::driver::serial_manager::SerialManager;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DEV_BROADCAST_HDR, DEV_BROADCAST_PORT_W,
};

const WM_DEVICECHANGE: u32 = 0x0219;
const DBT_DEVICEARRIVAL: u32 = 0x8000;
const DBT_DEVICEREMOVECOMPLETE: u32 = 0x8004;
const DBT_DEVTYP_PORT: u32 = 0x0003;

fn extract_port_name(lparam: LPARAM) -> Option<String> {
    unsafe {
        let hdr = lparam.0 as *const DEV_BROADCAST_HDR;
        if hdr.is_null() {
            return None;
        }
        if (*hdr).dbch_devicetype
            != windows::Win32::UI::WindowsAndMessaging::DEV_BROADCAST_HDR_DEVICE_TYPE(
                DBT_DEVTYP_PORT,
            )
        {
            return None;
        }
        let port = hdr as *const DEV_BROADCAST_PORT_W;
        if port.is_null() {
            return None;
        }

        // dbcp_name 是 [u16; N]，以 0 结尾
        let ptr = (*port).dbcp_name.as_ptr();
        if ptr.is_null() {
            return None;
        }

        // 计算长度
        let mut len = 0usize;
        let mut p = ptr;
        while *p != 0 {
            len += 1;
            p = p.add(1);
        }

        let slice = std::slice::from_raw_parts(ptr, len);
        let s = String::from_utf16_lossy(slice);
        Some(s)
    }
}

pub extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // 捕获 panic，避免跨 FFI 边界 unwind
    let result = std::panic::catch_unwind(|| {
        match msg {
            WM_DEVICECHANGE => {
                let event_type = wparam.0 as u32;
                if event_type == DBT_DEVICEARRIVAL {
                    if let Some(port_name) = extract_port_name(lparam) {
                        // 交由 SerialManager 处理（包含超时逻辑）
                        SerialManager::handle_device_arrival(port_name);
                    }
                } else if event_type == DBT_DEVICEREMOVECOMPLETE {
                    // 设备拔出，通知 SerialManager 关闭
                    SerialManager::handle_device_removal();
                }
            }
            _ => {}
        }
    });

    unsafe {
        match result {
            Ok(_) => DefWindowProcW(hwnd, msg, wparam, lparam),
            Err(_) => {
                eprintln!("Panic caught in wnd_proc; returning safe LRESULT");
                LRESULT(0)
            }
        }
    }
}
