//! 仅dev诊断构建记录本DLL Rust请求字节，模块由debug_assertions门控制；不记录Node/V8 C++分配，不改变释放策略。

#[cfg(feature = "memory-diagnostics")]
mod tracked {
    use std::{alloc::{GlobalAlloc, Layout, System}, sync::atomic::{AtomicU64, Ordering::Relaxed}};

    static LIVE: AtomicU64 = AtomicU64::new(0);
    static PEAK: AtomicU64 = AtomicU64::new(0);
    static ALLOCATED: AtomicU64 = AtomicU64::new(0);
    static FREED: AtomicU64 = AtomicU64::new(0);
    struct TrackedSystem;

    /// 参数bytes为新增请求量；无返回及分配，更新诊断原子计数；只统计System成功分配。
    fn add(bytes: usize) {
        let live = LIVE.fetch_add(bytes as u64, Relaxed) + bytes as u64;
        PEAK.fetch_max(live, Relaxed);
        ALLOCATED.fetch_add(bytes as u64, Relaxed);
    }

    /// 参数bytes为释放请求量；无返回及分配，不能传未经本allocator分配的布局。
    fn remove(bytes: usize) { LIVE.fetch_sub(bytes as u64, Relaxed); FREED.fetch_add(bytes as u64, Relaxed); }

    /// 所有操作保持System的地址/布局合同；诊断原子计数不扫描指针或持有额外分配。
    unsafe impl GlobalAlloc for TrackedSystem {
        /// 参数layout为标准有效布局；返回System地址或null，失败不计数。
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let pointer = unsafe { System.alloc(layout) };
            if !pointer.is_null() { add(layout.size()); }
            pointer
        }
        /// 参数layout为标准有效布局；返回清零地址或null，失败不计数。
        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            let pointer = unsafe { System.alloc_zeroed(layout) };
            if !pointer.is_null() { add(layout.size()); }
            pointer
        }
        /// 参数pointer/layout必须为本allocator有效分配；返回空，委托System后扣除请求字节。
        unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
            unsafe { System.dealloc(pointer, layout); }
            remove(layout.size());
        }
        /// 参数为有效旧分配与新size；返回System结果，失败保留旧计数，不把临时复制峰值当RSS。
        unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
            let result = unsafe { System.realloc(pointer, layout, size) };
            if !result.is_null() { if size >= layout.size() { add(size - layout.size()); } else { remove(layout.size() - size); } }
            result
        }
    }

    #[global_allocator]
    static ALLOCATOR: TrackedSystem = TrackedSystem;

    /// 无参数；返回Rust请求量快照，非原子一致事务，不含C++/Node/allocator元数据或已free缓存。
    pub(super) fn snapshot() -> serde_json::Value {
        serde_json::json!({"tracking":true,"requestedLiveBytes":LIVE.load(Relaxed),"requestedPeakBytes":PEAK.load(Relaxed),"allocatedBytes":ALLOCATED.load(Relaxed),"freedBytes":FREED.load(Relaxed)})
    }
}

/// 无参数；返回诊断启用状态与可用计数；普通构建不插入每次分配的原子开销，不以0伪装已测。
pub(crate) fn snapshot() -> serde_json::Value {
    #[cfg(feature = "memory-diagnostics")]
    { tracked::snapshot() }
    #[cfg(not(feature = "memory-diagnostics"))]
    { serde_json::json!({"tracking":false}) }
}
