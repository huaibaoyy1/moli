use super::*;

/// 对照独立标准摘要验证旧版状态字路径；无参数，覆盖完整padding边界，状态或字节序错误时断言失败。
#[test]
fn legacy_compression_matches_standard_digest() {
    for length in [0, 1, 55, 56, 63, 64, 119, 120, 255] {
        let input=vec![b'a';length];
        let expected=moli_crypto::sha256_digest(&input);
        assert_eq!(crate::kernel::hash_candidate(&input),crate::kernel::digest_to_state(&expected),"length={length}");
    }
}

/// 验证用户给出的完整任务参数；无输入，固定从0到262144，命中及标准SHA不一致则失败，不使用页面或JS计算。
#[test]
fn provided_worker_example_uses_complete_interval() {
    let params=SearchParams { start:0,end:262144,hex_width:"0000".into(),first1:4,first2:4,ends:65535,temp:"6113191762e37789a4365e7354262deb6a9cb53232c843677f581ac6cb1".into(),target:"8eeedc36dc5e97d756e4d062c4746a667a68350137ddb7ea9338922d3a3b2a5d".into() };
    let result=run(&params).unwrap();
    assert!(result.found);
    assert!(result.z.is_some_and(|z|(0..=params.end).contains(&z)));
    assert_eq!(moli_crypto::sha256_hex(result.candidate.unwrap().as_bytes()),params.target);
}

/// 构造旧版测试合同；无外部输入，返回默认从 0 开始的参数，目标为 prefix103，无副作用。
fn params() -> SearchParams {
    SearchParams { hex_width: "00".into(), first1: 2, first2: 1, ends: 255, temp: "prefix".into(), target: moli_crypto::sha256_hex(b"prefix103"), end: 4095, ..Default::default() }
}

/// 为测试同步执行并回收独立池；params 为合法或待拒绝输入，返回原始结果，无进程全局状态。
fn run(params: &SearchParams) -> Result<SearchResult, Error> {
    let prepared = prepare(params)?;
    let pool = Pool::default();
    let closed = AtomicBool::new(false);
    let result = pool.run(params, &prepared, &AtomicBool::new(false), &closed);
    closed.store(true, Ordering::Release);
    pool.shutdown();
    result
}

/// 独立格式化参考候选；params/z 来自测试，返回旧拼接规则字符串，无错误及外部副作用。
fn reference(params: &SearchParams, z: i64) -> String {
    let high = params.first2 + (z >> (params.first1 * 4));
    let low = format!("{:x}", z & params.ends);
    let zeros = (params.first1 as usize).saturating_sub(low.len()).min(params.hex_width.len());
    format!("{}{:x}{}{}", params.temp, high, &params.hex_width[params.hex_width.len() - zeros..], low)
}

/// 验证默认起点和旧版确定性样例；无参数，断言失配时失败，不使用 Page 或网络。
#[test]
fn legacy_candidate_and_default_start() {
    let params = params();
    assert_eq!(params.start, 0);
    let result = run(&params).unwrap();
    assert!(result.found);
    assert_eq!(result.z, Some(3));
    assert_eq!(result.candidate.as_deref(), Some("prefix103"));
    assert!((1..=4096).contains(&result.candidates_searched));
}

/// 验证大量重复命中只公布一个结果并停止其余块；无参数，搜索计数超出同时在算的线程数则失败。
#[test]
fn first_hit_stops_remaining_chunks() {
    let mut params = params();
    params.first1 = 15;
    params.ends = 0;
    params.end = (1_i64 << 60) - 1;
    let expected = reference(&params, 0);
    params.target = moli_crypto::sha256_hex(expected.as_bytes());
    let result = run(&params).unwrap();
    let workers = thread::available_parallelism().map_or(1, |count| count.get().min(8));
    assert!(result.found);
    assert_eq!(result.candidate.as_deref(), Some(expected.as_str()));
    assert!((1..=workers as u64).contains(&result.candidates_searched));
    assert!((0..=params.end).contains(&result.z.unwrap()));
}

