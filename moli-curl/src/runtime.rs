//! Owns the common native thread used by the WebSocket transport.
//!
//! 线程和Multi在首次提交WebSocket时才创建：多数Page从不打开WebSocket，按Page预建线程只会增加常驻线程与空闲轮询唤醒。

mod config;
pub(crate) mod diagnostics;
pub(crate) mod identity;
mod owner;
use crate::websocket::{CurlWebSocketConnector, Submission};
use anyhow::{Context, Result, bail};
use crossbeam_channel::Sender;
use curl::multi::MultiWaker;
use parking_lot::Mutex;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

pub use config::CurlMultiRuntimeConfig;
pub use identity::CurlTransferId;
use owner::CurlRuntimeOwner;

#[derive(Debug)]
pub(crate) enum CurlRuntimeCommand {
    Shutdown,
}

/// Owns at most one native thread, started on first WebSocket submission. Request handles cannot extend its lifetime or join it.
#[derive(Debug)]
pub struct CurlMultiRuntime {
    websocket_connector: CurlWebSocketConnector,
    owner: Arc<LazyOwner>,
}

impl CurlMultiRuntime {
    /// 校验配置并创建未启动的运行时；config为线程名与轮询配置，返回运行时，配置非法报错；不创建线程或Multi，首次connect才启动。
    pub fn new(config: CurlMultiRuntimeConfig) -> Result<Self> {
        config.validate()?;
        let owner = Arc::new(LazyOwner { config, shutdown_requested: Arc::new(AtomicBool::new(false)), state: Mutex::new(OwnerState::Idle) });
        Ok(Self { websocket_connector: CurlWebSocketConnector::new(Arc::clone(&owner)), owner })
    }

    /// 关闭运行时；无参数无返回，幂等；已启动时通知owner并join其线程，未启动时只标记关闭，之后的connect均报错。
    pub fn shutdown(&self) {
        self.owner.shutdown();
    }

    /// Creates WebSockets on this runtime's owner and Multi. The capability
    /// cannot keep the runtime alive or shut down unrelated HTTP transfers.
    pub fn websocket_connector(&self) -> CurlWebSocketConnector {
        self.websocket_connector.clone()
    }

    /// 测试用：owner线程是否已启动；无参数，返回布尔，无错误。
    #[cfg(test)]
    fn is_started(&self) -> bool {
        matches!(*self.owner.state.lock(), OwnerState::Running(_))
    }
}

impl Drop for CurlMultiRuntime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// 按需启动的owner；连接器clone只持有此状态，不持有线程生命周期，线程仍由CurlMultiRuntime的shutdown/Drop负责join。
#[derive(Debug)]
pub(crate) struct LazyOwner {
    config: CurlMultiRuntimeConfig,
    shutdown_requested: Arc<AtomicBool>,
    state: Mutex<OwnerState>,
}

#[derive(Debug)]
enum OwnerState {
    Idle,
    Running(RunningOwner),
    Closed,
}

#[derive(Debug)]
struct RunningOwner {
    command_tx: Sender<CurlRuntimeCommand>,
    submissions: Sender<Submission>,
    waker: MultiWaker,
    handle: Option<thread::JoinHandle<()>>,
}

impl LazyOwner {
    /// 运行时是否已请求关闭；无参数，返回布尔，无错误，不加锁。
    pub(crate) fn is_closed(&self) -> bool {
        self.shutdown_requested.load(Ordering::Acquire)
    }

    /// 返回已运行owner的提交端与waker，首次调用时启动线程；无参数；已关闭或线程/Multi创建失败时报错，失败后保持未启动以便下次重试。
    /// 启动在锁内完成，保证并发首个connect只建一个线程；等待owner发布waker为一次短暂阻塞，仅发生在首个WebSocket。
    pub(crate) fn ensure_started(&self) -> Result<(Sender<Submission>, MultiWaker)> {
        if self.shutdown_requested.load(Ordering::Acquire) { bail!("curl WebSocket runtime is closed"); }
        let mut state = self.state.lock();
        match &*state {
            OwnerState::Running(running) => return Ok((running.submissions.clone(), running.waker.clone())),
            OwnerState::Closed => bail!("curl WebSocket runtime is closed"),
            OwnerState::Idle => {}
        }
        let (command_tx, command_rx) = crossbeam_channel::unbounded();
        let (waker_tx, waker_rx) = crossbeam_channel::bounded(1);
        let (submissions, websocket_rx) = CurlWebSocketConnector::channel();
        let config = self.config.clone();
        let owner_shutdown = Arc::clone(&self.shutdown_requested);
        let handle = thread::Builder::new()
            .name(self.config.thread_name.clone())
            .spawn(move || CurlRuntimeOwner::run(config, command_rx, waker_tx, owner_shutdown, websocket_rx))
            .context("failed to spawn curl multi runtime owner thread")?;
        let waker = waker_rx.recv().context("curl multi runtime owner did not publish a waker")?;
        *state = OwnerState::Running(RunningOwner { command_tx, submissions: submissions.clone(), waker: waker.clone(), handle: Some(handle) });
        Ok((submissions, waker))
    }

    /// 标记关闭并停止已启动的owner；无参数无返回，幂等；join在释放锁后执行，避免与并发connect互等。
    fn shutdown(&self) {
        self.shutdown_requested.store(true, Ordering::SeqCst);
        let previous = std::mem::replace(&mut *self.state.lock(), OwnerState::Closed);
        if let OwnerState::Running(mut running) = previous {
            let _ = running.command_tx.send(CurlRuntimeCommand::Shutdown);
            let _ = running.waker.wakeup();
            if let Some(handle) = running.handle.take() { let _ = handle.join(); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::websocket::CurlWebSocketRequest;

    fn runtime() -> CurlMultiRuntime {
        CurlMultiRuntime::new(CurlMultiRuntimeConfig { thread_name: "lazy-curl-test".to_owned(), ..CurlMultiRuntimeConfig::default() }).unwrap()
    }

    /// 创建与取连接器都不启动线程；首个connect启动，之后复用同一owner；shutdown后拒绝新连接。
    #[test]
    fn owner_starts_on_first_connect_only() {
        let runtime = runtime();
        let connector = runtime.websocket_connector();
        assert!(!runtime.is_started(), "new() must not spawn the owner thread");
        let first = connector.connect(CurlWebSocketRequest::new("ws://127.0.0.1:9/".to_owned()));
        assert!(first.is_ok(), "first connect should start the owner: {:?}", first.err());
        assert!(runtime.is_started());
        assert!(connector.connect(CurlWebSocketRequest::new("ws://127.0.0.1:9/".to_owned())).is_ok());
        drop(first);
        runtime.shutdown();
        assert!(!runtime.is_started());
        let error = connector.connect(CurlWebSocketRequest::new("ws://127.0.0.1:9/".to_owned())).unwrap_err();
        assert!(error.to_string().contains("closed"), "{error}");
    }

    /// 从未使用即关闭：不启动线程，连接器clone在运行时drop后仍只返回关闭错误。
    #[test]
    fn shutdown_before_start_never_spawns() {
        let runtime = runtime();
        let connector = runtime.websocket_connector();
        drop(runtime);
        let error = connector.connect(CurlWebSocketRequest::new("ws://127.0.0.1:9/".to_owned())).unwrap_err();
        assert!(error.to_string().contains("closed"), "{error}");
    }
}
