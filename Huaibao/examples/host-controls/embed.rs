//! 用真实回环 HTTP 和 EmbeddedPage 验证宿主接口，运行不生成 DLL。
use std::{sync::Arc, time::Duration};
use anyhow::{Result, ensure};
use moli_core::runtime::EmbeddedPage;
use serde_json::json;
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}, sync::Notify};

mod navigation_audit;
mod reset_approval;
mod http_policy;

/// 本地提供导航、重定向、Cookie 和慢请求。输入连接与通知，返回 I/O 结果，不访问外网。
async fn serve(mut socket: TcpStream, waiting: Arc<Notify>) -> Result<()> {
    let mut request = Vec::new();
    let mut chunk = [0; 2048];
    while !request.windows(4).any(|part| part == b"\r\n\r\n") {
        let count = socket.read(&mut chunk).await?;
        if count == 0 { return Ok(()); }
        request.extend_from_slice(&chunk[..count]);
    }
    let request = String::from_utf8_lossy(&request);
    let path = request.split_ascii_whitespace().nth(1).unwrap_or("/");
    let (status, headers, text) = match path {
        "/redirect" => ("302 Found", "Location: /home\r\n", ""),
        "/home" => ("200 OK", "Set-Cookie: main=one; Path=/; HttpOnly; SameSite=Lax\r\n", "<!doctype html><p id='state'>original-home-marker</p><script src='/asset.js'></script>"),
        "/side" => ("200 OK", "Set-Cookie: other=two; Path=/; Max-Age=600\r\n", "<!doctype html><p>side</p>"),
        "/reject-home" => ("200 OK", "Set-Cookie: rejected=one; Path=/; HttpOnly\r\n", "<!doctype html><p>b-reject-marker</p><script>localStorage.setItem('rejected', '1');globalThis.rejectedHomeOnly=true</script>"),
        "/fresh-home" if request.lines().any(|line| line.split_once(':').is_some_and(|(name, value)| name.eq_ignore_ascii_case("cookie") && value.contains("rejected=one"))) => ("400 Bad Request", "", "<!doctype html><p>unexpected-cookie</p>"),
        "/fresh-home" => ("200 OK", "Set-Cookie: fresh=two; Path=/; HttpOnly\r\n", "<!doctype html><p>fresh-page-marker</p>"),
        "/reuse-home" if request.lines().any(|line| line.split_once(':').is_some_and(|(name, value)| name.eq_ignore_ascii_case("cookie") && value.contains("rejected=one"))) => ("200 OK", "", "<!doctype html><p>reused-page-marker</p>"),
        "/asset.js" => ("200 OK", "X-Asset: yes\r\n", "document.body.setAttribute('data-asset','run');"),
        "/slow" => { waiting.notify_one(); tokio::time::sleep(Duration::from_millis(360)).await; ("200 OK", "", "ok") }
        _ => ("404 Not Found", "", ""),
    };
    let mime = if path == "/asset.js" { "application/javascript" } else { "text/html; charset=utf-8" };
    socket.write_all(format!("HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n{text}", text.len()).as_bytes()).await?;
    Ok(())
}

