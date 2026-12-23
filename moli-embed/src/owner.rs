use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use moli_core::runtime::EmbeddedPage;
use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::sync::{mpsc as queue, watch};
use tokio::time::Instant;
use tokio::task::JoinSet;

mod page;

use crate::{completion::Completion, options::PageOptions, reaper, value};

/// Page 通道单次操作的默认软超时；宿主可在请求里用 `timeoutMs` 覆盖。
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);
/// `timeoutMs` 允许的上限（24 小时）。
const MAX_TIMEOUT_MS: u64 = 86_400_000;
/// 软超时之后的宽限：Promise/加载等待先在软超时温和报错，只有 renderer 真卡住才走到硬截止并关闭该 Page。
const HARD_DEADLINE_GRACE: Duration = Duration::from_secs(5);

pub(crate) struct Request {
    pub(crate) value: Value,
    pub(crate) done: Completion,
    /// 硬截止：软超时加宽限；超过时只关闭所属 Page，不作废 engine。
    deadline: Instant,
    /// 软超时：Promise 等待与导航加载等待的上限。
    timeout: Duration,
}

/// 取出 Page 通道请求里的 `timeoutMs` 并校验。
///
/// # 参数
/// `value`：宿主 JSON 请求；存在 `timeoutMs` 时会被移除，使命令反序列化（deny_unknown_fields）不受影响。
///
/// # 返回 / 错误
/// 返回软超时，缺省为 [`DEFAULT_TIMEOUT`]；不是 1..=86400000 的整数时报错，请求不会被接受。
/// 控制通道（huaibaoNetwork 等）自带同名业务字段，调用方不得对其调用本函数。
fn take_timeout(value: &mut Value) -> Result<Duration> {
    let Some(raw) = value.as_object_mut().and_then(|object| object.remove("timeoutMs")) else { return Ok(DEFAULT_TIMEOUT) };
    match raw.as_u64() {
        Some(ms) if (1..=MAX_TIMEOUT_MS).contains(&ms) => Ok(Duration::from_millis(ms)),
        _ => bail!("timeoutMs must be an integer between 1 and {MAX_TIMEOUT_MS}"),
    }
}

#[derive(Default)]
struct Lifecycle { closing: bool, exited: bool, shutdown: Vec<Completion> }

struct ClientState {
    sender: queue::Sender<Request>,
    control_sender: queue::Sender<Request>,
    controls: crate::control::Controls,
    shutdown: watch::Sender<bool>,
    lifecycle: Mutex<Lifecycle>,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl Drop for ClientState {
    /// 无参数；最后一个 Client 释放时独立发关闭信号，返回空；队列已满也能通知 owner，禁止在任意语言调用线程等待 renderer join。
    fn drop(&mut self) { self.controls.close(None); let _ = self.shutdown.send(true); }
}

/// 可在线程间传递的宿主句柄；Core/Rc/V8 始终留在专用 owner 线程，调用方只能发送 JSON。
#[derive(Clone)]
pub struct Client(Arc<ClientState>);

impl Client {
    /// 参数为独占命令和完成权；返回接受状态，关闭/队列满报错且不回调；接受后由owner恰好完成一次。
    pub fn submit(&self, mut value: Value, mut done: Completion) -> Result<()> {
        let op = value.get("op").and_then(Value::as_str);
        let closing = op == Some("closeEngine");
        let controlling = matches!(op, Some("huaibaoNetwork" | "huaibaoFileChecksum"));
        let close_page = if op == Some("closePage") { value.get("page").and_then(Value::as_u64) } else { None };
        let timeout = if controlling { Ok(DEFAULT_TIMEOUT) } else { take_timeout(&mut value) };
        let timeout = match timeout { Ok(timeout) => timeout, Err(error) => { done.disarm(); return Err(error); } };
        let mut state = self.0.lifecycle.lock().unwrap_or_else(|error| error.into_inner());
        if state.closing || state.exited { done.disarm(); bail!("engine is closed or invalidated"); }
        let request = Request { value, done, deadline: Instant::now() + timeout + HARD_DEADLINE_GRACE, timeout };
        let sender = if controlling { &self.0.control_sender } else { &self.0.sender };
        match sender.try_send(request) {
            Ok(()) => { if closing { state.closing = true; self.0.controls.close(None); } else if let Some(page) = close_page { self.0.controls.close(Some(page)); } Ok(()) }
            Err(error) => { let reason = error.to_string(); let mut request = error.into_inner(); request.done.disarm(); bail!("engine command queue unavailable: {reason}"); }
        }
    }

