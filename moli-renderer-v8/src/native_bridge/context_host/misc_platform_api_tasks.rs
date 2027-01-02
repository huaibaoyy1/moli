use moli_webidl_callback::WebIdlCallbackFunction;

use crate::{
    document_runtime::{DocumentContentSecurityPolicyViolation, DomHandle},
    context_bootstrap::{
        LegacyStorageQuotaCallbackOutcome, LegacyStorageQuotaCallbackTask,
        LegacyStorageQuotaCallbackTaskEffect,
    },
    page_task_queue::{
        PageMiscPlatformApiTargetEffect, RendererPageMiscPlatformApiTaskId,
        RendererPageMiscPlatformApiTaskKind,
    },
};

use super::window_document_tasks::{ExactWindowDocumentTaskLedger, PendingExactWindowDocumentTask};
use super::{JsContextHost, WindowDocumentTaskTarget};

pub(super) type MiscPlatformApiTaskState = ExactWindowDocumentTaskLedger<
    RendererPageMiscPlatformApiTaskId,
    RendererPageMiscPlatformApiTaskKind,
    MiscPlatformApiTaskPayload,
>;

/// 排队等待在目标文档里执行的任务内容。
pub(crate) enum MiscPlatformApiTaskPayload {
    StorageQuota(LegacyStorageQuotaCallbackTask),
    SecurityPolicyViolation {
        target: Option<DomHandle>,
        violation: Box<DocumentContentSecurityPolicyViolation>,
        send_report: bool,
    },
}

impl JsContextHost {
    /// Publish one deprecated-quota callback to the exact calling
    /// Window/Document's miscellaneous-platform task source.
    pub(crate) fn queue_legacy_storage_quota_callback_task(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        callback: WebIdlCallbackFunction,
        outcome: LegacyStorageQuotaCallbackOutcome,
    ) -> bool {
        let Some(target) = self.current_window_document_task_target(scope) else {
            return false;
        };
        let task_id = self
            .misc_platform_api_tasks
            .allocate_task_id(RendererPageMiscPlatformApiTaskId::from_raw);
        let kind = outcome.kind();
        let task = LegacyStorageQuotaCallbackTask::new(scope, self, callback, outcome);
        self.misc_platform_api_tasks
            .push(PendingExactWindowDocumentTask::new(
                task_id, target, kind, MiscPlatformApiTaskPayload::StorageQuota(task),
            ));

        if self
            .page_misc_platform_api_sender()
            .send(target, task_id, kind)
            .is_ok()
        {
            return true;
        }

        let _ = self
            .misc_platform_api_tasks
            .remove_exact(task_id, target, kind);
        tracing::debug!(
            ?target,
            ?task_id,
            ?kind,
            "retired deprecated storage quota callback after MiscPlatformApi route closure"
        );
        false
    }

    /// 把子文档的违规事件排进它自己的任务队列，与 Chrome 一样不在触发点同步派发。
    ///
    /// `element` 是触发违规的元素，缺省派发到文档；上报也在任务执行时发出。
    pub(crate) fn queue_child_csp_violation(
        &mut self,
        child_handle: DomHandle,
        element: Option<DomHandle>,
        violation: &DocumentContentSecurityPolicyViolation,
        send_report: bool,
    ) {
        let (Some(target), Some(sender)) = (
            self.current_window_document_task_target_for_dispatch_scope(
                super::OwnerDispatchScope::Child(child_handle),
            ),
            self.page_misc_platform_api_sender_if_installed(),
        ) else {
            return;
        };
        let mut violation = violation.clone();
        if let Some(url) = self.child_browsing_context_current_url(child_handle) {
            // 匹配 `'self'` 用的是继承来的来源，事件里仍要给文档自己的地址。
            violation.document_uri = crate::content_security_policy::csp_url_for_report(&url);
        }
        let task_id = self
            .misc_platform_api_tasks
            .allocate_task_id(RendererPageMiscPlatformApiTaskId::from_raw);
        let kind = RendererPageMiscPlatformApiTaskKind::SecurityPolicyViolation;
        self.misc_platform_api_tasks
            .push(PendingExactWindowDocumentTask::new(
                task_id,
                target,
                kind,
                MiscPlatformApiTaskPayload::SecurityPolicyViolation {
                    target: element,
                    violation: Box::new(violation),
                    send_report,
                },
            ));
        if sender.send(target, task_id, kind).is_err() {
            let _ = self
                .misc_platform_api_tasks
                .remove_exact(task_id, target, kind);
        }
    }

    pub(crate) fn current_pending_misc_platform_api_task(
        &self,
        task_id: RendererPageMiscPlatformApiTaskId,
    ) -> Option<(
        WindowDocumentTaskTarget,
        RendererPageMiscPlatformApiTaskKind,
    )> {
        let pending = self.misc_platform_api_tasks.pending(task_id)?;
        let current_target = self.current_window_document_task_target_for_dispatch_scope(
            pending.target().dispatch_scope(),
        )?;
        Some((current_target, pending.kind()))
    }

    pub(crate) fn take_pending_misc_platform_api_task_for_exact_target(
        &mut self,
        task_id: RendererPageMiscPlatformApiTaskId,
        target: WindowDocumentTaskTarget,
        kind: RendererPageMiscPlatformApiTaskKind,
    ) -> Option<MiscPlatformApiTaskPayload> {
        self.misc_platform_api_tasks
            .remove_exact(task_id, target, kind)
            .map(PendingExactWindowDocumentTask::into_payload)
    }

    pub(crate) fn discard_pending_misc_platform_api_task(
        &mut self,
        task_id: RendererPageMiscPlatformApiTaskId,
    ) -> bool {
        self.misc_platform_api_tasks.remove(task_id).is_some()
    }

    pub(crate) fn dispatch_authorized_misc_platform_api_task(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        target: WindowDocumentTaskTarget,
        task: MiscPlatformApiTaskPayload,
    ) -> PageMiscPlatformApiTargetEffect {
        let Some(resolved) = self.resolve_authorized_window_document_task_context(scope, target)
        else {
            return PageMiscPlatformApiTargetEffect::CurrentOwnerCallbackRetired;
        };
        let scope = &mut v8::ContextScope::new(scope, resolved.context);
        let dispatch_scope = target.dispatch_scope();
        let previous_scope = dispatch_scope.enter(scope);
        let effect = match task {
            MiscPlatformApiTaskPayload::StorageQuota(task) => match task.invoke(scope, host_ptr) {
                LegacyStorageQuotaCallbackTaskEffect::CallbackInvoked => {
                    PageMiscPlatformApiTargetEffect::CallbackInvokedForCurrentOwner
                }
                LegacyStorageQuotaCallbackTaskEffect::CallbackNotInvoked => {
                    PageMiscPlatformApiTargetEffect::CurrentOwnerCallbackRetired
                }
            },
            MiscPlatformApiTaskPayload::SecurityPolicyViolation {
                target: element,
                violation,
                send_report,
            } => {
                self.dispatch_queued_child_csp_violation(
                    scope,
                    host_ptr,
                    dispatch_scope,
                    resolved.document_handle,
                    element,
                    &violation,
                    send_report,
                );
                PageMiscPlatformApiTargetEffect::CallbackInvokedForCurrentOwner
            }
        };
        dispatch_scope.restore(scope, previous_scope);
        effect
    }
}
