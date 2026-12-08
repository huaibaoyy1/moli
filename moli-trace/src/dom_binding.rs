use std::time::Duration;
#[cfg(debug_assertions)]
use std::{cell::RefCell, collections::BTreeMap};

#[cfg(debug_assertions)]
use crate::dom_binding_timing_enabled;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DomBindingOperationStats {
    pub op: &'static str,
    pub count: u64,
    pub total_us: u128,
    pub max_us: u128,
}

#[cfg(debug_assertions)]
thread_local! {
    static DOM_BINDING_OPERATION_STATS: RefCell<BTreeMap<&'static str, DomBindingOperationStats>> =
        const { RefCell::new(BTreeMap::new()) };
}

/// 累计开发绑定耗时；op为稳定操作名、elapsed为耗时；无返回值或错误，release不建立TLS或保留统计。
#[cfg(debug_assertions)]
pub fn record_dom_binding_operation(op: &'static str, elapsed: Duration) {
    if !dom_binding_timing_enabled() {
        return;
    }
    let elapsed_us = elapsed.as_micros();
    DOM_BINDING_OPERATION_STATS.with_borrow_mut(|stats| {
        let entry = stats.entry(op).or_insert_with(|| DomBindingOperationStats {
            op,
            ..DomBindingOperationStats::default()
        });
        entry.count += 1;
        entry.total_us += elapsed_us;
        entry.max_us = entry.max_us.max(elapsed_us);
    });
}

/// 无参数；取走开发线程统计并重置，返回快照；无错误，release返回空且不分配统计表。
#[cfg(debug_assertions)]
pub fn take_dom_binding_operation_stats() -> Vec<DomBindingOperationStats> {
    if !dom_binding_timing_enabled() {
        return Vec::new();
    }
    DOM_BINDING_OPERATION_STATS.with_borrow_mut(|stats| {
        std::mem::take(stats)
            .into_values()
            .filter(|stat| stat.count > 0)
            .collect()
    })
}

/// 保留跨crate可消除的调用边界；参数为操作名和耗时；无返回值或错误，发布不记录统计。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn record_dom_binding_operation(_: &'static str, _: Duration) {}

/// 无参数；返回不分配堆存储的空统计；无错误，发布不编译开发TLS。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn take_dom_binding_operation_stats() -> Vec<DomBindingOperationStats> { Vec::new() }
