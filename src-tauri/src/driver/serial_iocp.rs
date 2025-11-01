#![allow(unused)]

use serialport::SerialPort;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
};
use std::time::Duration;
use std::{mem, ptr, thread};

use crossbeam_channel::{bounded, Receiver, Sender, TryRecvError};
use crossbeam_queue::SegQueue;
use std::ffi::{c_void, OsStr};
use std::iter::once;
use std::mem::zeroed;
use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Devices::Communication::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::IO::*;

/// Size of one IO buffer. Choose >= max frame size, maybe 4096.
const IO_BUF_SIZE: usize = 4096;
/// Number of preallocated buffers in pool
const POOL_CAPACITY: usize = 64;

/// Kind of IO operation
#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum IoKind {
    Read = 1,
    Write = 2,
}

/// Buffer allocated for an overlapped operation.
/// We box this and pass pointer in ReadFile/WriteFile as the overlapped pointer.

/// Simple error type
#[derive(Debug)]
pub enum SerialError {
    Win(windows::core::Error),
    Io(std::io::Error),
    DuplicateOpen(String, String),
    Other(String),
}

impl From<windows::core::Error> for SerialError {
    fn from(e: windows::core::Error) -> Self {
        SerialError::Win(e)
    }
}
impl From<std::io::Error> for SerialError {
    fn from(e: std::io::Error) -> Self {
        SerialError::Io(e)
    }
}

static SERIAL_DRIVER: OnceLock<Arc<Mutex<SerialDriver>>> = OnceLock::new();

/// The main driver
pub struct SerialDriver {
    port_name: String,
    iocp: HANDLE,
    handle: HANDLE,
    running: Arc<AtomicBool>,
    write_tx: Option<Sender<Vec<u8>>>,
    // keep pool and worker alive
    _pool: Arc<BufferPool>,
    _worker: Option<thread::JoinHandle<()>>,
    _writer: Option<thread::JoinHandle<()>>,
}

unsafe impl Send for SerialDriver {}
unsafe impl Sync for SerialDriver {}

/// Buffer pool: lock-free queue of Box<IoBuffer>
#[repr(C)]
struct IoBuffer {
    pub overlapped: OVERLAPPED,
    pub kind: IoKind,
    pub buf: Vec<u8>,
}

impl IoBuffer {
    pub fn new(kind: IoKind, size: usize) -> Box<Self> {
        Box::new(Self {
            kind,
            overlapped: unsafe { mem::zeroed() },
            buf: vec![0u8; size],
        })
    }
}

// ⚠️ unsafe impl：手动声明线程安全
unsafe impl Send for IoBuffer {}
unsafe impl Sync for IoBuffer {}

pub struct BufferPool {
    queue: SegQueue<*mut IoBuffer>,
}

unsafe impl Send for BufferPool {}
unsafe impl Sync for BufferPool {}

impl BufferPool {
    fn new(capacity: usize, buf_size: usize) -> Arc<Self> {
        let pool = Arc::new(Self {
            queue: SegQueue::new(),
        });
        for _ in 0..capacity {
            let b = IoBuffer::new(IoKind::Read, buf_size);
            pool.queue.push(Box::into_raw(b));
        }
        pool
    }

    fn acquire(&self) -> *mut IoBuffer {
        self.queue
            .pop()
            .unwrap_or_else(|| Box::into_raw(IoBuffer::new(IoKind::Read, 4096)))
    }

    fn release(&self, ptr: *mut IoBuffer) {
        self.queue.push(ptr);
    }
}

impl Drop for BufferPool {
    fn drop(&mut self) {
        while let Some(ptr) = self.queue.pop() {
            unsafe {
                drop(Box::from_raw(ptr));
            }
        }
    }
}
#[inline(always)]
fn dcb_set_flag(bitfield: &mut u32, bit: u32, value: bool) {
    if value {
        *bitfield |= 1 << bit;
    } else {
        *bitfield &= !(1 << bit);
    }
}

