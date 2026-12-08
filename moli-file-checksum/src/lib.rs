//! 宿主共用的区间 SHA-256 搜索；运行时租约管理 Rayon 线程的创建和回收。

use std::{fmt, io, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}};

mod registry;
mod kernel;
mod search;
pub use registry::{Registry, SearchTask, parse_source};
pub use search::{SearchParams, SearchResult, search};

const MAX_INPUT: usize = 4 * 1024 * 1024;
static RUNTIME: Mutex<Option<Registration>> = Mutex::new(None);

struct Registration {
    pool: Arc<Pool>,
    owners: usize,
}

#[derive(Default)]
struct Pool {
    closed: AtomicBool,
    search: search::Pool,
}

#[derive(Debug)]
pub enum Error {
    Unavailable,
    Closed,
    TooLarge,
    UnsupportedWidth { hex_width: String, target: String },
    InvalidParams(&'static str),
    Spawn(io::Error),
}

impl fmt::Display for Error {
    /// 输出不含候选及盐值的错误；formatter 为输出器，返回格式化结果，写入错误向上传递。
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => formatter.write_str("search runtime is unavailable"),
            Self::Closed => formatter.write_str("search task was cancelled"),
            Self::TooLarge => formatter.write_str("search input exceeds 4 MiB"),
            Self::UnsupportedWidth { .. } => formatter.write_str("unsupported hex width"),
            Self::InvalidParams(message) => formatter.write_str(message),
            Self::Spawn(error) => write!(formatter, "cannot start search thread: {error}"),
        }
    }
}

impl std::error::Error for Error {}

/// EXE 或 DLL Engine 持有的运行时租约；最后一个宿主释放时取消计算并等待所有线程退出。
pub struct Runtime {
    pool: Arc<Pool>,
}

impl Runtime {
    /// 无参数；取得进程共用租约，无 I/O，返回运行时或错误；宿主须在计算线程之外持有和释放。
    pub fn start() -> Result<Self, Error> {
        let mut current = RUNTIME.lock().unwrap();
        let registration = current.get_or_insert_with(|| Registration { pool: Arc::new(Pool::default()), owners: 0 });
        registration.owners += 1;
        Ok(Self { pool: Arc::clone(&registration.pool) })
    }
}

impl Drop for Runtime {
    /// 归还宿主租约；无参数和返回值，最后一次释放先关闭提交再 join，不从搜索线程调用。
    fn drop(&mut self) {
        let mut current = RUNTIME.lock().unwrap();
        let Some(registration) = current.as_mut() else { return; };
        registration.owners -= 1;
        if registration.owners == 0 {
            self.pool.closed.store(true, Ordering::Release);
            self.pool.search.shutdown();
            current.take();
        }
    }
}

/// 只获取活动运行时；无参数，返回共享池或不可用错误，不新增宿主租约，不改变生命周期。
fn pool() -> Result<Arc<Pool>, Error> {
    RUNTIME.lock().unwrap().as_ref().map(|registration| Arc::clone(&registration.pool)).ok_or(Error::Unavailable)
}

#[cfg(test)]
mod tests;
