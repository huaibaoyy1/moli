impl PageVm {
    fn record_notified_module_script_graph_failure(
        &mut self,
        mut script_continuation: ModuleScriptContinuation,
        error: crate::module_runtime::ModuleLoadError,
    ) -> Option<DynamicScriptOwnerId> {
        let message = error.message().to_owned();
        let failure_classification = PageOwnedScriptFailureClassification::from_module_load_error(
            &script_continuation.script,
            &error,
        );
        let completion_owner = script_continuation.completion_owner();
        let dynamic_script_owner_id = script_continuation.dynamic_script_owner_id();
        let load_delay_binding = script_continuation.take_main_document_load_delay_binding();
        let settlement_script = script_continuation.script.clone();
        let (outcome, selected_runtime_terminal) = match (
            completion_owner.is_runtime_owned(),
            dynamic_script_owner_id,
            failure_classification,
        ) {
            (
                true,
                Some(id),
                PageOwnedScriptFailureClassification::Typed {
                    dynamic_kind,
                    module_failure_policy,
                    error_constructor,
                },
            ) if dynamic_kind.is_deferrable_module() => {
                self.vm_mut()
                    .record_runtime_owned_module_failure_for_selected_action(
                        id,
                        &script_continuation.script,
                        message.clone(),
                        dynamic_kind,
                        module_failure_policy,
                        error_constructor,
                    );
                (
                    complete_prepared_script_execution_failure_report(
                        script_continuation.script,
                        message,
                    ),
                    Some(id),
                )
            }
            (_, _, failure_classification) => (
                complete_prepared_script_execution_failure(
                    self.vm_mut(),
                    script_continuation.script,
                    completion_owner,
                    dynamic_script_owner_id,
                    message,
                    failure_classification,
                ),
                None,
            ),
        };
        if let Some(binding) = load_delay_binding {
            let _ = self
                .vm_mut()
                .enqueue_main_document_script_load_delay_settlement_best_effort(
                    &settlement_script,
                    binding,
                );
        }
        let run = outcome.into_run();
        self.report.runs.push(run);
        selected_runtime_terminal
    }

    /// Applies one native-module owner action as a bounded transaction: first
    /// record every graph failure, then synchronously settle only exact error
    /// terminals from that same action which DynamicScriptOwner says are now
    /// runnable. Remaining ordered failures retain stable residence and get a
    /// normal continuation signal.
    fn record_notified_module_script_graph_failures(
        &mut self,
        failures: impl IntoIterator<
            Item = (
                ModuleScriptContinuation,
                crate::module_runtime::ModuleLoadError,
            ),
        >,
    ) -> (bool, Vec<crate::dynamic_script_owner::DynamicScriptOwnerId>) {
        let mut completed = false;
        let mut selected_runtime_terminals = Vec::new();
        for (script_continuation, error) in failures {
            completed = true;
            if let Some(id) =
                self.record_notified_module_script_graph_failure(script_continuation, error)
            {
                selected_runtime_terminals.push(id);
            }
        }
        (completed, selected_runtime_terminals)
    }

    fn complete_notified_module_script_graph_failures(
        &mut self,
        failures: impl IntoIterator<
            Item = (
                ModuleScriptContinuation,
                crate::module_runtime::ModuleLoadError,
            ),
        >,
    ) -> bool {
        let (completed, selected_runtime_terminals) =
            self.record_notified_module_script_graph_failures(failures);
        if !selected_runtime_terminals.is_empty() {
            let _ = self
                .vm_mut()
                .settle_runtime_owned_module_failures_for_selected_action(
                    &selected_runtime_terminals,
                );
            self.vm_mut()
                .enqueue_immediate_runtime_script_work_if_needed();
        }
        completed
    }

    fn handle_immediate_native_module_owner_actions(&mut self, actions: NativeModuleOwnerActions) {
        let _ = self
            .complete_notified_module_script_graph_failures(actions.into_runtime_module_failures());
    }

    /// Body-only settlement for a graph terminal already selected from the
    /// ResourceCompletion source. Event dispatch and load-gate release are
    /// returned to that task's central completion coordinator.
    fn handle_immediate_native_module_owner_actions_body(
        &mut self,
        actions: NativeModuleOwnerActions,
    ) -> crate::script_vm::RuntimeOwnedModuleFailureBodySettlement {
        let (_, selected_runtime_terminals) = self
            .record_notified_module_script_graph_failures(actions.into_runtime_module_failures());
        if selected_runtime_terminals.is_empty() {
            return crate::script_vm::RuntimeOwnedModuleFailureBodySettlement::none();
        }
        let settlement = self
            .vm_mut()
            .settle_runtime_owned_module_failures_for_selected_action_body(
                &selected_runtime_terminals,
            );
        self.vm_mut()
            .enqueue_immediate_runtime_script_work_if_needed();
        settlement
    }

    fn handle_module_script_continuation_graph_advance(
        &mut self,
        advance: ModuleScriptContinuationGraphAdvance,
    ) -> Result<()> {
        let actions = self
            .vm_mut()
            .handle_module_script_graph_advance_for_owner(advance);
        self.handle_immediate_native_module_owner_actions(actions);
        Ok(())
    }

    fn take_ready_runtime_owned_module_script_continuation(
        &mut self,
    ) -> Option<RuntimeOwnedModuleScriptContinuation> {
        let actions = self
            .vm_mut()
            .drain_ready_runtime_owned_module_owner_actions()
            .ok()?;
        let (mut ready_scripts, mut ready_evaluations, runtime_failures) = actions.into_parts();
        let _ = self.complete_notified_module_script_graph_failures(runtime_failures);
        if let Some(script) = ready_scripts.pop() {
            return Some(RuntimeOwnedModuleScriptContinuation::Graph(script));
        }
        ready_evaluations
            .pop()
            .map(RuntimeOwnedModuleScriptContinuation::Evaluation)
    }

    fn reserve_module_script_evaluation_reaction_id(&mut self) -> u64 {
        let reaction_id = self.next_module_script_evaluation_reaction_id;
        self.next_module_script_evaluation_reaction_id = self
            .next_module_script_evaluation_reaction_id
            .wrapping_add(1);
        reaction_id
    }

    fn push_module_evaluation_continuation(
        &mut self,
        evaluation: ModuleScriptEvaluationContinuation,
    ) {
        self.vm_mut()
            .note_module_script_evaluation_suspended_for_owner(evaluation);
    }

    fn has_ready_runtime_owned_module_script_continuation_work(&mut self) -> bool {
        self.vm_mut().has_ready_runtime_owned_module_owner_actions()
    }

    #[cfg(test)]
    fn has_pending_parser_owned_module_script(&self) -> bool {
        self.vm().has_pending_parser_owned_module_script()
    }

    #[cfg(test)]
    fn has_pending_parser_owned_module_fetch(&self) -> bool {
        self.vm().has_pending_parser_owned_module_fetch()
    }

    #[cfg(test)]
    fn has_pending_runtime_owned_module_graph(&mut self) -> bool {
        self.vm_mut()
            .has_pending_runtime_owned_module_script_graph()
    }

    #[cfg(test)]
    fn has_pending_runtime_owned_module_evaluation(&mut self) -> bool {
        self.vm_mut()
            .has_pending_runtime_owned_module_script_evaluation()
    }

    #[cfg(test)]
    fn has_pending_module_fetch_for_target_stage(&mut self) -> bool {
        self.has_pending_parser_owned_module_fetch()
            || (!matches!(self.target_stage, PageVmInitStage::DomContentLoaded)
                && (self.has_pending_runtime_owned_module_graph()
                    || self.vm().has_inflight_dynamic_module_fetch()))
    }

    #[cfg(test)]
    fn has_pending_module_script_for_target_stage(&mut self) -> bool {
        // Parser-owned defer/module-defer is released by the post-parse
        // PendingScript marker. Its lifecycle token is a DCL gate, not a signal
        // that a command wait owns the next transition. Concrete module tasks
        // remain authoritative.
        self.vm().document_runtime.dom_content_loaded_dispatched()
            && !matches!(self.target_stage, PageVmInitStage::DomContentLoaded)
            && (self.has_pending_runtime_owned_module_graph()
                || self.has_pending_runtime_owned_module_evaluation())
    }

    async fn run_ready_runtime_owned_module_script_continuation(
        &mut self,
        loader: &ResourceRequestClient,
    ) -> Result<bool> {
        let Some(continuation) = self.take_ready_runtime_owned_module_script_continuation() else {
            return Ok(false);
        };

        match continuation {
            RuntimeOwnedModuleScriptContinuation::Graph(script_continuation) => {
                let _ = self
                    .finish_ready_completed_module_script(
                        loader,
                        script_continuation,
                        ParserModuleTerminalDisposition::CompleteWithinModuleSettlement,
                    )
                    .await?;
            }
            RuntimeOwnedModuleScriptContinuation::Evaluation(evaluation) => {
                let _ = self
                    .run_ready_module_evaluation_completion(
                        loader,
                        Some(evaluation),
                        ParserModuleTerminalDisposition::CompleteWithinModuleSettlement,
                    )
                    .await?;
            }
        }
        Ok(true)
    }

    fn start_module_script_graph_evaluation(
        &mut self,
        graph: &crate::module_runtime::ModuleGraphHandle,
    ) -> std::result::Result<ModuleScriptEvaluationStart, ModuleScriptEvaluationStartFailure> {
        // Duplicate parser-owned module scripts share the evaluated module map
        // entry, but each script still needs its own load/finalize path below.
        if self
            .vm()
            .document_runtime
            .native_module_entry_state(graph.root_entry)
            == crate::module_runtime::ModuleMapEntryState::Evaluated
        {
            return Ok(ModuleScriptEvaluationStart::Completed(
                crate::script_vm::PreparedScriptBodyActivity::NotEntered,
            ));
        }
        self.vm_mut()
            .instantiate_native_module_graph(graph)
            .map_err(|error| {
                ModuleScriptEvaluationStartFailure::new(
                    wrap_native_esm_module_load_error("NativeEsmInstantiateFailed", error),
                    crate::script_vm::PreparedScriptBodyActivity::NotEntered,
                )
            })?;
        if let Some(promise) = self
            .vm_mut()
            .evaluate_native_module_graph(graph.root_entry)
            .map_err(|error| {
                ModuleScriptEvaluationStartFailure::new(
                    wrap_native_esm_module_load_error("NativeEsmEvaluateFailed", error),
                    crate::script_vm::PreparedScriptBodyActivity::Entered,
                )
            })?
        {
            let reaction_id = self.reserve_module_script_evaluation_reaction_id();
            self.vm_mut()
                .attach_native_module_script_evaluation_reactions(reaction_id, promise)
                .map_err(|error| {
                    ModuleScriptEvaluationStartFailure::new(
                        wrap_native_esm_module_load_error("NativeEsmEvaluateFailed", error),
                        crate::script_vm::PreparedScriptBodyActivity::Entered,
                    )
                })?;
            return Ok(ModuleScriptEvaluationStart::Pending {
                root_entry: graph.root_entry,
                reaction_id,
            });
        }
        Ok(ModuleScriptEvaluationStart::Completed(
            crate::script_vm::PreparedScriptBodyActivity::Entered,
        ))
    }

    #[cfg(test)]
    fn has_ready_page_websocket_task_for_test(&mut self) -> bool {
        let current_document = self.document_lifecycle.identity().document;
        self.page_task_executor_sources_for_test()
            .next_runnable_websocket_at_for_executor_test(current_document)
            .is_some()
    }

    #[cfg(test)]
    async fn wait_for_page_websocket_task_for_test(&mut self) -> bool {
        loop {
            if self.has_ready_page_websocket_task_for_test() {
                return true;
            }
            self.page_task_queue.wait_for_page_runtime_wake().await;
        }
    }

    /// Execute one exact WebSocket task through the production selected-task
    /// dispatcher and return only the output it produced.
    ///
    /// Browser-context producer lanes are deliberately outside this helper.
    /// Direct fixtures that create SharedWorker or ServiceWorker work must
    /// admit those lanes explicitly before selecting the resident WebSocket
    /// task.
    #[cfg(test)]
    pub(super) async fn run_exact_page_websocket_selected_task_for_test(
        &mut self,
    ) -> Result<Option<RendererOwnerResourceActivitySource>> {
        let current_document = self.document_lifecycle.identity().document;
        let sources = self.page_task_executor_sources_for_test();
        if let Some(task) = sources.take_scheduler_task_for_executor_test(|descriptor| {
            matches!(
                descriptor,
                crate::page_task_queue::RendererPageReadyDescriptor::WebSocket {
                    owner,
                    readiness,
                    ..
                } if matches!(
                    readiness,
                    crate::page_task_queue::RendererPageWebSocketReadiness::Ready
                ) || owner.root_document() != current_document
            )
        }) {
            let crate::page_task_queue::RendererPageSchedulerTask::WebSocket(task) = task else {
                unreachable!("WebSocket descriptor must dequeue its own typed source")
            };
            let outcome = self.apply_selected_page_websocket_turn(task)?;
            let action = outcome.action;
            let produced_output = !matches!(
                action.target_effect,
                crate::page_task_queue::PageWebSocketTargetEffect::ParkedForReadableBackpressure
            );
            let loader = self.request_client.clone();
            self.finish_selected_page_task_completion(action.into_page_task_completion(), &loader)
                .await?;
            return Ok(produced_output.then_some(RendererOwnerResourceActivitySource::WebSocket));
        }
        Ok(None)
    }

    #[cfg(test)]
    fn should_wait_for_runtime_owned_work(
        &self,
        include_post_domcontentloaded_runtime_work: bool,
    ) -> bool {
        include_post_domcontentloaded_runtime_work
            || !matches!(self.target_stage, PageVmInitStage::DomContentLoaded)
    }

    /// Execute one due timer through the production selected-task dispatcher.
    ///
    /// This helper belongs only to timer-focused direct PageVm fixtures. It
    /// does not compare timers with another source or participate in lifecycle
    /// task selection.
    #[cfg(test)]
    async fn run_one_due_timer_selected_task_for_test(
        &mut self,
        loader: &ResourceRequestClient,
    ) -> Result<bool> {
        let Some(crate::page_task_queue::RendererPageReadyDescriptor::Timer {
            deadline,
            selection,
        }) = self.due_page_timer_ready_descriptor(
            crate::page_task_queue::RendererPageTimerSelection::AnyReady,
        )
        else {
            return Ok(false);
        };
        Box::pin(self.apply_selected_page_scheduler_task(
            crate::page_task_queue::RendererPageSchedulerTask::Timer {
                deadline,
                selection,
            },
            loader,
        ))
        .await?;
        Ok(true)
    }

    /// Advance one child semantic action from the production stable sources in
    /// direct PageVm fixtures that do not own a full RendererOwner loop.
    #[cfg(test)]
    pub(in crate::runtime) async fn run_next_child_frame_task_source_for_semantic_test(
        &mut self,
    ) -> Option<crate::frame_owner_model::ChildFrameSemanticTurnKind> {
        use crate::frame_owner_model::ChildFrameSemanticTurnKind;

        let loader = self.request_client.clone();

        if self
            .run_child_realm_materialization_body_for_test()
            .expect("child realm materialization prerequisite should succeed")
            .is_some()
        {
            return Some(ChildFrameSemanticTurnKind::RealmMaterialization);
        }
        if self
            .run_child_navigation_commit_body_for_test()
            .expect("typed child navigation-commit body should succeed")
            .is_some()
        {
            return Some(ChildFrameSemanticTurnKind::NavigationCommit);
        }
        if self
            .run_exact_selected_page_task_for_test(
                PageSelectedTaskTestSelector::ChildDocumentLifecycle,
                &loader,
            )
            .await
            .expect("typed child lifecycle executor turn should succeed")
        {
            return Some(ChildFrameSemanticTurnKind::DocumentLifecycle);
        }
        if self
            .run_exact_selected_page_task_for_test(
                PageSelectedTaskTestSelector::ChildDocumentScriptReady,
                &loader,
            )
            .await
            .expect("typed child DocumentScriptReady executor turn should succeed")
        {
            return Some(ChildFrameSemanticTurnKind::DocumentScriptReady);
        }
        if self
            .run_exact_selected_page_task_for_test(
                PageSelectedTaskTestSelector::ChildHostLoad,
                &loader,
            )
            .await
            .expect("typed child HostLoad selected task should succeed")
        {
            return Some(ChildFrameSemanticTurnKind::HostLoad);
        }
        if self
            .run_exact_selected_page_task_for_test(
                PageSelectedTaskTestSelector::ChildParserModuleRootStart,
                &loader,
            )
            .await
            .expect("typed child parser module root selected task should succeed")
        {
            return Some(ChildFrameSemanticTurnKind::ParserModuleRootStart);
        }
        if self
            .run_exact_selected_page_task_for_test(
                PageSelectedTaskTestSelector::ChildClassicScriptSourceLoad,
                &loader,
            )
            .await
            .expect("typed child classic source-load selected task should succeed")
        {
            return Some(ChildFrameSemanticTurnKind::ClassicScriptSourceLoad);
        }
        None
    }

}
