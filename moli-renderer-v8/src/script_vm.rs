include!("script_vm/imports.rs");
include!("script_vm/support.rs");
include!("script_vm/declarations.rs");
include!("script_vm/state.rs");
include!("script_vm/protocol_dispatch.rs");
include!("script_vm/bootstrap.rs");
include!("script_vm/lifecycle.rs");

#[cfg(test)]
impl ScriptVm {
    /// Drain only parser-owned pre-DCL CSP violation work for runtime tests.
    ///
    /// The helper remains available to small runtime tests after the heavy
    /// ScriptVm browser suite is feature-gated; it never consumes script work
    /// or unrelated lifecycle tasks.
    pub(crate) fn drain_pre_domcontentloaded_content_security_policy_violation_tasks_for_test(
        &mut self,
    ) -> usize {
        let mut task_count = 0;
        while let Some(action) = self
            .document_runtime
            .pop_parser_owned_pre_domcontentloaded_action()
        {
            let crate::document_runtime::DocumentProcessingAction::PostParsePageOwnedWork(work) = action else {
                panic!("focused CSP task runner must not consume script work: {action:?}");
            };
            let crate::page_task_queue::PostParsePageOwnedWork::Lifecycle(work) = *work else {
                panic!("focused CSP task runner must not consume document script work");
            };
            assert!(
                matches!(
                    work.as_ref(),
                    crate::page_task_queue::PostParseLifecycleWork::DispatchContentSecurityPolicyViolation(_)
                ),
                "focused CSP task runner must not consume unrelated lifecycle work: {work:?}"
            );
            self.execute_post_parse_lifecycle_work_best_effort(*work)
                .expect("focused pre-DCL CSP page task should run");
            task_count += 1;
        }
        task_count
    }
}