    /// 参数为环境退出完成权；返回接受状态，重复关闭共享真实退出结果；回调不持锁，不等待Node线程。
    pub fn shutdown(&self, done: Completion) -> Result<()> {
        self.0.controls.close(None);
        let mut state = self.0.lifecycle.lock().unwrap_or_else(|error| error.into_inner());
        if state.exited { drop(state); done.finish(Ok(Value::Null)); return Ok(()); }
        if state.shutdown.len() >= 32 { let mut done = done; done.disarm(); bail!("engine shutdown queue is full"); }
        state.closing = true;
        state.shutdown.push(done);
        let _ = self.0.shutdown.send(true);
        Ok(())
    }
}

/// 参数为engine及启动完成权；返回Client或启动错误，无同步启动等待；失败提交取消回调权，成功由owner报告就绪。
pub fn start(id: u64, done: Completion) -> Result<Client> {
    let (sender, receiver) = queue::channel(32);
    let (control_sender, control_receiver) = queue::channel(128);
    let (shutdown, shutdown_receiver) = watch::channel(false);
    let startup = Arc::new(Mutex::new(Some(done)));
    let mut startup_guard = startup.lock().unwrap_or_else(|error| error.into_inner());
    let reaper = match reaper::sender() { Ok(sender) => sender, Err(error) => { startup_guard.as_mut().unwrap().disarm(); return Err(error); } };
    let client = Arc::new(ClientState { sender, control_sender, controls: Default::default(), shutdown, lifecycle: Mutex::new(Lifecycle::default()), thread: Mutex::new(None) });
    let owner = client.clone();
    let ready = startup.clone();
    let mut thread_guard = client.thread.lock().unwrap_or_else(|error| error.into_inner());
    let thread = std::thread::Builder::new().name("moli-embed-owner".to_owned()).spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _search_runtime = moli_file_checksum::Runtime::start().expect("search runtime initialization");
            let done = ready.lock().unwrap_or_else(|error| error.into_inner()).take().expect("startup completion");
            match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(runtime) => { done.finish(Ok(Value::Null)); runtime.block_on(tokio::task::LocalSet::new().run_until(run(receiver, control_receiver, shutdown_receiver, owner.clone()))) }
                Err(error) => { done.finish(Err(error.into())); None }
            }
        }));
        owner.controls.close(None);
        // Core与Tokio在此之前已销毁；共享收尾线程只join即将退出的owner，正常请求无额外等待线程。
        let thread = owner.thread.lock().unwrap_or_else(|error| error.into_inner()).take().expect("owner join handle");
        let finish = Box::new(move |joined| {
            crate::remove_engine(id);
            let mut state = owner.lifecycle.lock().unwrap_or_else(|error| error.into_inner());
            state.exited = true;
            let shutdown = std::mem::take(&mut state.shutdown);
            drop(state);
            let healthy = joined && result.is_ok();
            if let Ok(Some((done, outcome))) = result { done.finish(if healthy { outcome } else { Err(anyhow::anyhow!("engine owner thread panicked")) }); }
            for done in shutdown { done.finish(if healthy { Ok(Value::Null) } else { Err(anyhow::anyhow!("engine owner thread panicked")) }); }
        });
        let _ = reaper.send(reaper::Retired { thread, finish });
    });
    match thread {
        Ok(thread) => { *thread_guard = Some(thread); drop(thread_guard); drop(startup_guard); Ok(Client(client)) }
        Err(error) => { startup_guard.as_mut().unwrap().disarm(); Err(error).context("failed to create embed owner thread") }
    }
}

