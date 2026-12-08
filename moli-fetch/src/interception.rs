//! 发送前请求接管；仅传递独占字节与决策，不持有Realm或renderer指针。
use std::{collections::{HashMap, VecDeque}, sync::{Arc, Mutex, OnceLock, atomic::{AtomicU8, Ordering}}, time::Duration};
use anyhow::{Result, anyhow, bail, ensure};
use tokio::sync::{Notify, oneshot};
use crate::request_timing::{RequestTimingStore, TimingCapture, TimingSnapshot};
use crate::response_observer::ResponseObserver;
pub use crate::response_observer::ObservedResponse;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterceptionMode { Capture, Pause }
#[derive(Debug, Clone)]
pub struct InterceptedRequest { pub id: u64, pub url: String, pub method: String, pub headers: Vec<(String, Vec<u8>)>, pub body: Vec<u8>, pub mode: InterceptionMode }
#[derive(Debug, Clone)]
pub struct InterceptedResponse { pub status: u16, pub headers: Vec<(String, Vec<u8>)>, pub body: Vec<u8> }
#[derive(Debug)]
pub enum RequestDecision { Continue, Abort, Fulfill(InterceptedResponse) }
#[derive(Debug)]
struct Pending { bytes: usize, mode: InterceptionMode, done: oneshot::Sender<RequestDecision> }
#[derive(Debug)]
struct State { pending_bytes: usize, enabled: bool, closed: bool, generation: u64, next: u64, mode: InterceptionMode, urls: Vec<String>, timeout: Duration, queue: VecDeque<InterceptedRequest>, pending: HashMap<u64, Pending> }
#[derive(Debug)]
struct Inner { state: Mutex<State>, ready: Notify, timing: Arc<RequestTimingStore>, responses: Arc<ResponseObserver>, approval: Arc<crate::navigation_approval::NavigationApproval>, activity: AtomicU8, resumed: Notify, http_policy: OnceLock<crate::page_http::PageHttpPolicy>, failures: Arc<crate::page_http::FailureObserver> }
/// 可跨线程复制的纯Rust控制句柄；Page销毁只终止Pending，已交付字节独立属于宿主。
#[derive(Debug, Clone)]
pub struct RequestBroker(Arc<Inner>);
impl Default for RequestBroker { fn default() -> Self { Self(Arc::new(Inner { state: Mutex::new(State { pending_bytes: 0, enabled: false, closed: false, generation: 0, next: 1, mode: InterceptionMode::Pause, urls: Vec::new(), timeout: Duration::from_secs(30), queue: VecDeque::new(), pending: HashMap::new() }), ready: Notify::new(), timing: Arc::default(), responses: Arc::default(), approval: Arc::default(), activity: AtomicU8::new(0), resumed: Notify::new(), http_policy: OnceLock::new(), failures: Arc::default() })) } }

impl RequestBroker {
    /// 安装本 Page 创建时的策略；重复安装返回错误。共享到子请求时只读取快照。
    pub fn set_http_policy(&self, policy: crate::page_http::PageHttpPolicy) -> Result<()> {
        self.0.http_policy.set(policy).map_err(|_| anyhow!("Page HTTP policy already installed"))
    }

