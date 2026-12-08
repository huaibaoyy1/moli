use super::*;

/// 验证多个 DLL Engine/EXE 租约共享池、最后关闭才停机；无参数，错误或生命周期偏差触发断言。
#[test]
fn runtime_owners_share_pool_and_last_owner_joins() {
    assert!(matches!(pool(), Err(Error::Unavailable)));
    let a = Runtime::start().unwrap();
    let b = Runtime::start().unwrap();
    assert!(Arc::ptr_eq(&a.pool, &b.pool));
    let params = SearchParams { hex_width: "00".into(), first1: 2, first2: 1, ends: 255, temp: "prefix".into(), target: moli_crypto::sha256_hex(b"prefix103"), end: 3, ..Default::default() };
    assert_eq!(search(params.clone(), &AtomicBool::new(false)).unwrap().z, Some(3));
    let shared = Arc::clone(&a.pool);
    drop(a);
    assert!(!shared.closed.load(Ordering::Acquire));
    assert_eq!(search(params.clone(), &AtomicBool::new(false)).unwrap().z, Some(3));
    drop(b);
    assert!(shared.closed.load(Ordering::Acquire));
    assert!(matches!(search(params, &AtomicBool::new(false)), Err(Error::Unavailable)));
    let next = Runtime::start().unwrap();
    assert!(!Arc::ptr_eq(&shared, &next.pool));
}