#[derive(Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
enum Command {
    #[serde(rename = "newPage")]
    NewPage { #[serde(default)] options: Map<String, Value> },
    #[serde(rename = "resetPage")]
    ResetPage { page: u64, #[serde(default)] options: Map<String, Value> },
    #[serde(rename = "goto")]
    Goto {
        page: u64,
        url: String,
        #[serde(default)]
        approval: Option<u64>,
        /// 只接受 `"no-referrer"`。宿主 goto 已一律按浏览器发起、不发 `Referer`，该字段不再改变行为。
        /// shortcut: 为不让已传该字段的宿主调用因 deny_unknown_fields 报错而保留，用户确认后连同 SDK 选项一起删除。
        #[allow(dead_code)]
        #[serde(default, rename = "referrerPolicy")]
        referrer_policy: Option<ReferrerPolicy>,
    },
    #[serde(rename = "huaibaoCookies")]
    Cookies { page: u64, #[serde(default)] domain: Option<String> },
    #[serde(rename = "huaibaoSetCookie")]
    SetCookie { page: u64, cookie: String },
    #[serde(rename = "huaibaoDom")]
    Dom { page: u64 },
    #[serde(rename = "huaibaoSetPaused")]
    SetPaused { page: u64, paused: bool },
    #[serde(rename = "evaluate")]
    Evaluate { page: u64, script: String, #[serde(default, rename = "awaitPromise")] await_promise: Option<bool> },
    /// 宿主控制调用：`group`/`method` 为纯 ASCII 字母标识符，`args` 按 JSON 传入，调用安装时保存的原始 `huaibao` 方法。
    #[serde(rename = "huaibaoControl")]
    HuaibaoControl { page: u64, group: String, method: String, #[serde(default)] args: Vec<Value> },
    #[serde(rename = "huaibaoWebIdl")]
    WebIdl { page: u64, source: String },
    #[serde(rename = "addInitScript")]
    AddInitScript { page: u64, script: String, #[serde(default)] target: moli_core::page::InitScriptTarget },
    #[serde(rename = "closePage")]
    ClosePage { page: u64 },
    #[serde(rename = "closeEngine")]
    CloseEngine,
    #[serde(rename = "refreshAssets")]
    RefreshAssets,
}

/// 运行engine分发器；接收队列及关闭信号，返回关闭完成权；Page由本地任务独占，异常沿既有完成权传播。
/// 不等待某个Page的业务Promise；同Page由有界FIFO保序，control不借Page，engine关闭必须等实际Page释放。
async fn run(mut receiver: queue::Receiver<Request>, mut control_receiver: queue::Receiver<Request>, mut shutdown: watch::Receiver<bool>, client: Arc<ClientState>) -> Option<(Completion, Result<Value>)> {
    let mut pages: HashMap<u64, page::PageLane> = HashMap::new(); let mut tasks: JoinSet<(u64, Result<()>)> = JoinSet::new(); let mut next_page = 1u64; let mut closing = None; let mut close_error = None;
    loop {
        let request = tokio::select! {
            biased;
            _ = shutdown.changed() => break,
            request = control_receiver.recv() => { match request { Some(request) => client.controls.dispatch(request), None => break } continue; }
            result = tasks.join_next(), if !tasks.is_empty() => {
                let (id, result) = result.expect("Page task set is nonempty").expect("embed Page owner task panicked");
                pages.remove(&id); if close_error.is_none() { close_error = result.err(); } continue;
            }
            request = receiver.recv() => match request { Some(request) => request, None => break },
        };
        let Request { value, done, deadline, timeout } = request;
        let command = match serde_json::from_value::<Command>(value).context("invalid engine command") { Ok(command) => command, Err(error) => { done.finish(Err(error)); continue; } };
        match command {
            Command::NewPage { options } => {
                let id = next_page;
                let Some(next) = next_page.checked_add(1) else { done.finish(Err(anyhow::anyhow!("page handle space exhausted"))); continue; };
                next_page = next;
                pages.insert(id, page::start(id, options, done, deadline, &client, &mut tasks));
            }
            Command::RefreshAssets => { moli_file_api::assets::refresh(); done.finish(Ok(Value::Null)); }
            Command::CloseEngine => { closing = Some(done); break; }
            command => {
                let id = command.page_id().expect("Page command has an ID");
                match pages.get(&id) {
                    Some(page) => page.submit(page::PageRequest { command, done, deadline, timeout }),
                    None => done.finish(Err(anyhow::anyhow!("unknown or closed page"))),
                }
            }
        }
    }
    client.controls.close(None);
    client.lifecycle.lock().unwrap_or_else(|error| error.into_inner()).closing = true;
    receiver.close(); control_receiver.close();
    while let Ok(request) = receiver.try_recv() { drop(request); }
    while let Ok(request) = control_receiver.try_recv() { drop(request); }
    for page in pages.values() { page.stop(); }
    while let Some(result) = tasks.join_next().await {
        let (_, result) = result.expect("embed Page owner task panicked during shutdown");
        if close_error.is_none() { close_error = result.err(); }
    }
    closing.map(|done| (done, close_error.map_or(Ok(Value::Null), Err)))
}

impl Command {
    /// 返回Page命令的目标ID；全局命令返回None，无状态变更；只用于已完成serde校验的命令。
    fn page_id(&self) -> Option<u64> {
        match self {
            Self::ResetPage { page, .. } | Self::Goto { page, .. } | Self::Cookies { page, .. } | Self::SetCookie { page, .. } | Self::Dom { page } | Self::SetPaused { page, .. } | Self::Evaluate { page, .. } | Self::HuaibaoControl { page, .. } | Self::WebIdl { page, .. } | Self::AddInitScript { page, .. } | Self::ClosePage { page } => Some(*page),
            Self::NewPage { .. } | Self::CloseEngine | Self::RefreshAssets => None,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ReferrerPolicy { NoReferrer }

/// 校验原始宿主配置并创建未公开的空白会话；文件准备、参数或 Page 创建失败时向调用方返回错误。
async fn create_page(options: &Map<String, Value>) -> Result<EmbeddedPage> {
    let fields = serde::de::value::MapDeserializer::<_, serde_json::Error>::new(options.iter().map(|(key, value)| (key.as_str(), value)));
    let options = PageOptions::deserialize(fields).context("invalid Page options")?;
    let options = tokio::task::spawn_blocking(move || options.prepare()).await.context("page options preparation task failed")??;
    let page = EmbeddedPage::new(options.proxy, options.resources, options.fingerprint, options.environment, options.viewport).await?;
    if let Some(network) = options.network { page.network_controller().0.set_http_policy(network)?; }
    Ok(page)
}
