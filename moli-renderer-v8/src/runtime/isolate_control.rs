//! Isolate环境唤醒与关闭控制；生产仅保留类型化任务及V8终止句柄，不建立调试target。

#[cfg(feature = "devtools-protocol")]
pub(crate) use crate::devtools::ingress::io::RendererInspectorIoOwnerWake as RendererIsolateOwnerWake;
#[cfg(feature = "devtools-protocol")]
pub(crate) use crate::devtools::target::RendererDevToolsTargetShutdownRegistry as RendererIsolateShutdownRegistry;
#[cfg(not(feature = "devtools-protocol"))]
pub(crate) use crate::script_vm::RendererEnvironmentOwnerWake as RendererIsolateOwnerWake;

#[cfg(any(test, not(feature = "devtools-protocol")))]
mod shutdown {
    use std::{collections::HashMap, sync::{Arc, Weak}};
    use parking_lot::Mutex;

    #[derive(Clone, Debug, Default)]
    pub(crate) struct RendererIsolateShutdownRegistry { inner: Arc<Mutex<State>> }
    #[derive(Debug, Default)]
    struct State { terminal: bool, next: u64, isolates: HashMap<u64, v8::IsolateHandle> }
    pub(crate) struct RendererIsolateShutdownRegistration { inner: Weak<Mutex<State>>, id: u64 }

    impl RendererIsolateShutdownRegistry {
        /// 注册当前isolate关闭句柄；handle由V8创建，返回RAII登记；关闭后立即中断并报错，禁止跨线程进入isolate。
        pub(crate) fn register(&self, handle: v8::IsolateHandle) -> Result<RendererIsolateShutdownRegistration, &'static str> {
            let mut state = self.inner.lock();
            if state.terminal { drop(state); handle.terminate_execution(); return Err("renderer owner is shut down"); }
            state.next = state.next.checked_add(1).ok_or("renderer isolate registration ID overflow")?;
            let id = state.next;
            state.isolates.insert(id, handle);
            Ok(RendererIsolateShutdownRegistration { inner: Arc::downgrade(&self.inner), id })
        }

        /// 无参数；终止本owner所有V8执行，无返回值或错误；先封闭登记并释放锁，再调用线程安全句柄。
        pub(crate) fn terminate_all(&self) {
            let handles = { let mut state = self.inner.lock(); state.terminal = true; std::mem::take(&mut state.isolates) };
            for handle in handles.into_values() { handle.terminate_execution(); }
        }
    }

    impl Drop for RendererIsolateShutdownRegistration {
        /// 无参数；移除已销毁isolate的登记，无返回值或错误；关闭已清空记录时仍可安全释放。
        fn drop(&mut self) { if let Some(inner) = self.inner.upgrade() { inner.lock().isolates.remove(&self.id); } }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// 验证关闭中断、销毁注销和关闭后拒绝；无参数或返回值，断言失败即回归失败，使用合成表达式验证真正终止效果。
        #[test]
        fn shutdown_registration_lifecycle() {
            crate::ensure_v8_for_test();
            let mut isolate = v8::Isolate::new(v8::CreateParams::default());
            let handle = isolate.thread_safe_handle();
            let registry = RendererIsolateShutdownRegistry::default();
            let registration = registry.register(handle.clone()).unwrap();
            assert_eq!(registry.inner.lock().isolates.len(), 1);
            drop(registration);
            assert!(registry.inner.lock().isolates.is_empty());
            let registration = registry.register(handle.clone()).unwrap();
            // V8在执行检查点处理终止请求，使用真实执行结果验证关闭效果。
            for first in [true, false] {
                {
                    let scope = std::pin::pin!(v8::HandleScope::new(&mut isolate));
                    let scope = &mut scope.init();
                    let context = v8::Context::new(scope, Default::default());
                    let scope = &mut v8::ContextScope::new(scope, context);
                    let scope = std::pin::pin!(v8::TryCatch::new(scope));
                    let scope = &mut scope.init();
                    let source = v8::String::new(scope, "1 + 1").unwrap();
                    if first { registry.terminate_all(); } else { assert!(registry.register(handle.clone()).is_err()); }
                    let result = v8::Script::compile(scope, source, None).and_then(|script| script.run(scope));
                    assert!(result.is_none());
                    assert!(scope.has_terminated());
                }
                isolate.cancel_terminate_execution();
            }
            drop(registration);
            assert!(registry.inner.lock().isolates.is_empty());
        }
    }
}

#[cfg(not(feature = "devtools-protocol"))]
pub(crate) use shutdown::{RendererIsolateShutdownRegistration, RendererIsolateShutdownRegistry};

/// 处理isolate所属owner的真实待办；wake是环境或开发IO任务，返回空且不跨线程进入V8，过期任务由目标生命周期校验。
pub(crate) fn dispatch_isolate_owner_wake(wake: RendererIsolateOwnerWake) {
    #[cfg(feature = "devtools-protocol")]
    crate::script_vm::dispatch_inspector_io_owner_wake(wake);
    #[cfg(not(feature = "devtools-protocol"))]
    crate::script_vm::dispatch_environment_owner_wake(wake);
}