#[inline(always)]
fn dcb_set_field(bitfield: &mut u32, shift: u32, width: u32, value: u32) {
    let mask = ((1 << width) - 1) << shift;
    *bitfield = (*bitfield & !mask) | ((value << shift) & mask);
}
static INSTANCE: OnceLock<Arc<Mutex<SerialDriver>>> = OnceLock::new();
impl SerialDriver {
    /// Open device and start IOCP worker & writer.
    /// on_data is called when a read completes with the buffer (Vec<u8>) - ownership moved.

    pub fn instance() -> &'static Arc<Mutex<SerialDriver>>{
        INSTANCE.get_or_init(|| Arc::new(Mutex::new(
        SerialDriver{
            port_name: "".to_string(),
            iocp: HANDLE(0 as *mut c_void),
            handle: HANDLE(0 as *mut c_void),
            running: Arc::new(AtomicBool::new(false)),
            write_tx: None,
            _pool: BufferPool::new(POOL_CAPACITY, IO_BUF_SIZE),
            _worker: None,
            _writer: None,
        }
        )))
    }
    pub fn open(
        port_name: &str,
        baud: u32,
        on_data: impl Fn(Vec<u8>) + Send + Sync + 'static,
    ) -> Result<(), SerialError> {

        let serial_container = SerialDriver::instance();

        let mut serial = serial_container.lock().unwrap();


        // 如果已经打开，返回重复开启错误
        if (serial.running.load(Ordering::SeqCst)) == true {
            return Err(SerialError::DuplicateOpen(port_name.to_string(), port_name.to_string()));
        }




        let pname = if port_name.to_lowercase().starts_with(r"\\.\") {
            port_name.to_string()
        } else {
            format!(r"\\.\{}", port_name)
        };

        // convert to wide
        let wide: Vec<u16> = OsStr::new(&pname).encode_wide().chain(once(0)).collect();

        unsafe {
            // 1.1 OVERLAPPED模式读取文件
            let handle = CreateFileW(
                PCWSTR(wide.as_ptr()),                        // lpFileName
                FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0,   // dwDesiredAccess
                FILE_SHARE_MODE(0),                           // dwShareMode = 0（独占）
                None,                                         // lpSecurityAttributes
                OPEN_EXISTING,                                // dwCreationDisposition
                FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED, // dwFlagsAndAttributes
                None,                                         // hTemplateFile
            )?;

            if handle == INVALID_HANDLE_VALUE {
                return Err(SerialError::Io(std::io::Error::last_os_error()));
            }

            println!("创建文件的句柄：{:#x}", handle.0 as usize);



            //
            // 1.2 配置DCB
            let mut dcb: DCB = zeroed();
            dcb.DCBlength = std::mem::size_of::<DCB>() as u32;
            GetCommState(handle, &mut dcb)?;

            dcb.BaudRate = baud;
            dcb.ByteSize = 8;
            dcb.Parity = DCB_PARITY(0u8);
            dcb.StopBits = DCB_STOP_BITS(0u8);

            // 1.3 配置串口标志位
            dcb_set_flag(&mut dcb._bitfield, 0, true); // fBinary = 1
            dcb_set_flag(&mut dcb._bitfield, 1, false); // fParity = 0
            dcb_set_flag(&mut dcb._bitfield, 2, false); // fOutxCtsFlow = 0
            dcb_set_flag(&mut dcb._bitfield, 3, false); // fOutxDsrFlow = 0
            dcb_set_field(&mut dcb._bitfield, 4, 2, 1); // fDtrControl = ENABLE
            dcb_set_flag(&mut dcb._bitfield, 6, false); // fDsrSensitivity = 0
            dcb_set_flag(&mut dcb._bitfield, 7, false); // fTXContinueOnXoff = 0
            dcb_set_flag(&mut dcb._bitfield, 8, false); // fOutX = 0
            dcb_set_flag(&mut dcb._bitfield, 9, false); // fInX = 0
            dcb_set_flag(&mut dcb._bitfield, 10, false); // fErrorChar = 0
            dcb_set_flag(&mut dcb._bitfield, 11, false); // fNull = 0
            dcb_set_field(&mut dcb._bitfield, 12, 2, 1); // fRtsControl = ENABLE
            dcb_set_flag(&mut dcb._bitfield, 14, false); // fAbortOnError = 0
                                                         // 1.4 提交DCB配置
            SetCommState(handle, &dcb)?;

            // 1.5 设置和提交超时时间
            let timeouts = COMMTIMEOUTS {
                ReadIntervalTimeout: 1,
                ReadTotalTimeoutMultiplier: 0,
                ReadTotalTimeoutConstant: 0,
                WriteTotalTimeoutMultiplier: 0,
                WriteTotalTimeoutConstant: 0,
            };
            let _ = SetCommTimeouts(handle, &timeouts);

            // 2.1 创建IOCP
            let iocp = CreateIoCompletionPort(handle, None, 129, 0).unwrap();

            println!("创建的IOCP的handle: {:#x}", iocp.0 as usize);


            if iocp.is_invalid() {
                CloseHandle(handle);
                return Err(SerialError::Other("CreateIoCompletionPort failed".into()));
            }


            // set comm mask to listen for RXCHAR and errors
            if SetCommMask(handle, EV_RXCHAR | EV_ERR).is_err() {
                println!("监听串口失败");
            }
            println!("SetCommMask设置EV_RECHAR | EV_ERR事件");

            // 2.1 配置缓冲池

            let pool_arc = serial._pool.clone();
            //
            //             // 2.5 设置写入队列
            let (write_tx, write_rx) = bounded::<Vec<u8>>(1024);

            // 2.6 设置运行标志位
            let running = serial.running.clone();

            // 2.7 创建IOCP循环线程
            let on_data = Arc::new(on_data);
            let running_worker = running.clone();
            let pool_worker = pool_arc.clone();
            let handle_clone = handle.0 as isize;
            let iocp_clone = iocp.0 as isize;
            let on_data_clone = on_data.clone();

            //==================================================================================================

            // 接收处理线程

            let worker = thread::spawn(move || {
                // Post initial read(s)
                // we post N outstanding reads to keep pipeline full
                const INITIAL_READS: usize = 4;

                for _ in 0..INITIAL_READS {
                    // 申请缓冲区
                    let buf_ptr = pool_worker.acquire();
                    (*buf_ptr).kind = IoKind::Read;
                    let buf_len = (*buf_ptr).buf.len();
                    let buf_slice =
                        std::slice::from_raw_parts_mut((*buf_ptr).buf.as_mut_ptr(), buf_len);

                    // 2️⃣ 必须确保 overlapped 内存被完全清零
                    // 这一点很重要，否则 IOCP 收到事件后结构体内容不确定
                    (*buf_ptr).overlapped = mem::zeroed::<OVERLAPPED>();

                    // 3️⃣ 启动异步读操作
                    println!("读取的文件句柄:{:#x}", handle_clone);
                    let res = unsafe {
                        ReadFile(
                            HANDLE(handle_clone as *mut c_void),
                            Some(buf_slice),                  // ✅ 新版直接传切片
                            None,                             // ✅ overlapped 模式必须是 None
                            Some(&mut (*buf_ptr).overlapped), // ✅ 新版 Option 包装
                        )
                    };

                    // 4️⃣ 检查结果
                    match res {
                        Ok(()) => continue, // ✅ 已经同步完成（极少见）
                        Err(e) => {
                            if e != ERROR_IO_PENDING.into() {
                                eprintln!("Read File Failed:,{:?}", e);
                            } else {
                                println!("异步读取");
                            }
                        }
                    }

                    let err = GetLastError();
                    println!("GetLastError:{:?}", err);
                    match err {
                        err_code if err_code == ERROR_IO_PENDING.into() => {
                            // ✅ 异步操作已提交，等待 IOCP 回调
                        }
                        _ => {
                            // ❌ 真正的错误
                            pool_worker.release(buf_ptr);
                            eprintln!("ReadFile failed to initiate: {err:?}");
                            break;
                        }
                    }
                }

                // IOCP main loop
                while running_worker.load(Ordering::SeqCst) {
                    let mut bytes_transferred: u32 = 0;
                    let mut completion_key: usize = 0;
                    let mut ol_ptr: *mut OVERLAPPED = null_mut();

                    let ok = unsafe {
                        let ret = GetQueuedCompletionStatus(
                            HANDLE(iocp_clone as *mut c_void),
                            &mut bytes_transferred,
                            &mut completion_key,
                            &mut ol_ptr,
                            INFINITE,
                        );

                        println!("GetQueuedCompletionStatus返回结果:{:?}", ret);
                        println!("传入参数IOCP队列状态的句柄:{:#x}", iocp_clone);
                        println!("bytes_transferred:{}", bytes_transferred);
                        println!("completion_key:{}", completion_key);
                        println!("ol_ptr:{}", ol_ptr as usize);
                    };

                    if ol_ptr.is_null() {
                        // special wakeup or shutdown
                        continue;
                    }

                    // ol_ptr is pointer to overlapped inside IoBuffer.
                    // compute pointer to IoBuffer: overlapped field is at offset 0 in IoBuffer struct, so ol_ptr == &mut (*buf_ptr).overlapped
                    // So we can cast pointer to IoBuffer
                    let buf_ptr = (ol_ptr as *mut IoBuffer);

                    // Safety: we allocated this as Box<IoBuffer>, so reconstruct
                    let mut boxed = unsafe { Box::from_raw(buf_ptr) };

                    // Now handle based on kind
                    match boxed.kind {
                        IoKind::Read => {
                            let mut n: u32 = 0;

                            GetOverlappedResult(
                                HANDLE(handle_clone as *mut c_void),
                                &mut boxed.overlapped,
                                &mut n,
                                false,
                            );

                            // 4️⃣ 清空缓冲区
                            let mut errors: CLEAR_COMM_ERROR_FLAGS = CLEAR_COMM_ERROR_FLAGS(0);
                            let mut commstat: COMSTAT = zeroed();
                            ClearCommError(
                                HANDLE(handle_clone as *mut c_void),
                                Some(&mut errors),
                                Some(&mut commstat),
                            );
                            PurgeComm(
                                HANDLE(handle_clone as *mut c_void),
                                PURGE_COMM_FLAGS(PURGE_RXCLEAR.0 | PURGE_TXCLEAR.0),
                            );

                            if n > 0 {
                                // take ownership of buffer content without copy by shrinking vec and moving
                                let mut v = boxed.buf[..(n as usize)].to_vec();

                                // set len to n; buf was allocated with size capacity but its len equals capacity
                                unsafe {
                                    v.set_len(n as usize);
                                    let s = String::from_utf8_lossy(&v);
                                    println!("{}", s)
                                } // safe because data written by kernel
                                  // call callback - note: callback should not block long; consider channel to parsing thread
                                (on_data_clone)(v);

                                pool_worker.release(Box::into_raw(boxed));
                            } else {
                                // n == 0: maybe graceful disconnect
                            }

                            // after processing, allocate new buffer for next Read
                            // Rather than push boxed back to pool (it was consumed), we allocate a new buffer or reuse by re-boxing.
                            // allocate a fresh buffer and post another read
                            let new_ptr = pool_worker.acquire();
                            unsafe {
                                (*new_ptr).kind = IoKind::Read;
                                (*new_ptr).overlapped = std::mem::zeroed();

                                let len = (*new_ptr).buf.len();

                                let slice: &mut [u8] = std::slice::from_raw_parts_mut(
                                    (*new_ptr).buf.as_mut_ptr(),
                                    len,
                                );

                                // 新版 ReadFile 调用
                                let res = ReadFile(
                                    HANDLE(handle_clone as *mut c_void),
                                    Some(slice),
                                    None, // overlapped 模式：此处必须 None
                                    Some(&mut (*new_ptr).overlapped),
                                );

                                match res {
                                    Ok(_) => {
                                        // ✅ 同步完成（极少情况）
                                    }
                                    Err(err) => {
                                        // 提取 Win32 错误码

                                        if err != ERROR_IO_PENDING.into() {
                                            // ❌ 真错误
                                            pool_worker.release(new_ptr);
                                            eprintln!("ReadFile failed to start {:?}", err);
                                            // 可选择尝试重连或退出
                                        } else {
                                            // ✅ 异步操作成功提交，等待 IOCP 通知
                                        }
                                    }
                                }
                            }
                            // free boxed (it contained original buf vector) - boxed drops here and memory freed
                        }
                        IoKind::Write => {
                            // write completed: nothing to deliver; free buffer or return to pool
                            // bytes_transferred indicates how many bytes written
                            // Free or recycle buffer: return boxed.buf's allocation to pool
                            // We want to reuse boxed for later reads - but sizes/kind differ; simplest: release memory by pushing pointer to pool after resetting
                            // For simplicity we drop boxed and not reuse
                            // boxed drops here

                            pool_worker.release(Box::into_raw(boxed));
                        }
                    }
                    // loop continue
                } // end while
                  // On exit, close iocp?

                println!("worker线程停止");
            });

            // Writer thread: consumes write_rx, issues WriteFile overlapped using new IoBuffer each time
            // writer thread: 不使用 IOCP，直接同步写
            let writer_handle = {
                let handle_writer = handle.0 as isize;
                let running_writer = running.clone();
                let write_rx = write_rx.clone();

                thread::spawn(move || {
                    while running_writer.load(Ordering::SeqCst) {
                        let mut ov: Box<OVERLAPPED> = Box::new(zeroed());

                        let ov_ptr = Box::into_raw(ov);

                        match write_rx.recv() {
                            Ok(write_buf) => unsafe {
                                let mut bytes_written: u32 = 0;
                                if write_buf.len() == 0 {
                                    continue;
                                }
                                let slice = &write_buf[..];
                                let res = WriteFile(
                                    HANDLE(handle_clone as *mut c_void),
                                    Some(slice),
                                    None,
                                    Some(ov_ptr.clone()),
                                );
                                match res {
                                    Ok(_) => {
                                        println!("同步写入 {} 字节", bytes_written);
                                    }
                                    Err(e) => {
                                        if e != ERROR_IO_PENDING.into() {
                                            eprintln!("WriteFile failed: {:?}", e);
                                        } else {
                                            println!("成功发送数据帧");
                                        }
                                    }
                                }
                            },
                            Err(e) =>  {
                                eprintln!("\r\n写入失败:{:?}\r\n", e);
                                continue
                            },
                        }
                    }

                    println!("writer线程停止");
                })
            };


            serial.port_name = pname;
            serial.handle = handle;
            serial.iocp = iocp;
            serial.running.store(true, Ordering::SeqCst);
            serial.write_tx = Some(write_tx);
            serial._worker = Some(worker);
            serial._writer = Some(writer_handle);

            Ok(())
        } // unsafe
    }

    /// enqueue async write (returns quickly)
    pub fn write_async(data: Vec<u8>){

        let serial_container = SerialDriver::instance();

        let serial = serial_container.lock().unwrap();

        // 检查是否是运行状态
        if (serial.running.load(Ordering::SeqCst)) == true {

            // 检查是否存在发送队列
            if let Some(writer_tx) = serial.write_tx.as_ref() {

                // 检查是否存在发送线程
                if let Some(_) = serial._writer {

                    if let Err(e) = serial.write_tx.as_ref().unwrap().send(data) {

                        eprintln!("队列发送失败:{:?}", e);
                    }
                }
            }

        }

    }

    /// Close and stop
    pub fn close() {

        let serial_container = SerialDriver::instance();
        let mut serial = serial_container.lock().unwrap();


        if serial.iocp == HANDLE(0 as *mut c_void)
            || serial.handle == HANDLE(0 as *mut c_void)
            || serial._writer.is_none()
            || serial._worker.is_none() {
            return;
        }

        serial.running.store(false, Ordering::SeqCst);

        unsafe {
            PostQueuedCompletionStatus(serial.iocp, 0, 0, None);
            drop(serial.write_tx.take().unwrap());
        }


        // 等待线程退出
        if let Some(worker) = serial._worker.take() {
            if let Err(e) = worker.join() {
                eprintln!("Error joining worker thread: {:?}", e);
            }
        }
        if let Some(writer) = serial._writer.take() {
            if let Err(e) = writer.join() {
                eprintln!("Error joining writer thread: {:?}", e);
            }
        }

        unsafe {
            CloseHandle(serial.handle);
            CloseHandle(serial.iocp);
        }

        println!("串口{}已关闭并释放资源。", serial.port_name);
    }
}
