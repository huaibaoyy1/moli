//! 不链接 DLL 的真实回环验收，验证批准前终止和旧会话清理。
use std::{sync::{Arc, Mutex}, time::Duration};
use anyhow::{Context, Result, ensure};
use moli_core::runtime::{EmbeddedNetworkController, EmbeddedPage};
use serde_json::{Value, json};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};

#[derive(Default)]
struct Audit { document_hits: usize, active_assets: usize, redirect_count: usize, redirect_cookie: bool, initial_referrer: Option<String>, old_timer: usize }

/// 读取本地网络请求，记录页面资源和 Cookie/Referer 的实际到达情况。
async fn serve(mut socket: TcpStream, audit: Arc<Mutex<Audit>>) -> Result<()> {
    let mut bytes = Vec::new();
    loop {
        let mut buffer = [0; 1024];
        let size = socket.read(&mut buffer).await?;
        if size == 0 { return Ok(()); }
        bytes.extend_from_slice(&buffer[..size]);
        if bytes.windows(4).any(|chunk| chunk == b"\r\n\r\n") { break; }
    }
    let headers = String::from_utf8_lossy(&bytes);
    let path = headers.split_ascii_whitespace().nth(1).context("missing local path")?;
    let (status, content_type, headers, body) = {
        let mut audit = audit.lock().unwrap();
        let header = |key: &str| headers.lines().filter_map(|line| line.split_once(':')).find(|(name, _)| name.eq_ignore_ascii_case(key)).map(|(_, value)| value.trim());
        match path {
            "/baseline" => ("200 OK", "text/html", "Set-Cookie: baseline=ok; Path=/; HttpOnly\r\n", "<!DOCTYPE html><p id='old'>baseline</p>"),
            "/start" => {
                audit.redirect_count += 1;
                audit.initial_referrer = header("referer").map(str::to_owned);
                ("302 Found", "text/html", "Location: /document\r\nSet-Cookie: redirect=staged; Path=/\r\n", "")
            }
            "/document" => {
                audit.document_hits += 1;
                audit.redirect_cookie = header("cookie").is_some_and(|value| value.contains("redirect=staged"));
                ("200 OK", "text/html", "Set-Cookie: accepted=yes; Path=/; HttpOnly\r\n", "<!DOCTYPE html><script src='/asset.js'></script><p id='new'>decision marker</p>")
            }
            "/asset.js" => { audit.active_assets += 1; ("200 OK", "application/javascript", "", "globalThis.approvedAssetRan=true;") }
            "/old-timer" => { audit.old_timer += 1; ("200 OK", "text/plain", "", "old") }
            "/reset-sw.js" => ("200 OK", "application/javascript", "", "self.addEventListener('install', () => self.skipWaiting());"),
            "/clean" => ("200 OK", "text/html", "", "<!DOCTYPE html><p id='clean'>clean</p>"),
            _ => ("404 Not Found", "text/plain", "", "unmatched"),
        }
    };
    socket.write_all(format!("HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n{body}", body.len()).as_bytes()).await?;
    Ok(())
}

/// 在独立控制通道读取正文，检查当前无派生请求，再提交确切的布尔决定。
async fn decide(control: EmbeddedNetworkController, audit: Arc<Mutex<Audit>>, id: u64, accepted: bool) -> Result<Value> {
    let snapshot = tokio::time::timeout(Duration::from_secs(5), control.next_approval(&json!({"approval":id}))).await??;
    ensure!(snapshot["active"] == true);
    ensure!(snapshot["response"]["text"].as_str().is_some_and(|body| body.contains("decision marker")));
    ensure!(snapshot["response"]["url"].as_str().is_some_and(|url| url.ends_with("/document")));
    tokio::time::sleep(Duration::from_millis(60)).await;
    ensure!(audit.lock().unwrap().active_assets == 0, "asset escaped before approval");
    control.control(&json!({"action":"decideApproval","approval":id,"accepted":accepted}))?;
    Ok(snapshot)
}

