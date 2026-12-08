//! 独立候选的闭区间搜索；参数构造沿用 Huaibao/lib.rs，池生命周期属于进程 Runtime。

use std::{ops::RangeInclusive, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, thread::{self, JoinHandle}};

use rayon::prelude::*;

use crate::{Error, MAX_INPUT};

/// 候选搜索参数；start 默认 0，start/end 均包含在搜索范围内，first1 为低位十六进制宽度。
/// first2 为高位偏移，ends 为低位掩码，hex_width 为补零模板，temp 为固定 UTF-8 前缀，target 为 64 位十六进制 SHA-256。
#[derive(Clone, Debug, Default)]
pub struct SearchParams {
    pub hex_width: String,
    pub first1: i64,
    pub first2: i64,
    pub ends: i64,
    pub temp: String,
    pub target: String,
    pub start: i64,
    pub end: i64,
}

/// 一次搜索的汇总；命中时 candidate/z 有值，未命中时均为空，计数包含所有已执行子区间。
/// 并行搜索返回最先公布的命中，多个候选均命中时不保证 z 最小。
#[derive(Debug, PartialEq, Eq)]
pub struct SearchResult {
    pub found: bool,
    pub candidate: Option<String>,
    pub z: Option<i64>,
    pub candidates_searched: u64,
    pub duration_ns: u64,
}

/// 提交一次阻塞式底层搜索；params 遵循旧候选规则，cancel 为调用方取消标志，返回汇总或校验/取消/池错误。
/// 须先持有 Runtime，且在计算或 blocking 线程调用；函数等所有子区间观察到停止后返回，不访问 Page/V8。
///
/// ```
/// use std::sync::atomic::AtomicBool;
/// use moli_file_checksum::{Runtime, SearchParams, search};
///
/// let runtime = Runtime::start().unwrap();
/// let params = SearchParams {
///     hex_width: "00".into(), first1: 2, first2: 1, ends: 255,
///     temp: "prefix".into(), end: 4095,
///     target: "e0e96a677838b57f1fefef2b15ad413ac9e368c6848f38548aa428e27837eaf9".into(),
///     ..Default::default()
/// };
/// let result = search(params, &AtomicBool::new(false)).unwrap();
/// assert_eq!(result.z, Some(3));
/// assert_eq!(result.candidate.as_deref(), Some("prefix103"));
/// drop(runtime);
/// ```
pub fn search(params: SearchParams, cancel: &AtomicBool) -> Result<SearchResult, Error> {
    let prepared = prepare(&params)?;
    let runtime = crate::pool()?;
    runtime.search.run(&params, &prepared, cancel, &runtime.closed)
}

pub(crate) struct Prepared {
    candidate: crate::kernel::Candidate,
    target_state: [u32; 8],
    pub(crate) target: [u8; 32],
}

/// 校验 params 并预解码摘要；返回固定计算状态或参数错误，所有校验在创建线程前完成。
pub(crate) fn prepare(params: &SearchParams) -> Result<Prepared, Error> {
    if params.start < 0 || params.end < params.start {
        return Err(Error::InvalidParams("invalid search range"));
    }
    if !(0..16).contains(&params.first1) || params.first2 < 0 || params.ends < 0 {
        return Err(Error::InvalidParams("invalid search integers"));
    }
    let shift = params.first1 as u32 * 4;
    if params.first2.checked_add(params.end >> shift).is_none() {
        return Err(Error::InvalidParams("search candidate overflow"));
    }
    if params.temp.len().saturating_add(params.hex_width.len()).saturating_add(params.target.len()) > MAX_INPUT {
        return Err(Error::TooLarge);
    }
    if params.temp.is_empty() || !params.hex_width.bytes().all(|byte| byte == b'0') {
        return Err(Error::InvalidParams("search requires a prefix and zero padding template"));
    }
    if params.target.len() != 64 || !params.target.is_ascii() {
        return Err(Error::InvalidParams("target must be a 64 digit hexadecimal SHA-256"));
    }
    let mut target = [0; 32];
    for (index, byte) in target.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&params.target[index * 2..index * 2 + 2], 16)
            .map_err(|_| Error::InvalidParams("target must be a 64 digit hexadecimal SHA-256"))?;
    }
    Ok(Prepared { candidate: crate::kernel::Candidate::new(params), target_state: crate::kernel::digest_to_state(&target), target })
}

struct Workers {
    pool: Arc<rayon::ThreadPool>,
    threads: Vec<JoinHandle<()>>,
}

#[derive(Default)]
pub(crate) struct Pool {
    workers: Mutex<Option<Workers>>,
}

