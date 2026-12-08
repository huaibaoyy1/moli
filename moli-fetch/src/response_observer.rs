//! 受信宿主的响应队列。页面取流不等待宿主，观察正文从已解码的网络分块复制。
use std::{collections::VecDeque, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}, time::Duration};

use anyhow::{Result, bail, ensure};
use tokio::sync::Notify;

const BODY_LIMIT: usize = 4 * 1024 * 1024;
const QUEUE_LIMIT: usize = 32;
const SAFE_ID: u64 = (1 << 53) - 1;

#[derive(Debug)]
pub struct ObservedResponse {
    pub id: u64,
    pub url: String,
    pub status: u16,
    pub headers: Vec<(String, Vec<u8>)>,
    pub text: String,
}

#[derive(Debug, Default)]
pub(crate) struct ResponseObserver {
    active: AtomicU64,
    state: Mutex<State>,
    ready: Notify,
}

#[derive(Debug, Default)]
struct State {
    generation: u64,
    closed: bool,
    subscription: Option<Subscription>,
}

#[derive(Debug)]
struct Subscription {
    main_only: bool,
    published: u64,
    queued_bytes: usize,
    queued: VecDeque<ObservedResponse>,
    error: Option<&'static str>,
}

impl ResponseObserver {
    /// 开启本 Page 的单个订阅，`main_only` 仅匹配顶层文档；返回代号，重复或关闭时报错。
    pub(crate) fn start(&self, main_only: bool) -> Result<u64> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        ensure!(!state.closed && state.subscription.is_none(), "response subscription is already active or Page is closed");
        ensure!(state.generation < SAFE_ID, "response subscription IDs exhausted");
        state.generation += 1;
        state.subscription = Some(Subscription { main_only, published: 0, queued_bytes: 0, queued: VecDeque::new(), error: None });
        self.active.store(state.generation, Ordering::Release);
        Ok(state.generation)
    }

    /// 解除指定代号，或永久关闭全部订阅；唤醒等待，已交付值仍归宿主。
    pub(crate) fn stop(&self, generation: Option<u64>) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if generation.is_some_and(|id| id != state.generation) { return; }
        state.closed |= generation.is_none();
        state.subscription = None;
        self.active.store(0, Ordering::Release);
        drop(state);
        self.ready.notify_waiters();
    }

    /// 获取响应头到达时的订阅代号。未开启、非目标或前一跳重定向不复制正文。
    pub(crate) fn capture(&self, is_main: bool, status: u16, headers: &http::HeaderMap) -> Option<u64> {
        if self.active.load(Ordering::Acquire) == 0 { return None; }
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let sub = state.subscription.as_ref()?;
        if sub.error.is_some() || sub.main_only && (!is_main || matches!(status, 301 | 302 | 303 | 307 | 308) && headers.contains_key(http::header::LOCATION)) { return None; }
        Some(state.generation)
    }

    pub(crate) fn is_current(&self, generation: u64) -> bool { self.active.load(Ordering::Acquire) == generation }

    /// 发布完整响应，代号隔离已取消订阅；请求继续按原流程完成，容量错误只交付宿主。
    pub(crate) fn publish(&self, generation: u64, url: &url::Url, status: u16, headers: Vec<(String, Vec<u8>)>, body: Option<std::borrow::Cow<'_, [u8]>>) {
        if !self.is_current(generation) { return; }
        let header_len = headers.iter().map(|(key, value)| key.len() + value.len()).sum::<usize>();
        let text = body.filter(|body| body.len() <= BODY_LIMIT && header_len <= 64 * 1024 && headers.len() <= 1024).map(|body| match body {
            std::borrow::Cow::Owned(bytes) if !bytes.starts_with(b"\xEF\xBB\xBF") => String::from_utf8(bytes).unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned()),
            bytes => String::from_utf8_lossy(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes)).into_owned(),
        });
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.generation != generation { return; }
        let Some(sub) = state.subscription.as_mut().filter(|sub| sub.error.is_none()) else { return; };
        if let Some(text) = text {
            if sub.queued.len() < QUEUE_LIMIT && text.len() <= (BODY_LIMIT * 4).saturating_sub(sub.queued_bytes) && sub.published < SAFE_ID {
                sub.published += 1;
                sub.queued_bytes += text.len();
                sub.queued.push_back(ObservedResponse { id: sub.published, url: url.to_string(), status, headers, text });
            } else { sub.error = Some("network response observer queue capacity exceeded"); }
        } else { sub.error = Some("network response observer response exceeds capacity"); }
        drop(state);
        self.ready.notify_waiters();
    }

    /// 返回指定订阅已发布的最后一个 ID。容量错误向宿主报告，已解除订阅返回空。
    pub(crate) fn published(&self, generation: u64) -> Result<Option<u64>> {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.generation != generation { return Ok(None); }
        let Some(sub) = state.subscription.as_ref() else { return Ok(None); };
        if let Some(error) = sub.error { bail!(error); }
        Ok(Some(sub.published))
    }

    /// 等待本订阅下一个响应。超时或解除返回空，容量错误拒绝，关闭唤醒全部等待。
    pub(crate) async fn next(self: Arc<Self>, generation: u64) -> Result<Option<ObservedResponse>> {
        let result = tokio::time::timeout(Duration::from_secs(25), async {
            loop {
                let ready = self.ready.notified();
                tokio::pin!(ready);
                ready.as_mut().enable();
                {
                    let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    if state.generation != generation { return Ok(None); }
                    let Some(sub) = state.subscription.as_mut() else { return Ok(None); };
                    if let Some(response) = sub.queued.pop_front() {
                        sub.queued_bytes -= response.text.len();
                        return Ok(Some(response));
                    }
                    if let Some(error) = sub.error { bail!(error); }
                }
                ready.await;
            }
        }).await;
        result.unwrap_or(Ok(None))
    }
}

/// 缓存正在流式交付的分块，不持有宿主引用；超预算时丢弃副本，保留失败通知。
pub(crate) fn append_body(body: &mut Option<Vec<u8>>, chunk: &[u8]) {
    if let Some(bytes) = body {
        if chunk.len() <= BODY_LIMIT.saturating_sub(bytes.len()) { bytes.extend_from_slice(chunk); } else { *body = None; }
    }
}
