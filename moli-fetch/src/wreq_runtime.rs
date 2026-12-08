use std::{
    collections::{HashMap, VecDeque},
    num::NonZeroUsize,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Mutex,
    },
    thread,
};

use anyhow::{Context, Result, anyhow};
use crossbeam_channel::{Receiver, Sender};
use futures_util::StreamExt;
use tokio::sync::Notify;
use url::Url;

use crate::{
    FetchCancelHandle, FetchConfig, Request,
    blocking::RequestHttpVersion,
    request_timing::TimingAttempt,
    wreq_transport::{WreqResponse, WreqTransport},
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct WreqOriginKey {
    pub(crate) scheme: String,
    pub(crate) host: String,
    pub(crate) port: Option<u16>,
}

/// 提交给 wreq owner 的单跳请求。
///
/// `current_url` 是当前重定向 hop，`Request::url` 仍保留原始 Fetch URL；
/// 这样上层可以继续使用 Moli 的 Origin、Cookie 和 redirect chain 语义。
pub(crate) struct WreqHttpJob {
    pub(crate) id: u64,
    pub(crate) request: Request,
    pub(crate) current_url: Url,
    pub(crate) origin: Option<WreqOriginKey>,
    pub(crate) priority: u8,
    pub(crate) cookie_header: Option<String>,
    pub(crate) max_response_size: Option<usize>,
    pub(crate) cancel_handle: FetchCancelHandle,
    pub(crate) http_version: RequestHttpVersion,
    pub(crate) response_mode: WreqResponseMode,
}

#[derive(Clone, Copy)]
pub(crate) enum WreqResponseMode {
    Buffered,
    Streaming,
}

/// wreq 单跳请求完成后的物化结果。
pub(crate) struct WreqCompletedResponse {
    pub(crate) url: Url,
    pub(crate) status: u16,
    pub(crate) version: wreq::Version,
    pub(crate) headers: http::HeaderMap,
    pub(crate) body: Vec<u8>,
}

/// wreq owner 回送给 FetchRuntimeOwner 的完成事件。
pub(crate) struct WreqCompletion {
    pub(crate) id: u64,
    pub(crate) event: WreqRuntimeEvent,
}

pub(crate) enum WreqRuntimeEvent {
    Buffered(Result<WreqCompletedResponse>),
    StreamingHeaders(Result<crate::wreq_transport::WreqResponseHead>),
    StreamingChunk(Vec<u8>),
    StreamingFinished(Result<()>),
}

enum WreqRuntimeCommand {
    Request(QueuedJob),
    Shutdown,
}

struct QueuedJob {
    job: WreqHttpJob,
    timing: Option<TimingAttempt>,
}

/// 为 FetchRuntimeOwner 提供一个可并发执行 wreq future 的 Tokio owner 线程。
///
/// 该模块只负责 transport 调度和响应物化，不处理重定向、Cookie Store、
/// Cache 或 network observation；这些语义继续由 FetchRuntimeOwner 统一处理。
pub(crate) struct WreqRuntime {
    command_tx: Sender<WreqRuntimeCommand>,
    notify: Arc<Notify>,
    shutdown_requested: Arc<AtomicBool>,
    owner_thread: Option<thread::JoinHandle<()>>,
}

impl WreqRuntime {
    /// 创建 wreq owner，并返回供语义 owner 消费的完成队列。
    ///
    /// # 参数
    ///
    /// * `config` - 当前 Fetch runtime 的 TLS、代理、DNS 和响应限制配置。
    ///
    /// # 返回
    ///
    /// 返回 wreq owner 与完成队列；wreq 初始化失败时返回错误。
    ///
    /// # 错误
    ///
    /// 当 wreq client 或 Tokio owner 线程无法创建时返回错误。
    pub(crate) fn new(
        config: &FetchConfig,
        completion_callback: impl Fn(WreqCompletion) + Send + Sync + 'static,
    ) -> Result<Self> {
        let transport = WreqTransport::new(config)?;
        let (command_tx, command_rx) = crossbeam_channel::unbounded();
        let notify = Arc::new(Notify::new());
        let shutdown_requested = Arc::new(AtomicBool::new(false));
        let owner_notify = Arc::clone(&notify);
        let owner_shutdown = Arc::clone(&shutdown_requested);
        let completion_callback: Arc<dyn Fn(WreqCompletion) + Send + Sync> =
            Arc::new(completion_callback);
        let owner_thread = thread::Builder::new()
            .name("lm-wreq-http".to_owned())
            .spawn(move || run_owner(
                transport,
                command_rx,
                completion_callback,
                owner_notify,
                owner_shutdown,
            ))
            .context("failed to spawn wreq HTTP owner thread")?;
        let runtime = Self {
            command_tx,
            notify,
            shutdown_requested,
            owner_thread: Some(owner_thread),
        };
        Ok(runtime)
    }

    /// 提交一条不自动跟随重定向的 wreq 请求。
    ///
    /// # 参数
    ///
    /// * `job` - 当前 hop 的请求和响应限制。
    ///
    /// # 返回
    ///
    /// 成功表示请求已进入 owner 队列。
    ///
    /// # 错误
    ///
    /// owner 已关闭或命令队列断开时返回错误。
    pub(crate) fn submit(&self, job: WreqHttpJob) -> Result<()> {
        if self.shutdown_requested.load(Ordering::Acquire) {
            return Err(anyhow!("wreq HTTP runtime is shutting down"));
        }
        let timing = job.request.timing_capture().and_then(|capture| capture.begin_hop(&job.request, &job.current_url));
        self.command_tx
            .send(WreqRuntimeCommand::Request(QueuedJob { job, timing }))
            .map_err(|_| anyhow!("wreq HTTP runtime is shutting down"))?;
        self.notify.notify_one();
        Ok(())
    }

    /// 请求 owner 停止接收新任务；已有任务完成后线程自行退出。
    pub(crate) fn request_shutdown(&self) {
        if !self.shutdown_requested.swap(true, Ordering::AcqRel) {
            let _ = self.command_tx.send(WreqRuntimeCommand::Shutdown);
            self.notify.notify_one();
        }
    }

    pub(crate) fn shutdown_and_join(&mut self) {
        self.request_shutdown();
        if let Some(owner_thread) = self.owner_thread.take() {
            let _ = owner_thread.join();
        }
    }
}

impl Drop for WreqRuntime {
    fn drop(&mut self) {
        self.shutdown_and_join();
    }
}

fn run_owner(
    transport: WreqTransport,
    command_rx: Receiver<WreqRuntimeCommand>,
    completion_callback: Arc<dyn Fn(WreqCompletion) + Send + Sync>,
    notify: Arc<Notify>,
    shutdown_requested: Arc<AtomicBool>,
) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("failed to build wreq Tokio runtime");
    runtime.block_on(async move {
        const DEFAULT_MAX_ACTIVE: usize = 256;
        let max_active = NonZeroUsize::new(
            transport
                .config()
                .http_max_concurrent()
                .map(|value| value.get() as usize)
                .unwrap_or(DEFAULT_MAX_ACTIVE),
        )
        .expect("wreq active transfer limit is non-zero");
        let max_host_active = transport
            .config()
            .http_max_host_open()
            .map(|value| value.get() as usize);
        let active = Arc::new(AtomicUsize::new(0));
        let active_origins = Arc::new(Mutex::new(HashMap::<WreqOriginKey, usize>::new()));
        let mut pending = VecDeque::new();
        let mut closing = false;
        loop {
            while let Ok(command) = command_rx.try_recv() {
                match command {
                    WreqRuntimeCommand::Request(job) if closing => {
                        send_queued_failure(
                            &completion_callback,
                            job,
                            "wreq HTTP runtime is shutting down",
                        );
                    }
                    WreqRuntimeCommand::Request(job) => {
                        enqueue_job(&mut pending, job);
                    }
                    WreqRuntimeCommand::Shutdown => {
                        closing = true;
                        shutdown_requested.store(true, Ordering::Release);
                        while let Some(job) = pending.pop_front() {
                            send_queued_failure(
                                &completion_callback,
                                job,
                                "wreq HTTP runtime is shutting down",
                            );
                        }
                    }
                }
            }

            while let Some(index) = pending
                .iter()
                .position(|queued: &QueuedJob| queued.job.cancel_handle.is_cancelled())
            {
                let job = pending
                    .remove(index)
                    .expect("cancelled wreq job index should exist");
                send_queued_failure(&completion_callback, job, "wreq request cancelled");
            }

            if !closing {
                while let Some(index) = next_eligible_job_index(
                    &pending,
                    active.load(Ordering::Acquire),
                    &active_origins,
                    max_active.get(),
                    max_host_active,
                ) {
                    let job = pending
                        .remove(index)
                        .expect("eligible wreq job index should exist");
                    start_job(
                        job,
                        &transport,
                        &completion_callback,
                        &notify,
                        &active,
                        &active_origins,
                    );
                }
            }

            if closing {
                while let Some(job) = pending.pop_front() {
                    send_queued_failure(
                        &completion_callback,
                        job,
                        "wreq HTTP runtime is shutting down",
                    );
                }
            }

            if closing && active.load(Ordering::Acquire) == 0 {
                return;
            }
            notify.notified().await;
        }
    });
}

