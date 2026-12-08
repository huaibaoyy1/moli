use std::{panic::AssertUnwindSafe, time::Duration};

use axum::{Router, http::header, routing::get};
use futures_util::{FutureExt, SinkExt, StreamExt};
use moli_protocol_server::{ProtocolServer, ServerConfig};
use serde_json::{Value, json};
use tokio::{net::{TcpListener, TcpStream}, time::{sleep, timeout}};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// 发送协议命令；参数socket/id/method/session/params为测试连接和命令字段，无返回值，失败panic；仅连接本测试创建的Moli，不连接用户浏览器。
async fn send(socket: &mut Socket, id: u64, method: &str, session: Option<&str>, params: Value) {
    let mut message = json!({"id": id, "method": method, "params": params});
    if let Some(session) = session { message["sessionId"] = json!(session); }
    socket.send(Message::Text(message.to_string().into())).await.expect("发送fixture命令");
}

/// 读取一条JSON消息；参数socket为fixture连接，返回消息，断开/解析失败panic；单次超时限制为5秒，避免卡死回归自身无限等待。
async fn read(socket: &mut Socket) -> Value {
    timeout(Duration::from_secs(5), async {
        loop {
            if let Message::Text(text) = socket.next().await.expect("fixture连接仍在").expect("读取fixture消息") { return serde_json::from_str(&text).expect("消息为JSON"); }
        }
    }).await.expect("协议处理超过5秒，可能被暂停请求堵住")
}

/// 等待命令响应；参数socket/id为连接和命令编号，返回result，协议错误panic；初始化阶段不发导航，不应出现待处理Fetch暂停。
async fn response(socket: &mut Socket, id: u64) -> Value {
    loop {
        let message = read(socket).await;
        if message["id"] == id { assert!(message.get("error").is_none(), "{message}"); return message["result"].clone(); }
    }
}

/// 复现Puppeteer独立CDP session的Request阶段拦截；参数allRequests为是否连主文档一起暂停，无返回值，流程不结束panic；不启动浏览器oracle，仅测试Moli协议服务。
async fn check_request_policy(all_requests: bool) {
    let fixture = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fixture_addr = fixture.local_addr().unwrap();
    let app = Router::new().route("/page", get(|| async {
        ([(header::CONTENT_TYPE, "text/html")], "<!doctype html><title>fixture</title><script src='/app-assets/main.js'></script><body>ready</body>")
    })).route("/app-assets/main.js", get(|| async { ([(header::CONTENT_TYPE, "application/javascript")], "globalThis.fixtureScript = true;") }));
    let fixture_task = tokio::spawn(async move { axum::serve(fixture, app).await.unwrap(); });
    let reservation = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = reservation.local_addr().unwrap().port();
    drop(reservation);
    let server_task = tokio::spawn(async move { ProtocolServer::new(ServerConfig { port, ..ServerConfig::default() }).serve().await.unwrap(); });
    let endpoint = format!("ws://127.0.0.1:{port}/devtools/browser/moli-browser");
    let (mut socket, _) = timeout(Duration::from_secs(5), async {
        loop { match connect_async(&endpoint).await { Ok(value) => return value, Err(_) => sleep(Duration::from_millis(25)).await } }
    }).await.expect("fixture服务应启动");
    send(&mut socket, 1, "Target.createTarget", None, json!({"url":"about:blank"})).await;
    let target = response(&mut socket, 1).await["targetId"].as_str().unwrap().to_owned();
    send(&mut socket, 2, "Target.attachToTarget", None, json!({"targetId":target,"flatten":true})).await;
    let navigation_session = response(&mut socket, 2).await["sessionId"].as_str().unwrap().to_owned();
    send(&mut socket, 3, "Target.attachToTarget", None, json!({"targetId":target,"flatten":true})).await;
    let policy_session = response(&mut socket, 3).await["sessionId"].as_str().unwrap().to_owned();
    send(&mut socket, 4, "Page.enable", Some(&navigation_session), json!({})).await;
    response(&mut socket, 4).await;
    let pattern = if all_requests { json!({"urlPattern":"*","requestStage":"Request"}) } else { json!({"urlPattern":"*","resourceType":"Script","requestStage":"Request"}) };
    send(&mut socket, 5, "Fetch.enable", Some(&policy_session), json!({"patterns":[pattern]})).await;
    response(&mut socket, 5).await;
    send(&mut socket, 6, "Page.navigate", Some(&navigation_session), json!({"url":format!("http://{fixture_addr}/page")})).await;
    let mut saw_script = false;
    let mut saw_navigation = false;
    let mut next_id = 10;
    let outcome = timeout(Duration::from_secs(12), AssertUnwindSafe(async {
        loop {
            let message = read(&mut socket).await;
            if message["method"] == "Fetch.requestPaused" {
                assert_eq!(message["sessionId"], policy_session);
                let is_script = message["params"]["resourceType"] == "Script";
                saw_script |= is_script;
                let method = if is_script { "Fetch.failRequest" } else { "Fetch.continueRequest" };
                let mut params = json!({"requestId":message["params"]["requestId"]});
                if is_script { params["errorReason"] = json!("BlockedByClient"); }
                send(&mut socket, next_id, method, Some(&policy_session), params).await;
                next_id += 1;
            }
            if message["id"] == 6 { assert!(message.get("error").is_none(), "{message}"); saw_navigation = true; }
            if message["method"] == "Page.domContentEventFired" && message["sessionId"] == navigation_session { break; }
        }
    }).catch_unwind()).await;
    drop(socket);
    server_task.abort();
    fixture_task.abort();
    assert!(matches!(outcome, Ok(Ok(()))), "主文档/脚本暂停应能继续处理，不能堵住协议actor");
    assert!(saw_script && saw_navigation, "脚本暂停和导航响应都应可见");
}

/// 全URL拦截需要放行Document并拒绝阻塞脚本；无参数/返回值，失败断言；回归用户Fetch.enable全Request配置。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn all_request_policy_can_continue_document_and_fail_parser_script() { check_request_policy(true).await; }

/// 仅Script拦截也不得堵住导航；无参数/返回值，失败断言；确认问题不靠跳过Document拦截掩盖。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn script_request_policy_does_not_block_protocol_navigation() { check_request_policy(false).await; }
