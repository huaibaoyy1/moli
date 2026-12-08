//! 只验证当前宿主导航与环境配置，所有 HTTP 请求都留在回环。
use std::{sync::{Arc, Mutex}, time::Duration};
use anyhow::{Context, Result, ensure};
use moli_browser_profile::PageEnvironmentOptions;
use moli_core::runtime::EmbeddedPage;
use serde_json::{Value, json};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};

#[derive(Default)]
struct Audit {
    requests: Vec<String>,
    target_referrer: Option<String>,
    cross_origin_referrer: Option<String>,
    old_fetch_closed: Option<bool>,
    commit_started: Option<usize>,
    target_head: Option<usize>,
}

/// 分发回环请求与观测节点；错误返回给本地任务，不向外提交请求。
async fn serve(mut socket: TcpStream, audit: Arc<Mutex<Audit>>) -> Result<()> {
    let mut request = Vec::new();
    let mut buffer = [0; 1024];
    while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
        let size = socket.read(&mut buffer).await?;
        if size == 0 { return Ok(()); }
        request.extend_from_slice(&buffer[..size]);
    }
    let request = String::from_utf8_lossy(&request);
    let path = request.split_ascii_whitespace().nth(1).context("missing route")?;
    {
        let mut state = audit.lock().unwrap();
        if matches!(path, "/target" | "/other-target") {
            let referrer = request.lines().filter_map(|line| line.split_once(':')).find(|(name, _)| name.eq_ignore_ascii_case("referer")).map(|(_, value)| value.trim().to_owned());
            if path == "/other-target" { state.cross_origin_referrer = referrer; } else { state.target_referrer = referrer; }
        }
        if path == "/target" {
            state.commit_started = Some(state.requests.len());
        }
        state.requests.push(path.to_owned());
    }
    let (mime, body) = match path {
        "/old?fixture=one" => ("text/html", "<!doctype html><p>old-document</p>"),
        "/worker.js" => ("application/javascript", "setInterval(() => { fetch('/worker-tick').catch(() => {}); }, 55);"),
        "/hold" => {
            let observed = tokio::time::timeout(Duration::from_secs(3), socket.read(&mut buffer)).await;
            audit.lock().unwrap().old_fetch_closed = Some(matches!(observed, Ok(Ok(0) | Err(_))));
            return Ok(());
        }
        "/target" => {
            tokio::time::sleep(Duration::from_millis(220)).await;
            let mut state = audit.lock().unwrap();
            state.target_head = Some(state.requests.len());
            ("text/html", "<!doctype html><p>new-document</p>")
        }
        "/other-target" => ("text/html", "<!doctype html><p>cross-origin-document</p>"),
        _ => ("text/plain", "ok"),
    };
    socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes()).await?;
    Ok(())
}

/// 观测旧页资源在新响应到头前及提交后；校验新 DOM，记录旧请求是否关闭与 referrer。
async fn check_lifetime(page: &mut EmbeddedPage, base: &str, audit: &Mutex<Audit>) -> Result<Value> {
    page.goto(&format!("{base}/old?fixture=one")).await?;
    page.evaluate(r#"(() => {
        globalThis.oldMarker = true;
        globalThis.auditWorker = new Worker('/worker.js');
        fetch('/hold').then(() => fetch('/old-fetch-handler')).catch(() => {});
        setTimeout(() => fetch('/old-window-timer'), 1100);
        return true;
    })()"#).await?;
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if audit.lock().unwrap().requests.iter().any(|path| path == "/worker-tick") { break; }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }).await?;
    page.goto(&format!("{base}/target")).await?;
    ensure!(page.evaluate("typeof globalThis.oldMarker").await?["value"] == "undefined");
    tokio::time::sleep(Duration::from_millis(125)).await;
    let stable = audit.lock().unwrap().requests.len();
    tokio::time::sleep(Duration::from_millis(1150)).await;
    tokio::time::timeout(Duration::from_secs(3), async {
        while audit.lock().unwrap().old_fetch_closed.is_none() { tokio::time::sleep(Duration::from_millis(20)).await; }
    }).await?;
    let mut result = {
        let state = audit.lock().unwrap();
        let start = state.commit_started.context("no new request")?;
        let head = state.target_head.context("no new response head")?;
        let pre_commit_count = state.requests[start..head].iter().filter(|path| *path == "/worker-tick").count();
        let after = state.requests[stable..].iter().filter(|path| matches!(path.as_str(), "/worker-tick" | "/old-window-timer" | "/old-fetch-handler")).count();
        let old_timer = state.requests.iter().any(|path| path == "/old-window-timer");
        json!({"workerRequestsWhileNextResponsePending":pre_commit_count,"oldRequestsAfterCommitAndGrace":after,"oldTimerRequest":old_timer,"oldFetchSocketClosed":state.old_fetch_closed,"nextNavigationReferer":state.target_referrer,"newDocumentGlobalIsolated":true})
    };
    page.goto(&format!("{base}/old?fixture=one")).await?;
    let other_base = base.replace("127.0.0.1", "localhost");
    page.goto(&format!("{other_base}/other-target")).await?;
    let state = audit.lock().unwrap();
    ensure!(state.requests.iter().any(|path| path == "/other-target"));
    result["crossOriginNavigationReferer"] = json!(state.cross_origin_referrer);
    Ok(result)
}

/// 以不同创建值读取原生时区和固定冬夏日期的偏移，记录源码行为，不断言缺口为合同。
async fn inspect_environment(country: &str, requested: &str) -> Result<Value> {
    let environment = PageEnvironmentOptions { country: Some(country.to_owned()), time_zone: Some(requested.to_owned()), ..Default::default() };
    let mut page = EmbeddedPage::new(None, Default::default(), None, environment, None).await?;
    let value = page.evaluate(r#"JSON.stringify({ zone: Intl.DateTimeFormat().resolvedOptions().timeZone, winter: new Date('2024-01-15T12:00:00Z').getTimezoneOffset(), summer: new Date('2024-07-15T12:00:00Z').getTimezoneOffset() })"#).await;
    let closed = page.close().await;
    let value = value?;
    closed?;
    let observed: Value = serde_json::from_str(value["value"].as_str().context("missing timezone readback")?)?;
    Ok(json!({"country":country,"requested":requested,"observed":observed}))
}

/// 运行本地资源生命周期与两套环境核查，退出前释放 Page 与监听 socket。
pub(super) async fn run() -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let base = format!("http://{}", listener.local_addr()?);
    let audit = Arc::new(Mutex::new(Audit::default()));
    let shared = audit.clone();
    let server = tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await { tokio::spawn(serve(socket, shared.clone())); }
    });
    let mut page = EmbeddedPage::new(None, Default::default(), None, Default::default(), None).await?;
    let lifetime = check_lifetime(&mut page, &base, &audit).await;
    let closed = page.close().await;
    server.abort();
    println!("{}", json!({"lifetime":lifetime?,"environment":[inspect_environment("US","America/New_York").await?,inspect_environment("JP","Asia/Tokyo").await?]}));
    closed
}
