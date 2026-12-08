#[cfg(debug_assertions)]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(debug_assertions)]
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// 开始记录一次原生WebIDL调用；参数为调用类别、操作名、回调名、receiver类型、参数类型和来源栈，返回调用序号；诊断关闭或release返回None，不保存参数原文。
#[cfg(debug_assertions)]
pub fn begin(kind: &str, operation: &str, callback: &str, receiver: &str, args: &str, source: &str) -> Option<u64> {
    if !crate::webidl_trace_enabled() || source.is_empty() { return None; }
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    tracing::info!(target: "moli_webidl_trace", event = "begin", seq = id, kind, operation, callback, receiver, args, source, "webidl trace");
    Some(id)
}

/// 结束一次原生WebIDL调用；id为begin返回的序号、status为结果分类，返回空；诊断关闭或release不输出日志。
#[cfg(debug_assertions)]
pub fn end(id: Option<u64>, status: &str) {
    if let Some(seq) = id { if status != "returned" { tracing::info!(target: "moli_webidl_trace", event = "result", seq, status, "webidl trace"); } }
}

/// 输出一条完整的页面WebIDL调用记录；仅当存在页面来源栈时写入，避免把Realm初始化和内部维护调用混入日志。
/// 参数：调用元数据、参数/返回值摘要与状态；返回值为空；错误不会影响原调用。
#[cfg(debug_assertions)]
pub fn call(kind: &str, operation: &str, callback: &str, receiver: &str, args: &str, source: &str, status: &str, result: &str) {
    if !crate::webidl_trace_enabled() || source.is_empty() { return; }
    let seq = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    tracing::info!(target: "moli_webidl_trace", event = "call", seq, kind, operation, callback, receiver, args, source, status, result, "webidl trace");
}

/// 发布构建的空实现；无日志和分配。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn call(_: &str, _: &str, _: &str, _: &str, _: &str, _: &str, _: &str, _: &str) {}

/// 发布构建的空实现；参数为诊断事件字段，返回None，无分配和日志。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn begin(_: &str, _: &str, _: &str, _: &str, _: &str, _: &str) -> Option<u64> { None }

/// 发布构建的空实现；参数为序号和状态，无返回值和日志。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn end(_: Option<u64>, _: &str) {}