fn enqueue_job(pending: &mut VecDeque<QueuedJob>, job: QueuedJob) {
    if let Some(index) = pending
        .iter()
        .position(|queued| job.job.priority > queued.job.priority)
    {
        pending.insert(index, job);
    } else {
        pending.push_back(job);
    }
}

fn next_eligible_job_index(
    pending: &VecDeque<QueuedJob>,
    active: usize,
    active_origins: &Mutex<HashMap<WreqOriginKey, usize>>,
    max_active: usize,
    max_host_active: Option<usize>,
) -> Option<usize> {
    if active >= max_active {
        return None;
    }
    let active_origins = active_origins.lock().expect("wreq origin scheduler lock");
    pending.iter().position(|queued| {
        max_host_active.is_none_or(|limit| {
            queued.job.origin
                .as_ref()
                .and_then(|origin| active_origins.get(origin))
                .copied()
                .unwrap_or(0)
                < limit
        })
    })
}

fn start_job(
    queued: QueuedJob,
    transport: &WreqTransport,
    completion_callback: &Arc<dyn Fn(WreqCompletion) + Send + Sync>,
    notify: &Arc<Notify>,
    active: &Arc<AtomicUsize>,
    active_origins: &Arc<Mutex<HashMap<WreqOriginKey, usize>>>,
) {
    let QueuedJob { job, mut timing } = queued;
    let id = job.id;
    let origin = job.origin.clone();
    active.fetch_add(1, Ordering::AcqRel);
    if let Some(origin) = origin.as_ref() {
        let mut active_origins = active_origins.lock().expect("wreq origin scheduler lock");
        *active_origins.entry(origin.clone()).or_default() += 1;
    }
    let transport = transport.clone();
    let completion_callback = Arc::clone(completion_callback);
    let notify = Arc::clone(notify);
    let active = Arc::clone(active);
    let active_origins = Arc::clone(active_origins);
    tokio::spawn(async move {
        match job.response_mode {
            WreqResponseMode::Buffered => {
                let broker = job.request.interception.clone();
                let main = job.request.is_top_level_navigation_request();
                let result = execute_buffered_job(&transport, job, timing.as_ref()).await;
                if let Some(timing) = timing.as_mut() { finish_timing(timing, &result, |response| response.body.len()); }
                if let (Some(broker), Ok(response)) = (broker, &result) {
                    let observer = broker.response_observer();
                    if let Some(generation) = observer.capture(main, response.status, &response.headers) {
                        observer.publish(generation, &response.url, response.status, copy_response_headers(&response.headers), Some(std::borrow::Cow::Borrowed(&response.body)));
                    }
                }
                completion_callback(WreqCompletion {
                    id,
                    event: WreqRuntimeEvent::Buffered(result),
                });
            }
            WreqResponseMode::Streaming => {
                execute_streaming_job(&transport, job, timing, |event| {
                    completion_callback(WreqCompletion { id, event });
                })
                .await;
            }
        }
        if let Some(origin) = origin {
            let mut active_origins = active_origins.lock().expect("wreq origin scheduler lock");
            if let Some(count) = active_origins.get_mut(&origin) {
                *count -= 1;
                if *count == 0 {
                    active_origins.remove(&origin);
                }
            }
        }
        active.fetch_sub(1, Ordering::AcqRel);
        notify.notify_one();
    });
}

