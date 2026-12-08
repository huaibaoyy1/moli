#[cfg(debug_assertions)]
use std::cell::RefCell;

#[cfg(debug_assertions)]
use crate::promise_hook_trace_enabled;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PromiseHookStats {
    pub init_count: u64,
    pub resolve_count: u64,
    pub reaction_before_count: u64,
    pub reaction_after_count: u64,
}

#[cfg(debug_assertions)]
thread_local! {
    static PROMISE_HOOK_STATS: RefCell<PromiseHookStats> =
        const { RefCell::new(PromiseHookStats {
            init_count: 0,
            resolve_count: 0,
            reaction_before_count: 0,
            reaction_after_count: 0,
        }) };
}

/// 无参数；更新或提取开发Promise统计；无错误，发布不编译此统计实现。
#[cfg(debug_assertions)]
pub fn record_promise_hook_init() {
    record_promise_hook(|stats| stats.init_count += 1);
}

/// 无参数；更新或提取开发Promise统计；无错误，发布不编译此统计实现。
#[cfg(debug_assertions)]
pub fn record_promise_hook_resolve() {
    record_promise_hook(|stats| stats.resolve_count += 1);
}

/// 无参数；更新或提取开发Promise统计；无错误，发布不编译此统计实现。
#[cfg(debug_assertions)]
pub fn record_promise_reaction_before() {
    record_promise_hook(|stats| stats.reaction_before_count += 1);
}

/// 无参数；更新或提取开发Promise统计；无错误，发布不编译此统计实现。
#[cfg(debug_assertions)]
pub fn record_promise_reaction_after() {
    record_promise_hook(|stats| stats.reaction_after_count += 1);
}

/// 无参数；更新或提取开发Promise统计；无错误，发布不编译此统计实现。
#[cfg(debug_assertions)]
pub fn take_promise_hook_stats() -> PromiseHookStats {
    if !promise_hook_trace_enabled() {
        return PromiseHookStats::default();
    }
    PROMISE_HOOK_STATS.with_borrow_mut(std::mem::take)
}

/// 参数为仅开发执行的统计闭包；无返回值或错误，调用方必须位于开发编译边界内。
#[cfg(debug_assertions)]
fn record_promise_hook(record: impl FnOnce(&mut PromiseHookStats)) {
    if !promise_hook_trace_enabled() {
        return;
    }
    PROMISE_HOOK_STATS.with_borrow_mut(record);
}

/// 无参数；无返回值或错误，发布不保留Promise诊断回调或线程统计。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn record_promise_hook_init() {}

/// 无参数；无返回值或错误，发布不保留Promise诊断回调或线程统计。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn record_promise_hook_resolve() {}

/// 无参数；无返回值或错误，发布不保留Promise诊断回调或线程统计。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn record_promise_reaction_before() {}

/// 无参数；无返回值或错误，发布不保留Promise诊断回调或线程统计。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn record_promise_reaction_after() {}

/// 无参数；返回全零统计；无错误，发布不存在对应TLS存储。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn take_promise_hook_stats() -> PromiseHookStats { PromiseHookStats::default() }
