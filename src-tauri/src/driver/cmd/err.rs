use crate::driver::cmd::subprotocol::{CallbackEntry, FrameType, SubProtocol, SubProtocolCallback};
use num_enum::IntoPrimitive;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, OnceLock};


#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, IntoPrimitive, Serialize, Deserialize, Default)]
pub enum McuError {
    #[default]
    // 为这个宏添加默认生成
    None = 0x00,
    NoFileSystem = 0x01,
    MountFileSystemFailed = 0x02,
    PayloadTooBig = 0x03,
    FileOpenFailed = 0x04,
    OffsetBeyondEdge = 0x05,
    Busy = 0x06,
    CmdNotFind = 0x07,
    BadLength = 0x08,
    BadSof = 0x09,
    DirOpenFailed = 0x0A,
    MemoryAllocationFailed = 0x0B,
    FileWriteFiled = 0x0C,
    FileCloseFiled = 0x0D,
    PathLengthBeyond = 0x0E,
    OffsetFailed = 0x0F,
    FileRemoveFailed = 0x10,
    RenameFailed = 0x11,
    DirCreateFailed = 0x12,
    Unknown = 0x13,
}

impl From<u8> for McuError {
    fn from(val: u8) -> Self {
        match val {
            0x00 => McuError::None,
            0x01 => McuError::NoFileSystem,
            0x02 => McuError::MountFileSystemFailed,
            0x03 => McuError::PayloadTooBig,
            0x04 => McuError::FileOpenFailed,
            0x05 => McuError::OffsetBeyondEdge,
            0x06 => McuError::Busy,
            0x07 => McuError::CmdNotFind,
            0x08 => McuError::BadLength,
            0x09 => McuError::BadSof,
            0x0A => McuError::DirOpenFailed,
            0x0B => McuError::MemoryAllocationFailed,
            0x0C => McuError::FileWriteFiled,
            0x0D => McuError::FileCloseFiled,
            0x0E => McuError::PathLengthBeyond,
            0x0F => McuError::OffsetFailed,
            0x10 => McuError::FileRemoveFailed,
            0x11 => McuError::RenameFailed,
            0x12 => McuError::DirCreateFailed,
            _ => McuError::Unknown,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Payload {
    pub err_code: McuError,
}

#[derive(Default)]
pub struct ErrMessageProtocol {
    pub payload: Payload,
    callbacks: Arc<Mutex<Vec<CallbackEntry<Payload>>>>,
    next_id: Mutex<usize>,
}

impl SubProtocol for ErrMessageProtocol {
    type ProtocolType = Payload;

    const FRAME_TYPE: FrameType = FrameType::Error;

    fn instance() -> &'static Arc<Mutex<ErrMessageProtocol>> {
        static INSTANCE: OnceLock<Arc<Mutex<ErrMessageProtocol>>> = OnceLock::new();

        INSTANCE.get_or_init(|| Arc::new(Mutex::new(ErrMessageProtocol::default())))

    }

    fn build(&self) -> Vec<u8> {
        bincode::serialize(&self.payload).unwrap()
    }

    fn parse(&self, payload: Vec<u8>) {
        // let temp: Payload = bincode::deserialize(&payload).unwrap();
        //
        // for cb in self.callbacks.lock().unwrap().iter() {
        //     // 调用回调传参数的时候使用clone()
        //     (cb.callback)(temp.clone());
        // }

        println!("{:?}", payload);
    }

    fn callback_registry(
        &self,
        cb: SubProtocolCallback<Payload>,
    ) -> Box<dyn FnOnce() + Send + Sync + 'static> {
        // 通过创建一个可变引用，对Mutex<T>进行修改
        let mut id_guard = self.next_id.lock().unwrap();
        let id = *id_guard;
        *id_guard += 1;
        drop(id_guard);

        let cb_entry = CallbackEntry {
            callback: cb,
            id: id,
        };

        self.callbacks.lock().unwrap().push(cb_entry);

        let callbacks = Arc::clone(&self.callbacks);
        Box::new(move || {
            let mut cb_guard = callbacks.lock().unwrap();
            cb_guard.retain(|cb_entry| cb_entry.id != id);
        })
    }
}
