use bincode::{Error};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, OnceLock};
use crate::driver::cmd::{CallbackEntry, FrameType, SubProtocol, SubProtocolCallback};

#[repr(u8)]
#[derive(Debug, Serialize, Deserialize, Clone, Default, Copy)]
pub enum ControlEnum {
    #[default]
    None = 0x00,
    HandShake = 0x01,
    HandShakeResp = 0x02,
}

impl From<u8> for ControlEnum {
    fn from(val: u8) -> Self {
        match val {
            0x00 => ControlEnum::None,
            0x01 => ControlEnum::HandShake,
            0x02 => ControlEnum::HandShakeResp,
            _ => ControlEnum::None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[repr(C)]
pub struct Payload {
    pub ctrl: ControlEnum,
    pub sub_payload_len: u16,
    pub sub_payload: Vec<u8>,
}

// 握手请求与应答结构体
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct HandShakeSubPayload {
    pub random_number: u32,
    pub version: u32,
}

// 控制帧解析器
#[derive(Default)]
pub struct ControlProtocol {
    pub payload: Payload,
    callbacks: Arc<Mutex<Vec<CallbackEntry<Payload>>>>,
    next_id: Mutex<usize>,
}

impl SubProtocol for ControlProtocol {
    type ProtocolType = Payload;

    const FRAME_TYPE: FrameType = FrameType::Cmd;
    fn instance() -> &'static Arc<Mutex<ControlProtocol>> {
        static INSTANCE: OnceLock<Arc<Mutex<ControlProtocol>>> = OnceLock::new();

        INSTANCE.get_or_init(|| Arc::new(Mutex::new(ControlProtocol::default())))
    }

    fn build(&self) -> Vec<u8> {
        let mut buf = Vec::new();

        let ctrl = self.payload.ctrl as u8;
        buf.push(ctrl);
        let sub_payload_len_low = self.payload.sub_payload_len & 0x00FF;
        let sub_payload_len_high = self.payload.sub_payload_len >> 8;
        buf.push(sub_payload_len_low as u8);
        buf.push(sub_payload_len_high as u8);

        buf.extend(&self.payload.sub_payload);

        buf
    }

    fn parse(&self, payload: Vec<u8>) {
        let _ret: std::result::Result<Payload, Error> = bincode::deserialize(&*payload);

        let message = Payload {
            ctrl: ControlEnum::from(payload[0]),
            sub_payload_len: (payload[1] as u16 | (payload[2] as u16) << 8),
            sub_payload: payload[3..].to_vec(),
        };


        let cbs = self.callbacks.lock().unwrap().clone();


        for cb in cbs.iter() {
            // 调用回调传参数的时候使用clone()
            (cb.callback)(message.clone());
        }
    }

    fn callback_registry(
        &mut self,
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
