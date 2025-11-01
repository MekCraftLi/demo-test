use std::sync::{Arc, Mutex, OnceLock};
use crate::driver::cmd::{FrameType, SubProtocol, SubProtocolCallback};

#[repr(u8)]
#[derive(Clone, Default)]
pub enum ResourceType{
    #[default]
    None,
    File,
    Directory,
}


#[derive(Clone, Default)]
pub struct ListResp {
    pub name: String,
    pub f_type: ResourceType,
    pub size: usize,
}

#[derive(Clone, Default)]
pub struct ListReq {
    pub path: String
}


#[derive(Clone, Default)]
pub struct ListProtocol {
    pub payload: ListReq,
    cb: Option<SubProtocolCallback<Vec<ListResp>>>,
}

impl SubProtocol for ListProtocol {

    type ProtocolType = Vec<ListResp>;
    const FRAME_TYPE: FrameType = FrameType::DirList;

    fn instance() -> &'static Arc<Mutex<Self>> {
        static INSTANCE: OnceLock<Arc<Mutex<ListProtocol>>> = OnceLock::new();

        INSTANCE.get_or_init(|| {Arc::new(Mutex::new(ListProtocol::default()))})
    }

    fn build(&self) -> Vec<u8> {

        let mut payload = self.payload.path.as_bytes().to_vec();

        payload.push(0);

        payload
    }

    fn parse(&self, payload: Vec<u8>) {
        let mut frames = Vec::new();
        let mut i = 0;

        while i < payload.len() {
            // 每段至少要有一个类型字节
            if i >= payload.len() {
                break;
            }

            // 1️⃣ 取类型字节
            let kind_byte = payload[i];
            i += 1;

            if i >= payload.len() - 4 {
                break;
            }

            // 至少有四个字节的大小段
            let file_size = payload[i] as u32
            | (payload[i + 1] as u32) << 8
            | (payload[i + 2] as u32) << 16
            | (payload[i + 3] as u32) << 24;

            i += 4;

            // 2️⃣ 找到下一个 '\0'
            if let Some(pos) = payload[i..].iter().position(|&b| b == 0) {
                let str_bytes = &payload[i..i + pos];
                i += pos + 1; // 跳过字符串和 \0

                // 3️⃣ 解析字符串部分
                let text = String::from_utf8_lossy(str_bytes).to_string();

                // 4️⃣ 转换枚举
                let kind = match kind_byte {
                    1 => ResourceType::File,
                    2 => ResourceType::Directory,
                    _other => ResourceType::None,
                };


                frames.push(ListResp { name: text, f_type: kind, size: file_size as usize});
            } else {
                // 没找到 \0，说明数据不完整，直接退出
                break;
            }
        }

        if let Some(cb) = self.cb.as_ref() {
            cb(frames);
        }
    }

    fn callback_registry(&mut self, cb: SubProtocolCallback<Self::ProtocolType>) -> Box<dyn FnOnce() + Send + Sync + 'static> {
        self.cb = Some(cb);
        Box::new(move||{})
    }



}