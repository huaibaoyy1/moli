use super::registration::DocumentInspectorContextRegistrationId;
use moli_v8_platform::{ProcessEnvironmentNotifications, ProcessEnvironmentNotifier};
use std::{
    cell::{RefCell, UnsafeCell},
    collections::{BTreeMap, HashMap},
    rc::{Rc, Weak},
    sync::{
        Arc, OnceLock, Weak as SyncWeak,
        atomic::{AtomicUsize, Ordering},
    },
};
use tokio::sync::mpsc;

#[derive(Clone, Debug)]
pub(crate) struct PageExecutionInterrupt {
    inner: Arc<PageExecutionInterruptState>,
}

#[derive(Debug)]
struct PageExecutionInterruptState {
    id: usize,
    isolate: v8::IsolateHandle,
}

struct PageExecutionIdentity(usize);
struct PageCloseTermination;
struct RealmOwnerIdentity(usize);

fn page_controls()
-> &'static parking_lot::Mutex<HashMap<usize, SyncWeak<PageExecutionInterruptState>>> {
    static CONTROLS: OnceLock<
        parking_lot::Mutex<HashMap<usize, SyncWeak<PageExecutionInterruptState>>>,
    > = OnceLock::new();
    CONTROLS.get_or_init(Default::default)
}

impl Drop for PageExecutionInterruptState {
    fn drop(&mut self) {
        let mut controls = page_controls().lock();
        controls.remove(&self.id);
        if controls.is_empty() {
            *controls = HashMap::new();
        }
    }
}

impl PageExecutionInterrupt {
    fn new(isolate: v8::IsolateHandle) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(1);
        let id = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(1)
            })
            .expect("execution owner identity exhausted");
        assert!(id != 0, "Page execution identity exhausted");
        let inner = Arc::new(PageExecutionInterruptState { id, isolate });
        assert!(
            page_controls()
                .lock()
                .insert(id, Arc::downgrade(&inner))
                .is_none()
        );
        Self { inner }
    }

    /// 请求中断本页当前JS；不会终止共享isolate中其他Page，句柄已关闭时返回false。
    pub(crate) fn close(&self) -> bool {
        self.inner
            .isolate
            .request_interrupt(page_close_interrupt, self.inner.id as *mut std::ffi::c_void)
    }
}

unsafe extern "C" fn page_close_interrupt(
    mut isolate: v8::UnsafeRawIsolatePtr,
    data: *mut std::ffi::c_void,
) {
    let target = page_controls()
        .lock()
        .get(&(data as usize))
        .and_then(SyncWeak::upgrade);
    let Some(target) = target else {
        return;
    };
    let isolate = unsafe { v8::Isolate::ref_from_raw_isolate_ptr_mut(&mut isolate) };
    let owns_context = {
        let scope = std::pin::pin!(v8::HandleScope::new(isolate));
        let scope = &mut scope.init();
        scope
            .try_get_entered_or_microtask_context()
            .is_some_and(|context| {
                context
                    .get_slot::<PageExecutionIdentity>()
                    .is_some_and(|identity| identity.id() == target.id)
            })
    };
    if owns_context {
        isolate.set_slot(PageCloseTermination);
        isolate.terminate_execution();
    }
}

impl PageExecutionIdentity {
    fn id(&self) -> usize {
        self.0
    }
}

/// 当前Page关闭的JS已经退出所有Context后恢复共享isolate；其他终止原因保持原样。
pub(in crate::script_vm) fn finish_page_close_termination(isolate: &mut v8::Isolate) {
    if isolate.get_slot::<PageCloseTermination>().is_none() {
        return;
    }
    let entered = {
        let scope = std::pin::pin!(v8::HandleScope::new(isolate));
        scope
            .init()
            .try_get_entered_or_microtask_context()
            .is_some()
    };
    if !entered && isolate.remove_slot::<PageCloseTermination>().is_some() {
        isolate.cancel_terminate_execution();
    }
}

