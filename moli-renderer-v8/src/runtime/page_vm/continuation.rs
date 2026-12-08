#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(feature = "devtools-protocol")]
pub(super) enum PageVmRuntimeCommandLifecycleAdvance {
    Pending,
    Completed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(feature = "devtools-protocol")]
pub(super) struct PageVmRuntimeCommandOutputScopeId(pub(super) u64);

#[cfg(feature = "devtools-protocol")]
pub(super) enum PageVmRuntimeCommandLifecycleTarget {
    AwaitingExplicitDocumentReplacement,
    Exact(RendererDocumentLifecycleIdentity),
}

#[cfg(feature = "devtools-protocol")]
pub(super) struct PageVmRuntimeCommandOutputScope {
    pub(super) id: PageVmRuntimeCommandOutputScopeId,
    pub(super) inspector_session_id: Option<String>,
    pub(super) protocol_configuration_command:
        Option<RendererInspectorProtocolConfigurationCommand>,
    pub(super) recorder: RendererRuntimeCommandOutputRecorder,
    pub(super) lifecycle_target: PageVmRuntimeCommandLifecycleTarget,
}

struct PageOwnedScriptExecutionOutcome {
    run: ScriptRun,
    activity: PageOwnedDocumentScriptBodyActivity,
}

impl PageOwnedScriptExecutionOutcome {
    fn without_page_code_or_event_dispatch(run: ScriptRun) -> Self {
        Self {
            run,
            activity: PageOwnedDocumentScriptBodyActivity::NoPageCodeOrEventDispatch,
        }
    }

    fn with_page_code_or_event_dispatch(run: ScriptRun) -> Self {
        Self {
            run,
            activity: PageOwnedDocumentScriptBodyActivity::PageCodeOrEventDispatch,
        }
    }

    fn from_prepared_script_activity(
        run: ScriptRun,
        activity: crate::script_vm::PreparedScriptBodyActivity,
    ) -> Self {
        match activity {
            crate::script_vm::PreparedScriptBodyActivity::NotEntered => {
                Self::without_page_code_or_event_dispatch(run)
            }
            crate::script_vm::PreparedScriptBodyActivity::Entered => {
                Self::with_page_code_or_event_dispatch(run)
            }
        }
    }

    fn note_terminal_activity(
        mut self,
        activity: crate::script_vm::ScriptTerminalBodyActivity,
    ) -> Self {
        if activity == crate::script_vm::ScriptTerminalBodyActivity::EventDispatchAttempted {
            self.activity = PageOwnedDocumentScriptBodyActivity::PageCodeOrEventDispatch;
        }
        self
    }

    fn into_run(self) -> ScriptRun {
        self.run
    }

    fn into_parts(self) -> (ScriptRun, PageOwnedDocumentScriptBodyActivity) {
        (self.run, self.activity)
    }

    fn into_body_execution(self) -> PageOwnedDocumentScriptBodyExecution {
        match self.activity {
            PageOwnedDocumentScriptBodyActivity::NoPageCodeOrEventDispatch => {
                PageOwnedDocumentScriptBodyExecution::without_page_code_or_event_dispatch(self.run)
            }
            PageOwnedDocumentScriptBodyActivity::PageCodeOrEventDispatch => {
                PageOwnedDocumentScriptBodyExecution::with_page_code_or_event_dispatch(self.run)
            }
        }
    }
}

struct MainDocumentLifecycleTaskRun {
    completion: MainDocumentLifecycleCompletion,
    checkpoint_elapsed_ms: u128,
    lifecycle_task_elapsed_ms: u128,
    lifecycle_elapsed_ms: u128,
}

struct PageOwnedMainDocumentPostParseBodyRun {
    execution: MainDocumentPostParseExecution,
    body_elapsed_ms: u128,
}

struct PageOwnedConnectedStyleLoadTaskRun {
    dispatch_elapsed_ms: u128,
    lifecycle_elapsed_ms: u128,
}

struct AwaitedOwnerLocalPageVm {
    ptr: NonNull<PageVm>,
    _not_send_or_sync: PhantomData<Rc<()>>,
}

