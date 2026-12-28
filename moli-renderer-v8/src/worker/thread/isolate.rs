#[cfg(feature = "devtools-protocol")]
use super::runtime_inspector::WorkerRuntimeInspector;
#[cfg(feature = "devtools-protocol")]
use std::rc::Rc;

#[cfg(feature = "devtools-protocol")]
use tokio::sync::mpsc;

use crate::v8_platform::{V8ForegroundTaskWake, V8PlatformIsolateRegistration};
#[cfg(feature = "devtools-protocol")]
use crate::worker::handle::WorkerToParentMessage;
use crate::worker::inspector_task_runner::WorkerInspectorTaskRunner;

use super::super::module_runtime::{
    worker_dynamic_import_callback, worker_dynamic_import_with_phase_callback,
    worker_initialize_import_meta_object_callback,
};

pub(super) struct WorkerIsolateState {
    // Inspector teardown touches V8-owned state, and platform registration must
    // be gone before the isolate is destroyed. Keep both fields before
    // `isolate` so Rust drops them first on normal worker teardown.
    #[cfg(feature = "devtools-protocol")]
    runtime_inspector: Rc<WorkerRuntimeInspector>,
    executions: super::runtime_execution::WorkerExecutionQueue,
    platform_registration: V8PlatformIsolateRegistration,
    isolate: v8::OwnedIsolate,
}

impl WorkerIsolateState {
    pub(super) fn new(
        platform_wake: V8ForegroundTaskWake,
        inspector_task_runner: WorkerInspectorTaskRunner,
        #[cfg(feature = "devtools-protocol")] parent_tx: mpsc::UnboundedSender<
            WorkerToParentMessage,
        >,
        #[cfg(feature = "devtools-protocol")] shared_worker: bool,
    ) -> Self {
        let mut isolate = v8::Isolate::new(Default::default());
        moli_v8_platform::install_isolate_clock(&mut isolate, moli_time::PageClock::default());
        crate::context_bootstrap::install_agent_microtask_checkpoint_tasks(&mut isolate);
        isolate.set_microtasks_policy(v8::MicrotasksPolicy::Explicit);
        isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 32);
        isolate.set_host_initialize_import_meta_object_callback(
            worker_initialize_import_meta_object_callback,
        );
        isolate.set_host_import_module_dynamically_callback(worker_dynamic_import_callback);
        isolate.set_host_import_module_with_phase_dynamically_callback(
            worker_dynamic_import_with_phase_callback,
        );
        isolate.set_allow_wasm_code_generation_callback(crate::script_vm::wasm_code_generation_check_callback);
        isolate.set_modify_code_generation_from_strings_callback(
            crate::script_vm::string_code_generation_check_callback,
        );
        #[cfg(feature = "devtools-protocol")]
        let runtime_inspector = WorkerRuntimeInspector::new(
            &mut isolate,
            inspector_task_runner.clone(),
            parent_tx,
            shared_worker,
        );
        let platform_registration = V8PlatformIsolateRegistration::register(
            &mut isolate,
            platform_wake.into_platform_wake(),
            inspector_task_runner.environment_notifier(),
        );

        Self {
            #[cfg(feature = "devtools-protocol")]
            runtime_inspector,
            executions: Default::default(),
            platform_registration,
            isolate,
        }
    }

    pub(super) fn worker_isolate_mut(&mut self) -> &mut v8::OwnedIsolate {
        &mut self.isolate
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn worker_runtime_inspector(&self) -> &WorkerRuntimeInspector {
        &self.runtime_inspector
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn worker_runtime_inspector_rc(&self) -> Rc<WorkerRuntimeInspector> {
        self.runtime_inspector.clone()
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn worker_isolate_and_runtime_inspector(
        &mut self,
    ) -> (&mut v8::OwnedIsolate, Rc<WorkerRuntimeInspector>) {
        (&mut self.isolate, Rc::clone(&self.runtime_inspector))
    }

    /// 在所属Realm开始内部调用；参数为Context、源码及完成通道，无返回值，异常通过通道返回，随后执行正常微任务检查点。
    pub(super) fn evaluate(
        &mut self,
        context: &v8::Global<v8::Context>,
        expression: &str,
        await_promise: bool,
        response_tx: tokio::sync::oneshot::Sender<Result<serde_json::Value, String>>,
    ) {
        let scope = std::pin::pin!(v8::HandleScope::new(&mut self.isolate));
        let scope = &mut scope.init();
        let context = v8::Local::new(scope, context);
        let scope = &mut v8::ContextScope::new(scope, context);
        self.executions
            .begin(scope, expression, await_promise, response_tx);
        super::dispatch::perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(
            scope,
        );
        self.executions.poll(scope);
    }

    /// 在任务边界继续Promise；参数为所属Context，无返回值，取消和关闭释放持有值，不能跨线程调用。
    pub(super) fn poll_executions(&mut self, context: &v8::Global<v8::Context>) {
        if self.executions.is_empty() {
            return;
        }
        let scope = std::pin::pin!(v8::HandleScope::new(&mut self.isolate));
        let scope = &mut scope.init();
        let context = v8::Local::new(scope, context);
        let scope = &mut v8::ContextScope::new(scope, context);
        self.executions.poll(scope);
    }

    #[cfg(test)]
    pub(super) fn execution_queue_length(&self) -> usize {
        self.executions.len()
    }

    /// 释放待续调用的全部Global；无参数及返回值，调用方收到关闭错误，必须先于Context/资源owner清理。
    pub(super) fn cancel_executions(&mut self) {
        self.executions.cancel_all();
    }

    pub(super) fn unregister_worker_isolate_platform(&mut self) {
        self.cancel_executions();
        self.platform_registration.unregister();
    }
}

impl Drop for WorkerIsolateState {
    fn drop(&mut self) {
        // 显式先销毁Promise/Context Globals，再取消平台注册；随后字段析构才会销毁Isolate。
        self.executions.cancel_all();
        self.platform_registration.unregister();
    }
}