/// 验证最终主文档、域过滤及暂停队列；失败返回测试错误，调用者仍关闭 Page。
async fn check(page: &mut EmbeddedPage, port: u16, waiting: Arc<Notify>) -> Result<()> {
    page.goto(&format!("http://localhost:{port}/side")).await?;
    let network = page.network_controller();
    let subscription = network.control(&json!({"action":"startResponses","mainDocument":true}))?;
    let root = format!("http://127.0.0.1:{port}");
    let url = page.goto(&format!("{root}/redirect")).await?;
    let query = json!({"action":"publishedResponses","subscription":subscription});
    ensure!(network.control(&query)? == 1, "only the final top-level response is expected");
    let response = tokio::time::timeout(Duration::from_secs(2), network.next_response(&query)).await??;
    ensure!(response["url"] == format!("{root}/home") && response["status"] == 200 && response["text"].as_str().is_some_and(|text| text.contains("original-home-marker")), "incorrect main response: {response}");
    ensure!(url == format!("{root}/home"));
    network.control(&json!({"action":"stopResponses","subscription":subscription}))?;
    ensure!(network.control(&query)?.is_null());
    let cookies = page.cookies(None)?;
    let main = page.cookies(Some(".127.0.0.1"))?;
    let side = page.cookies(Some("LOCALHOST"))?;
    ensure!(cookies.as_array().is_some_and(|rows| rows.len() == 2) && main[0]["httpOnly"] == true && main[0]["expires"].is_null() && main[0]["sameSite"] == "Lax" && side[0]["expires"].is_number(), "cookie projection mismatch");
    ensure!(page.cookies(Some("absent.invalid"))? == json!([]));
    page.evaluate(r#"(() => {
        const body = document.body;
        setTimeout(() => body.dataset.timer = 'done', 500);
        addEventListener('message', () => body.dataset.event = 'done');
        setTimeout(() => postMessage('event', '*'), 500);
        const url = URL.createObjectURL(new Blob(["setTimeout(()=>postMessage('done'),500)"], {type:'application/javascript'}));
        globalThis.probeWorker = new Worker(url);
        probeWorker.onmessage = () => { body.dataset.worker = 'done'; URL.revokeObjectURL(url); };
        fetch('/slow').then(r => r.text()).then(() => body.dataset.fetch = 'done');
        return true;
    })()"#).await?;
    tokio::time::timeout(Duration::from_secs(3), waiting.notified()).await?;
    ensure!(page.set_paused(true).await? && page.set_paused(true).await?);
    let mut queued_request = moli_fetch::Request::get(&format!("{root}/slow"))?;
    queued_request.interception = Some(network.0.clone());
    let pending = tokio::task::spawn_local(async move {
        let client = moli_fetch::FetchClient::new(&moli_fetch::FetchConfig::default(), moli_cookie_jar::new_shared_browser_cookie_store());
        let result = client.fetch(queued_request).await;
        ensure!(client.shutdown().is_clean());
        result
    });
    ensure!(tokio::time::timeout(Duration::from_millis(110), waiting.notified()).await.is_err(), "new HTTP request was sent while paused");
    tokio::time::sleep(Duration::from_millis(700)).await;
    let before = page.dom().await?;
    for attribute in ["data-fetch=", "data-timer=", "data-worker=", "data-event="] { ensure!(!before.contains(attribute), "ran while paused: {attribute}"); }
    ensure!(before.contains("original-home-marker") && page.cookies(None)? == cookies);
    ensure!(page.evaluate("1").await.is_err());
    ensure!(!page.set_paused(false).await? && !page.set_paused(false).await?);
    tokio::time::timeout(Duration::from_secs(3), waiting.notified()).await?;
    tokio::time::sleep(Duration::from_millis(760)).await;
    ensure!(tokio::time::timeout(Duration::from_secs(2), pending).await???.status == 200);
    let after = page.dom().await?;
    for attribute in ["data-fetch=", "data-timer=", "data-worker=", "data-event="] { ensure!(after.contains(attribute), "did not resume: {attribute}"); }
    page.evaluate("huaibao.clock.freeze().frozen").await?;
    page.set_paused(true).await?;
    page.set_paused(false).await?;
    ensure!(page.evaluate("huaibao.clock.state().frozen").await?["value"] == true);
    println!("{}", json!({"passed":true,"cookies":true,"domainFilter":true,"mainResponse":true,"timer":true,"event":true,"worker":true,"fetchDelivery":true,"sendAdmission":true,"frozenClockPreserved":true}));
    Ok(())
}

