//! # 全局共享变量

use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
/*--- 串口通信 ---*/

// 全局数据帧生成与接收管理

pub fn global_frame_manager() -> MutexGuard<'static, crate::driver::protocol_parser::MekFrame> {
    static GLOBAL_FRAME_MANAGER: OnceLock<Arc<Mutex<crate::driver::protocol_parser::MekFrame>>> = OnceLock::new();

    let f_guard = GLOBAL_FRAME_MANAGER.get_or_init(|| Arc::new(Mutex::new(crate::driver::protocol_parser::MekFrame::default())));

    if let Ok(frame) = f_guard.lock() {
        frame
    } else {
        eprintln!("锁中毒，跳过当前数据");
        loop{}
    }
}





// 全局通信状态管理

#[derive(Default)]
pub struct DeviceState {
    pub com_code: String,
    pub online: bool,
    pub handshake_done: bool,
}


pub fn global_device_state() -> Result<MutexGuard< 'static, DeviceState >, ()> {
    static GLOBAL_DEVICE_ONLINE: OnceLock<Arc<Mutex<DeviceState>>> = OnceLock::new();

    let d_guard = GLOBAL_DEVICE_ONLINE.get_or_init(|| Arc::new(Mutex::new(DeviceState::default())));
    match d_guard.lock() {
        Ok(guard) => Ok(guard),
        Err(_) => Err(()),
    }
}