/// 验证单点、偏移与最大整数端点的完整分块；无参数，遗漏或重叠使断言失败，无线程。
#[test]
fn chunks_cover_closed_range_without_overflow() {
    for (start, end) in [(0, 0), (0, 2), (7, 259), (0, i64::MAX), (i64::MAX - 3, i64::MAX)] {
        for workers in [1, 2, 8] {
            let chunks = split_chunks(start, end, workers);
            assert_eq!(*chunks.first().unwrap().start(), start);
            assert_eq!(*chunks.last().unwrap().end(), end);
            assert!(chunks.iter().all(|chunk| chunk.start() <= chunk.end()));
            assert!(chunks.windows(2).all(|pair| *pair[0].end() + 1 == *pair[1].start()));
            assert_eq!(chunks.iter().map(|chunk| (*chunk.end() - *chunk.start()) as u64 + 1).sum::<u64>(), (end - start) as u64 + 1);
        }
    }
}

/// 验证 SHA-256 padding 边界、非 ASCII 前缀和最大候选；无参数，参考计算失配则失败，独立池均回收。
#[test]
fn candidates_match_reference_at_boundaries() {
    for length in [1, 52, 53, 60, 61, 116, 117] {
        let mut params = params();
        params.temp = "a".repeat(length);
        params.start = 4095;
        params.end = 4095;
        let expected = reference(&params, params.end);
        params.target = moli_crypto::sha256_hex(expected.as_bytes()).to_uppercase();
        let result = run(&params).unwrap();
        assert_eq!(result.candidate.as_deref(), Some(expected.as_str()));
        assert_eq!(result.candidates_searched, 1);
    }
    let mut params = params();
    params.temp = "前缀🙂".into();
    params.first1 = 15;
    params.ends = i64::MAX;
    params.start = i64::MAX;
    params.end = i64::MAX;
    let expected = reference(&params, params.end);
    params.target = moli_crypto::sha256_hex(expected.as_bytes());
    assert_eq!(run(&params).unwrap().candidate.as_deref(), Some(expected.as_str()));
}

/// 验证无命中完整计数和结束端点；无参数，漏算则失败，无进程全局状态。
#[test]
fn no_match_counts_all_candidates_and_end_is_inclusive() {
    let mut params = params();
    params.start = 11;
    params.end = 113;
    params.target = moli_crypto::sha256_hex(b"outside this search");
    let result = run(&params).unwrap();
    assert!(!result.found);
    assert_eq!(result.candidate, None);
    assert_eq!(result.z, None);
    assert_eq!(result.candidates_searched, 103);
    params.target = moli_crypto::sha256_hex(reference(&params, params.end).as_bytes());
    assert_eq!(run(&params).unwrap().z, Some(params.end));
}

/// 验证参数拒收和预取消均不创建线程；无参数，错误类型不符则失败，覆盖整数和摘要边界。
#[test]
fn invalid_and_cancelled_inputs_do_not_start_pool() {
    let mut invalid = Vec::new();
    invalid.push(SearchParams { start: -1, ..params() });
    invalid.push(SearchParams { end: -1, ..params() });
    invalid.push(SearchParams { first1: 16, ..params() });
    invalid.push(SearchParams { first1: -1, ..params() });
    invalid.push(SearchParams { first2: -1, ..params() });
    invalid.push(SearchParams { ends: -1, ..params() });
    invalid.push(SearchParams { first1: 0, first2: i64::MAX, ..params() });
    invalid.push(SearchParams { temp: String::new(), ..params() });
    invalid.push(SearchParams { hex_width: "0🙂".into(), ..params() });
    invalid.push(SearchParams { target: "g".repeat(64), ..params() });
    invalid.push(SearchParams { target: "🙂".repeat(16), ..params() });
    invalid.push(SearchParams { target: "00".into(), ..params() });
    for params in invalid { assert!(matches!(prepare(&params), Err(Error::InvalidParams(_)))); }
    assert!(matches!(prepare(&SearchParams { temp: "x".repeat(MAX_INPUT), ..params() }), Err(Error::TooLarge)));
    let pool = Pool::default();
    let params = params();
    assert!(matches!(pool.run(&params, &prepare(&params).unwrap(), &AtomicBool::new(true), &AtomicBool::new(false)), Err(Error::Closed)));
    assert!(pool.workers.lock().unwrap().is_none());
}

