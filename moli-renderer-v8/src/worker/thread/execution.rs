//! release Worker环境邮箱；不保留任何调试命令、暂停队列或Inspector实例。
use crate::worker::handle::WorkerMessage;
use moli_v8_platform::{ProcessEnvironmentNotifications, ProcessEnvironmentNotifier};
use parking_lot::Mutex;
use std::{
    ffi::c_void,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::sync::mpsc;

#[derive(Clone)]
pub(crate) struct WorkerInspectorTaskRunner {
    shared: Arc<EnvironmentOwner>,
}
struct EnvironmentOwner {
    notifications: ProcessEnvironmentNotifications,
    wake_tx: mpsc::UnboundedSender<WorkerMessage>,
    isolate_handle: Arc<Mutex<Option<v8::IsolateHandle>>>,
    ready: AtomicBool,
    closed: AtomicBool,
    owner_armed: AtomicBool,
    interrupt_armed: AtomicBool,
}

impl WorkerInspectorTaskRunner {
    /// 建立所属线程环境邮箱；参数为唤醒通道和Isolate句柄，返回控制器，无错误，不包含调试功能。
    pub(crate) fn new(
        wake_tx: mpsc::UnboundedSender<WorkerMessage>,
        isolate_handle: Arc<Mutex<Option<v8::IsolateHandle>>>,
    ) -> Self {
        Self {
            shared: Arc::new(EnvironmentOwner {
                notifications: Default::default(),
                wake_tx,
                isolate_handle,
                ready: AtomicBool::new(false),
                closed: AtomicBool::new(false),
                owner_armed: AtomicBool::new(false),
                interrupt_armed: AtomicBool::new(false),
            }),
        }
    }
    /// 返回进程环境通知入口；无参数，返回通知器，无错误，通知先发布再合并唤醒以避免每次变化分配消息。
    pub(crate) fn environment_notifier(&self) -> ProcessEnvironmentNotifier {
        let owner = self.clone();
        self.shared.notifications.notifier(move || owner.wake())
    }
    fn wake(&self) {
        if self.shared.closed.load(Ordering::Acquire) || !self.shared.notifications.has_pending() {
            return;
        }
        if !self.shared.owner_armed.swap(true, Ordering::AcqRel)
            && self
                .shared
                .wake_tx
                .send(WorkerMessage::RunEnvironmentNotification)
                .is_err()
        {
            self.dispose("Worker environment owner is unavailable");
            return;
        }
        self.request_interrupt_if_needed();
    }
    /// 取出所属线程通知；无参数，返回合并变更或空，无错误，先解除唤醒位以避免遗漏并发发布。
    pub(crate) fn claim_environment_for_owner(
        &self,
    ) -> Option<moli_v8_platform::ProcessEnvironmentInvalidation> {
        self.shared.owner_armed.store(false, Ordering::Release);
        self.shared.notifications.take()
    }
    /// 允许环境中断；无参数及返回值，无错误，须在Realm初始化完成后调用。
    pub(crate) fn activate_isolate(&self) {
        self.shared.ready.store(true, Ordering::Release);
        self.request_interrupt_if_needed();
    }
    /// 请求环境中断；无参数及返回值，无错误，只在有待处理通知时持有一个中断引用。
    pub(crate) fn request_interrupt_if_needed(&self) {
        if self.shared.closed.load(Ordering::Acquire)
            || !self.shared.ready.load(Ordering::Acquire)
            || !self.shared.notifications.has_pending()
            || self.shared.interrupt_armed.swap(true, Ordering::AcqRel)
        {
            return;
        }
        let target = Arc::into_raw(self.shared.clone());
        let accepted = self
            .shared
            .isolate_handle
            .lock()
            .as_ref()
            .is_some_and(|handle| {
                handle.request_interrupt(invalidate_environment, target.cast_mut().cast::<c_void>())
            });
        if !accepted {
            // SAFETY: V8拒绝后不会消费该引用，由请求方立即释放。
            unsafe {
                drop(Arc::from_raw(target));
            }
            self.shared.interrupt_armed.store(false, Ordering::Release);
        }
    }
    /// 停止环境通知；参数为诊断原因，无返回值，无错误，重复调用安全，不能中断正常的资源清理。
    pub(crate) fn dispose(&self, _message: &str) {
        self.shared.closed.store(true, Ordering::Release);
        self.shared.notifications.close();
    }
}

unsafe extern "C" fn invalidate_environment(
    mut isolate: v8::UnsafeRawIsolatePtr,
    data: *mut c_void,
) {
    // SAFETY: 每个V8接受的回调只消费请求时转移的一个Arc，回调仅在所属线程执行。
    let owner = unsafe { Arc::from_raw(data.cast::<EnvironmentOwner>()) };
    owner.interrupt_armed.store(false, Ordering::Release);
    if let Some(invalidation) = owner.notifications.take() {
        let isolate = unsafe { v8::Isolate::ref_from_raw_isolate_ptr_mut(&mut isolate) };
        invalidation.notify_isolate(isolate);
    }
    WorkerInspectorTaskRunner { shared: owner }.request_interrupt_if_needed();
}

impl std::fmt::Debug for WorkerInspectorTaskRunner {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WorkerEnvironmentOwner")
            .field("ready", &self.shared.ready.load(Ordering::Acquire))
            .finish()
    }
}
