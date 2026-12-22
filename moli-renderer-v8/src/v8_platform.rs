//! Custom V8 platform that routes foreground tasks to their isolate owner,
//! replacing the need for manual `pump_message_loop()` calls.
//!
//! When V8 background threads complete async work (e.g. WebAssembly
//! compilation), they post foreground continuation tasks through the platform.
//! With V8's `DefaultPlatform` these tasks sit in an internal queue and require
//! explicit pumping. For a Page isolate, this platform transfers each concrete
//! task into the stable Page-owned source so the owner scheduler can arbitrate
//! and execute exactly one task per turn. Worker isolates retain their own
//! thread-local wake-and-drain loop.

use crate::page_task_queue::RendererPageV8ForegroundTaskSender;
pub(crate) use moli_v8_platform::V8PlatformIsolateRegistration;
mod page_routes;
pub(crate) use page_routes::{RendererIsolateForegroundTaskRouter, RendererIsolatePageMembership};

/// 为开发构建的 4 MiB V8 栈预算预留 Rust 调用帧与异常处理空间。
pub(crate) const V8_OWNER_NATIVE_STACK_BYTES: usize = 8 * 1024 * 1024;

/// Isolate-scoped dispatch target installed in the V8 platform registration.
///
/// V8 posts foreground tasks when background work completes, including async
/// WebAssembly compilation. Page registrations transfer the concrete task to
/// the stable Page source. Worker registrations signal their thread-local loop,
/// which then drains the platform task. Neither path relies on a polling
/// timeout.
///
/// This wake is isolate-scoped. Chromium's Gin platform also exposes foreground
/// task runners from `V8Platform::GetForegroundTaskRunner(v8::Isolate*)`; Blink
/// inspector context groups are attached at DevTools/session/current-context
/// boundaries, not to foreground task callbacks themselves.
#[derive(Clone, Debug)]
pub(crate) struct V8ForegroundTaskWake {
    kind: V8ForegroundTaskWakeKind,
}

#[derive(Clone, Debug)]
enum V8ForegroundTaskWakeKind {
    Page(RendererIsolateForegroundTaskRouter),
    Worker(tokio::sync::mpsc::UnboundedSender<()>),
}

impl V8ForegroundTaskWake {
    pub(crate) fn page_router(&self) -> Option<RendererIsolateForegroundTaskRouter> {
        match &self.kind {
            V8ForegroundTaskWakeKind::Page(router) => Some(router.clone()),
            V8ForegroundTaskWakeKind::Worker(_) => None,
        }
    }

    pub(crate) fn page(sender: RendererPageV8ForegroundTaskSender) -> anyhow::Result<Self> {
        Ok(Self {
            kind: V8ForegroundTaskWakeKind::Page(RendererIsolateForegroundTaskRouter::new(sender)?),
        })
    }

    pub(crate) fn worker(tx: tokio::sync::mpsc::UnboundedSender<()>) -> Self {
        Self {
            kind: V8ForegroundTaskWakeKind::Worker(tx),
        }
    }

    pub(crate) fn into_platform_wake(self) -> moli_v8_platform::V8ForegroundTaskWake {
        match self.kind {
            V8ForegroundTaskWakeKind::Page(router) => {
                moli_v8_platform::V8ForegroundTaskWake::queued(move |task| {
                    router.dispatch(task);
                })
            }
            V8ForegroundTaskWakeKind::Worker(tx) => {
                moli_v8_platform::V8ForegroundTaskWake::new(move || {
                    let _ = tx.send(());
                })
            }
        }
    }
}

/// 渲染进程启动 V8 时使用的标志。
///
/// # 返回
/// 完整标志串。`import source`／`import.source()` 语法 Chrome 154 未开启，只在单元测试中打开以覆盖模块图里仍保留的实现。
pub(crate) fn initialization_flags() -> &'static str {
    // 渲染与 Worker owner 均预留 8 MiB 原生栈，调试构建放宽预算，避免 V8 超出栈预算前触及系统保护页。
    macro_rules! flags { ($extra:literal) => { concat!($extra, "--harmony-import-attributes --js-joint-iteration --js-iterator-includes --js-iterator-join --enable-sharedarraybuffer-per-context") }; }
    match (cfg!(debug_assertions), cfg!(test)) {
        (true, true) => flags!("--stack-size=4096 --js-source-phase-imports "),
        (true, false) => flags!("--stack-size=4096 "),
        (false, true) => flags!("--js-source-phase-imports "),
        (false, false) => flags!(""),
    }
}

/// Create the shared V8 platform using our custom foreground task routing.
///
/// `thread_pool_size = 0` lets V8 choose the default worker count.
/// `idle_task_support = false` because we don't implement idle scheduling.
/// `unprotected = false` keeps V8's thread-isolated allocation protection
/// (Memory Protection Keys / pkeys) enabled. This is safe because our
/// production isolates are created on the render_runtime thread — V8 is
/// initialized exactly once and subsequent isolate creations on the same or
/// child threads do not violate pkey constraints on current Linux kernels
/// (pkeys are per-process, not per-thread-of-init).
pub(crate) fn create_platform() -> v8::SharedRef<v8::Platform> {
    moli_v8_platform::create_platform()
}
