use super::*;

/// 无参数；验证快照字节、一次完成、capture交付、timeout和close；失败断言，真实时间不使用Page虚拟时钟。
#[tokio::test]
async fn broker_owns_snapshots_and_settles_once() {
    let broker = RequestBroker::default();
    broker.enable(InterceptionMode::Pause, vec!["*test*".into()], Duration::from_secs(2)).unwrap();
    let sender = broker.clone();
    let pending = tokio::spawn(async move { sender.intercept("https://test/x", "POST", vec![("X-Test".into(), vec![255]),("X-Test".into(),vec![128,0])], vec![0,255]).await });
    let request = broker.next_request(Duration::from_secs(1)).await.unwrap();
    assert_eq!(request.body, [0,255]); assert_eq!(request.headers,[("X-Test".into(),vec![255]),("X-Test".into(),vec![128,0])]);
    broker.decide(request.id, RequestDecision::Continue).unwrap();
    assert!(broker.decide(request.id, RequestDecision::Abort).is_err());
    assert!(matches!(pending.await.unwrap().unwrap(), RequestDecision::Continue));
    broker.disable(false);
    broker.enable(InterceptionMode::Capture, vec![], Duration::from_secs(1)).unwrap();
    let sender = broker.clone(); let pending = tokio::spawn(async move { sender.intercept("https://test/x", "GET", vec![], vec![1]).await });
    let captured = broker.next_request(Duration::from_secs(1)).await.unwrap();
    assert!(matches!(pending.await.unwrap().unwrap(), RequestDecision::Abort));
    broker.disable(true); assert_eq!(captured.body, [1]); assert!(broker.decide(captured.id, RequestDecision::Continue).is_err());
}

/// 无参数；验证未交付超时移除ID，关闭唤醒poll，不保留待完成请求；失败断言。
#[tokio::test]
async fn timeout_and_close_retire_pending() {
    let broker = RequestBroker::default(); broker.enable(InterceptionMode::Pause, vec![], Duration::from_millis(1)).unwrap();
    assert!(broker.intercept("https://test/", "GET", vec![], vec![]).await.is_err());
    assert!(broker.take_request().unwrap().is_none());
    broker.disable(false); broker.enable(InterceptionMode::Capture, vec![], Duration::from_millis(1)).unwrap();
    assert!(broker.intercept("https://test/", "GET", vec![], vec![1]).await.is_err());
    { let state = broker.0.state.lock().unwrap(); assert_eq!(state.pending_bytes,0); assert!(state.queue.is_empty() && state.pending.is_empty()); }
    let waiter = broker.clone(); let waiting = tokio::spawn(async move { waiter.next_request(Duration::from_secs(1)).await });
    tokio::task::yield_now().await; broker.disable(true); assert!(waiting.await.unwrap().is_err());
}

/// 无参数；验证容量拒绝不登记ID、不残留字节预算；一次测试分配17MiB，失败断言，不构造巨大JSON副本。
#[tokio::test]
async fn oversized_snapshot_rejects_without_leaking_completion() {
    let broker = RequestBroker::default(); broker.enable(InterceptionMode::Pause, vec![], Duration::from_secs(1)).unwrap();
    assert!(RequestBroker::snapshot_size("https://test/", "POST", &[], 100 * 1024 * 1024).is_err());
    assert!(RequestBroker::snapshot_size("https://test/", "POST", &[], usize::MAX).is_err());
    assert!(broker.intercept("https://test/", "POST", vec![], vec![0;16*1024*1024+1]).await.is_err());
    assert!(broker.intercept("https://test/", "GET", vec![("X-Large".into(), vec![b'x';6*1024*1024])], vec![]).await.is_err());
    assert!(broker.take_request().unwrap().is_none());
    let state = broker.0.state.lock().unwrap(); assert_eq!(state.pending_bytes,0); assert!(state.pending.is_empty());
}

/// 无参数；验证capture在队列期间仍计费、128项溢出拒绝且disable清理全部完成权；失败断言，不分配巨正文。
#[tokio::test]
async fn capture_queue_keeps_budget_until_delivery_or_cleanup() {
    let broker = RequestBroker::default(); broker.enable(InterceptionMode::Capture, vec![], Duration::from_secs(5)).unwrap();
    let mut requests = Vec::new();
    for _ in 0..128 { let sender = broker.clone(); requests.push(tokio::spawn(async move { sender.intercept("https://test/", "GET", vec![], vec![1]).await })); }
    tokio::time::timeout(Duration::from_secs(2), async { loop { if broker.0.state.lock().unwrap().pending.len() == 128 { break; } tokio::task::yield_now().await; } }).await.unwrap();
    let before = { let state = broker.0.state.lock().unwrap(); assert_eq!(state.queue.len(),128); assert!(state.pending_bytes > 0); state.pending_bytes };
    assert!(broker.intercept("https://test/", "GET", vec![], vec![]).await.is_err());
    let item = broker.take_request().unwrap().unwrap(); assert_eq!(item.body,[1]);
    { let state = broker.0.state.lock().unwrap(); assert_eq!(state.pending.len(),127); assert_eq!(state.queue.len(),127); assert!(state.pending_bytes > 0 && state.pending_bytes < before); }
    broker.disable(false);
    for request in requests { assert!(matches!(request.await.unwrap().unwrap(),RequestDecision::Abort)); }
    let state = broker.0.state.lock().unwrap(); assert_eq!(state.pending_bytes,0); assert!(state.queue.is_empty() && state.pending.is_empty());
}

/// 无参数；断言生成器在u32以上和JS安全上界交付不失真，不复用耗尽ID；失败断言，无V8依赖。
#[tokio::test]
async fn ids_do_not_wrap_or_reuse_at_safe_integer_limit() {
    let broker = RequestBroker::default(); broker.enable(InterceptionMode::Pause, vec![], Duration::from_secs(1)).unwrap();
    for id in [4_294_967_296,9_007_199_254_740_991] {
        broker.0.state.lock().unwrap().next = id;
        let sender = broker.clone(); let pending = tokio::spawn(async move { sender.intercept("https://test/", "GET", vec![], vec![]).await });
        let request = broker.next_request(Duration::from_secs(1)).await.unwrap(); assert_eq!(request.id,id); broker.decide(id, RequestDecision::Continue).unwrap(); assert!(matches!(pending.await.unwrap().unwrap(),RequestDecision::Continue));
    }
    assert!(broker.intercept("https://test/", "GET", vec![], vec![]).await.is_err());
    assert!(broker.take_request().unwrap().is_none()); assert!(broker.0.state.lock().unwrap().pending.is_empty());
}

/// 无参数；验证尚未poll的旧等待也绑定旧generation，不可跨disable/enable偷走新请求；失败断言。
#[tokio::test]
async fn unpolled_waiter_cannot_enter_a_new_generation() {
    let broker = RequestBroker::default(); broker.enable(InterceptionMode::Pause, vec![], Duration::from_secs(1)).unwrap();
    let stale = broker.next_request(Duration::from_secs(1));
    broker.disable(false); broker.enable(InterceptionMode::Pause, vec![], Duration::from_secs(1)).unwrap();
    let sender = broker.clone(); let pending = tokio::spawn(async move { sender.intercept("https://test/", "GET", vec![], vec![1]).await });
    tokio::task::yield_now().await;
    assert!(stale.await.is_err());
    let item = broker.next_request(Duration::from_secs(1)).await.unwrap(); assert_eq!(item.body,[1]); broker.decide(item.id,RequestDecision::Abort).unwrap(); assert!(matches!(pending.await.unwrap().unwrap(),RequestDecision::Abort));
}
