//! Page 原生请求耗时。只持有真实单调坐标和有界元数据，不保存请求头或正文。

use std::{
    collections::VecDeque,
    sync::{Arc, atomic::{AtomicU64, Ordering}},
    time::Instant,
};

use parking_lot::Mutex;
use url::Url;

use crate::Request;

pub const CAPACITY: usize = 1024;

#[derive(Debug, Default)]
pub(crate) struct RequestTimingStore {
    active: AtomicU64,
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    generation: u64,
    started: Option<Instant>,
    next_id: u64,
    dropped: u64,
    rows: VecDeque<Row>,
}

#[derive(Debug, Clone)]
struct Row {
    id: u64,
    metadata: Arc<RequestTimingMetadata>,
    start: Instant,
    sent: Option<Instant>,
    headers: Option<Instant>,
    end: Option<Instant>,
    source: &'static str,
    state: &'static str,
    status: Option<u16>,
    body_bytes: Option<usize>,
}

#[derive(Debug)]
struct RequestTimingMetadata {
    url: String,
    method: String,
    origin: Option<String>,
    target_origin: String,
}

pub struct TimingSnapshot {
    pub enabled: bool,
    pub dropped: Option<u64>,
    pub entries: Vec<TimingEntry>,
}

pub struct TimingEntry {
    pub id: u64,
    pub url: String,
    pub method: String,
    pub source: &'static str,
    pub state: &'static str,
    pub status: Option<u16>,
    pub body_bytes: Option<usize>,
    pub start_ms: f64,
    pub queue_ms: Option<f64>,
    pub headers_ms: Option<f64>,
    pub body_ms: Option<f64>,
    pub total_ms: Option<f64>,
}

/// 请求进入 Page 网络层时绑定本轮采集。开启新一轮后旧请求不写入新结果。
#[derive(Clone, Debug)]
pub struct TimingCapture {
    store: Arc<RequestTimingStore>,
    generation: u64,
    admitted: Instant,
}

#[derive(Debug)]
pub(crate) struct TimingAttempt {
    capture: TimingCapture,
    id: u64,
    finished: bool,
}

impl RequestTimingStore {
    /// 新建一轮采集并替换旧记录；返回空，无 I/O 或错误。
    pub(crate) fn start(&self) {
        let mut state = self.state.lock();
        state.generation = state.generation.wrapping_add(1).max(1);
        state.started = Some(Instant::now());
        state.rows.clear();
        state.next_id = 1;
        state.dropped = 0;
        self.active.store(state.generation, Ordering::Release);
    }

    /// Page 关闭时释放记录；无参数、返回值或错误。
    pub(crate) fn close(&self) {
        let mut state = self.state.lock();
        self.active.store(0, Ordering::Release);
        state.started = None;
        state.rows.clear();
    }

    /// 默认关闭时只查开关；开启时返回请求所属轮次和真实登记时刻，无错误。
    pub(crate) fn capture(self: &Arc<Self>) -> Option<TimingCapture> {
        let generation = self.active.load(Ordering::Acquire);
        (generation != 0).then(|| TimingCapture { store: self.clone(), generation, admitted: Instant::now() })
    }

    /// 返回独立快照，无副作用。宿主传 None；页面只读发起方和目标都匹配其源的记录。
    pub(crate) fn snapshot(&self, origin: Option<&str>) -> TimingSnapshot {
        let state = self.state.lock();
        let started = state.started;
        let dropped = origin.is_none().then_some(state.dropped);
        let rows = started.map_or_else(Vec::new, |_| {
            state.rows.iter().filter(|row| origin.is_none_or(|scope| {
                scope != "null" && row.metadata.origin.as_deref() == Some(scope) && row.metadata.target_origin == scope
            })).cloned().collect()
        });
        drop(state);
        let entries = started.map_or_else(Vec::new, |started| rows.into_iter().map(|row| row.snapshot(started)).collect());
        TimingSnapshot { enabled: started.is_some(), dropped, entries }
    }
}

impl TimingCapture {
    /// 为一个实际 HTTP hop 登记等待传输的起点；已切换采集轮次或非 HTTP URL 时返回 None。
    pub(crate) fn begin_hop(&self, request: &Request, url: &Url) -> Option<TimingAttempt> {
        self.begin(request, url, Instant::now(), "network")
    }

    /// 记录交付的本地或缓存命中；只保留发生位置、总耗时及状态，传输阶段保持空值。
    pub fn record_local(&self, request: &Request, url: &Url, source: &'static str, status: u16) {
        if let Some(mut attempt) = self.begin(request, url, self.admitted, source) {
            attempt.response(status, source);
            attempt.finish("finished", None);
        }
    }

    fn begin(&self, request: &Request, url: &Url, start: Instant, source: &'static str) -> Option<TimingAttempt> {
        if !matches!(url.scheme(), "http" | "https") || self.store.active.load(Ordering::Acquire) != self.generation { return None; }
        let target_origin = url.origin().ascii_serialization();
        let origin = request.request_origin().filter(|origin| !origin.is_opaque()).map(|origin| origin.ascii_serialization().to_owned());
        let mut safe_url = url.clone();
        let _ = safe_url.set_username("");
        let _ = safe_url.set_password(None);
        safe_url.set_query(None);
        safe_url.set_fragment(None);
        let metadata = Arc::new(RequestTimingMetadata {
            url: safe_url.as_str().chars().take(2048).collect(),
            method: request.method.chars().take(64).collect(),
            origin,
            target_origin,
        });
        let mut state = self.store.state.lock();
        if state.started.is_none() || state.generation != self.generation { return None; }
        if state.rows.len() == CAPACITY {
            state.rows.pop_front();
            state.dropped = state.dropped.saturating_add(1);
        }
        let id = state.next_id;
        state.next_id = id.checked_add(1)?;
        state.rows.push_back(Row {
            id, metadata, start, sent: None, headers: None, end: None, source, state: "pending", status: None, body_bytes: None,
        });
        Some(TimingAttempt { capture: self.clone(), id, finished: false })
    }
}