impl AwaitedOwnerLocalPageVm {
    fn new(page_vm: &mut PageVm) -> Self {
        Self {
            ptr: NonNull::from(page_vm),
            _not_send_or_sync: PhantomData,
        }
    }

    fn get_mut(&mut self) -> &mut PageVm {
        // SAFETY: this handle is only created immediately before a
        // `run_named_owner_local_task` spawn, and every caller awaits that task
        // before touching the borrowed `PageVm` again. The Rc marker keeps the
        // handle !Send/!Sync so it remains an owner-local task boundary.
        unsafe { self.ptr.as_mut() }
    }
}

enum ModuleScriptEvaluationStart {
    Completed(crate::script_vm::PreparedScriptBodyActivity),
    Pending {
        root_entry: crate::module_runtime::ModuleEntryId,
        reaction_id: u64,
    },
}

struct ModuleScriptEvaluationStartFailure {
    error: crate::module_runtime::ModuleLoadError,
    body_activity: crate::script_vm::PreparedScriptBodyActivity,
}

impl ModuleScriptEvaluationStartFailure {
    fn new(
        error: crate::module_runtime::ModuleLoadError,
        body_activity: crate::script_vm::PreparedScriptBodyActivity,
    ) -> Self {
        Self {
            error,
            body_activity,
        }
    }

    fn into_parts(
        self,
    ) -> (
        crate::module_runtime::ModuleLoadError,
        crate::script_vm::PreparedScriptBodyActivity,
    ) {
        (self.error, self.body_activity)
    }
}