    pub(crate) fn http_policy(&self) -> Option<&crate::page_http::PageHttpPolicy> { self.0.http_policy.get() }
    pub fn has_http_policy(&self) -> bool { self.http_policy().is_some() }
    pub(crate) fn is_closed(&self) -> bool { self.0.activity.load(Ordering::Acquire) == 2 }
    pub(crate) fn request_failures(&self) -> &crate::page_http::FailureObserver { &self.0.failures }
    pub fn start_request_failures(&self) -> Result<u64> { self.0.failures.start() }
    pub fn stop_request_failures(&self, id: u64) { self.0.failures.stop(Some(id)); }
    pub fn next_request_failure(&self, id: u64) -> impl std::future::Future<Output = Result<(bool, Option<crate::page_http::RequestFailure>)>> + Send + 'static + use<> {
        let observer = self.0.failures.clone();
        async move { observer.next(id).await }
    }
    /// 返回当前 Page 的独立一次性批准入口；不借用页面或 V8。
    pub fn navigation_approval(&self) -> Arc<crate::navigation_approval::NavigationApproval> { self.0.approval.clone() }

    /// 开启批准并与 Page 关闭顺序化；已关闭时报错。
    pub fn start_navigation_approval(&self, id: u64) -> Result<()> {
        let state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        ensure!(!state.closed, "network controller is closed");
        self.0.approval.start(id)
    }
    /// 暂停或恢复新的 HTTP 发送；永久关闭的控制器保持关闭，恢复唤醒全部待发送任务。
    pub fn set_transport_paused(&self, paused: bool) {
        let activity = &self.0.activity;
        let _ = activity.compare_exchange(u8::from(!paused), u8::from(paused), Ordering::AcqRel, Ordering::Acquire);
        if !paused { self.0.resumed.notify_waiters(); }
    }

    pub(crate) async fn wait_for_transport_admission(&self) -> Result<()> {
        if self.0.activity.load(Ordering::Acquire) == 0 { return Ok(()); }
        loop {
            let ready = self.0.resumed.notified();
            tokio::pin!(ready);
            ready.as_mut().enable();
            match self.0.activity.load(Ordering::Acquire) {
                0 => return Ok(()),
                2 => return Err(crate::FetchCancelled.into()),
                _ => ready.await,
            }
        }
    }

    pub fn start_responses(&self, main_only: bool) -> Result<u64> { self.0.responses.start(main_only) }
    pub fn stop_responses(&self, generation: u64) { self.0.responses.stop(Some(generation)); }
    pub fn published_responses(&self, generation: u64) -> Result<Option<u64>> { self.0.responses.published(generation) }
    pub fn next_response(&self, generation: u64) -> impl std::future::Future<Output = Result<Option<ObservedResponse>>> + Send + 'static + use<> { self.0.responses.clone().next(generation) }
    pub(crate) fn response_observer(&self) -> &ResponseObserver { &self.0.responses }

    /// 开启或重开本 Page 的独立计时；无参数，关闭时返回错误，不启用请求接管。
    pub fn start_timing(&self) -> Result<()> {
        let state = self.0.state.lock().unwrap_or_else(|error| error.into_inner());
        ensure!(!state.closed, "network controller is closed");
        self.0.timing.start();
        Ok(())
    }

    /// 已开启时获取本轮网络采集句柄，无参数或错误；默认不分配记录。
    pub fn timing_capture(&self) -> Option<TimingCapture> { self.0.timing.capture() }

    /// 读回同 Page 快照；origin 为页面可见源且由宿主核定，None 仅用于受信宿主。
    pub fn timings(&self, origin: Option<&str>) -> TimingSnapshot { self.0.timing.snapshot(origin) }
    /// 参数为快照借用字段及正文长度；返回计费字节或超界错误；发送前先调用避免复制超大正文，登记时仍须核总Pending预算。
    pub fn snapshot_size(url: &str, method: &str, headers: &[(String, Vec<u8>)], body_len: usize) -> Result<usize> {
        ensure!(body_len <= 16 * 1024 * 1024, "network interception body exceeded 16MiB");
        ensure!(headers.len() <= 4096, "network interception headers exceeded capacity");
        let header_bytes = headers.iter().fold(0usize, |bytes, (name, value)| bytes.saturating_add(name.len()).saturating_add(value.len()));
        ensure!(header_bytes <= 8 * 1024 * 1024, "network interception headers exceeded capacity");
        let metadata_bytes = url.len().saturating_add(method.len()).saturating_add(header_bytes);
        // JSON字符串最坏六倍转义；限制整个wire，不能只限制正文再依赖宿主拒收。
        let wire_bytes = body_len.div_ceil(3).saturating_mul(4).saturating_add(metadata_bytes.saturating_mul(6)).saturating_add(headers.len().saturating_mul(8)).saturating_add(256);
        ensure!(wire_bytes <= 32 * 1024 * 1024, "network interception wire capacity exceeded");
        Ok(body_len.saturating_add(metadata_bytes).saturating_add(headers.len().saturating_mul(64)))
    }
    /// 参数为模式、URL模式和真实超时；返回空或配置错误；重启前须disable，默认空URLs匹配全部，不改变既有资源策略。
    pub fn enable(&self, mode: InterceptionMode, urls: Vec<String>, timeout: Duration) -> Result<()> {
        ensure!(!timeout.is_zero() && timeout <= Duration::from_secs(3600), "network timeout must be in 1..3600000ms");
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        ensure!(!state.closed, "network controller is closed");
        ensure!(!state.enabled, "network interception is already enabled");
        state.enabled = true; state.generation += 1; state.mode = mode; state.urls = urls; state.timeout = timeout;
        drop(state); self.0.ready.notify_waiters(); Ok(())
    }
    /// 无参数；返回是否开启；无IO/错误，供发送边界判断，不缓存该状态。
    pub fn enabled(&self) -> bool { self.0.state.lock().unwrap_or_else(|e| e.into_inner()).enabled }
    /// 参数url为当前hop，返回是否需要接管；无IO/错误，先筛选再复制大正文，关闭状态仍交拦截路径拒绝发送。
    pub fn matches(&self, url: &str) -> bool { let state = self.0.state.lock().unwrap_or_else(|e| e.into_inner()); state.closed || state.enabled && (state.urls.is_empty() || state.urls.iter().any(|pattern| crate::url_pattern_matches(pattern, url))) }
    /// 参数closed表示永久关闭；无返回值；终止全部原请求并唤醒poll，重复关闭安全，快照不回收宿主字节。
    pub fn disable(&self, closed: bool) {
        let pending = { let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner()); state.enabled = false; state.closed |= closed; state.generation += 1; state.queue.clear(); state.pending_bytes = 0; std::mem::take(&mut state.pending) };
        for (_, pending) in pending { let _ = pending.done.send(RequestDecision::Abort); }
        if closed { self.0.activity.store(2, Ordering::Release); self.0.resumed.notify_waiters(); self.0.timing.close(); self.0.responses.stop(None); self.0.approval.stop(None); self.0.failures.stop(None); }
        self.0.ready.notify_waiters();
    }
    /// 参数为待发送URL、方法、重复头和原始正文；返回唯一决策或超时/关闭错误；等待使用真实时间，取消future自动撤销ID。
    pub async fn intercept(&self, url: &str, method: &str, headers: Vec<(String, Vec<u8>)>, body: Vec<u8>) -> Result<RequestDecision> {
        let (id, timeout, receiver) = {
            let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
            ensure!(!state.closed, "network controller is closed");
            if !state.enabled || (!state.urls.is_empty() && !state.urls.iter().any(|pattern| crate::url_pattern_matches(pattern, url))) { return Ok(RequestDecision::Continue); }
            let bytes = Self::snapshot_size(url, method, &headers, body.len())?;
            ensure!(state.pending.len() < 128 && bytes <= (32usize * 1024 * 1024).saturating_sub(state.pending_bytes), "network interception capacity exceeded");
            let id = state.next; ensure!(id <= 9_007_199_254_740_991, "network request IDs exhausted"); state.next = id.checked_add(1).ok_or_else(|| anyhow!("network request IDs exhausted"))?;
            let mode = state.mode; let timeout = state.timeout; let (done, receiver) = oneshot::channel();
            state.pending_bytes += bytes;
            state.pending.insert(id, Pending { bytes, mode, done });
            state.queue.push_back(InterceptedRequest { id, url: url.to_owned(), method: method.to_owned(), headers, body, mode });
            (id, timeout, receiver)
        };
        let _guard = PendingGuard { broker: self.clone(), id };
        self.0.ready.notify_waiters();
        tokio::time::timeout(timeout, receiver).await.map_err(|_| anyhow!("network interception timed out"))?.map_err(|_| anyhow!("network interception closed"))
    }
    /// 无参数；返回已排队的独占快照或空，关闭时报错；capture在实际取走时终止原请求，不等待或轮询线程。
    pub fn take_request(&self) -> Result<Option<InterceptedRequest>> {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        ensure!(state.enabled, "network interception is disabled or closed");
        let Some(item) = state.queue.pop_front() else { return Ok(None); };
        let finish = if item.mode == InterceptionMode::Capture { state.pending.remove(&item.id) } else { None };
        if let Some(pending) = finish.as_ref() { state.pending_bytes -= pending.bytes; }
        drop(state); if let Some(pending) = finish { let _ = pending.done.send(RequestDecision::Abort); } Ok(Some(item))
    }
    /// 参数为宿主poll的真实等待上限；返回独占快照；disable/close/超时报错，capture只在交付时终止原请求。
    pub fn next_request(&self, timeout: Duration) -> impl std::future::Future<Output = Result<InterceptedRequest>> + Send + 'static + use<> {
        let generation = self.0.state.lock().unwrap_or_else(|e| e.into_inner()).generation;
        let broker = self.clone();
        async move { tokio::time::timeout(timeout, async {
            loop {
                let ready = broker.0.ready.notified(); tokio::pin!(ready); ready.as_mut().enable();
                let item = {
                    let mut state = broker.0.state.lock().unwrap_or_else(|e| e.into_inner());
                    ensure!(state.enabled && state.generation == generation, "network interception is disabled or closed");
                    state.queue.pop_front().map(|item| {
                        let finish = if item.mode == InterceptionMode::Capture { state.pending.remove(&item.id) } else { None };
                        if let Some(pending) = finish.as_ref() { state.pending_bytes -= pending.bytes; }
                        (item, finish)
                    })
                };
                if let Some((item, finish)) = item { if let Some(pending) = finish { let _ = pending.done.send(RequestDecision::Abort); } return Ok(item); }
                ready.await;
            }
        }).await.map_err(|_| anyhow!("network nextRequest timed out"))? }
    }
    /// 参数为请求ID和终结决策；返回空或迟到/重复/模式错误；移除完成权后恰好发送一次，capture不可回填。
    pub fn decide(&self, id: u64, decision: RequestDecision) -> Result<()> {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        let Some(pending) = state.pending.get(&id) else { bail!("network request is closed, expired, or already settled"); };
        ensure!(pending.mode == InterceptionMode::Pause, "capture requests cannot be continued or fulfilled");
        let pending = state.pending.remove(&id).unwrap(); state.pending_bytes -= pending.bytes; state.queue.retain(|item| item.id != id); drop(state);
        pending.done.send(decision).map_err(|_| anyhow!("network request is no longer waiting"))
    }
}
struct PendingGuard { broker: RequestBroker, id: u64 }
impl Drop for PendingGuard {
    fn drop(&mut self) { let mut state = self.broker.0.state.lock().unwrap_or_else(|e| e.into_inner()); if let Some(pending) = state.pending.remove(&self.id) { state.pending_bytes -= pending.bytes; } state.queue.retain(|item| item.id != self.id); }
}
#[cfg(test)] mod tests;
