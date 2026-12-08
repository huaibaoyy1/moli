use std::sync::atomic::{AtomicU64, Ordering};

use moli_fetch::{FetchCancelHandle, RequestResourceType, StreamingRawResponse};
use super::*;

static NEXT_TEST: AtomicU64 = AtomicU64::new(0);

struct TestDir(PathBuf);

impl TestDir {
    /// 无参数；返回本轮临时目录，创建错误返回 Err。Drop 清理本测试产物。
    fn new() -> Result<Self> {
        let base = std::env::var_os("MOLI_CACHE_TEST_ROOT").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.codex_artifacts/20261011_120000/temp"));
        let path = base.join(format!("cache-{}-{}", std::process::id(), NEXT_TEST.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TestDir {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

/// 参数 url 为测试 URL；返回使用真实 Request 类型的脚本请求，解析错误返回 Err。
fn script_request(url: &str) -> Result<Request> {
    Ok(Request::get(url)?.with_resource_type(RequestResourceType::Script).with_page_network_policy())
}

/// 参数 url/body 为测试数据；返回完整二进制响应，无额外错误。
fn response(url: &Url, body: &[u8]) -> RawResponse {
    let mut head = cached_head(url.clone(), 200, vec![("Content-Type".into(), b"text/javascript".to_vec()), ("Set-Cookie".into(), b"secret=1".to_vec())]);
    head.from_cache = false;
    RawResponse::from_head_and_body(head, body.to_vec())
}

/// 无参数；断言默认 TTL、首次懒读及二进制头保留，返回结果或测试 I/O 错误。
#[tokio::test]
async fn reopen_reads_once_then_uses_memory_and_preserves_binary_headers() -> Result<()> {
    let dir = TestDir::new()?;
    let url = Url::parse("https://example.test/app.js")?;
    {
        let cache = PageResourceCache::open(&dir.0, &["*app.js".into()])?;
        cache.put(url.clone(), response(&url, &[0, 255, 1])).await?;
        let config: CacheConfig = serde_json::from_slice(&fs::read(dir.0.join("resource-cache.json"))?)?;
        assert_eq!(config.ttl_ms, 600_000);
        assert!(config.entries[url.as_str()].expires_at >= unix_ms() + 599_000);
    }
    let cache = PageResourceCache::open(&dir.0, &["*app.js".into()])?;
    assert!(cache.inner.memory.lock().responses.is_empty());
    let first = cache.get(&url).await?.unwrap();
    let file = cache.inner.state.lock().entries[url.as_str()].file.clone();
    fs::remove_file(dir.0.join("entries").join(file))?;
    let second = cache.get(&url).await?.unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(&*second.body, &[0, 255, 1]);
    assert!(!second.head.headers.iter().any(|(name, _)| name.eq_ignore_ascii_case("set-cookie")));
    assert!(second.head.from_cache);
    Ok(())
}

/// 无参数；断言缺失与过期条目重新执行规则，返回结果或 fixture 错误。
#[tokio::test]
async fn ttl_expiry_and_missing_body_reapply_block_and_allow_policies() -> Result<()> {
    let dir = TestDir::new()?;
    let request = script_request("https://example.test/app.js")?;
    let cache = PageResourceCache::open(&dir.0, &["*app.js".into()])?;
    cache.put(request.url.clone(), response(&request.url, b"old")).await?;
    let policy = crate::network::PageNetworkPolicy::default();
    policy.set_resource_cache(Some(cache.clone()));
    policy.set_resource_fetch_enabled(crate::types::SubresourceResourceType::Script, false);
    let snapshot = policy.snapshot();
    assert!(snapshot.apply_to_request_with_cached_resource(request.clone(), cache.get(&request.url).await?.is_some()).is_ok());
    policy.set_blocked_url_patterns(&[request.url.to_string()]);
    assert!(policy.snapshot().apply_to_request_with_cached_resource(request.clone(), true).is_err());
    policy.set_blocked_url_patterns(&[]);
    cache.inner.memory.lock().responses.clear();
    let file = cache.inner.state.lock().entries[request.url.as_str()].file.clone();
    fs::remove_file(dir.0.join("entries").join(file))?;
    assert!(cache.get(&request.url).await?.is_none());
    assert!(policy.snapshot().apply_to_request_with_cached_resource(request.clone(), false).is_err());
    cache.put(request.url.clone(), response(&request.url, b"new")).await?;
    cache.inner.state.lock().entries.get_mut(request.url.as_str()).unwrap().expires_at = 0;
    assert!(!cache.has_fresh(&request));
    assert!(cache.get(&request.url).await?.is_none());
    Ok(())
}

/// 无参数；断言 JSON URL 选择及不参与缓存的请求边界，返回结果或配置错误。
#[test]
fn selection_does_not_capture_post_navigation_range_or_no_store() -> Result<()> {
    let dir = TestDir::new()?;
    fs::write(dir.0.join("resource-cache.json"), br#"{"ttlMs":1234,"urls":["*app.js"]}"#)?;
    let cache = PageResourceCache::open(&dir.0, &[])?;
    let request = script_request("https://example.test/app.js")?;
    assert!(cache.matches(&request));
    assert_eq!(cache.inner.state.lock().ttl_ms, 1234);
    assert!(!cache.matches(&script_request("https://example.test/other.js")?));
    let mut post = request.clone();
    post.method = "POST".into();
    assert!(!cache.matches(&post));
    assert!(!cache.matches(&Request::get(request.url.as_str())?.with_page_network_policy()));
    assert!(!cache.matches(&request.clone().with_cache_mode(RequestCacheMode::NoStore)));
    let mut range = request;
    range.request_headers = vec![("Range".to_owned(), "bytes=0-1".to_owned())].into();
    assert!(!cache.matches(&range));
    Ok(())
}

/// 无参数；断言同目录串行发布、Page URL 独立，返回结果或并发任务错误。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_pages_share_directory_writes_but_keep_url_rules_independent() -> Result<()> {
    let dir = TestDir::new()?;
    let first = PageResourceCache::open(&dir.0, &["*first.js".into()])?;
    let second = PageResourceCache::open(&dir.0, &["*second.js".into()])?;
    assert!(Arc::ptr_eq(&first.inner, &second.inner));
    assert!(!first.matches(&script_request("https://example.test/second.js")?));
    let mut tasks = Vec::new();
    for index in 0..8 {
        let cache = if index % 2 == 0 { first.clone() } else { second.clone() };
        let url = Url::parse(if index % 2 == 0 { "https://example.test/first.js" } else { "https://example.test/second.js" })?;
        tasks.push(tokio::spawn(async move { cache.put(url.clone(), response(&url, b"same")).await }));
    }
    for task in tasks { task.await??; }
    let config: CacheConfig = serde_json::from_slice(&fs::read(dir.0.join("resource-cache.json"))?)?;
    assert_eq!(config.entries.len(), 2);
    assert_eq!(fs::read_dir(dir.0.join("entries"))?.count(), 1);
    Ok(())
}

/// 无参数；断言越界文件名、体积和 TTL 限制，返回结果或 fixture 错误。
#[tokio::test]
async fn corrupt_path_oversize_and_zero_ttl_do_not_produce_hits() -> Result<()> {
    let dir = TestDir::new()?;
    let url = Url::parse("https://example.test/app.js")?;
    let cache = PageResourceCache::open(&dir.0, &["*app.js".into()])?;
    cache.inner.state.lock().max_body_bytes = 3;
    cache.put(url.clone(), response(&url, b"four")).await?;
    assert!(cache.get(&url).await?.is_none());
    cache.put(url.clone(), response(&url, b"ok")).await?;
    cache.inner.memory.lock().responses.clear();
    cache.inner.state.lock().entries.get_mut(url.as_str()).unwrap().file = "../resource-cache.json".into();
    assert!(cache.get(&url).await?.is_none());
    cache.inner.state.lock().ttl_ms = 0;
    cache.put(url.clone(), response(&url, b"ok")).await?;
    assert!(cache.get(&url).await?.is_none());
    Ok(())
}

/// 参数 url/body/result 为模拟传输结果；返回真实 StreamingRawResponse 和取消句柄，无错误。
fn stream(url: &Url, body: &[u8], terminal: Result<()>) -> (StreamingRawResponse, FetchCancelHandle) {
    let (body_tx, body_rx) = tokio::sync::mpsc::unbounded_channel();
    let (done_tx, done_rx) = tokio::sync::oneshot::channel();
    body_tx.send(body.to_vec()).unwrap();
    drop(body_tx);
    done_tx.send(terminal).unwrap();
    let cancel = FetchCancelHandle::new();
    (StreamingRawResponse::new_with_head(response(url, body).head(), body_rx, cancel.clone(), done_rx), cancel)
}

/// 无参数；断言 body 预算淘汰后能从索引恢复，返回结果或读写错误。
#[tokio::test]
async fn memory_budget_evicts_old_body_without_losing_disk_index() -> Result<()> {
    let dir = TestDir::new()?;
    let cache = PageResourceCache::open(&dir.0, &["*.js".into()])?;
    cache.inner.state.lock().max_body_bytes = 2;
    cache.inner.state.lock().max_memory_bytes = 2;
    let first = Url::parse("https://example.test/first.js")?;
    let second = Url::parse("https://example.test/second.js")?;
    cache.put(first.clone(), response(&first, b"aa")).await?;
    cache.put(second.clone(), response(&second, b"bb")).await?;
    assert_eq!(cache.inner.memory.lock().bytes, 2);
    assert!(!cache.inner.memory.lock().responses.contains_key(first.as_str()));
    assert_eq!(&*cache.get(&first).await?.unwrap().body, b"aa");
    assert_eq!(cache.inner.memory.lock().bytes, 2);
    Ok(())
}

/// 无参数；使用本地 wreq 请求验证过期刷新，返回结果或网络错误；不启动浏览器。
#[tokio::test]
async fn real_wreq_stream_reuses_then_refreshes_after_ttl() -> Result<()> {
    use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener};
    let dir = TestDir::new()?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = Url::parse(&format!("http://{}/app.js", listener.local_addr()?))?;
    let server = tokio::spawn(async move {
        for body in ["v1", "v2"] {
            let (mut socket, _) = listener.accept().await?;
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                let mut byte = [0; 1];
                if socket.read(&mut byte).await? == 0 { break; }
                head.push(byte[0]);
            }
            socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nCache-Control: max-age=86400\r\nConnection: close\r\n\r\n{body}").as_bytes()).await?;
        }
        Ok::<_, anyhow::Error>(())
    });
    let cache = PageResourceCache::open(&dir.0, &["*app.js".into()])?;
    let client = moli_fetch::FetchClient::new(&moli_fetch::FetchConfig::default(), moli_cookie_jar::new_shared_browser_cookie_store());
    let request = script_request(url.as_str())?;
    let stream = client.fetch_raw_stream_with_cancel(request.clone().with_cache_mode(RequestCacheMode::Bypass), FetchCancelHandle::new()).await?;
    assert_eq!(stream::tee_response(cache.clone(), url.clone(), stream).into_materialized_raw_response().await?.body_bytes(), b"v1");
    assert_eq!(&*cache.get(&url).await?.unwrap().body, b"v1");
    cache.inner.state.lock().entries.get_mut(url.as_str()).unwrap().expires_at = 0;
    assert!(cache.get(&url).await?.is_none());
    let stream = client.fetch_raw_stream_with_cancel(request.with_cache_mode(RequestCacheMode::Bypass), FetchCancelHandle::new()).await?;
    assert_eq!(stream::tee_response(cache.clone(), url.clone(), stream).into_materialized_raw_response().await?.body_bytes(), b"v2");
    assert_eq!(&*cache.get(&url).await?.unwrap().body, b"v2");
    tokio::time::timeout(std::time::Duration::from_secs(5), server).await???;
    Ok(())
}

/// 无参数；断言传输终态和大小限制，返回结果或 fixture 错误。
#[tokio::test]
async fn tee_waits_for_terminal_and_rejects_failed_or_oversized_transfer() -> Result<()> {
    let dir = TestDir::new()?;
    let url = Url::parse("https://example.test/app.js")?;
    let cache = PageResourceCache::open(&dir.0, &["*app.js".into()])?;
    let (failed, _) = stream(&url, b"partial", Err(anyhow::anyhow!("truncated")));
    assert!(stream::tee_response(cache.clone(), url.clone(), failed).into_materialized_raw_response().await.is_err());
    assert!(cache.get(&url).await?.is_none());
    cache.inner.state.lock().max_body_bytes = 3;
    let (large, _) = stream(&url, b"large", Ok(()));
    assert_eq!(stream::tee_response(cache.clone(), url.clone(), large).into_materialized_raw_response().await?.body_bytes(), b"large");
    assert!(cache.get(&url).await?.is_none());
    let (ok, _) = stream(&url, &[0, 255], Ok(()));
    stream::tee_response(cache.clone(), url.clone(), ok).into_materialized_raw_response().await?;
    assert_eq!(&*cache.get(&url).await?.unwrap().body, &[0, 255]);
    Ok(())
}

/// 无参数；断言丢弃流时取消且不保存半体，返回结果或超时错误。
#[tokio::test]
async fn dropping_stream_before_terminal_cancels_without_publishing_cache() -> Result<()> {
    let dir = TestDir::new()?;
    let url = Url::parse("https://example.test/app.js")?;
    let cache = PageResourceCache::open(&dir.0, &["*app.js".into()])?;
    let (body_tx, body_rx) = tokio::sync::mpsc::unbounded_channel();
    let (mut done_tx, done_rx) = tokio::sync::oneshot::channel();
    let cancel = FetchCancelHandle::new();
    let inner = StreamingRawResponse::new_with_head(response(&url, b"x").head(), body_rx, cancel.clone(), done_rx);
    let mut outward = stream::tee_response(cache.clone(), url.clone(), inner);
    body_tx.send(b"x".to_vec())?;
    assert_eq!(outward.next_chunk().await.unwrap(), b"x");
    drop(body_tx);
    assert!(cache.get(&url).await?.is_none());
    drop(outward);
    tokio::time::timeout(std::time::Duration::from_secs(2), done_tx.closed()).await?;
    assert!(cancel.is_cancelled());
    assert!(cache.get(&url).await?.is_none());
    Ok(())
}

/// 无参数；断言写盘失败不破坏网络结果和内存副本，返回结果或 fixture 错误。
#[tokio::test]
async fn persistence_failure_keeps_successful_response_and_memory_copy() -> Result<()> {
    let dir = TestDir::new()?;
    let url = Url::parse("https://example.test/app.js")?;
    let cache = PageResourceCache::open(&dir.0, &["*app.js".into()])?;
    fs::remove_dir(dir.0.join("entries"))?;
    let (ok, _) = stream(&url, b"ok", Ok(()));
    assert_eq!(stream::tee_response(cache.clone(), url.clone(), ok).into_materialized_raw_response().await?.body_bytes(), b"ok");
    assert_eq!(&*cache.get(&url).await?.unwrap().body, b"ok");
    Ok(())
}
