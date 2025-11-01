use crate::driver::cmd::list::{ListProtocol, ListReq, ListResp, ResourceType};
use crate::driver::cmd::{list, SubProtocol};
use crate::driver::serial_iocp::SerialDriver;
use crate::globals::{global_app_handle, global_frame_manager};
use serde::{Deserialize, Serialize};
use std::sync::{Mutex};
use tauri::{Emitter};
use tokio::sync::oneshot;

#[derive(Serialize, Deserialize)]
pub struct ResourceItem {
    name: String,
    path: String,
    r#type: String,
    size: usize,
    modified: Option<u64>,
}

impl From<ListResp> for ResourceItem {
    fn from(list: ListResp) -> Self {
        ResourceItem {
            name: list.name.clone(),
            path: list.name.clone(),
            r#type: match list.f_type.clone() {
                ResourceType::None => "None".to_string(),
                ResourceType::File => "File".to_string(),
                ResourceType::Directory => "Directory".to_string(),
            },
            size: list.size,
            modified: None,
        }
    }
}

#[derive(Default)]
pub struct PendingResponse {
    list_sender: Option<oneshot::Sender<Vec<list::ListResp>>>,
}

pub fn notify_device_connected() {
    if let Some(app_handle) = global_app_handle() {
        let _ = app_handle.emit_to("MEKs-Embedded-Kommand", "device_event", 1);
    }
}

pub fn notify_device_disconnected() {
    if let Some(app_handle) = global_app_handle() {
        let _ = app_handle.emit_to("MEKs-Embedded-Kommand", "device_event", 2);
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
pub enum FileSystemNode {
    File {
        name: String,
        size: u64,
    },
    Directory {
        name: String,
        items: Vec<FileSystemNode>,
    },
}

fn normalize_path(path: &str) -> String {
    let parts: Vec<&str> = path
        .split(|c| c == '/' || c == '\\') // 支持两种分隔符
        .filter(|s| !s.is_empty()) // 过滤掉空项
        .collect();

    // 拼接为标准形式
    let mut normalized = String::new();
    normalized.push('/'); // 以 '/' 开头
    normalized.push_str(&parts.join("/"));
    normalized
}

#[tauri::command]
pub async fn list_resources(path: String) -> Result<Vec<ResourceItem>, String> {
    use std::sync::Arc;
    use tokio::sync::oneshot;
    use tokio::time::{timeout, Duration};

    let (tx, rx) = oneshot::channel::<Vec<ListResp>>(); // ✅ 外部先创建通道

    let frame_container = <ListProtocol as SubProtocol>::instance();
    {
        let mut frame_guard = frame_container.lock().map_err(|_| "帧锁定失败")?;

        frame_guard.payload = ListReq {
            path: normalize_path(path.as_str()),
        };

        // ✅ 在回调中使用 tx.clone()

        let tx = Arc::new(Mutex::new(Some(tx)));
        frame_guard.callback_registry({
            let tx = tx.clone();
            Arc::new(move |frames: Vec<ListResp>| {
                if let Ok(mut tx) = tx.lock() {
                    if let Some(sender) = tx.take() {
                        let _ = sender.send(frames);
                    }
                }
            })
        });

        // ✅ 发送请求
        let mut protocol_container = global_frame_manager();
        SerialDriver::write_async(protocol_container.encode(&*frame_guard));
    }

    // ✅ 等待回调数据
    match timeout(Duration::from_millis(500), rx).await {
        Ok(Ok(list)) => Ok(list.into_iter().map(|a| a.into()).collect()),
        Ok(Err(_)) => Err("接收通道被关闭".to_string()),
        Err(_) => Err("等待超时".to_string()),
    }
}
