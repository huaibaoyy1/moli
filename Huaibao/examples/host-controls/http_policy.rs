//! 同源 HTTP 回环验证真实失败次数、时钟和拒绝重试的边界。不生成 DLL。
use std::{collections::HashMap, sync::{Arc, Mutex}, time::Duration};

use anyhow::{Context, Result, ensure};
use moli_core::runtime::{EmbeddedPage, PageHttpPolicy};
use serde_json::{Value, json};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};

type Counts = Arc<Mutex<HashMap<String, u32>>>;

/// 处理一个回环请求。输入 socket 与计数，返回 HTTP I/O 结果，故意慢的路由只在本地生效。
async fn serve(mut socket: TcpStream, counts: Counts) -> Result<()> {
    let mut bytes = Vec::new();
    let mut buf = [0; 1024];
    while !bytes.windows(4).any(|value| value == b"\r\n\r\n") {
        let count = socket.read(&mut buf).await?;
        if count == 0 { return Ok(()); }
        bytes.extend_from_slice(&buf[..count]);
    }
    let request = String::from_utf8_lossy(&bytes);
    let path = request.split_ascii_whitespace().nth(1).context("missing request path")?;
    let seen = {
        let mut counts = counts.lock().unwrap();
        let seen = counts.entry(path.to_owned()).or_default();
        *seen += 1;
        *seen
    };
    let ok = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";
    match path {
        "/" => socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 24\r\nConnection: close\r\n\r\n<!doctype html><p>ok</p>").await?,
        "/status" => socket.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await?,
        "/rescue" if seen == 2 => socket.write_all(ok).await?,
        "/redirect" => {
            tokio::time::sleep(Duration::from_millis(100)).await;
            socket.write_all(b"HTTP/1.1 302 Found\r\nLocation: /redirect-final\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await?;
        }
        "/redirect-final" => {
            tokio::time::sleep(Duration::from_millis(110)).await;
            socket.write_all(ok).await?;
        }
        "/body" => {
            socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\no").await?;
            tokio::time::sleep(Duration::from_millis(450)).await;
            socket.write_all(b"k").await?;
        }
        _ => {
            tokio::time::sleep(Duration::from_millis(450)).await;
            socket.write_all(ok).await?;
        }
    }
    Ok(())
}

/// 验证 Page 自有配置、传输实际次数与最终事件。失败时由调用层统一关闭页面。
async fn check(page: &mut EmbeddedPage, url: &str, counts: Counts) -> Result<()> {
    let control = page.network_controller();
    control.0.set_http_policy(PageHttpPolicy::new(Some(160), Some(1), vec![
        ("/special\\?short=yes$".into(), Some(65), Some(2)),
        ("/special".into(), Some(500), Some(0)),
        ("/redirect$".into(), None, Some(0)),
    ])?)?;
    let id = control.control(&json!({"action":"startRequestFailures"}))?;
    page.goto(url).await?;
    page.evaluate("huaibao.clock.freeze()").await?;
    let result = page.evaluate(r#"(async () => {
      const failure = (url, options) => fetch(url, options).then(r => r.text()).then(() => false, () => true);
      const controller = new AbortController();
      const canceled = failure('/cancel', { signal: controller.signal }); controller.abort();
      return JSON.stringify(await Promise.all([
        failure('/default'), failure('/special?short=yes'), failure('/special?long=yes'), failure('/redirect'),
        failure('/post', { method: 'POST', body: 'x' }), failure('/body'),
        fetch('/status').then(r => r.status), fetch('/rescue').then(r => r.text()), canceled
      ]));
    })()"#).await?;
    let values: Value = serde_json::from_str(result["value"].as_str().context("invalid page result")?)?;
    ensure!(values == json!([true,true,false,true,true,true,500,"ok",true]), "unexpected request results: {values}");
    let mut failures = HashMap::new();
    for _ in 0..5 {
        let row = tokio::time::timeout(Duration::from_secs(2), control.next_request_failure(&json!({"subscription":id}))).await??;
        let failure = row["event"].clone();
        let url = failure["url"].as_str().context("missing failure URL")?;
        let path = url.splitn(4, '/').nth(3).context("no failure path")?.to_owned();
        ensure!(failures.insert(path, failure).is_none(), "duplicate final failure");
    }
    for (path, attempts, stage) in [("default",2,"headers"),("special?short=yes",3,"headers"),("redirect",1,"headers"),("post",1,"headers"),("body",1,"body")] {
        ensure!(failures[path]["attempts"] == attempts && failures[path]["retries"] == attempts-1 && failures[path]["stage"] == stage && failures[path]["reason"] == "timeout", "unexpected final failure: {:?}", failures[path]);
    }
    page.evaluate("huaibao.clock.resume()").await?;
    ensure!(page.evaluate(r#"(async () => {
        const controller = new AbortController();
        const request = fetch('/cancel-live', {signal: controller.signal});
        setTimeout(() => controller.abort(), 50);
        try { await request; return false; } catch (error) { return error.name === 'AbortError'; }
    })()"#).await?["value"] == true);
    ensure!(tokio::time::timeout(Duration::from_millis(170), control.next_request_failure(&json!({"subscription":id}))).await.is_err(), "unexpected extra failure");
    for (path, times) in [("/default",2),("/special?short=yes",3),("/special?long=yes",1),("/redirect",1),("/redirect-final",1),("/post",1),("/body",1),("/status",1),("/rescue",2),("/cancel-live",1)] {
        let actual = counts.lock().unwrap().get(path).copied();
        ensure!(actual == Some(times), "wrong actual request count for {path}: {actual:?}");
    }
    ensure!(page.goto(&format!("{url}main-failure")).await.is_err());
    let row = tokio::time::timeout(Duration::from_secs(2), control.next_request_failure(&json!({"subscription":id}))).await??;
    ensure!(row["event"]["resourceType"] == "document" && row["event"]["attempts"] == 2, "no main navigation failure: {row}");
    ensure!(counts.lock().unwrap().get("/main-failure") == Some(&2));
    println!("{}", json!({"passed":true,"regexFirstMatch":true,"inheritsDefaultFields":true,"redirectSharedBudget":true,"realClockDuringFreeze":true,"noPostRetry":true,"noDeliveredBodyRetry":true,"noHttpStatusRetry":true,"finalEventsExactlyOnce":true,"abortNotReported":true,"successfulRetryNotReported":true,"mainFailureReported":true,"transportCounts":*counts.lock().unwrap(),"failures":failures}));
    Ok(())
}