impl TimingAttempt {
    fn update(&self, apply: impl FnOnce(&mut Row)) {
        let mut state = self.capture.store.state.lock();
        if state.started.is_none() || state.generation != self.capture.generation { return; }
        if let Some(index) = state.rows.front().and_then(|row| self.id.checked_sub(row.id)).and_then(|index| usize::try_from(index).ok())
            && let Some(row) = state.rows.get_mut(index) {
            apply(row);
        }
    }

    /// 在交给真实传输前标记发送阶段。无参数、返回值或错误。
    pub(crate) fn sent(&self) { self.update(|row| row.sent = Some(Instant::now())); }

    /// 记录响应头可用的真实时刻及 HTTP 状态；本地/回填保留来源。
    pub(crate) fn response(&self, status: u16, source: &'static str) {
        self.update(|row| { row.headers = Some(Instant::now()); row.status = Some(status); row.source = source; });
    }

    /// 原请求在拦截阶段终止；记录来源和取消时刻，无错误。
    pub(crate) fn intercepted_abort(&self) {
        self.update(|row| { row.source = "intercepted"; row.state = "cancelled"; row.end = Some(Instant::now()); });
    }

    /// 记录 EOF 或失败发生时刻。body_bytes 为交付传输层的已解码字节，失败或本地路径可以省略。
    pub(crate) fn finish(&mut self, terminal: &'static str, body_bytes: Option<usize>) {
        if self.finished { return; }
        self.finished = true;
        self.update(|row| if row.end.is_none() { row.end = Some(Instant::now()); row.state = terminal; row.body_bytes = body_bytes; });
    }
}

impl Drop for TimingAttempt {
    fn drop(&mut self) { self.finish("cancelled", None); }
}

impl Row {
    fn snapshot(&self, started: Instant) -> TimingEntry {
        let ms = |from: Instant, to: Instant| to.saturating_duration_since(from).as_secs_f64() * 1000.0;
        TimingEntry {
            id: self.id, url: self.metadata.url.clone(), method: self.metadata.method.clone(), source: self.source,
            state: self.state, status: self.status, body_bytes: self.body_bytes,
            start_ms: ms(started, self.start), queue_ms: self.sent.map(|sent| ms(self.start, sent)),
            headers_ms: self.sent.zip(self.headers).map(|(sent, headers)| ms(sent, headers)),
            body_ms: self.sent.and(self.headers).zip(self.end).map(|(headers, end)| ms(headers, end)),
            total_ms: self.end.map(|end| ms(self.start, end)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_is_bounded_and_retired_rows_cannot_reappear() {
        let store = Arc::new(RequestTimingStore::default());
        let request = Request::get("http://example.test/a?secret=x").unwrap();
        assert!(store.capture().is_none());
        store.start();
        let first = store.capture().unwrap();
        for _ in 0..=CAPACITY { first.record_local(&request, &request.url, "local", 200); }
        let snapshot = store.snapshot(None);
        assert_eq!(snapshot.entries.len(), CAPACITY);
        assert_eq!(snapshot.dropped, Some(1));
        assert_eq!(snapshot.entries[0].url, "http://example.test/a");
        store.start();
        assert!(first.begin_hop(&request, &request.url).is_none());
        assert!(store.snapshot(None).entries.is_empty());
        let capture = store.capture().unwrap();
        let request = request.with_request_origin(moli_url::WebOrigin::from_serialized("http://example.test"));
        capture.record_local(&request, &request.url, "local", 200);
        capture.record_local(&request, &Url::parse("https://other.test/").unwrap(), "local", 200);
        assert_eq!(store.snapshot(None).entries.len(), 2);
        assert_eq!(store.snapshot(Some("http://example.test")).entries.len(), 1);
        assert!(store.snapshot(Some("https://other.test")).entries.is_empty());
        store.close();
        assert!(store.capture().is_none());
    }

    #[tokio::test]
    async fn streaming_transport_samples_headers_and_body_separately() -> anyhow::Result<()> {
        use std::time::Duration;
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
        let url = format!("http://{}/timed", listener.local_addr()?);
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await?;
            let mut request = Vec::new();
            let mut buffer = [0; 512];
            while !request.windows(4).any(|part| part == b"\r\n\r\n") {
                let read = socket.read(&mut buffer).await?;
                if read == 0 { return Ok::<_, std::io::Error>(()); }
                request.extend_from_slice(&buffer[..read]);
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
            socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nhead").await?;
            tokio::time::sleep(Duration::from_millis(40)).await;
            socket.write_all(b"tail").await
        });
        let store = Arc::new(RequestTimingStore::default());
        store.start();
        let client = crate::FetchClient::new(&crate::FetchConfig::default(), moli_cookie_jar::new_shared_browser_cookie_store());
        let request = Request::get(&url)?.with_timing_capture(store.capture());
        let response = client.fetch(request).await?;
        server.await??;
        assert_eq!(response.status, 200);
        let mut measured = store.snapshot(None).entries;
        assert_eq!(measured.len(), 1);
        let row = measured.pop().unwrap();
        assert_eq!((row.source, row.state, row.body_bytes), ("network", "finished", Some(8)));
        assert!(row.headers_ms.is_some_and(|value| value >= 15.0));
        assert!(row.body_ms.is_some_and(|value| value >= 25.0));
        assert!(client.shutdown().is_clean());
        Ok(())
    }
}