fn send_queued_failure(
    completion_callback: &Arc<dyn Fn(WreqCompletion) + Send + Sync>,
    queued: QueuedJob,
    message: &'static str,
) {
    let QueuedJob { job, mut timing } = queued;
    if let Some(timing) = timing.as_mut() { timing.finish(if job.cancel_handle.is_cancelled() { "cancelled" } else { "failed" }, None); }
    let event = match job.response_mode {
        WreqResponseMode::Buffered => WreqRuntimeEvent::Buffered(Err(anyhow!(message))),
        WreqResponseMode::Streaming => WreqRuntimeEvent::StreamingFinished(Err(anyhow!(message))),
    };
    completion_callback(WreqCompletion { id: job.id, event });
}

/// 用传输结果结束时间记录；读取到 EOF 才计入已解码字节，取消与失败分别保留。
fn finish_timing<T>(timing: &mut TimingAttempt, result: &Result<T>, body_size: impl FnOnce(&T) -> usize) {
    match result {
        Ok(value) => timing.finish("finished", Some(body_size(value))),
        Err(error) => timing.finish(if error.is::<crate::FetchCancelled>() { "cancelled" } else { "failed" }, None),
    }
}

async fn execute_buffered_job(
    transport: &WreqTransport,
    job: WreqHttpJob,
    timing: Option<&TimingAttempt>,
) -> Result<WreqCompletedResponse> {
    if job.cancel_handle.is_cancelled() {
        return Err(anyhow::Error::new(crate::FetchCancelled));
    }
    let mut budget = None;
    let response = receive_wreq_head(transport, &job, timing, &mut budget).await?;
    enforce_response_limit(&response, job.max_response_size)?;
    let WreqResponse {
        url,
        status,
        version,
        headers,
        body: response_body,
    } = response;
    let mut stream = response_body.bytes_stream();
    let mut body = Vec::new();
    loop {
        check_wreq_body_progress(&job, budget.as_ref()).map_err(|error| if budget.is_some() { error.context(crate::page_http::BufferedBodyFailure) } else { error })?;
        let chunk = match tokio::time::timeout(
            std::time::Duration::from_millis(25),
            stream.next(),
        )
        .await
        {
            Ok(chunk) => chunk,
            Err(_) => continue,
        };
        let Some(chunk) = chunk.transpose().map_err(|error| {
            if job.request.page_http_attempt.is_some() { error.context(crate::page_http::BufferedBodyFailure) }
            else { error.context(format!("failed to read wreq response body for {url}")) }
        })? else {
            break;
        };
        if job
            .max_response_size
            .is_some_and(|limit| chunk.len() > limit.saturating_sub(body.len()))
        {
            return Err(anyhow!("response exceeded configured limit for {url}"));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(WreqCompletedResponse { url, status, version, headers, body })
}

fn check_wreq_body_progress(job: &WreqHttpJob, budget: Option<&crate::page_http::HopBudget>) -> Result<()> {
    if job.cancel_handle.is_cancelled() || job.request.page_http_attempt.is_some() && job.request.interception.as_ref().is_some_and(crate::interception::RequestBroker::is_closed) {
        return Err(crate::FetchCancelled.into());
    }
    if budget.is_some_and(|budget| std::time::Instant::now() >= budget.deadline) { return Err(crate::page_http::AttemptTimeout.into()); }
    Ok(())
}

async fn receive_wreq_head(
    transport: &WreqTransport,
    job: &WreqHttpJob,
    timing: Option<&TimingAttempt>,
    budget: &mut Option<crate::page_http::HopBudget>,
) -> Result<WreqResponse> {
    let send = transport.send_with_cookie_header_at_url(
        &job.request,
        &job.current_url,
        job.cookie_header.as_deref(),
        job.http_version,
        timing,
        budget,
    );
    tokio::pin!(send);
    loop {
        tokio::select! {
            result = &mut send => {
                return result.with_context(|| format!("wreq request failed for {}", job.current_url));
            }
            _ = tokio::time::sleep(std::time::Duration::from_millis(25)) => {
                check_wreq_body_progress(job, None)?;
            }
        }
    }
}

async fn execute_streaming_job(
    transport: &WreqTransport,
    job: WreqHttpJob,
    mut timing: Option<TimingAttempt>,
    mut emit: impl FnMut(WreqRuntimeEvent),
) {
    let result = async {
        if job.cancel_handle.is_cancelled() {
            return Err(anyhow::Error::new(crate::FetchCancelled));
        }
        let mut budget = None;
        let response = receive_wreq_head(transport, &job, timing.as_ref(), &mut budget).await?;
        enforce_response_limit(&response, job.max_response_size)?;
        let crate::wreq_transport::WreqResponse {
            url,
            status,
            version,
            headers,
            body,
        } = response;
        let observer = job.request.interception.as_ref().map(|broker| broker.response_observer());
        let capture = observer.and_then(|observer| observer.capture(job.request.is_top_level_navigation_request(), status, &headers).map(|id| (observer, id, copy_response_headers(&headers))));
        let mut observed = capture.as_ref().map(|_| Vec::new());
        emit(WreqRuntimeEvent::StreamingHeaders(Ok(
            crate::wreq_transport::WreqResponseHead {
                status,
                version,
                headers,
            },
        )));
        let mut stream = body.bytes_stream();
        let mut response_bytes = 0usize;
        loop {
            check_wreq_body_progress(&job, budget.as_ref())?;
            let chunk = match tokio::time::timeout(
                std::time::Duration::from_millis(25),
                stream.next(),
            )
            .await
            {
                Ok(chunk) => chunk,
                Err(_) => continue,
            };
            let Some(chunk) = chunk.transpose().with_context(|| {
                format!("failed to read wreq response body for {url}")
            })? else {
                break;
            };
            if job.max_response_size.is_some_and(|limit| {
                chunk.len() > limit.saturating_sub(response_bytes)
            }) {
                return Err(anyhow!("response exceeded configured limit for {url}"));
            }
            response_bytes += chunk.len();
            if let Some((observer, id, _)) = &capture {
                if observer.is_current(*id) { crate::response_observer::append_body(&mut observed, &chunk); } else { observed = None; }
            }
            emit(WreqRuntimeEvent::StreamingChunk(chunk));
        }
        if let Some((observer, id, headers)) = capture { observer.publish(id, &url, status, headers, observed.map(std::borrow::Cow::Owned)); }
        Ok(response_bytes)
    }
    .await;
    if let Some(timing) = timing.as_mut() { finish_timing(timing, &result, |size| *size); }
    emit(WreqRuntimeEvent::StreamingFinished(result.map(|_| ())));
}

fn copy_response_headers(headers: &http::HeaderMap) -> Vec<(String, Vec<u8>)> {
    headers.iter().map(|(name, value)| (name.as_str().to_owned(), value.as_bytes().to_vec())).collect()
}

fn enforce_response_limit(response: &WreqResponse, limit: Option<usize>) -> Result<()> {
    let Some(limit) = limit else {
        return Ok(());
    };
    if response
        .headers
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<usize>().ok())
        .is_some_and(|length| length > limit)
    {
        return Err(anyhow!(
            "response exceeded configured limit of {limit} bytes for {}",
            response.url
        ));
    }
    Ok(())
}