/// 启动本地 HTTP 服务并完成验证；返回断言或 I/O 错误，退出前关闭页面。
pub(super) async fn run() -> Result<()> {
    ensure!(PageHttpPolicy::new(Some(0), Some(0), Vec::new()).is_err());
    ensure!(PageHttpPolicy::new(None, None, vec![("(".into(), None, None)]).is_err());
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let url = format!("http://{}/", listener.local_addr()?);
    let counts = Counts::default();
    let serve_counts = counts.clone();
    let server = tokio::spawn(async move { while let Ok((socket, _)) = listener.accept().await { tokio::spawn(serve(socket, serve_counts.clone())); } });
    let mut page = EmbeddedPage::new(None, Default::default(), None, Default::default(), None).await?;
    let result = check(&mut page, &url, counts.clone()).await;
    let close = page.close().await;
    result.and(close)?;
    let mut unconfigured = EmbeddedPage::new(None, Default::default(), None, Default::default(), None).await?;
    let baseline = async {
        unconfigured.goto(&url).await?;
        let control = unconfigured.network_controller();
        let id = control.control(&json!({"action":"startRequestFailures"}))?;
        ensure!(unconfigured.evaluate("fetch('/unconfigured').then(response => response.text())").await?["value"] == "ok");
        ensure!(counts.lock().unwrap().get("/unconfigured") == Some(&1));
        ensure!(tokio::time::timeout(Duration::from_millis(80), control.next_request_failure(&json!({"subscription":id}))).await.is_err());
        println!("{}", json!({"unconfiguredUsesPreviousDefaults":true,"invalidConfigurationRejected":true}));
        Ok::<_, anyhow::Error>(())
    }.await;
    let close = unconfigured.close().await;
    server.abort();
    baseline.and(close)
}
