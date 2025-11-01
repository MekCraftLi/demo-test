pub mod control;
pub mod err;
pub mod list;

use num_enum::IntoPrimitive;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use std::sync::{Arc, Mutex};

#[repr(u8)]
#[derive(Debug, Clone, PartialEq, Eq, IntoPrimitive, Serialize, Deserialize)]
pub enum FrameType {
    None = 0x00,

    // ---------- 文件操作 ----------
    ///< Description: Request to read a file
    ///< Payload: File path, offset, length
    ///< Note: Worker reads from LittleFS and responds with FileReadResp
    FileReadReq = 0x01,

    ///< Description: Response containing file data
    ///< Payload: File data + optional sequence number for multi-part
    ///< Note: Feed reassembles multipart frames automatically
    FileReadResp = 0x02,

    ///< Description: Request to write a file
    ///< Payload: File path, offset, length + file data
    ///< Note: Worker writes to LittleFS and responds with FileWriteAck
    FileWriteReq = 0x03,

    ///< Description: Acknowledgment of file write
    ///< Payload: Status code (0=success, non-zero=error)
    ///< Note: Indicates result of FileWriteReq
    FileWriteAck = 0x04,

    ///< Description: Request to delete a file
    ///< Payload: File path
    ///< Note: Worker responds with FileDeleteAck
    FileDelete = 0x05,

    ///< Description: Response to FileDelete
    ///< Payload: Status code (0=success, non-zero=error)
    FileDeleteAck = 0x06,

    ///< Description: Request to rename/move a file
    ///< Payload: Old file path + New file path
    ///< Note: Worker calls lfs_rename() and responds with FILE_RENAME_ACK
    Rename = 0x0E,

    ///< Description: Response to FILE_RENAME
    ///< Payload: Status code (0=success, non-zero=error)
    RenameAck = 0x0F,

    // ---------- 目录操作 ----------
    ///< Description: Request to create a directory
    ///< Payload: Directory path
    ///< Note: Worker calls lfs_mkdir() and responds with DirCreateAck
    DirCreate = 0x12,

    ///< Description: Response to DirCreate
    ///< Payload: Status code (0=success, non-zero=error)
    DirCreateAck = 0x13,

    ///< Description: Request to delete a directory
    ///< Payload: Directory path
    ///< Note: Worker calls lfs_remove() and responds with DirDeleteAck
    DirDelete = 0x14,

    ///< Description: Response to DirDelete
    ///< Payload: Status code (0=success, non-zero=error)
    DirDeleteAck = 0x15,

    ///< Description: Request to list directory contents
    ///< Payload: Directory path
    ///< Note: Worker responds with DirListResp
    DirList = 0x18,

    ///< Description: Response containing directory entries
    ///< Payload: File and sub-directory names
    DirListResp = 0x19,

    // ---------- 系统与控制 ----------
    ///< Description: Heartbeat frame for link keep-alive
    ///< Payload: Optional timestamp or random number
    ///< Note: Ensures MCU and host remain connected
    HeartBeat = 0x20,

    ///< Description: Error reporting frame
    ///< Payload: Error code + description
    ///< Note: Used to report CRC, protocol, or file operation errors
    Error = 0x21,

    ///< Description: System command frame
    ///< Payload: Command ID + parameters
    ///< Note: Can be extended for operations like reboot, status query
    Cmd = 0x22,
}

impl From<u8> for FrameType {
    fn from(val: u8) -> Self {
        match val {
            0x00 => FrameType::None,
            0x01 => FrameType::FileReadReq,
            0x02 => FrameType::FileReadResp,
            0x03 => FrameType::FileWriteReq,
            0x04 => FrameType::FileWriteAck,
            0x05 => FrameType::FileDelete,
            0x06 => FrameType::FileDeleteAck,
            0x0E => FrameType::Rename,
            0x0F => FrameType::RenameAck,
            0x12 => FrameType::DirCreate,
            0x13 => FrameType::DirCreateAck,
            0x14 => FrameType::DirDelete,
            0x15 => FrameType::DirDeleteAck,
            0x18 => FrameType::DirList,
            0x19 => FrameType::DirListResp,
            0x20 => FrameType::HeartBeat,
            0x21 => FrameType::Error,
            0x22 => FrameType::Cmd,
            _ => FrameType::None,
        }
    }
}


pub type SubProtocolCallback<T> = Arc<dyn Fn(T) + Send + Sync + 'static>;

#[derive(Clone)]
pub struct CallbackEntry<T>{
    pub callback: SubProtocolCallback<T>,
    pub id: usize,
}


// Send:所有权安全地在线程间移动
// Sync:多个协议安全地共享引用
// Debug:可调试打印
// 'static:所有值在在整个程序运行期间有效

// 对象安全
/// 1. 所有方法不能返回Self
/// 2. 不能有泛型方法
/// 3. 不能有关联常量或者关联类型
pub trait SubProtocol: Send + Sync + 'static {

    type ProtocolType;

    const FRAME_TYPE: FrameType;

    fn instance() -> &'static Arc<Mutex<Self>>;

    /// 生成paylaod与cmd
    fn build(&self) -> Vec<u8>;

    /// 解析
    fn parse(&self, payload: Vec<u8>);

    /// 注册回调
    fn callback_registry(&mut self, cb: SubProtocolCallback<Self::ProtocolType>) -> Box<dyn FnOnce() + Send + Sync + 'static>;
}