fn wrap_native_esm_module_load_error(
    prefix: &str,
    error: crate::module_runtime::ModuleLoadError,
) -> crate::module_runtime::ModuleLoadError {
    let wrapped = crate::module_runtime::ModuleLoadError::new(
        error.stage(),
        format!("{prefix}: {}", error.message()),
    );
    match error.error_constructor() {
        Some(error_constructor) => wrapped.with_error_constructor(error_constructor),
        None => wrapped,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ScriptExecutionReportSnapshotSignature {
    runs: usize,
    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    globals: usize,
    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    globals_snapshot_state: crate::types::ScriptGlobalsSnapshotState,
    observable_outputs: usize,
    subresource_network_records: usize,
    websocket_network_events: usize,
    websocket_lifecycle_events: usize,
}

impl ScriptExecutionReportSnapshotSignature {
    fn from_report(report: &ScriptExecutionReport) -> Self {
        Self {
            runs: report.runs().len(),
            #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
            globals: report.globals().len(),
            #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
            globals_snapshot_state: report.globals_snapshot_state(),
            observable_outputs: report.observable_output_items().len(),
            subresource_network_records: report.subresource_network_records().len(),
            websocket_network_events: report.websocket_network_events().len(),
            websocket_lifecycle_events: report.websocket_lifecycle_events().len(),
        }
    }
}

#[cfg(feature = "devtools-protocol")]
fn content_security_policy_violation_type(
    violation: &crate::content_security_policy::ContentSecurityPolicyUrlViolation,
) -> ContentSecurityPolicyViolationType {
    match violation.blocked_uri.as_str() {
        "inline" => ContentSecurityPolicyViolationType::Inline,
        "eval" => ContentSecurityPolicyViolationType::Eval,
        "wasm-eval" => ContentSecurityPolicyViolationType::WasmEval,
        "trusted-types-sink" => ContentSecurityPolicyViolationType::TrustedTypesSink,
        _ if violation.effective_directive == "trusted-types" => {
            ContentSecurityPolicyViolationType::TrustedTypesPolicy
        }
        _ => ContentSecurityPolicyViolationType::Url,
    }
}

enum RuntimeOwnedModuleScriptContinuation {
    Graph(ModuleScriptContinuation),
    Evaluation(ModuleScriptEvaluationContinuation),
}

enum PageOwnedScriptFailureClassification {
    LegacyMessageText,
    Typed {
        dynamic_kind: crate::dynamic_script_owner::DynamicScriptFailureKind,
        module_failure_policy: Option<crate::host::ModuleFailurePolicy>,
        error_constructor: Option<ScriptErrorConstructorKind>,
    },
}

impl PageOwnedScriptFailureClassification {
    fn from_prepared_script_error(
        script: &PreparedScript,
        error: &crate::script_vm::PreparedScriptExecutionError,
    ) -> Self {
        error.module_load_stage().map_or(
            PageOwnedScriptFailureClassification::LegacyMessageText,
            |stage| PageOwnedScriptFailureClassification::Typed {
                dynamic_kind:
                    crate::dynamic_script_owner::DynamicScriptOwner::module_load_failure_kind(
                        script, stage,
                    ),
                module_failure_policy: error.module_failure_policy(),
                error_constructor: error.error_constructor(),
            },
        )
    }

    fn from_module_load_error(
        script: &PreparedScript,
        error: &crate::module_runtime::ModuleLoadError,
    ) -> Self {
        let module_failure_policy = crate::host::ModuleFailurePolicy::for_module_load_error(error);
        PageOwnedScriptFailureClassification::Typed {
            dynamic_kind: crate::dynamic_script_owner::DynamicScriptOwner::module_load_failure_kind(
                script,
                error.stage(),
            ),
            module_failure_policy: Some(module_failure_policy),
            error_constructor: error.error_constructor(),
        }
    }
}

fn complete_prepared_script_execution_success(
    script: PreparedScript,
) -> PageOwnedScriptExecutionOutcome {
    PageOwnedScriptExecutionOutcome::without_page_code_or_event_dispatch(ScriptRun::executed(
        script.node_id,
        script.kind,
        script.mode,
        script.source_kind,
        script.url,
    ))
}

fn complete_prepared_script_execution_success_with_activity(
    script: PreparedScript,
    activity: crate::script_vm::PreparedScriptBodyActivity,
) -> PageOwnedScriptExecutionOutcome {
    PageOwnedScriptExecutionOutcome::from_prepared_script_activity(
        ScriptRun::executed(
            script.node_id,
            script.kind,
            script.mode,
            script.source_kind,
            script.url,
        ),
        activity,
    )
}

fn complete_prepared_script_execution_failure_report(
    script: PreparedScript,
    error: String,
) -> PageOwnedScriptExecutionOutcome {
    PageOwnedScriptExecutionOutcome::without_page_code_or_event_dispatch(ScriptRun::failed(
        script.node_id,
        script.kind,
        script.mode,
        script.source_kind,
        script.url,
        error,
    ))
}

fn complete_prepared_script_execution_failure_report_with_activity(
    script: PreparedScript,
    error: String,
    activity: crate::script_vm::PreparedScriptBodyActivity,
) -> PageOwnedScriptExecutionOutcome {
    PageOwnedScriptExecutionOutcome::from_prepared_script_activity(
        ScriptRun::failed(
            script.node_id,
            script.kind,
            script.mode,
            script.source_kind,
            script.url,
            error,
        ),
        activity,
    )
}

fn complete_prepared_script_execution_failure(
    vm: &mut ScriptVm,
    script: PreparedScript,
    completion_owner: ModuleScriptCompletionOwner,
    dynamic_script_owner_id: Option<DynamicScriptOwnerId>,
    error: String,
    failure_classification: PageOwnedScriptFailureClassification,
) -> PageOwnedScriptExecutionOutcome {
    if completion_owner.is_runtime_owned() {
        match failure_classification {
            PageOwnedScriptFailureClassification::Typed {
                dynamic_kind,
                module_failure_policy,
                error_constructor,
            } => vm.finish_runtime_owned_script_failure_with_kind(
                dynamic_script_owner_id,
                &script,
                &error,
                dynamic_kind,
                module_failure_policy,
                error_constructor,
            ),
            PageOwnedScriptFailureClassification::LegacyMessageText => {
                vm.finish_runtime_owned_script_failure(dynamic_script_owner_id, &script, &error);
            }
        }
    } else if vm.parser_owned_inline_importmap_reports_window_error_immediately(&script) {
        vm.report_parser_import_map_registration_failure_and_finish_algorithm_best_effort(
            &error,
            Some(script.url.as_str()),
        );
    } else if vm.parser_owned_module_reports_failure_immediately(&script) {
        let (module_failure_policy, error_constructor) = match failure_classification {
            PageOwnedScriptFailureClassification::Typed {
                module_failure_policy,
                error_constructor,
                ..
            } => (module_failure_policy, error_constructor),
            PageOwnedScriptFailureClassification::LegacyMessageText => (None, None),
        };
        vm.dispatch_parser_owned_module_failure_and_finish_settlement_best_effort(
            &script,
            &error,
            module_failure_policy,
            error_constructor,
        );
    } else {
        let (module_failure_policy, error_constructor) = match failure_classification {
            PageOwnedScriptFailureClassification::Typed {
                module_failure_policy,
                error_constructor,
                ..
            } => (module_failure_policy, error_constructor),
            PageOwnedScriptFailureClassification::LegacyMessageText => (None, None),
        };
        vm.enqueue_script_failure_lifecycle_work_best_effort(
            &script,
            &error,
            module_failure_policy,
            error_constructor,
        );
    }
    complete_prepared_script_execution_failure_report(script, error)
}

fn complete_page_owned_prepared_script_execution_failure_body(
    vm: &mut ScriptVm,
    script: PreparedScript,
    completion_owner: ModuleScriptCompletionOwner,
    dynamic_script_owner_id: Option<DynamicScriptOwnerId>,
    error: String,
    failure_classification: PageOwnedScriptFailureClassification,
    prepared_script_activity: crate::script_vm::PreparedScriptBodyActivity,
) -> PageOwnedScriptExecutionOutcome {
    let terminal_activity = if completion_owner.is_runtime_owned() {
        let (dynamic_kind, module_failure_policy, error_constructor) = match failure_classification
        {
            PageOwnedScriptFailureClassification::Typed {
                dynamic_kind,
                module_failure_policy,
                error_constructor,
            } => (dynamic_kind, module_failure_policy, error_constructor),
            PageOwnedScriptFailureClassification::LegacyMessageText => (
                crate::dynamic_script_owner::DynamicScriptOwner::legacy_message_failure_kind(
                    &script, &error,
                ),
                None,
                None,
            ),
        };
        vm.finish_runtime_owned_script_failure_body_with_kind(
            dynamic_script_owner_id,
            &script,
            &error,
            dynamic_kind,
            module_failure_policy,
            error_constructor,
        )
    } else if vm.parser_owned_inline_importmap_reports_window_error_immediately(&script) {
        vm.report_window_error_body_best_effort(&error, Some(script.url.as_str()), None);
        crate::script_vm::ScriptTerminalBodyActivity::EventDispatchAttempted
    } else if vm.parser_owned_module_reports_failure_immediately(&script) {
        let (module_failure_policy, error_constructor) = match failure_classification {
            PageOwnedScriptFailureClassification::Typed {
                module_failure_policy,
                error_constructor,
                ..
            } => (module_failure_policy, error_constructor),
            PageOwnedScriptFailureClassification::LegacyMessageText => (None, None),
        };
        vm.dispatch_current_prepared_script_error_body_best_effort(
            &script,
            &error,
            module_failure_policy,
            error_constructor,
        )
    } else {
        let (module_failure_policy, error_constructor) = match failure_classification {
            PageOwnedScriptFailureClassification::Typed {
                module_failure_policy,
                error_constructor,
                ..
            } => (module_failure_policy, error_constructor),
            PageOwnedScriptFailureClassification::LegacyMessageText => (None, None),
        };
        vm.enqueue_script_failure_lifecycle_work_best_effort(
            &script,
            &error,
            module_failure_policy,
            error_constructor,
        );
        crate::script_vm::ScriptTerminalBodyActivity::NoEventDispatch
    };

    complete_prepared_script_execution_failure_report_with_activity(
        script,
        error,
        prepared_script_activity,
    )
    .note_terminal_activity(terminal_activity)
}

async fn execute_prepared_script_on_script_execution_lane(
    local_executor: &JsLocalExecutor,
    loader: &ResourceRequestClient,
    vm: &mut ScriptVm,
    script: PreparedScript,
    mut runtime_script_claim: Option<DynamicScriptPageTaskClaim>,
    script_execution_disabled: bool,
) -> PageOwnedScriptExecutionOutcome {
    debug_assert!(
        is_on_script_execution_lane_for(local_executor),
        "prepared script execution must stay on the current script execution lane"
    );
    let dynamic_script_owner_id = runtime_script_claim
        .as_ref()
        .map(DynamicScriptPageTaskClaim::id);
    if script_execution_disabled {
        if let Some(claim) = runtime_script_claim.take() {
            vm.cancel_claimed_runtime_owned_script_load_delay_body(claim, &script);
        }
        return PageOwnedScriptExecutionOutcome::without_page_code_or_event_dispatch(
            ScriptRun::skipped(
                script.node_id,
                script.kind,
                script.mode,
                script.source_kind,
                script.url,
                ScriptSkipReason::ScriptExecutionDisabled,
            ),
        );
    }
    if script.kind == crate::types::ScriptKind::Module
        && let Some(claim) = runtime_script_claim.take()
    {
        vm.restore_runtime_owned_script_page_task_claim(claim);
    }
    let completion_owner = if vm.prepared_script_uses_runtime_owned_page_task_execution(&script) {
        ModuleScriptCompletionOwner::Runtime
    } else {
        ModuleScriptCompletionOwner::Parser
    };
    let execution_result = vm
        .run_prepared_script(loader, &script, dynamic_script_owner_id)
        .await;

    match execution_result {
        Ok(PreparedScriptExecutionOutcome::Completed(activity)) => {
            let mut outcome =
                complete_prepared_script_execution_success_with_activity(script.clone(), activity);
            if completion_owner.is_runtime_owned() {
                let terminal_activity = if let Some(claim) = runtime_script_claim.take() {
                    vm.finish_claimed_runtime_owned_script_success_body(claim, &script)
                } else if let Some(owner_id) = dynamic_script_owner_id {
                    vm.finish_runtime_owned_script_success_body(owner_id, &script)
                } else {
                    crate::script_vm::ScriptTerminalBodyActivity::NoEventDispatch
                };
                outcome = outcome.note_terminal_activity(terminal_activity);
            }
            outcome
        }
        Ok(PreparedScriptExecutionOutcome::DeferredModuleCompletion) => {
            complete_prepared_script_execution_success(script)
        }
        Ok(PreparedScriptExecutionOutcome::Dropped(activity)) => {
            if let Some(claim) = runtime_script_claim.take() {
                vm.cancel_claimed_runtime_owned_script_load_delay_body(claim, &script);
            } else if let Some(owner_id) = dynamic_script_owner_id {
                vm.cancel_runtime_owned_script_load_delay_body(&script, owner_id);
            }
            complete_prepared_script_execution_success_with_activity(script, activity)
        }
        Err(error) => {
            let prepared_script_activity = error.body_activity();
            let failure_classification =
                PageOwnedScriptFailureClassification::from_prepared_script_error(&script, &error);
            if let Some(claim) = runtime_script_claim.take() {
                let (module_failure_policy, error_constructor) = match failure_classification {
                    PageOwnedScriptFailureClassification::LegacyMessageText => (None, None),
                    PageOwnedScriptFailureClassification::Typed {
                        module_failure_policy,
                        error_constructor,
                        ..
                    } => (module_failure_policy, error_constructor),
                };
                let message = error.into_message();
                let terminal_activity = vm.finish_claimed_runtime_owned_script_failure_body(
                    claim,
                    &script,
                    &message,
                    module_failure_policy,
                    error_constructor,
                );
                return complete_prepared_script_execution_failure_report_with_activity(
                    script,
                    message,
                    prepared_script_activity,
                )
                .note_terminal_activity(terminal_activity);
            }
            complete_page_owned_prepared_script_execution_failure_body(
                vm,
                script,
                completion_owner,
                dynamic_script_owner_id,
                error.into_message(),
                failure_classification,
                prepared_script_activity,
            )
        }
    }
}

async fn execute_main_document_post_parse_body_on_owner_local_task(
    page_vm: &mut PageVm,
    selected_owner: MainDocumentPostParseOwner,
    work: MainDocumentPostParseWork,
) -> Result<PageOwnedMainDocumentPostParseBodyRun> {
    // CSP and script terminal work can synchronously enter page callbacks.
    // Keep body entry on a fresh owner-local task so V8 is not invoked from a
    // deep phase-one poll stack. The task-end checkpoint deliberately remains
    // outside this body-only boundary.
    let local_executor = page_vm.local_executor.clone();
    let mut page_vm_ref = AwaitedOwnerLocalPageVm::new(page_vm);
    run_named_owner_local_task(
        local_executor,
        "main-document post-parse body local task channel closed",
        async move {
            let page_vm = page_vm_ref.get_mut();
            page_vm.ensure_document_replacement_lifecycle_journal_is_valid()?;
            page_vm.request_pending_cross_document_navigation_termination();
            let body_started = Instant::now();
            let execution = page_vm
                .vm_mut()
                .execute_main_document_post_parse_body(selected_owner, work);
            page_vm.request_pending_cross_document_navigation_termination();
            Ok(PageOwnedMainDocumentPostParseBodyRun {
                execution,
                body_elapsed_ms: body_started.elapsed().as_millis(),
            })
        },
    )
    .await
}

async fn execute_connected_style_load_task_on_owner_local_task(
    loader: &ResourceRequestClient,
    page_vm: &mut PageVm,
    ready: crate::document_runtime::ReadyConnectedStyleLoad,
) -> Result<PageOwnedConnectedStyleLoadTaskRun> {
    // Style load/error handlers are page callbacks too. Dispatch them from a
    // fresh owner-local task so V8 does not inherit deep lifecycle poll stacks.
    let local_executor = page_vm.local_executor.clone();
    let mut page_vm_ref = AwaitedOwnerLocalPageVm::new(page_vm);
    let loader = loader.clone();
    run_named_owner_local_task(
        local_executor,
        "page-owned connected style load local task channel closed",
        async move {
            let page_vm = page_vm_ref.get_mut();
            let dispatch_started = Instant::now();
            let binding = ready.load_event_binding();
            let dispatched = page_vm.vm_mut().dispatch_connected_style_load(ready);
            page_vm.vm_mut().settle_connected_style_load(binding);
            if dispatched {
                page_vm.finish_selected_page_callback_task(&loader).await?;
            } else {
                page_vm.finish_selected_page_task_checkpoint()?;
            }
            let dispatch_elapsed_ms = dispatch_started.elapsed().as_millis();

            let lifecycle_started = Instant::now();
            page_vm
                .vm_mut()
                .prime_document_lifecycle_processing_and_record_stylesheet_network_results();
            let lifecycle_elapsed_ms = lifecycle_started.elapsed().as_millis();

            Ok(PageOwnedConnectedStyleLoadTaskRun {
                dispatch_elapsed_ms,
                lifecycle_elapsed_ms,
            })
        },
    )
    .await
}

async fn execute_page_owned_work_on_script_execution_lane(
    loader: &ResourceRequestClient,
    page_vm: &mut PageVm,
    work: PostParsePageOwnedWork,
) -> Result<parser_continuation::PostParsePageOwnedExecution> {
    debug_assert!(
        is_on_script_execution_lane_for(&page_vm.local_executor),
        "page-owned tasks must execute on the current script execution lane"
    );
    let lifecycle_work = match work {
        PostParsePageOwnedWork::Lifecycle(work) => *work,
        PostParsePageOwnedWork::DocumentScript(work)
        | PostParsePageOwnedWork::DocumentScriptWithStylesheetSnapshot { work, .. } => {
            let execution =
                page_owned_document_script::MainPageOwnedDocumentScriptOwner::new(page_vm, loader)
                    .run_work(*work)
                    .await?;
            return Ok(
                parser_continuation::PostParsePageOwnedExecution::document_script(execution),
            );
        }
    };
    let task_phase = lifecycle_work.phase_label();
    let cdp_nav_timing_enabled = moli_trace::cdp_nav_timing_enabled();
    if let Some(body) = MainDocumentLifecycleBody::from_post_parse_work(&lifecycle_work) {
        let task_started = Instant::now();
        let run = main_document_lifecycle_completion::execute_main_document_lifecycle_on_owner_local_task(
            page_vm,
            body,
        )
        .await?;
        let execution = run.completion;
        let target: MainDocumentLifecycleTargetEffect = execution.target();
        let callback: MainDocumentLifecycleCallbackEffect = execution.callback();
        tracing::debug!(
            kind = ?execution.kind(),
            owner = ?execution.owner(),
            ?target,
            ?callback,
            "reconciled typed main-document lifecycle execution"
        );
        match execution.into_followup() {
            MainDocumentLifecycleFollowup::None => {}
            MainDocumentLifecycleFollowup::ScheduleInternalLoading { task, ready_at } => {
                page_vm
                    .vm()
                    .schedule_page_internal_loading_task(task, ready_at)?;
            }
        }
        tracing::debug!(
            phase = task_phase,
            total_elapsed_ms = task_started.elapsed().as_millis(),
            checkpoint_elapsed_ms = run.checkpoint_elapsed_ms,
            lifecycle_task_elapsed_ms = run.lifecycle_task_elapsed_ms,
            lifecycle_elapsed_ms = run.lifecycle_elapsed_ms,
            "main-document lifecycle task completed"
        );
        return Ok(parser_continuation::PostParsePageOwnedExecution::ordinary(
            None,
        ));
    }

    let lifecycle_work = match lifecycle_work {
        PostParseLifecycleWork::AdvanceMainParserDeferredScripts {
            owner,
            initial_count: _,
        } => {
            let execution = page_vm
                .run_next_main_parser_deferred_script(loader, owner)
                .await?;
            return Ok(
                parser_continuation::PostParsePageOwnedExecution::main_parser_continuation(
                    execution,
                ),
            );
        }
        work => work,
    };
    if let PostParseLifecycleWork::DispatchConnectedStyleLoad(ready) = &lifecycle_work {
        let task_started = Instant::now();
        tracing::debug!(
            phase = task_phase,
            "executing page-owned connected style load task"
        );
        let run =
            execute_connected_style_load_task_on_owner_local_task(loader, page_vm, ready.clone())
                .await?;
        tracing::debug!(
            phase = task_phase,
            total_elapsed_ms = task_started.elapsed().as_millis(),
            dispatch_elapsed_ms = run.dispatch_elapsed_ms,
            lifecycle_elapsed_ms = run.lifecycle_elapsed_ms,
            "page-owned connected style load task completed"
        );
        if cdp_nav_timing_enabled {
            tracing::info!(
                target: "moli_cdp_nav_timing",
                phase = task_phase,
                total_elapsed_ms = task_started.elapsed().as_millis(),
                dispatch_elapsed_ms = run.dispatch_elapsed_ms,
                lifecycle_elapsed_ms = run.lifecycle_elapsed_ms,
                stage = "page_owned_connected_style_load_task_completed",
            );
        }
        Ok(parser_continuation::PostParsePageOwnedExecution::ordinary(
            None,
        ))
    } else {
        let task_started = Instant::now();
        tracing::debug!(phase = task_phase, "executing typed post-parse task body");
        let work = match MainDocumentPostParseWork::try_from_lifecycle(lifecycle_work) {
            Ok(work) => work,
            Err(work) => anyhow::bail!("post-parse work escaped its dedicated executor: {work:?}"),
        };
        let Some(selected_owner) = page_vm.vm().current_main_document_post_parse_owner() else {
            return Ok(
                parser_continuation::PostParsePageOwnedExecution::main_document_post_parse(
                    work.discarded_stale(None),
                ),
            );
        };
        let run = execute_main_document_post_parse_body_on_owner_local_task(
            page_vm,
            selected_owner,
            work,
        )
        .await?;
        tracing::debug!(
            phase = task_phase,
            total_elapsed_ms = task_started.elapsed().as_millis(),
            body_elapsed_ms = run.body_elapsed_ms,
            kind = run.execution.kind(),
            target = ?run.execution.target(),
            "typed post-parse task body completed"
        );
        if cdp_nav_timing_enabled {
            tracing::info!(
                target: "moli_cdp_nav_timing",
                phase = task_phase,
                total_elapsed_ms = task_started.elapsed().as_millis(),
                body_elapsed_ms = run.body_elapsed_ms,
                stage = "page_owned_post_parse_task_body_completed",
            );
        }
        Ok(
            parser_continuation::PostParsePageOwnedExecution::main_document_post_parse(
                run.execution,
            ),
        )
    }
}
