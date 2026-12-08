use super::*;

/// 构造可复核的旧格式脚本；width/end 为提取变量，返回文本，无副作用或错误。
fn source(width: &str, end: i64) -> String {
    format!(r#"(function(){{}}).apply(null, [9, {end}, 255, "{width}", 2, 1, "prefix", 1.5, "{}"]);"#, moli_crypto::sha256_hex(b"prefix103"))
}

/// 验证完整正则和所有查表分支；无参数，提取值不符则断言失败，不执行脚本。
#[test]
fn extraction_uses_captures_and_range_floor() {
    for (width, floor) in [("000", 32768), ("0000", 65536), ("00000", 1048576), ("000000", 16777216)] {
        let params = parse_source(&source(width, 10)).unwrap().unwrap();
        assert_eq!(params.start, 0);
        assert_eq!(params.end, floor);
        assert_eq!(params.ends, 255);
        assert_eq!(params.first1, 2);
        assert_eq!(params.first2, 1);
        assert_eq!(params.temp, "prefix");
        assert_eq!(params.hex_width, width);
        assert_eq!(parse_source(&source(width, floor + 1)).unwrap().unwrap().end, floor + 1);
        assert_eq!(parse_source(&source(width, floor)).unwrap().unwrap().end, floor);
        assert_eq!(parse_source(&source(width, i64::MAX)).unwrap().unwrap().end, i64::MAX);
    }
    assert!(parse_source("postMessage('ordinary worker')").unwrap().is_none());
    assert!(parse_source(&" ".repeat(MAX_INPUT + 1)).unwrap().is_none());
    assert!(matches!(parse_source(&(" ".repeat(MAX_INPUT) + &source("000", 10))), Err(Error::TooLarge)));
    assert!(matches!(parse_source(&(" ".repeat(MAX_INPUT) + &source("missing", 10))), Err(Error::TooLarge)));
    for width in ["", "0", "00", "0000000", "missing"] {
        assert!(matches!(parse_source(&source(width, 50000)), Err(Error::UnsupportedWidth { .. })));
    }
    assert!(parse_source(&source("000", 10).replace(", 2, 1,", ", 999, 1,")).is_err());
    assert!(parse_source(&source("000", 10).replace("1.5", "1")).unwrap().is_some());
}

/// 验证脚本较大END参与max；无参数，40000超过查表最低值时仍须命中，漏扫则失败。
#[test]
fn script_end_extends_lookup_floor() {
    let mut params = parse_source(&source("000", 50000)).unwrap().unwrap();
    params.target = moli_crypto::sha256_hex(b"prefix9d40");
    let runtime = Arc::new(crate::Pool::default());
    let registry = Registry::default();
    let task = registry.submit_to(runtime.clone(), params).unwrap().unwrap();
    let executor = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let result = executor.block_on(task.result()).unwrap();
    assert!(result.found);
    assert_eq!(result.z, Some(40000));
    assert_eq!(result.candidate.as_deref(), Some("prefix9d40"));
    runtime.closed.store(true, Ordering::Release);
    runtime.search.shutdown();
}

/// 验证并发首次提交、大小写一致性和终态去重；无参数，只允许一个接收者，线程与池在测试结束收尾。
#[test]
fn concurrent_target_is_submitted_once_and_retained_after_completion() {
    let runtime = Arc::new(crate::Pool::default());
    let registry = Arc::new(Registry::default());
    let params = parse_source(&source("000", 10)).unwrap().unwrap();
    let tasks = std::thread::scope(|scope| {
        let workers = (0..8).map(|_| scope.spawn(|| registry.submit_to(runtime.clone(), params.clone()).unwrap())).collect::<Vec<_>>();
        workers.into_iter().filter_map(|worker| worker.join().unwrap()).collect::<Vec<_>>()
    });
    assert_eq!(tasks.len(), 1);
    let executor = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let result = executor.block_on(tasks.into_iter().next().unwrap().result()).unwrap();
    assert_eq!(result.candidate.as_deref(), Some("prefix103"));
    let mut same = params.clone();
    same.target.make_ascii_uppercase();
    assert!(registry.submit_to(runtime.clone(), same).unwrap().is_none());
    let next_document = Registry::default();
    assert!(next_document.submit_to(runtime.clone(), params).unwrap().is_some());
    runtime.closed.store(true, Ordering::Release);
    runtime.search.shutdown();
}

/// 验证不同目标独立与接收者释放取消；无参数，重复取消不会重开任务，池显式关闭。
#[test]
fn distinct_targets_and_cancelled_owner_keep_their_identity() {
    let runtime = Arc::new(crate::Pool::default());
    let registry = Registry::default();
    let mut params = parse_source(&source("000", 10)).unwrap().unwrap();
    params.first1 = 15;
    params.end = i64::MAX;
    params.target = moli_crypto::sha256_hex(b"unmatched one");
    let first = registry.submit_to(runtime.clone(), params.clone()).unwrap().unwrap();
    let cancelled = Arc::clone(&first.cancel);
    drop(first);
    assert!(cancelled.load(Ordering::Acquire));
    assert!(registry.submit_to(runtime.clone(), params.clone()).unwrap().is_none());
    params.target = moli_crypto::sha256_hex(b"unmatched two");
    assert!(registry.submit_to(runtime.clone(), params).unwrap().is_some());
    runtime.closed.store(true, Ordering::Release);
    runtime.search.shutdown();
}
