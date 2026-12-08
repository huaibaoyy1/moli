impl PageVm {
    pub(super) fn replay_pending_owner_wakes_after_attach(
        &mut self,
        has_page_task_source: bool,
    ) -> bool {
        let Some(owner_wake) = self.runtime_hooks.owner_wake.clone() else {
            return false;
        };
        let mut replayed = false;
        if has_page_task_source {
            owner_wake.signal_scheduler_continuation();
            tracing::debug!(
                page_id = self.page_id.as_u64(),
                "replayed durable Page-source wake after page attachment"
            );
            replayed = true;
        }
        replayed
    }

    pub(in crate::runtime) fn child_frame_lifecycle_work_is_complete(&self) -> bool {
        !self.vm().has_pending_location_navigation()
            && !self.vm().has_pending_child_frame_realm_materialization()
            && !self.vm().has_pending_child_document_lifecycle()
            && !self.vm().has_pending_lightweight_popup_resource_loads()
    }

    #[cfg(test)]
    pub(super) async fn wait_for_page_work_arrival_without_timeout(
        &mut self,
        include_post_domcontentloaded_runtime_work: bool,
    ) -> bool {
        self.wait_for_page_work_arrival_without_timeout_with_timer_policy(
            include_post_domcontentloaded_runtime_work,
            true,
        )
        .await
    }

    #[cfg(test)]
    async fn wait_for_lifecycle_blocking_page_work_arrival_without_timeout(
        &mut self,
        include_post_domcontentloaded_runtime_work: bool,
    ) -> bool {
        self.wait_for_page_work_arrival_without_timeout_with_timer_policy(
            include_post_domcontentloaded_runtime_work,
            include_post_domcontentloaded_runtime_work,
        )
        .await
    }

    #[cfg(test)]
    async fn wait_for_document_style_progress_without_timeout(&mut self) -> bool {
        let PageVm {
            vm,
            page_task_queue,
            ..
        } = self;
        vm.as_mut()
            .expect("PageVm must retain a live ScriptVm until drop")
            .document_runtime
            .wait_for_document_processing_wake_source(page_task_queue)
            .await
            .is_some()
    }

    #[cfg(test)]
    async fn wait_for_page_work_arrival_without_timeout_with_timer_policy(
        &mut self,
        include_post_domcontentloaded_runtime_work: bool,
        include_timer_work: bool,
    ) -> bool {
        let wait_for_runtime_owned_module_work =
            self.should_wait_for_runtime_owned_work(include_post_domcontentloaded_runtime_work);
        if include_timer_work && self.vm().has_ready_timeout() {
            return true;
        }
        if self.has_ready_page_networking_task() {
            return true;
        }
        if self.has_ready_parser_owned_document_script_action() {
            return true;
        }
        if wait_for_runtime_owned_module_work
            && self.has_ready_runtime_owned_module_script_continuation_work()
        {
            return true;
        }
        if self.vm().has_ready_dynamic_module_job() {
            return true;
        }
        if wait_for_runtime_owned_module_work && self.vm().has_pending_native_module_job() {
            return true;
        }
        if wait_for_runtime_owned_module_work
            && self.vm_mut().has_runnable_runtime_script_work_now()
        {
            return true;
        }
        if self.page_task_queue.complete_ready_source_loads() {
            return true;
        }
        if self.vm().has_ready_dynamic_module_job() {
            return true;
        }
        if self
            .vm()
            .document_runtime
            .has_pending_document_write_stylesheet_blocked_script()
        {
            return self
                .wait_for_document_style_progress_without_timeout()
                .await;
        }
        if self
            .vm()
            .document_runtime
            .has_pending_document_write_external_script_load()
            || self.vm().has_pending_child_document_lifecycle()
            || self.vm().has_pending_lightweight_popup_resource_loads()
            || self.has_pending_module_script_for_target_stage()
        {
            let timer_deadline = include_timer_work
                .then(|| self.vm().next_timeout_deadline())
                .flatten();
            let PageVm {
                page_task_queue, ..
            } = self;
            let pending_task_source_load = page_task_queue.pending_task_source_load();
            return tokio::select! {
                biased;
                arrived = page_task_queue.wait_for_injected_task_arrival_without_timeout() => arrived,
                arrived = wait_for_page_task_source_load_arrival(pending_task_source_load) => arrived,
                _ = wait_for_page_timer_deadline(timer_deadline) => true,
            };
        }
        let pending_task_source_load = self.page_task_queue.pending_task_source_load();
        let timer_deadline = include_timer_work
            .then(|| self.vm().next_timeout_deadline())
            .flatten();
        tokio::select! {
            biased;
            arrived = self.page_task_queue.wait_for_injected_task_arrival_without_timeout() => arrived,
            arrived = wait_for_page_task_source_load_arrival(pending_task_source_load) => arrived,
            _ = wait_for_page_timer_deadline(timer_deadline) => true,
        }
    }

    #[cfg(test)]
    async fn handle_post_parse_lifecycle_advance_on_named_owner_lane(
        &mut self,
        stage: PageVmInitStage,
        advance: PostParseLifecycleAdvance,
    ) -> Result<PostParseLifecycleLoopAdvance> {
        match advance {
            PostParseLifecycleAdvance::PageOwnedTask(mut task) => {
                let request_client = self.request_client.clone();
                self.execute_ordinary_post_parse_page_owned_task_on_named_owner_lane(
                    &request_client,
                    task.take_work_for_execution(),
                )
                .await?;
                if self.vm().has_pending_location_navigation() {
                    return Ok(PostParseLifecycleLoopAdvance::Complete(
                        PostParseLifecycleCompletionAction::TriggeredNavigation,
                    ));
                }
                Ok(PostParseLifecycleLoopAdvance::Continue(Box::new(Some(
                    *task,
                ))))
            }
            PostParseLifecycleAdvance::NeedsContinuation => {
                Ok(PostParseLifecycleLoopAdvance::Continue(Box::new(None)))
            }
            PostParseLifecycleAdvance::AwaitProgress => {
                let wait_for_runtime_owned_work =
                    !matches!(stage, PageVmInitStage::DomContentLoaded);
                self.admit_ready_parser_owned_document_script_action();
                let request_client = self.request_client.clone();
                if self
                    .run_one_oldest_ready_page_task_on_owner_lane_for_test(&request_client)
                    .await?
                {
                    return Ok(PostParseLifecycleLoopAdvance::Continue(Box::new(None)));
                }
                let _ = self
                    .wait_for_lifecycle_blocking_page_work_arrival_without_timeout(
                        wait_for_runtime_owned_work,
                    )
                    .await;
                Ok(PostParseLifecycleLoopAdvance::Continue(Box::new(None)))
            }
            PostParseLifecycleAdvance::Complete(completion_action) => {
                Ok(PostParseLifecycleLoopAdvance::Complete(completion_action))
            }
        }
    }

    #[cfg(test)]
    async fn drive_post_parse_lifecycle_loop_on_named_owner_lane(
        &mut self,
        stage: PageVmInitStage,
        lifecycle_driver: crate::script_vm::PostParseLifecycleDriver,
    ) -> Result<PostParseLifecycleCompletionAction> {
        let mut completed_task = None;
        let wait_for_runtime_owned_module_work =
            !matches!(stage, PageVmInitStage::DomContentLoaded);
        loop {
            let wait_for_child_browsing_context_work =
                !matches!(stage, PageVmInitStage::DomContentLoaded);
            let pending_module_script_for_target_stage =
                self.has_pending_module_script_for_target_stage();
            let pending_runtime_native_job = wait_for_runtime_owned_module_work
                && self.vm().document_runtime.dom_content_loaded_dispatched()
                && (self.vm_mut().has_pending_native_module_job()
                    || self.vm_mut().has_ready_native_module_owner_actions());
            if pending_module_script_for_target_stage || pending_runtime_native_job {
                let ms_to_next = self.vm().ms_to_next_timeout();
                match ms_to_next {
                    Some(0) => {
                        if self.has_pending_module_fetch_for_target_stage() {
                            let _ = self
                                .wait_for_lifecycle_blocking_page_work_arrival_without_timeout(
                                    wait_for_runtime_owned_module_work,
                                )
                                .await;
                        }
                    }
                    Some(ms_to_next) => {
                        let sleep_for = std::time::Duration::from_millis(ms_to_next);
                        tokio::select! {
                            arrived = self.wait_for_lifecycle_blocking_page_work_arrival_without_timeout(wait_for_runtime_owned_module_work) => {
                                if !arrived {
                                    tokio::time::sleep(sleep_for).await;
                                }
                            }
                            _ = tokio::time::sleep(sleep_for) => {}
                        }
                    }
                    None => {
                        let _ = self
                            .wait_for_lifecycle_blocking_page_work_arrival_without_timeout(
                                wait_for_runtime_owned_module_work,
                            )
                            .await;
                    }
                }
                continue;
            }
            let wait_for_load_event_delaying_subresources = wait_for_runtime_owned_module_work
                && self.vm().document_runtime.dom_content_loaded_dispatched()
                && self
                    .vm()
                    .has_pending_load_event_delaying_subresource_requests();
            if self
                .vm()
                .document_runtime
                .has_pending_document_write_stylesheet_blocked_script()
            {
                let _ = self
                    .wait_for_document_style_progress_without_timeout()
                    .await;
                continue;
            }
            if self
                .vm()
                .document_runtime
                .has_pending_document_write_external_script_load()
                || wait_for_load_event_delaying_subresources
                || (wait_for_child_browsing_context_work
                    && (self.vm().has_pending_child_document_lifecycle()
                        || self.vm().has_pending_lightweight_popup_resource_loads()))
            {
                let _ = self
                    .wait_for_lifecycle_blocking_page_work_arrival_without_timeout(
                        wait_for_runtime_owned_module_work,
                    )
                    .await;
                continue;
            }
            let request_client = self.request_client.clone();
            let advance = {
                let PageVm {
                    vm,
                    page_task_queue,
                    report,
                    ..
                } = self;
                vm.as_mut()
                    .expect("PageVm must retain a live ScriptVm until drop")
                    .advance_post_parse_lifecycle(
                        &request_client,
                        page_task_queue,
                        report,
                        lifecycle_driver,
                        completed_task.take(),
                    )
                    .await
                    .map_err(|message| anyhow::anyhow!(message))?
            };
            match self
                .handle_post_parse_lifecycle_advance_on_named_owner_lane(stage, advance)
                .await?
            {
                PostParseLifecycleLoopAdvance::Continue(task) => {
                    completed_task = *task;
                }
                PostParseLifecycleLoopAdvance::Complete(completion_action) => {
                    break Ok(completion_action);
                }
            }
        }
    }

    async fn finish_post_parse_lifecycle_completion_on_named_owner_lane(
        &mut self,
        stage: PageVmInitStage,
        started: Instant,
        completion_action: PostParseLifecycleCompletionAction,
    ) -> Result<()> {
        #[cfg(test)]
        let triggered_navigation = matches!(
            completion_action,
            PostParseLifecycleCompletionAction::TriggeredNavigation
        );
        #[cfg(not(test))]
        let triggered_navigation = false;
        if !triggered_navigation {
            let milestone = renderer_document_lifecycle_milestone_for_stage(stage);
            match self.document_lifecycle_wait_outcome(milestone) {
                RendererDocumentLifecycleWaitOutcome::Reached(_) => {}
                RendererDocumentLifecycleWaitOutcome::Interrupted(termination) => {
                    anyhow::bail!(
                        "renderer document lifecycle was interrupted before {milestone:?}: {:?}",
                        termination.reason
                    );
                }
                RendererDocumentLifecycleWaitOutcome::Pending => {
                    anyhow::bail!(
                        "post-parse lifecycle completed without renderer {milestone:?} milestone"
                    );
                }
            }
        }
        match completion_action {
            #[cfg(test)]
            PostParseLifecycleCompletionAction::TriggeredNavigation => {}
            PostParseLifecycleCompletionAction::ReturnAtStage(reached_stage) => {
                tracing::debug!(
                    phase = "stage done",
                    stage = ?stage,
                    reached_stage,
                    elapsed_ms = started.elapsed().as_millis(),
                    "returning at lifecycle stage"
                );
            }
            PostParseLifecycleCompletionAction::Finalize(finalization) => {
                tracing::debug!(
                    phase = "post-parse lifecycle queue",
                    defer_count = finalization.defer_count(),
                    async_count = finalization.async_count(),
                    detached_count = finalization.detached_count(),
                    elapsed_ms = finalization.elapsed_ms(),
                    "post-parse lifecycle queue drained"
                );
                tracing::debug!(
                    phase = "detached scripts",
                    elapsed_ms = started.elapsed().as_millis(),
                    "detached scripts recorded"
                );
                tracing::debug!(
                    phase = "completed",
                    stage = ?stage,
                    elapsed_ms = started.elapsed().as_millis(),
                    "page VM creation completed"
                );
            }
        }
        Ok(())
    }

    async fn execute_parser_owned_classic_script_body_on_current_lane(
        &mut self,
        loader: &ResourceRequestClient,
        execution_context: ParserOwnedClassicScriptExecutionContext,
        script: Box<PreparedScript>,
    ) -> parser_deferred_classic::MainParserDeferredClassicBodyExecution {
        let _ = self
            .vm_mut()
            .document_runtime
            .mark_script_already_started_by_node_id(script.node_id);
        let (run, script_element_event, evaluation, body_activity) = if self
            .script_execution_disabled()
        {
            (
                ScriptRun::skipped(
                    script.node_id,
                    script.kind,
                    script.mode,
                    script.source_kind,
                    script.url.clone(),
                    ScriptSkipReason::ScriptExecutionDisabled,
                ),
                None,
                crate::script_vm::ParserOwnedClassicScriptEvaluationSettlement::NotSettled,
                crate::script_vm::PreparedScriptBodyActivity::NotEntered,
            )
        } else {
            let execution_report = self
                .vm_mut()
                .run_parser_owned_classic_script_without_blocker_wait(
                    loader,
                    &script,
                    &execution_context,
                )
                .await;
            let (execution_result, script_element_event, evaluation, body_activity) =
                execution_report.into_parts();
            let run = match execution_result {
                Ok(()) => ScriptRun::executed(
                    script.node_id,
                    script.kind,
                    script.mode,
                    script.source_kind,
                    script.url.clone(),
                ),
                Err(error) => {
                    let error = error.into_message();
                    if script_element_event.is_none() {
                        if self
                            .vm_mut()
                            .parser_owned_inline_importmap_reports_window_error_immediately(&script)
                        {
                            self.vm_mut()
                                .report_parser_import_map_registration_failure_and_finish_algorithm_best_effort(
                                    &error,
                                    Some(script.url.as_str()),
                                );
                        } else {
                            self.vm_mut()
                                .enqueue_script_failure_lifecycle_work_best_effort(
                                    &script, &error, None, None,
                                );
                        }
                    }
                    ScriptRun::failed(
                        script.node_id,
                        script.kind,
                        script.mode,
                        script.source_kind,
                        script.url.clone(),
                        error,
                    )
                }
            };
            (run, script_element_event, evaluation, body_activity)
        };
        let navigation_triggered = self.vm_mut().has_pending_location_navigation();
        let completion = ParserOwnedClassicScriptCompletion::after_execution(
            execution_context,
            script_element_event,
            evaluation,
        );
        parser_deferred_classic::MainParserDeferredClassicBodyExecution::new(
            run,
            navigation_triggered,
            completion,
            body_activity,
        )
    }

    pub(super) async fn execute_parser_owned_classic_script_on_current_lane(
        &mut self,
        loader: &ResourceRequestClient,
        execution_context: ParserOwnedClassicScriptExecutionContext,
        script: Box<PreparedScript>,
    ) -> (ScriptRun, bool, ParserOwnedClassicScriptCompletion) {
        let execution = self
            .execute_parser_owned_classic_script_body_on_current_lane(
                loader,
                execution_context,
                script,
            )
            .await;
        self.vm_mut()
            .prime_document_lifecycle_processing_and_record_stylesheet_network_results();
        let (run, navigation_triggered, completion, _) = execution.into_parts();
        (run, navigation_triggered, completion)
    }

    async fn execute_main_parser_deferred_classic_script_body_on_current_lane(
        &mut self,
        loader: &ResourceRequestClient,
        script: Box<PreparedScript>,
    ) -> parser_deferred_classic::MainParserDeferredClassicBodyExecution {
        self.execute_parser_owned_classic_script_body_on_current_lane(
            loader,
            ParserOwnedClassicScriptExecutionContext::Deferred,
            script,
        )
        .await
    }

    /// Executes a parse-time task directly on the runtime's live document.
    ///
    /// The runtime already owns the DomHost (single-DOM authority). Before
    /// executing any V8 code, we run custom-element upgrades for nodes the
    /// parser may have created since the last script execution.
    pub(super) async fn execute_parse_time_on_existing_live_document_on_named_owner_local_task(
        &mut self,
        execution: ParseTimeLiveExecution,
    ) -> Result<ParseTimeLiveExecutionOutcome> {
        let request_client = self.request_client.clone();
        debug_assert!(
            is_on_named_owner_execution_lane_for(&self.local_executor),
            "parse-time bridge execution must stay on the matching named owner lane"
        );
        let local_executor = self.local_executor.clone();
        let mut page_vm_ref = AwaitedOwnerLocalPageVm::new(self);
        run_named_owner_local_task(
            local_executor,
            "phase-one page-vm local task channel closed",
            async move {
                let page_vm = page_vm_ref.get_mut();
                // Parser-created iframe/frame hosts need to be visible to parse-time inline
                // scripts before the parser hands control back to runtime-wide resync points.
                page_vm.vm_mut().resync_child_browsing_contexts();

                // Run late-definition upgrades before parser-connected V8 execution.
                page_vm
                    .vm_mut()
                    .upgrade_late_defined_custom_elements_after_parser_checkpoint()?;

                let (
                    run,
                    navigation_triggered,
                    parser_owned_classic_script_completion,
                    main_parser_completion,
                ) = match execution {
                    ParseTimeLiveExecution::ParserOwnedClassicScript {
                        execution_context,
                        script,
                    } => {
                        let (run, navigation_triggered, completion) = page_vm
                            .execute_parser_owned_classic_script_on_current_lane(
                                &request_client,
                                execution_context,
                                script,
                            )
                            .await;
                        (
                            Some(run),
                            navigation_triggered,
                            Some(completion),
                            None,
                        )
                    }
                    ParseTimeLiveExecution::ConnectedStyleLoad { ready } => {
                        let binding = ready.load_event_binding();
                        let dispatched =
                            page_vm.vm_mut().dispatch_connected_style_load(ready);
                        page_vm.vm_mut().settle_connected_style_load(binding);
                        if dispatched {
                            page_vm
                                .finish_selected_page_callback_task(&request_client)
                                .await?;
                        } else {
                            page_vm.finish_selected_page_task_checkpoint()?;
                        }
                        let navigation_triggered =
                            page_vm.vm_mut().has_pending_location_navigation();
                        (None, navigation_triggered, None, None)
                    }
                    ParseTimeLiveExecution::PageOwnedDocumentScript {
                        lane,
                        script,
                        load_delay_binding,
                    } => {
                        let execution =
                            page_owned_document_script::MainPageOwnedDocumentScriptOwner::new(
                                page_vm,
                                &request_client,
                            )
                            .run_work(
                                crate::document_script_scheduler::PageOwnedDocumentScriptWork::parser_async_script(
                                    lane,
                                    *script,
                                    load_delay_binding,
                                ),
                            )
                            .await?;
                        let run = page_vm
                            .finish_main_page_owned_document_script_execution(execution)?;
                        let navigation_triggered =
                            page_vm.vm_mut().has_pending_location_navigation();
                        (Some(run), navigation_triggered, None, None)
                    }
                    ParseTimeLiveExecution::PageOwnedWork { work } => {
                        let execution = execute_page_owned_work_on_script_execution_lane(
                            &request_client,
                            page_vm,
                            *work,
                        )
                        .await?;
                        let (run, parser_completion) = match execution {
                            parser_continuation::PostParsePageOwnedExecution::Ordinary(
                                run,
                            ) => (run, None),
                            parser_continuation::PostParsePageOwnedExecution::DocumentScript(
                                execution,
                            ) => {
                                let run = page_vm
                                    .finish_main_page_owned_document_script_execution(execution)?;
                                (Some(run), None)
                            }
                            parser_continuation::PostParsePageOwnedExecution::MainDocumentPostParse(
                                execution,
                            ) => {
                                page_vm.finish_main_document_post_parse_execution(execution)?;
                                (None, None)
                            }
                            parser_continuation::PostParsePageOwnedExecution::MainParserContinuation(
                                execution,
                            ) => {
                                let (run, completion) = execution.into_parts();
                                (run, Some(completion))
                            }
                        };
                        let navigation_triggered =
                            page_vm.vm_mut().has_pending_location_navigation();
                        (
                            run,
                            navigation_triggered,
                            None,
                            parser_completion,
                        )
                    }
                };
                let navigation_triggered = if navigation_triggered
                    && page_vm.vm().has_pending_javascript_location_navigation()
                {
                    match page_vm.follow_pending_javascript_location_navigation_if_present(
                        PageVmInitStage::Load,
                    )? {
                        PageVmFollowNavigationTurnOutcome::Completed => false,
                        PageVmFollowNavigationTurnOutcome::PostParseLifecycle { .. } => {
                            unreachable!(
                                "javascript: location navigation cannot start post-parse lifecycle"
                            )
                        }
                        PageVmFollowNavigationTurnOutcome::Download(_) => true,
                        PageVmFollowNavigationTurnOutcome::TriggeredNavigation { .. } => true,
                    }
                } else {
                    navigation_triggered
                };
                if let Some(run) = run {
                    page_vm.report.runs.push(run);
                }
                // Parse-time scripts and page-owned tasks can retarget iframe/frame hosts inside
                // the live runtime after the pre-execution resync point. Refresh the child
                // browsing-context store again before control returns to later load/harness code
                // so late `contentDocument` reads see the final live document state.
                page_vm.vm_mut().resync_child_browsing_contexts();
                Ok(ParseTimeLiveExecutionOutcome::new(
                    navigation_triggered,
                    parser_owned_classic_script_completion,
                    main_parser_completion,
                ))
            },
        )
        .await
    }

    pub(super) async fn apply_parser_owned_classic_script_completion_on_named_owner_local_task(
        &mut self,
        expected_owner: crate::frame_owner_model::FrameDocumentTaskOwner,
        completion: ParserOwnedClassicScriptCompletion,
    ) -> Result<ParserOwnedClassicScriptCompletionApplication> {
        let local_executor = self.local_executor.clone();
        let mut page_vm_ref = AwaitedOwnerLocalPageVm::new(self);
        run_named_owner_local_task(
            local_executor,
            "phase-one parser-connected completion local task channel closed",
            async move {
                let page_vm = page_vm_ref.get_mut();
                let current_owner = page_vm.vm().current_main_document_task_owner();
                if current_owner != Some(expected_owner) {
                    tracing::debug!(
                        ?expected_owner,
                        ?current_owner,
                        event = ?completion.script_element_event().map(|task| task.kind),
                        evaluation = ?completion.evaluation(),
                        "dropping stale main parser-owned classic completion effects"
                    );
                    return Ok(ParserOwnedClassicScriptCompletionApplication::stale_owner());
                }
                tracing::debug!(
                    ?expected_owner,
                    event = ?completion.script_element_event().map(|task| task.kind),
                    evaluation = ?completion.evaluation(),
                    "applying main parser-owned classic completion effects"
                );
                let body = page_vm
                    .vm_mut()
                    .apply_main_parser_blocking_classic_completion_body(
                        expected_owner,
                        completion,
                    )
                    .map_err(anyhow::Error::msg)?;
                let (mut application, terminal_activity) = body.into_parts();
                if terminal_activity
                    == crate::script_vm::ScriptTerminalBodyActivity::EventDispatchAttempted
                {
                    page_vm
                        .vm_mut()
                        .finish_main_parser_blocking_classic_terminal_checkpoint()?;
                }
                let current_owner = page_vm.vm().current_main_document_task_owner();
                if current_owner != Some(expected_owner) {
                    tracing::debug!(
                        ?expected_owner,
                        ?current_owner,
                        "skipping parser-blocking continuation admission after terminal replaced the document owner"
                    );
                    application.note_stale_owner();
                    return Ok(application);
                }
                page_vm
                    .vm_mut()
                    .start_pending_main_parser_deferred_scripts()
                    .map_err(anyhow::Error::msg)?;
                Ok(application)
            },
        )
        .await
    }

    pub(super) async fn run_pending_parser_post_step_runtime_work_on_named_owner_local_task(
        &mut self,
    ) -> Result<bool> {
        if !self
            .vm()
            .document_runtime
            .has_pending_parser_post_step_runtime_work()
        {
            return Ok(false);
        }
        debug_assert!(
            is_on_named_owner_execution_lane_for(&self.local_executor),
            "parser tree-mutation runtime work must stay on the matching named owner lane"
        );
        let local_executor = self.local_executor.clone();
        let mut page_vm_ref = AwaitedOwnerLocalPageVm::new(self);
        run_named_owner_local_task(
            local_executor,
            "phase-one parser post-step runtime work local task channel closed",
            async move {
                let page_vm = page_vm_ref.get_mut();
                page_vm.vm_mut().resync_child_browsing_contexts();
                page_vm
                    .vm_mut()
                    .run_pending_parser_post_step_runtime_work_in_default_context()?;
                page_vm.vm_mut().resync_child_browsing_contexts();
                let navigation_triggered = page_vm.vm_mut().has_pending_location_navigation();
                let navigation_triggered = if navigation_triggered
                    && page_vm.vm().has_pending_javascript_location_navigation()
                {
                    match page_vm.follow_pending_javascript_location_navigation_if_present(
                        PageVmInitStage::Load,
                    )? {
                        PageVmFollowNavigationTurnOutcome::Completed => false,
                        PageVmFollowNavigationTurnOutcome::PostParseLifecycle { .. } => {
                            unreachable!(
                                "javascript: location navigation cannot start post-parse lifecycle"
                            )
                        }
                        PageVmFollowNavigationTurnOutcome::Download(_) => true,
                        PageVmFollowNavigationTurnOutcome::TriggeredNavigation { .. } => true,
                    }
                } else {
                    navigation_triggered
                };
                Ok(navigation_triggered)
            },
        )
        .await
    }

    #[cfg(test)]
    pub(crate) async fn advance_timers_until_deadline_for_test(
        &mut self,
        loader: &ResourceRequestClient,
    ) -> Result<()> {
        let executor = self.local_executor.clone();
        debug_assert!(
            is_on_named_owner_execution_lane_for(&executor),
            "test deadline timer advance must execute on the matching named owner lane"
        );
        let loader = loader.clone();
        let mut page_vm_ref = AwaitedOwnerLocalPageVm::new(self);
        run_named_owner_local_task(
            executor,
            "test deadline timer advance local task channel closed",
            async move {
                let page_vm = page_vm_ref.get_mut();
                let deadline = std::time::Instant::now()
                    .checked_add(std::time::Duration::from_millis(3_200))
                    .unwrap_or_else(std::time::Instant::now);
                for _ in 0..10_000 {
                    if page_vm
                        .run_one_due_timer_selected_task_for_test(&loader)
                        .await?
                    {
                        continue;
                    }
                    let Some(ms_to_next) = page_vm.vm().ms_to_next_timeout() else {
                        break;
                    };
                    let now = std::time::Instant::now();
                    if now >= deadline {
                        break;
                    }
                    let sleep_for = std::time::Duration::from_millis(ms_to_next)
                        .min(deadline.saturating_duration_since(now));
                    if sleep_for.is_zero() {
                        continue;
                    }
                    tokio::time::sleep(sleep_for).await;
                }
                Ok(())
            },
        )
        .await?;
        Ok(())
    }
}