impl Pool {
    /// 取得复用池；closed 表示所属 Runtime 正在关闭，返回共享池或关闭/线程创建错误。
    pub(crate) fn start(&self, closed: &AtomicBool) -> Result<Arc<rayon::ThreadPool>, Error> {
        let mut workers = self.workers.lock().unwrap();
        if closed.load(Ordering::Acquire) { return Err(Error::Closed); }
        if workers.is_none() {
            let threads = Arc::new(Mutex::new(Vec::new()));
            let handles = Arc::clone(&threads);
            let count = thread::available_parallelism().map_or(1, |count| count.get().min(8));
            let pool = rayon::ThreadPoolBuilder::new().num_threads(count)
                .thread_name(|index| format!("moli-range-search-{index}"))
                .spawn_handler(move |worker| {
                    let handle = thread::Builder::new().name(worker.name().unwrap().to_owned()).spawn(move || worker.run())?;
                    handles.lock().unwrap().push(handle);
                    Ok(())
                }).build();
            let threads = std::mem::take(&mut *threads.lock().unwrap());
            match pool {
                Ok(pool) => *workers = Some(Workers { pool: Arc::new(pool), threads }),
                Err(error) => {
                    for thread in threads { let _ = thread.join(); }
                    return Err(Error::Spawn(std::io::Error::other(error.to_string())));
                }
            }
        }
        Ok(Arc::clone(&workers.as_ref().unwrap().pool))
    }

    /// 并行搜索 params；prepared 已校验，cancel/closed 独立于命中标志，返回结果或取消错误。
    pub(crate) fn run(&self, params: &SearchParams, prepared: &Prepared, cancel: &AtomicBool, closed: &AtomicBool) -> Result<SearchResult, Error> {
        let started = std::time::Instant::now();
        if cancel.load(Ordering::Acquire) || closed.load(Ordering::Acquire) { return Err(Error::Closed); }
        let pool = self.start(closed)?;
        let chunks = split_chunks(params.start, params.end, pool.current_num_threads());
        let found = AtomicBool::new(false);
        let (hit, candidates_searched) = pool.install(|| {
            chunks.into_par_iter().map(|chunk| search_chunk(params, prepared, chunk, &found, cancel, closed))
                .reduce(|| (None, 0), |(left, a), (right, b)| (left.or(right), a + b))
        });
        if cancel.load(Ordering::Acquire) || closed.load(Ordering::Acquire) { return Err(Error::Closed); }
        let (candidate, z) = match hit { Some((z, candidate)) => (Some(candidate), Some(z)), None => (None, None) };
        Ok(SearchResult { found: candidate.is_some(), candidate, z, candidates_searched, duration_ns: started.elapsed().as_nanos().min(u64::MAX as u128) as u64 })
    }

    /// 所属 Runtime 已先设置 closed；释放池所有权并等待真实线程退出，无参数和返回值，不能从池线程调用。
    pub(crate) fn shutdown(&self) {
        let workers = self.workers.lock().unwrap().take();
        if let Some(Workers { pool, threads }) = workers {
            drop(pool);
            for thread in threads { let _ = thread.join(); }
        }
    }
}

/// 将合法闭区间均分为每线程至多两个块；返回无重叠且覆盖完整的区间，使用 u64 防止 i64::MAX 端点溢出。
fn split_chunks(start: i64, end: i64, workers: usize) -> Vec<RangeInclusive<i64>> {
    let total = (end - start) as u64 + 1;
    let count = (workers as u64 * 2).min(total).max(1);
    let size = total / count;
    (0..count).map(|index| {
        let begin = start as u64 + index * size;
        let last = if index + 1 == count { end as u64 } else { begin + size - 1 };
        begin as i64..=last as i64
    }).collect()
}

/// 在 chunk 内复用候选缓冲并计算摘要；三个原子标志用于命中、调用取消及关闭，返回唯一命中和实际计数。
/// 每个候选前检查停止；只在命中时分配返回字符串，热循环不共享可变缓冲。
fn search_chunk(_params: &SearchParams, prepared: &Prepared, chunk: RangeInclusive<i64>, found: &AtomicBool, cancel: &AtomicBool, closed: &AtomicBool) -> (Option<(i64, String)>, u64) {
    let mut candidate = prepared.candidate.buffer();
    let mut searched = 0;
    for z in chunk {
        if found.load(Ordering::Acquire) || cancel.load(Ordering::Acquire) || closed.load(Ordering::Acquire) { break; }
        prepared.candidate.write(z, &mut candidate);
        searched += 1;
        if crate::kernel::hash_candidate(&candidate) == prepared.target_state {
            if found.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_ok() { return (Some((z, String::from_utf8(candidate).unwrap_or_default())), searched); }
            break;
        }
    }
    (None, searched)
}

#[cfg(test)]
mod tests;