/// 模拟宿主按正文放弃旧页，再以独立 Page 请求同源地址；测试失败返回错误。
async fn check_page_replacement(port: u16) -> Result<()> {
    let root = format!("http://127.0.0.1:{port}");
    let mut old = EmbeddedPage::new(None, Default::default(), None, Default::default(), None).await?;
    let old_network = old.network_controller();
    let old_subscription = old_network.control(&json!({"action":"startResponses","mainDocument":true}))?;
    let old_result = async {
        old.goto(&format!("{root}/reject-home")).await?;
        let response = tokio::time::timeout(Duration::from_secs(2), old_network.next_response(&json!({"subscription":old_subscription}))).await??;
        ensure!(response["text"].as_str().is_some_and(|body| body.contains("b-reject-marker")));
        let cookies = old.cookies(None)?;
        ensure!(cookies.as_array().is_some_and(|rows| rows.iter().any(|cookie| cookie["name"] == "rejected")));
        ensure!(old.evaluate("localStorage.getItem('rejected')").await?["value"] == "1");
        old_network.control(&json!({"action":"stopResponses","subscription":old_subscription}))?;
        Ok::<_, anyhow::Error>(())
    }.await;
    let closed = old.close().await;
    old_result?;
    closed?;
    ensure!(old_network.control(&json!({"action":"startResponses"})).is_err());

    let environment = moli_browser_profile::PageEnvironmentOptions { time_zone: Some("Asia/Shanghai".to_owned()), ..Default::default() };
    let profile = moli_browser_profile::HuaibaoFingerprintProfile::from_value(
        "page-reuse-fixture".to_owned(), moli_browser_profile::HuaibaoFingerprintCap::Shape, json!({"navigator":{"hardwareConcurrency":3}}),
    )?;
    let mut fresh = EmbeddedPage::new(None, Default::default(), Some(Arc::new(profile)), environment, None).await?;
    let fresh_result = async {
        ensure!(fresh.cookies(None)? == json!([]));
        let network = fresh.network_controller();
        let subscription = network.control(&json!({"action":"startResponses","mainDocument":true}))?;
        fresh.goto(&format!("{root}/fresh-home")).await?;
        let response = tokio::time::timeout(Duration::from_secs(2), network.next_response(&json!({"subscription":subscription}))).await??;
        ensure!(response["status"] == 200 && response["text"].as_str().is_some_and(|body| body.contains("fresh-page-marker")));
        let cookies = fresh.cookies(None)?;
        ensure!(cookies.as_array().is_some_and(|rows| rows.len() == 1 && rows[0]["name"] == "fresh"));
        ensure!(fresh.evaluate("localStorage.getItem('rejected')").await?["value"].is_null());
        network.control(&json!({"action":"stopResponses","subscription":subscription}))?;
        let reject = network.control(&json!({"action":"startResponses","mainDocument":true}))?;
        fresh.goto(&format!("{root}/reject-home")).await?;
        let response = tokio::time::timeout(Duration::from_secs(2), network.next_response(&json!({"subscription":reject}))).await??;
        ensure!(response["text"].as_str().is_some_and(|body| body.contains("b-reject-marker")));
        ensure!(fresh.evaluate("globalThis.rejectedHomeOnly").await?["value"] == true);
        network.control(&json!({"action":"stopResponses","subscription":reject}))?;
        let reuse = network.control(&json!({"action":"startResponses","mainDocument":true}))?;
        fresh.goto(&format!("{root}/reuse-home")).await?;
        let response = tokio::time::timeout(Duration::from_secs(2), network.next_response(&json!({"subscription":reuse}))).await??;
        ensure!(response["status"] == 200 && response["text"].as_str().is_some_and(|body| body.contains("reused-page-marker")));
        ensure!(fresh.evaluate("typeof globalThis.rejectedHomeOnly").await?["value"] == "undefined");
        ensure!(fresh.evaluate("localStorage.getItem('rejected')").await?["value"] == "1");
        ensure!(fresh.evaluate("new Intl.DateTimeFormat().resolvedOptions().timeZone").await?["value"] == "Asia/Shanghai");
        ensure!(fresh.evaluate("navigator.hardwareConcurrency").await?["value"] == 3);
        Ok::<_, anyhow::Error>(())
    }.await;
    let closed = fresh.close().await;
    fresh_result?;
    closed?;
    println!("{}", json!({"pageReplacement":true,"rejectedHomeClosed":true,"freshResponse":true,"cookieNotSent":true,"localStorageIsolated":true,"samePageReuse":true,"newDocumentGlobal":true,"reusedCookiesOnWire":true,"reusedStorage":true,"originalTimeZonePreserved":true,"originalFingerprintFieldPreserved":true}));
    Ok(())
}

/// 启动本地夹具并完成清理。无参数，返回验证结果，网络或关闭错误传播。
async fn run() -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let port = listener.local_addr()?.port();
    let waiting = Arc::new(Notify::new());
    let signal = waiting.clone();
    let server = tokio::spawn(async move {
        while let Ok((socket, address)) = listener.accept().await {
            if address.ip().is_loopback() { tokio::spawn(serve(socket, signal.clone())); }
        }
    });
    let mut page = EmbeddedPage::new(None, Default::default(), None, Default::default(), None).await?;
    let result = check(&mut page, port, waiting).await;
    let closed = page.close().await;
    let replacement = match result.and(closed) {
        Ok(()) => check_page_replacement(port).await,
        Err(error) => Err(error),
    };
    server.abort();
    replacement
}

fn main() -> Result<()> {
    let _checksum = moli_file_checksum::Runtime::start()?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let local = tokio::task::LocalSet::new();
    if std::env::args().any(|arg| arg == "--navigation-audit") { runtime.block_on(local.run_until(navigation_audit::run())) }
    else if std::env::args().any(|arg| arg == "--reset-approval") { runtime.block_on(local.run_until(reset_approval::run())) }
    else if std::env::args().any(|arg| arg == "--http-policy") { runtime.block_on(local.run_until(http_policy::run())) }
    else { runtime.block_on(local.run_until(run())) }
}
