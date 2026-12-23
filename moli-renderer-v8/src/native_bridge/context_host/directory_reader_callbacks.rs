use crate::{
    context_bootstrap::{
        DirectoryReaderCallbackAdmission, DirectoryReaderCallbackTask,
        DirectoryReaderCallbackTaskEffect,
    },
    page_task_queue::{
        PageFileReadingTargetEffect, RendererPageFileReadingTaskId, RendererPageFileReadingTaskKind,
    },
};
use moli_webidl_callback::WebIdlCallbackFunction;

use super::window_document_tasks::{ExactWindowDocumentTaskLedger, PendingExactWindowDocumentTask};
use super::{JsContextHost, WindowDocumentTaskTarget};

pub(super) type DirectoryReaderCallbackState = ExactWindowDocumentTaskLedger<
    RendererPageFileReadingTaskId,
    RendererPageFileReadingTaskKind,
    FileReadingTaskPayload,
>;

/// 文件读取任务在精确 Document 退休时统一丢弃，V8 句柄始终留在其线程。
pub(crate) enum FileReadingTaskPayload {
    Directory(DirectoryReaderCallbackTask),
    Native(v8::Global<v8::Function>),
}

impl JsContextHost {
    /// Admit one `readEntries()` operation on the exact calling
    /// Window/Document and publish its immutable envelope to FileReading.
    pub(crate) fn queue_directory_reader_callback_task<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        reader: v8::Local<'s, v8::Object>,
        success_callback: WebIdlCallbackFunction,
        error_callback: Option<WebIdlCallbackFunction>,
    ) -> bool {
        let Some(target) = self.current_window_document_task_target(scope) else {
            return false;
        };
        let task_id = self
            .directory_reader_callbacks
            .allocate_task_id(RendererPageFileReadingTaskId::from_raw);
        let admission = DirectoryReaderCallbackTask::admit(
            scope,
            self,
            reader,
            success_callback,
            error_callback,
            task_id,
        );
        let DirectoryReaderCallbackAdmission::Task { kind, task } = admission else {
            return true;
        };
        self.directory_reader_callbacks
            .push(PendingExactWindowDocumentTask::new(
                task_id,
                target,
                kind,
                FileReadingTaskPayload::Directory(task),
            ));

        if self
            .page_file_reading_sender()
            .send(target, task_id, kind)
            .is_ok()
        {
            return true;
        }

        self.discard_pending_file_reading_task(scope, task_id);
        tracing::debug!(
            ?target,
            ?task_id,
            ?kind,
            "retired directory-reader callback after FileReading route closure"
        );
        false
    }

    /// 将 `callback` 交给 `scope` 的确切 Document，入队失败时释放句柄。
    /// 返回是否已入队；`kind` 只用于原生文件读取的任务分类。
    pub(crate) fn queue_native_file_reading_task<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        kind: RendererPageFileReadingTaskKind,
        callback: v8::Local<'s, v8::Function>,
    ) -> bool {
        let Some(target) = self.current_window_document_task_target(scope) else {
            return false;
        };
        let task_id = self
            .directory_reader_callbacks
            .allocate_task_id(RendererPageFileReadingTaskId::from_raw);
        let payload = FileReadingTaskPayload::Native(v8::Global::new(scope, callback));
        self.directory_reader_callbacks
            .push(PendingExactWindowDocumentTask::new(
                task_id, target, kind, payload,
            ));
        if self
            .page_file_reading_sender()
            .send(target, task_id, kind)
            .is_ok()
        {
            return true;
        }
        self.discard_pending_file_reading_task(scope, task_id);
        false
    }

    pub(crate) fn current_pending_file_reading_task(
        &self,
        task_id: RendererPageFileReadingTaskId,
    ) -> Option<(WindowDocumentTaskTarget, RendererPageFileReadingTaskKind)> {
        let pending = self.directory_reader_callbacks.pending(task_id)?;
        let current_target = self.current_window_document_task_target_for_dispatch_scope(
            pending.target().dispatch_scope(),
        )?;
        Some((current_target, pending.kind()))
    }

    /// 取出最早入队的文件读取任务及其目标 Document；队列为空时返回 None。只供单测使用。
    #[cfg(test)]
    pub(crate) fn take_first_file_reading_task_for_test(&mut self) -> Option<(WindowDocumentTaskTarget, FileReadingTaskPayload)> {
        let pending = self.directory_reader_callbacks.first()?;
        let (task_id, target) = (pending.task_id(), pending.target());
        self.directory_reader_callbacks.remove(task_id).map(|pending| (target, pending.into_payload()))
    }

    pub(crate) fn take_pending_file_reading_task(
        &mut self,
        task_id: RendererPageFileReadingTaskId,
        target: WindowDocumentTaskTarget,
        kind: RendererPageFileReadingTaskKind,
    ) -> Option<FileReadingTaskPayload> {
        self.directory_reader_callbacks
            .remove_exact(task_id, target, kind)
            .map(PendingExactWindowDocumentTask::into_payload)
    }

    /// Discard one stale scheduler envelope and roll back only the exact
    /// active reader request installed by that payload.
    pub(crate) fn discard_pending_file_reading_task(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        task_id: RendererPageFileReadingTaskId,
    ) -> bool {
        let Some(pending) = self.directory_reader_callbacks.remove(task_id) else {
            return false;
        };
        if let FileReadingTaskPayload::Directory(task) = pending.payload() {
            task.rollback_admission(scope);
        }
        true
    }

    pub(crate) fn dispatch_authorized_file_reading_task(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        target: WindowDocumentTaskTarget,
        task: FileReadingTaskPayload,
    ) -> PageFileReadingTargetEffect {
        let Some(resolved) = self.resolve_authorized_window_document_task_context(scope, target)
        else {
            return PageFileReadingTargetEffect::CurrentOwnerCallbackRetired;
        };
        let scope = &mut v8::ContextScope::new(scope, resolved.context);
        let dispatch_scope = target.dispatch_scope();
        let previous_scope = dispatch_scope.enter(scope);
        let effect = match task {
            FileReadingTaskPayload::Native(callback) => {
                let callback = v8::Local::new(scope, callback);
                let receiver = v8::undefined(scope).into();
                let _ = callback.call(scope, receiver, &[]);
                PageFileReadingTargetEffect::CallbackInvokedForCurrentOwner
            }
            FileReadingTaskPayload::Directory(task) => match task.invoke(scope, host_ptr) {
                DirectoryReaderCallbackTaskEffect::CallbackInvoked => {
                    PageFileReadingTargetEffect::CallbackInvokedForCurrentOwner
                }
                DirectoryReaderCallbackTaskEffect::CallbackNotInvoked => {
                    PageFileReadingTargetEffect::CurrentOwnerCallbackRetired
                }
                DirectoryReaderCallbackTaskEffect::StaleReaderRequest => {
                    PageFileReadingTargetEffect::DiscardedStaleReaderRequest
                }
            },
        };
        dispatch_scope.restore(scope, previous_scope);
        effect
    }
}