/// 验证真实池线程复用和单任务可分布到多线程；无参数，Barrier 检查失败则失败，关闭时回收所有线程。
#[test]
fn pool_reuses_threads_and_runs_chunks_in_parallel() {
    let pool = Pool::default();
    let closed = AtomicBool::new(false);
    let first = pool.start(&closed).unwrap();
    let second = pool.start(&closed).unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    let count = first.current_num_threads();
    let gate = std::sync::Barrier::new(count);
    let ids = first.install(|| (0..count).into_par_iter().map(|_| {
        gate.wait();
        thread::current().id()
    }).collect::<Vec<_>>());
    let unique = ids.into_iter().collect::<std::collections::HashSet<_>>();
    assert_eq!(unique.len(), count);
    let handles = pool.workers.lock().unwrap().as_ref().unwrap().threads.iter().map(|handle| handle.thread().id()).collect::<Vec<_>>();
    assert!(handles.iter().all(|id| unique.contains(id)));
    drop(first);
    drop(second);
    closed.store(true, Ordering::Release);
    pool.shutdown();
    assert!(matches!(pool.start(&closed), Err(Error::Closed)));
    assert!(pool.workers.lock().unwrap().is_none());
}

/// 验证并发任务的命中标志互相隔离；无参数，任一搜索被其他任务截断则失败，独立池统一收尾。
#[test]
fn concurrent_searches_have_independent_stop_flags() {
    let pool = Pool::default();
    let closed = AtomicBool::new(false);
    thread::scope(|scope| {
        let a = scope.spawn(|| {
            let params = params();
            pool.run(&params, &prepare(&params).unwrap(), &AtomicBool::new(false), &closed).unwrap()
        });
        let b = scope.spawn(|| {
            let mut params = params();
            params.target = moli_crypto::sha256_hex(b"outside this search");
            pool.run(&params, &prepare(&params).unwrap(), &AtomicBool::new(false), &closed).unwrap()
        });
        assert_eq!(a.join().unwrap().z, Some(3));
        assert_eq!(b.join().unwrap().candidates_searched, 4096);
    });
    closed.store(true, Ordering::Release);
    pool.shutdown();
}

/// 等到计算者取得池所有权；pool/lease 来自同一测试池，超时断言失败，避免依赖固定 sleep。
fn wait_active(lease: &Arc<rayon::ThreadPool>) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while Arc::strong_count(lease) < 3 {
        assert!(std::time::Instant::now() < deadline, "search did not acquire pool");
        thread::yield_now();
    }
}

/// 验证活动搜索的取消及运行时关闭，含单线程池调度；无参数，退出超时或结果错误则失败。
#[test]
fn active_search_observes_cancel_and_shutdown() {
    for shutdown in [false, true] {
        let pool = Pool::default();
        let closed = AtomicBool::new(false);
        let cancel = AtomicBool::new(false);
        let lease = pool.start(&closed).unwrap();
        let params = SearchParams { end: i64::MAX, first1: 15, target: moli_crypto::sha256_hex(b"outside this search"), ..params() };
        let prepared = prepare(&params).unwrap();
        thread::scope(|scope| {
            let search = scope.spawn(|| pool.run(&params, &prepared, &cancel, &closed));
            wait_active(&lease);
            if shutdown { closed.store(true, Ordering::Release); } else { cancel.store(true, Ordering::Release); }
            drop(lease);
            pool.shutdown();
            assert!(matches!(search.join().unwrap(), Err(Error::Closed)));
        });
    }
}
