const MAX_PAYLOAD: usize = 512;
const SOF: u16 = 0xAA55;

use crate::driver::cmd;
use crate::driver::cmd::{FrameType, SubProtocol};
#[derive(Debug, Clone, Default)]
pub struct MekFrame {
    t_seq: u16,
    buffer: Vec<u8>,
}

impl MekFrame {
    /* 构造函数 */
    pub fn encode<T>(&mut self, protocol: &T) -> Vec<u8>
    where
        T: SubProtocol,
    {
        let payload: Vec<u8> = protocol.build();

        let payload_len = payload.len() as u16;

        //sof(2) + seq(2) + cmd(1) + payload len(2) = 9
        let mut buf = Vec::with_capacity(9 + payload.len());

        // SOF
        buf.extend(&SOF.to_le_bytes());

        // SEQ
        buf.extend(self.t_seq.to_le_bytes());

        // CMD
        buf.push(u8::from(<T as SubProtocol>::FRAME_TYPE));

        // PAYLOAD_LEN
        buf.extend(&payload_len.to_le_bytes());

        // PAYLOAD
        buf.extend(&payload);

        // CRC16
        let crc: u16 = 0x2332;
        buf.extend(&crc.to_le_bytes());

        self.t_seq += 1;

        buf
    }

    pub fn decode(&mut self) -> (Option<Vec<u8>>, usize) {
        if 9 <= self.buffer.len() {
            // 查找 SOF
            if (self.buffer[0] as u16 | (self.buffer[1] as u16) << 8 ) != SOF {
                // 弹出一个字节, 包序号为0
                let invalid_stream = self.buffer.drain(..1).collect::<Vec<u8>>();
                return (Some(invalid_stream), self.buffer.len());
            }

            // 读取头部
            let _seq = u16::from_le_bytes([self.buffer[2], self.buffer[3]]);
            let cmd = self.buffer[4];
            let payload_len = u16::from_le_bytes([self.buffer[5], self.buffer[6]]) as usize;

            if payload_len > MAX_PAYLOAD || 7 + payload_len > self.buffer.len() {
                // 长度异常或缓冲区不足 → 丢弃 SOF，查找下一个
                let invalid_stream = self.buffer.drain(..2).collect::<Vec<u8>>();
                return (Some(invalid_stream), self.buffer.len());
            }

            let payload = self.buffer[7..7 + payload_len].to_vec();
            let crc_recv = u16::from_le_bytes(
                self.buffer[7 + payload_len..7 + payload_len + 2]
                    .try_into()
                    .unwrap(),
            );

            // CRC校验结果
            let crc_calc = crc_recv;

            if crc_calc != crc_recv {
                // CRC 错误 → 丢弃 SOF，继续查找
                let invalid_stream = self.buffer.drain(..2).collect::<Vec<u8>>();
                return (Some(invalid_stream), self.buffer.len());
            }

            // 数据帧处理

            match FrameType::from(cmd) {
                FrameType::None => {
                    let invalid_stream = self.buffer.drain(..2).collect::<Vec<u8>>();
                    return (Some(invalid_stream), self.buffer.len());
                }
                FrameType::FileReadReq => {}
                FrameType::FileReadResp => {}
                FrameType::FileWriteReq => {}
                FrameType::FileWriteAck => {}
                FrameType::FileDelete => {}
                FrameType::FileDeleteAck => {}
                FrameType::Rename => {}
                FrameType::RenameAck => {}
                FrameType::DirCreate => {}
                FrameType::DirCreateAck => {}
                FrameType::DirDelete => {}
                FrameType::DirDeleteAck => {}
                FrameType::DirList => {}
                FrameType::DirListResp => {
                    let frame_container = <cmd::list::ListProtocol as SubProtocol>::instance();

                    let frame_guard = frame_container.lock();
                    if let Ok(frame) = frame_guard {
                        frame.parse(payload);
                    }

                }
                FrameType::HeartBeat => {}
                FrameType::Error => {
                    let frame_container = <cmd::err::ErrMessageProtocol as SubProtocol>::instance();
                    let frame_guard = frame_container.lock();
                    if let Ok(frame) = frame_guard {
                        frame.parse(payload);
                    }
                }
                FrameType::Cmd => {
                    let frame_container = <cmd::control::ControlProtocol as SubProtocol>::instance();
                    let frame_guard = frame_container.lock();
                    if let Ok(frame) = frame_guard {
                        frame.parse(payload);
                    }
                }
            };
            let _ = self.buffer.drain(..7 + payload_len + 2).collect::<Vec<u8>>();
            println!("完成一帧数据帧解析");
            return (None, self.buffer.len());
        }
        (None, self.buffer.len())
    }

    pub fn feed(&mut self, stream: Vec<u8>) {
        self.buffer.extend(stream);
    }
}
