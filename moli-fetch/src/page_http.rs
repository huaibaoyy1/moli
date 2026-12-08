//! Page HTTP 策略、单次尝试预算及最终失败通知。未配置时不创建尝试状态。
use std::{collections::VecDeque, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};

use anyhow::{Context, Result, ensure};
use parking_lot::Mutex;
use regex::{Regex, RegexBuilder};
use tokio::sync::Notify;

use crate::{FetchCancelHandle, Request, interception::RequestBroker};

#[derive(Clone, Copy, Debug, Default)]
struct Limits { timeout_ms: Option<u64>, retries: Option<u32> }

#[derive(Debug)]
pub struct PageHttpPolicy { defaults: Limits, rules: Vec<(Regex, Limits)> }

impl PageHttpPolicy {
    /// 编译 Page 默认值和按顺序匹配的规则，非法时返回配置错误；不启动网络。
    pub fn new(timeout_ms: Option<u64>, retries: Option<u32>, rules: Vec<(String, Option<u64>, Option<u32>)>) -> Result<Self> {
        let check = |timeout_ms: Option<u64>, retries: Option<u32>| -> Result<Limits> {
            ensure!(timeout_ms.is_none_or(|value| (1..=u32::MAX as u64).contains(&value)), "network timeoutMs must be in 1..4294967295");
            ensure!(retries.is_none_or(|value| value < u32::MAX), "network maxRetries must be less than 4294967295");
            Ok(Limits { timeout_ms, retries })
        };
        let defaults = check(timeout_ms, retries)?;
        let rules = rules.into_iter().enumerate().map(|(index, (pattern, timeout, retry))| {
            let pattern = RegexBuilder::new(&pattern).size_limit(1024 * 1024).build().with_context(|| format!("invalid network.rules[{index}].urlPattern"))?;
            Ok::<_, anyhow::Error>((pattern, check(timeout, retry)?))
        }).collect::<Result<_>>()?;
        Ok(Self { defaults, rules })
    }

    fn limits(&self, url: &str) -> Limits {
        self.rules.iter().find(|(pattern, _)| pattern.is_match(url)).map_or(self.defaults, |(_, rule)| Limits {
            timeout_ms: rule.timeout_ms.or(self.defaults.timeout_ms), retries: rule.retries.or(self.defaults.retries),
        })
    }
}

#[derive(Clone, Debug)]
pub struct RequestFailure {
    pub url: String, pub method: String, pub resource_type: String, pub attempts: u32,
    pub elapsed_ms: f64, pub stage: &'static str, pub reason: &'static str,
}

#[derive(Debug, Default)]
pub(crate) struct FailureObserver { state: Mutex<FailureState>, ready: Notify }

#[derive(Debug, Default)]
struct FailureState { subscription: u64, active: bool, closed: bool, overflow: bool, rows: VecDeque<RequestFailure> }

impl FailureObserver {
    pub(crate) fn start(&self) -> Result<u64> {
        let mut state = self.state.lock();
        ensure!(!state.closed && !state.active, "request failure listener is active or Page is closed");
        ensure!(state.subscription < (1 << 53) - 1, "request failure listener IDs exhausted");
        state.subscription += 1;
        state.active = true;
        state.overflow = false;
        Ok(state.subscription)
    }

    pub(crate) fn stop(&self, id: Option<u64>) {
        let mut state = self.state.lock();
        if id.is_some_and(|id| id != state.subscription) { return; }
        state.closed |= id.is_none();
        state.active = false;
        state.rows.clear();
        drop(state);
        self.ready.notify_waiters();
    }

    fn publish(&self, event: RequestFailure) {
        let mut state = self.state.lock();
        if !state.active { return; }
        if state.rows.len() == 256 { state.overflow = true; } else if !state.overflow { state.rows.push_back(event); }
        drop(state);
        self.ready.notify_waiters();
    }

    pub(crate) async fn next(&self, id: u64) -> Result<(bool, Option<RequestFailure>)> {
        tokio::time::timeout(Duration::from_secs(25), async {
            loop {
                let notified = self.ready.notified();
                tokio::pin!(notified);
                notified.as_mut().enable();
                {
                    let mut state = self.state.lock();
                    if !state.active || id != state.subscription { return Ok((false, None)); }
                    if let Some(event) = state.rows.pop_front() { return Ok((true, Some(event))); }
                    ensure!(!state.overflow, "Page HTTP failure notification queue overflowed");
                }
                notified.await;
            }
        }).await.unwrap_or(Ok((true, None)))
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct AttemptTimeout;
impl std::fmt::Display for AttemptTimeout {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.write_str("Page HTTP attempt timed out") }
}
impl std::error::Error for AttemptTimeout {}

#[derive(Debug, Clone, Copy)]
pub(crate) struct BufferedBodyFailure;
impl std::fmt::Display for BufferedBodyFailure {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.write_str("failed to receive buffered HTTP body") }
}

#[derive(Debug)]
pub(crate) struct Attempt {
    request: Arc<LogicalRequest>, number: u32, remaining: Mutex<Option<Duration>>, reported: AtomicBool,
}

