// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
extern crate core;

/******* import ***********************************************************************************/
use crate::command::shell::Sessions;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Arc;
use std::sync::Mutex;
use windows::core::w;
use windows::Win32::Foundation::{HINSTANCE, HWND};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DispatchMessageW, GetMessageW, RegisterClassW, TranslateMessage, CW_USEDEFAULT, MSG, WINDOW_EX_STYLE, WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE};
use crate::command::{
    shell,
    file,
    serial,
    window,
};
use crate::command::file::PendingResponse;
use crate::globals::{global_app_handle_set};

mod command;
mod driver;
mod config;
mod globals;
mod state;

fn main() {
    run();
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let sessions: Sessions = Arc::new(Mutex::new(HashMap::new()));
    let initial_state: command::shell::PtyWriterState = Arc::new(Mutex::new(None));

    // 全局设备变量
    let device_state = globals::global_device_state().clone();

    // 全局通信队列
    let pending_resp: PendingResponse = PendingResponse::default();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(None::<command::serial::TaskState>))
        .manage(sessions)
        .manage(initial_state)
        .manage(device_state) // 全局设备状态管理
        .manage(pending_resp)

        .invoke_handler(tauri::generate_handler![
            /* 设置对前端开放的接口函数 */
            window::create_window,
            window::close_window,
            window::maximize_window,
            window::minimize_window,
            window::reset_window,
            serial::start_serial_simulation,
            serial::start_receive_comm,
            serial::stop_receive_comm,
            shell::is_shell_running,
            shell::stop_shell,
            shell::start_shell,
            shell::send_shell_input,
            file::list_resources,
        ])
        .setup(|app| {

            if let Err(_) = global_app_handle_set(app.handle()) {
                eprintln!("全局应用句柄设置失败");
            }



            std::thread::spawn(move || unsafe {
                let hinstance = GetModuleHandleW(None).unwrap();
                let hinstance = HINSTANCE(hinstance.0);

                let class_name = w!("GetCom");

                let wc = WNDCLASSW {
                    hInstance: HINSTANCE(hinstance.0),
                    lpszClassName: class_name,
                    lpfnWndProc: Some(driver::windows::wnd_proc),
                    ..Default::default()
                };

                let _atom = RegisterClassW(&wc);

                let _hwnd = CreateWindowExW(
                    WINDOW_EX_STYLE::default(),
                    class_name,
                    w!("Rust Window Example"),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    CW_USEDEFAULT,
                    CW_USEDEFAULT,
                    0,
                    0,
                    None,
                    None,
                    Some(hinstance),
                    None,
                );


                // 消息循环
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, Some(HWND(0 as *mut c_void)), 0, 0).into() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
