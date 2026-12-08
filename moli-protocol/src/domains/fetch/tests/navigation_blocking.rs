use super::*;

/// 验证主文档 Fetch 继续先交付 Document，经典阻塞脚本随后继续解析。
/// 无参数；无返回值；断言或超时代表回归，HTTP fixture 不使用外部浏览器。
#[tokio::test(flavor = "multi_thread")]
async fn request_continue_releases_parser_blocking_classic_script() {
    tokio::task::LocalSet::new().run_until(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let app = Router::new()
                .route("/page", get(|| async { ([(CONTENT_TYPE.as_str(), "text/html")], "<!doctype html><script src='/blocking.js'></script><p>ready</p>") }))
                .route("/blocking.js", get(|| async { ([(CONTENT_TYPE.as_str(), "text/javascript")], "globalThis.blockingReady=42;") }));
            axum::serve(listener, app).await.unwrap();
        });
        let mut ctx = TestContext::new();
        ctx.enable_background_navigation_scheduler_for_test();
        ctx.conn.install_browser_context_fixture_for_test(attached_browser_context());
        ctx.process_async(json!({"id":0,"sessionId":"SID-1","method":"Page.enable"})).await;
        ctx.expect_result(0, json!({}), Some("SID-1"));
        ctx.sent.clear();
        ctx.process_async(json!({"id":1,"sessionId":"SID-1","method":"Fetch.enable","params":{"patterns":[{"urlPattern":"*","resourceType":"Document","requestStage":"Request"}]}})).await;
        ctx.expect_result(1, json!({}), Some("SID-1"));
        ctx.process_async(json!({"id":2,"sessionId":"SID-1","method":"Page.navigate","params":{"url":format!("http://{addr}/page")}})).await;
        let paused = take_main_document_request_pause(&mut ctx).await;
        let frame_id = paused["params"]["frameId"].as_str().unwrap().to_owned();
        tokio::time::timeout(std::time::Duration::from_secs(5), ctx.process_async(json!({"id":3,"sessionId":"SID-1","method":"Fetch.continueRequest","params":{"requestId":paused["params"]["requestId"]}}))).await.expect("主文档继续不得等待阻塞脚本解析结束");
        ctx.expect_result(3, json!({}), Some("SID-1"));
        wait_until_frame_stopped_loading(&mut ctx, &frame_id).await;
        ctx.process_async(json!({"id":4,"sessionId":"SID-1","method":"Runtime.evaluate","params":{"expression":"globalThis.blockingReady","returnByValue":true}})).await;
        assert_eq!(take_response_by_id(&mut ctx, 4)["result"]["result"]["value"], 42);
        server.abort();
    }).await;
}
