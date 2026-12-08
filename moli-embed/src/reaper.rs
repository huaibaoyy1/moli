use std::sync::{OnceLock, mpsc};
use std::thread::JoinHandle;

use anyhow::{Context, Result};

pub struct Retired {
    pub thread: JoinHandle<()>,
    pub finish: Box<dyn FnOnce(bool) + Send>,
}

static REAPER: OnceLock<mpsc::Sender<Retired>> = OnceLock::new();

/// 无参数；返回共享收尾队列，创建失败报错；仅owner结束后提交join，避免每请求等待线程及轮询活跃owner。
pub fn sender() -> Result<mpsc::Sender<Retired>> {
    if let Some(sender) = REAPER.get() { return Ok(sender.clone()); }
    let (sender, receiver) = mpsc::channel::<Retired>();
    std::thread::Builder::new().name("moli-embed-reaper".to_owned()).stack_size(256 * 1024).spawn(move || {
        for retired in receiver {
            let joined = retired.thread.join().is_ok();
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (retired.finish)(joined)));
        }
    }).context("failed to start embed completion reaper")?;
    let _ = REAPER.set(sender);
    Ok(REAPER.get().expect("reaper initialized").clone())
}