thread_local! { static OWNERS: RefCell<BTreeMap<usize, Weak<RealmBackend>>> = const { RefCell::new(BTreeMap::new()) }; }

#[derive(Clone, Debug)]
pub(crate) struct RendererEnvironmentOwnerWake {
    id: usize,
}

struct RealmBackend {
    id: usize,
    isolate: UnsafeCell<v8::UnsafeRawIsolatePtr>,
    environment: ProcessEnvironmentNotifications,
    notifier: ProcessEnvironmentNotifier,
    wake: Arc<parking_lot::Mutex<Option<mpsc::UnboundedSender<RendererEnvironmentOwnerWake>>>>,
    contexts: RefCell<BTreeMap<DocumentInspectorContextRegistrationId, v8::Global<v8::Context>>>,
}

pub(in crate::script_vm) struct RendererInspectorIsolateBackend {
    inner: Rc<RealmBackend>,
}

#[derive(Clone)]
pub(crate) struct RendererInspectorIsolateBackendHandle {
    inner: Rc<RealmBackend>,
    execution: PageExecutionInterrupt,
}

impl std::fmt::Debug for RendererInspectorIsolateBackendHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RealmBackendHandle")
            .field("id", &self.inner.id)
            .finish()
    }
}

impl RendererInspectorIsolateBackend {
    /// 为isolate建立环境通知和Realm句柄所有权；只能在isolate所属线程调用。
    pub(in crate::script_vm) fn new(isolate: &mut v8::Isolate) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(1);
        let id = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(1)
            })
            .expect("execution owner identity exhausted");
        assert!(id > 0, "Realm owner identity exhausted");
        assert!(
            isolate.set_slot(RealmOwnerIdentity(id)),
            "one Realm backend must own the isolate"
        );
        let environment = ProcessEnvironmentNotifications::default();
        let wake = Arc::new(parking_lot::Mutex::new(
            None::<mpsc::UnboundedSender<RendererEnvironmentOwnerWake>>,
        ));
        let sender = wake.clone();
        let isolate_handle = isolate.thread_safe_handle();
        let notifier = environment.notifier(move || {
            if let Some(sender) = sender.lock().as_ref() {
                let _ = sender.send(RendererEnvironmentOwnerWake { id });
            }
            isolate_handle.request_interrupt(environment_interrupt, id as *mut std::ffi::c_void);
        });
        let inner = Rc::new(RealmBackend {
            id,
            isolate: UnsafeCell::new(unsafe { isolate.as_raw_isolate_ptr() }),
            environment,
            notifier,
            wake,
            contexts: RefCell::new(BTreeMap::new()),
        });
        OWNERS.with(|owners| {
            assert!(
                owners
                    .borrow_mut()
                    .insert(id, Rc::downgrade(&inner))
                    .is_none()
            );
        });
        Self { inner }
    }
    pub(crate) fn handle(&self) -> RendererInspectorIsolateBackendHandle {
        RendererInspectorIsolateBackendHandle {
            inner: self.inner.clone(),
            execution: PageExecutionInterrupt::new(
                unsafe {
                    v8::Isolate::ref_from_raw_isolate_ptr_mut(&mut *self.inner.isolate.get())
                }
                .thread_safe_handle(),
            ),
        }
    }
}

