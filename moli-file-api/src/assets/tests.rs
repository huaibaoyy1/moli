use super::*;
use std::sync::{Barrier, atomic::{AtomicUsize, Ordering}};

/// 无参数；验证同key并发只执行一次加载及共享同一结果，线程失败或结果不符触发断言，不读取文件。
#[test]
fn concurrent_loads_share_one_result() {
    let store = Arc::new(AssetStore::default());
    let starts = Arc::new(Barrier::new(16));
    let reads = Arc::new(AtomicUsize::new(0));
    let tasks: Vec<_> = (0..16).map(|_| {
        let (store, starts, reads) = (store.clone(), starts.clone(), reads.clone());
        std::thread::spawn(move || { starts.wait(); store.get(PathBuf::from("same"), "", || { reads.fetch_add(1, Ordering::SeqCst); Ok::<_, io::Error>(vec![1u8, 2, 3]) }).unwrap() })
    }).collect();
    let values: Vec<_> = tasks.into_iter().map(|task| task.join().unwrap()).collect();
    assert_eq!(reads.load(Ordering::SeqCst), 1);
    assert!(values.iter().all(|value| Arc::ptr_eq(value, &values[0])));
}

/// 无参数；验证失败可重试、变体及Rust类型不串数据；错误不符合预期触发断言，无I/O。
#[test]
fn failed_loads_retry_and_keys_stay_separate() {
    let store = AssetStore::default();
    let key = PathBuf::from("same");
    assert!(store.get::<u32, _>(key.clone(), "a", || Err("failed")).is_err());
    assert!(store.entries.lock().is_empty());
    assert_eq!(*store.get(key.clone(), "a", || Ok::<_, &str>(3u32)).unwrap(), 3);
    assert_eq!(*store.get(key.clone(), "a", || Ok::<_, &str>(9u32)).unwrap(), 3);
    assert_eq!(*store.get(key.clone(), "b", || Ok::<_, &str>(4u32)).unwrap(), 4);
    assert_eq!(*store.get(key, "a", || Ok::<_, &str>(5u64)).unwrap(), 5);
}

/// 无参数；验证旧解析失败只能退休对应原始字节，不误删后来成功的新缓存；异常触发断言，无文件I/O。
#[test]
fn stale_failure_does_not_remove_a_reloaded_file() {
    let store = AssetStore::default();
    let path = std::path::absolute("asset-retry-fixture").unwrap();
    let old: Arc<[u8]> = Arc::from([1u8]);
    let new: Arc<[u8]> = Arc::from([2u8]);
    store.get(path.clone(), "", || Ok::<_, ()>(FileBytes(old.clone()))).unwrap();
    store.forget_file(&path, &old).unwrap();
    store.get(path.clone(), "", || Ok::<_, ()>(FileBytes(new.clone()))).unwrap();
    store.forget_file(&path, &old).unwrap();
    let retained = store.get(path, "", || Err::<FileBytes, _>("must stay cached")).unwrap();
    assert!(Arc::ptr_eq(&retained.0, &new));
}

/// 无参数；验证刷新更换代际、旧快照仍可用且最终能释放；生命周期错误触发断言，不修改业务文件。
#[test]
fn refresh_preserves_old_references_without_retaining_history() {
    let old = current();
    let weak = Arc::downgrade(&old);
    let value = old.get(PathBuf::from("snapshot"), "", || Ok::<_, ()>(7u32)).unwrap();
    refresh();
    let new = current();
    assert!(!Arc::ptr_eq(&old, &new));
    assert_eq!(*value, 7);
    assert_eq!(*new.get(PathBuf::from("snapshot"), "", || Ok::<_, ()>(8u32)).unwrap(), 8);
    drop(old);
    assert!(weak.upgrade().is_none());
}