/// 真实运行拒绝和批准，再换代。错误向外传递，宿主仍负责关闭 Page。
async fn verify(page: &mut EmbeddedPage, base: &str, audit: Arc<Mutex<Audit>>) -> Result<()> {
    page.goto(&format!("{base}/baseline")).await?;
    page.add_init_script("globalThis.oldBootstrap = true").await?;
    let control = page.network_controller();
    for (id, accepted) in [(1, false), (2, true)] {
        control.control(&json!({"action":"startApproval","approval":id}))?;
        let decision = tokio::task::spawn_local(decide(control.clone(), audit.clone(), id, accepted));
        let result = page.goto_with_policy(&format!("{base}/start"), Some(id), true).await;
        decision.await??;
        if accepted {
            ensure!(result? == format!("{base}/document"));
            ensure!(page.evaluate("globalThis.approvedAssetRan").await?["value"] == true);
            ensure!(page.evaluate("document.referrer").await?["value"] == "");
            ensure!(page.cookies(None)?.as_array().is_some_and(|rows| rows.iter().any(|cookie| cookie["name"] == "accepted")));
        } else {
            ensure!(result.is_err_and(|error| format!("{error:#}").contains("navigation rejected by response handler")));
            ensure!(page.dom().await?.contains("baseline"));
            ensure!(page.cookies(None)?.as_array().is_some_and(|rows| rows.len() == 1 && rows[0]["name"] == "baseline"));
        }
        let audit = audit.lock().unwrap();
        ensure!(audit.document_hits == id as usize && audit.redirect_count == id as usize, "document fetched again");
        ensure!(audit.redirect_cookie && audit.initial_referrer.is_none());
    }
    page.evaluate(r#"(async () => {
        localStorage.setItem('old','x'); sessionStorage.setItem('old','y');
        await caches.open('old-cache');
        await new Promise((resolve, reject) => {const request = indexedDB.open('old-db'); request.onsuccess = () => {request.result.close(); resolve();}; request.onerror = () => reject(request.error);});
        await navigator.serviceWorker.register('/reset-sw.js');
        setTimeout(() => fetch('/old-timer'), 800);
        return true;
    })()"#).await?;
    let profile = moli_browser_profile::HuaibaoFingerprintProfile::from_value("reset-approved-fixture".to_owned(), moli_browser_profile::HuaibaoFingerprintCap::Shape, json!({"navigator":{"hardwareConcurrency":3}}))?;
    let replacement = EmbeddedPage::new(None, Default::default(), Some(Arc::new(profile)), Default::default(), None).await?;
    let mut peer = EmbeddedPage::new(None, Default::default(), None, Default::default(), None).await?;
    peer.goto(&format!("{base}/baseline")).await?;
    peer.evaluate("localStorage.setItem('peer', 'retained')").await?;
    page.replace_session(replacement).await?;
    ensure!(control.control(&json!({"action":"startApproval","approval":3})).is_err());
    ensure!(page.cookies(None)? == json!([]));
    page.goto(&format!("{base}/clean")).await?;
    let result = page.evaluate(r#"(async () => JSON.stringify([localStorage.getItem('old'),sessionStorage.getItem('old'),await caches.keys(),(await indexedDB.databases()).map(db=>db.name),typeof globalThis.oldBootstrap,navigator.hardwareConcurrency,(await navigator.serviceWorker.getRegistrations()).length]))()"#).await?;
    let observed: Value = serde_json::from_str(result["value"].as_str().context("missing storage readback")?)?;
    ensure!(observed == json!([null,null,[],[],"undefined",3,0]), "old session leaked: {observed}");
    ensure!(peer.evaluate("localStorage.getItem('peer')").await?["value"] == "retained" && peer.cookies(None)?.as_array().is_some_and(|cookies| cookies.iter().any(|cookie| cookie["name"] == "baseline")));
    peer.close().await?;
    tokio::time::sleep(Duration::from_millis(850)).await;
    ensure!(audit.lock().unwrap().old_timer == 0);
    println!("{}", json!({"passed":true,"rejectBeforeParsing":true,"cookieRollback":true,"singleFetchOnApproval":true,"redirectUsesTemporaryCookies":true,"noReferrer":true,"freshCookieJar":true,"freshStorage":true,"peerUnaffected":true,"staleBrokerClosed":true,"oldTimerStopped":true,"newFingerprint":true}));
    Ok(())
}

/// 启动独立本地服务器，最终关闭 Page 和监听 socket。
pub(super) async fn run() -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let base = format!("http://{}", listener.local_addr()?);
    let audit = Arc::new(Mutex::new(Audit::default()));
    let tracked = audit.clone();
    let server = tokio::spawn(async move { while let Ok((socket, _)) = listener.accept().await { tokio::spawn(serve(socket, tracked.clone())); } });
    let mut page = EmbeddedPage::new(None, Default::default(), None, Default::default(), None).await?;
    let result = verify(&mut page, &base, audit).await;
    let closed = page.close().await;
    server.abort();
    result.and(closed)
}
