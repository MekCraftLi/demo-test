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

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(None::<command::serial::TaskState>))
        .manage(sessions)
        .manage(initial_state)
        .invoke_handler(tauri::generate_handler![
            /* 设置对前端开放的接口函数 */
            command::window::create_window,
            command::window::close_window,
            command::window::maximize_window,
            command::window::minimize_window,
            command::window::reset_window,
            command::serial::start_serial_simulation,
            command::serial::start_receive_comm,
            command::serial::stop_receive_comm,
            command::file::get_filesystem,
            command::file::read_file,
            command::file::write_file,
            command::file::create_file,
            command::file::delete_file,
            command::file::delete_folder,
            command::file::create_folder,
            command::file::rename_file,
            command::shell::is_shell_running,
            command::shell::stop_shell,
            command::shell::start_shell,
            command::shell::send_shell_input,
        ])
        .setup(|app| {
            let _app_handle = app.handle();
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