#[derive(Debug)]
struct LogicalRequest { broker: RequestBroker, url: String, method: String, resource_type: String, started: Instant }

impl Attempt {
    /// 领取本 HTTP hop 的剩余时间；预算耗尽立即报错。宿主拦截和暂停先于此处结算。
    pub(crate) fn begin_hop(self: &Arc<Self>) -> Result<Option<HopBudget>> {
        let Some(remaining) = *self.remaining.lock() else { return Ok(None); };
        if remaining.is_zero() { return Err(AttemptTimeout.into()); }
        let start = Instant::now();
        Ok(Some(HopBudget { attempt: self.clone(), start, deadline: start + remaining }))
    }

    pub(crate) fn report(&self, error: &anyhow::Error, body: bool) {
        if self.request.broker.is_closed() || error.is::<crate::FetchCancelled>() { return; }
        let Some((stage, reason, _)) = classify(error, body) else { return; };
        if self.reported.swap(true, Ordering::AcqRel) { return; }
        let request = &self.request;
        request.broker.request_failures().publish(RequestFailure { url: request.url.clone(), method: request.method.clone(), resource_type: request.resource_type.clone(), attempts: self.number, elapsed_ms: request.started.elapsed().as_secs_f64() * 1000.0, stage, reason });
    }
}

pub(crate) struct HopBudget { attempt: Arc<Attempt>, start: Instant, pub(crate) deadline: Instant }
impl Drop for HopBudget {
    fn drop(&mut self) {
        let mut remaining = self.attempt.remaining.lock();
        if let Some(value) = remaining.as_mut() { *value = value.saturating_sub(self.start.elapsed()); }
    }
}

fn classify(error: &anyhow::Error, body: bool) -> Option<(&'static str, &'static str, bool)> {
    let body = body || error.is::<BufferedBodyFailure>();
    let transport = error.downcast_ref::<wreq::Error>();
    if error.is::<AttemptTimeout>() || transport.is_some_and(wreq::Error::is_timeout) { return Some((if body { "body" } else if transport.is_some_and(wreq::Error::is_connect) { "connect" } else { "headers" }, "timeout", true)); }
    let error = transport?;
    if error.is_tls() { return Some(("tls", "tls_error", false)); }
    if error.is_dns() { return Some(("dns", "dns_error", true)); }
    if error.is_connect() { return Some(("connect", "connection_error", true)); }
    if error.is_decode() { return Some(("body", "decode_error", false)); }
    if error.is_connection_reset() || (!body && error.is_request() && !error.is_builder() && !error.is_redirect() && !error.is_status()) {
        return Some((if body { "body" } else { "headers" }, "transport_error", true));
    }
    if body && error.is_body() { return Some(("body", "transport_error", true)); }
    None
}

/// 对同一个逻辑请求运行独立尝试。成功交付的流只在传输层报告正文错误，不重新提交请求。
pub(crate) async fn request<T, Fut>(request: Request, cancel: FetchCancelHandle, send: impl Fn(Request, FetchCancelHandle) -> Fut) -> Result<T>
where Fut: std::future::Future<Output = Result<T>> {
    let Some(broker) = request.interception.as_ref().filter(|_| matches!(request.url.scheme(), "http" | "https")) else { return send(request, cancel).await; };
    let Some(policy) = broker.http_policy() else { return send(request, cancel).await; };
    let url = request.url.as_str().split_once('#').map_or(request.url.as_str(), |(url, _)| url);
    let limits = policy.limits(url);
    if limits.timeout_ms.is_none() && limits.retries.is_none() { return send(request, cancel).await; }
    let retry = matches!(request.method.as_str(), "GET" | "HEAD") && request.body.is_none();
    let resource_type = if request.is_top_level_navigation_request() { "document".to_owned() } else if request.is_subframe_navigation_request() { "iframe".to_owned() } else if let Some(metadata) = request.browser_request_metadata() { format!("{metadata:?}").to_ascii_lowercase() } else { format!("{:?}", request.resource_type).to_ascii_lowercase() };
    let logical = Arc::new(LogicalRequest { broker: broker.clone(), url: url.to_owned(), method: request.method.clone(), resource_type, started: Instant::now() });
    let last = if retry { limits.retries.unwrap_or_default() + 1 } else { 1 };
    for number in 1..=last {
        if cancel.is_cancelled() || broker.is_closed() { return Err(crate::FetchCancelled.into()); }
        let attempt = Arc::new(Attempt { request: logical.clone(), number, remaining: Mutex::new(limits.timeout_ms.map(Duration::from_millis)), reported: AtomicBool::new(false) });
        let mut hop = request.clone();
        hop.page_http_attempt = Some(attempt.clone());
        match send(hop, cancel.clone()).await {
            Ok(response) => return Ok(response),
            Err(error) => {
                if cancel.is_cancelled() || broker.is_closed() { return Err(crate::FetchCancelled.into()); }
                if number < last && classify(&error, false).is_some_and(|(_, _, retry)| retry) { continue; }
                attempt.report(&error, false);
                return Err(error);
            }
        }
    }
    unreachable!("request must run at least one attempt")
}