impl RendererInspectorIsolateBackendHandle {
    pub(crate) fn configure_owner_wake(
        &self,
        sender: mpsc::UnboundedSender<RendererEnvironmentOwnerWake>,
    ) {
        *self.inner.wake.lock() = Some(sender.clone());
        if self.inner.environment.has_pending() {
            let _ = sender.send(RendererEnvironmentOwnerWake { id: self.inner.id });
        }
    }
    pub(crate) fn environment_notifier(&self) -> ProcessEnvironmentNotifier {
        self.inner.notifier.clone()
    }
    pub(crate) fn new_page_handle(&self, _isolate: &mut v8::Isolate) -> anyhow::Result<Self> {
        anyhow::ensure!(
            _isolate
                .get_slot::<RealmOwnerIdentity>()
                .is_some_and(|identity| identity.0 == self.inner.id),
            "related Page must share its admitted isolate"
        );
        Ok(Self {
            inner: self.inner.clone(),
            execution: PageExecutionInterrupt::new(_isolate.thread_safe_handle()),
        })
    }
    pub(crate) fn execution_interrupt(&self) -> PageExecutionInterrupt {
        self.execution.clone()
    }
    pub(super) fn bind_execution_context(&self, context: v8::Local<'_, v8::Context>) {
        context.set_slot(Rc::new(PageExecutionIdentity(self.execution.inner.id)));
    }
    pub(super) fn assert_matches(&self, backend: &RendererInspectorIsolateBackend) {
        assert!(
            Rc::ptr_eq(&self.inner, &backend.inner),
            "Realm belongs to another isolate"
        );
    }
    pub(super) fn register(
        &self,
        context: v8::Global<v8::Context>,
    ) -> DocumentInspectorContextRegistrationId {
        let id = DocumentInspectorContextRegistrationId::next();
        assert!(
            self.inner
                .contexts
                .borrow_mut()
                .insert(id, context)
                .is_none()
        );
        id
    }
    pub(super) fn unregister(&self, id: DocumentInspectorContextRegistrationId) {
        // registration的Global必须在所属isolate进入期间释放，避免跨Page销毁顺序影响。
        unsafe {
            let isolate = v8::Isolate::ref_from_raw_isolate_ptr_mut(&mut *self.inner.isolate.get());
            isolate.enter();
            drop(self.inner.contexts.borrow_mut().remove(&id));
            isolate.exit();
        }
    }
}

impl Drop for RealmBackend {
    fn drop(&mut self) {
        self.environment.close();
        *self.wake.lock() = None;
        let _ = OWNERS.try_with(|owners| owners.borrow_mut().remove(&self.id));
    }
}

/// 在owner线程应用已发布环境变化；过期wake安全丢弃，不保存配置或运行页面JS。
pub(crate) fn dispatch_environment_owner_wake(wake: RendererEnvironmentOwnerWake) {
    let owner = OWNERS.with(|owners| owners.borrow().get(&wake.id).and_then(Weak::upgrade));
    let Some(owner) = owner else {
        return;
    };
    let Some(invalidation) = owner.environment.take() else {
        return;
    };
    // 此路由只在所属owner线程调用，Weak先验证isolate仍存活。
    unsafe {
        let isolate = v8::Isolate::ref_from_raw_isolate_ptr_mut(&mut *owner.isolate.get());
        isolate.enter();
        invalidation.notify_isolate(isolate);
        isolate.exit();
    }
}

unsafe extern "C" fn environment_interrupt(
    mut isolate: v8::UnsafeRawIsolatePtr,
    data: *mut std::ffi::c_void,
) {
    let owner = OWNERS.with(|owners| {
        owners
            .borrow()
            .get(&(data as usize))
            .and_then(Weak::upgrade)
    });
    if let Some(owner) = owner
        && let Some(invalidation) = owner.environment.take()
    {
        invalidation
            .notify_isolate(unsafe { v8::Isolate::ref_from_raw_isolate_ptr_mut(&mut isolate) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pending_interrupt_does_not_own_the_page_lifetime() {
        crate::ensure_v8_for_test();
        let isolate = v8::Isolate::new(Default::default());
        let page = PageExecutionInterrupt::new(isolate.thread_safe_handle());
        let id = page.inner.id;
        let weak = Arc::downgrade(&page.inner);
        assert!(page.close());
        drop(page);
        assert!(
            weak.upgrade().is_none(),
            "accepted callback must not retain the Page"
        );
        assert!(
            !page_controls().lock().contains_key(&id),
            "late callbacks must see an expired route"
        );
        drop(isolate);
    }
}
