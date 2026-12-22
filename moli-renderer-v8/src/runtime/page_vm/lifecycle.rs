impl PageVm {
    #[cfg(not(feature = "devtools-protocol"))]
    pub(crate) fn execution_interrupt(&self) -> crate::script_vm::PageExecutionInterrupt {
        self.vm().execution_interrupt()
    }
    pub(super) async fn run_ready_document_write_stylesheet_blocked_script(
        &mut self,
    ) -> Result<bool> {
        if !self
            .vm()
            .document_runtime
            .has_pending_document_write_stylesheet_blocked_script()
        {
            return Ok(false);
        }

        self.vm_mut()
            .prime_document_lifecycle_processing_and_record_stylesheet_network_results();

        if !self
            .vm_mut()
            .document_runtime
            .document_write_stylesheet_blocked_script_is_ready()
        {
            return Ok(false);
        }

        self.vm_mut().sync_live_document_style_sources();
        let resumed = self
            .vm_mut()
            .resume_document_write_stylesheet_blocked_script()?;
        if resumed {
            self.vm_mut()
                .prime_document_lifecycle_processing_and_record_stylesheet_network_results();
        }
        Ok(resumed)
    }

    pub(super) fn devtools_agent_token(&self) -> RendererDevToolsAgentToken {
        self.vm().devtools_agent_token()
    }

    pub(super) fn settle_renderer_output_publication(
        &mut self,
    ) -> Option<crate::runtime::RendererOutputPublication> {
        // Every owner turn must freeze its DOM facts into the same ordered
        // stream as its other observations before settlement. Command turns
        // have already moved their causal suffix into command records; this
        // call is therefore a no-op for that suffix and a safety boundary for
        // ordinary, lifecycle, error, and maintenance turns.
        #[cfg(feature = "devtools-protocol")]
        self.absorb_pending_dom_mutations_into_output_journal();
        self.record_document_title_change_if_needed();
        self.vm_mut().settle_renderer_output_publication()
    }

    /// Nested Main dispatch cannot end the suspended outer command scope.
    /// Drain its ready prefix, materialize native DOM facts, and use the same
    /// Inspector-state resolution as ordinary owner settlement before replying.
    #[cfg(feature = "devtools-protocol")]
    pub(super) fn publish_nested_command_output_prefix(
        &mut self,
    ) -> Option<super::RendererOutputFence> {
        self.vm().append_live_command_output_prefix();
        #[cfg(feature = "devtools-protocol")]
        self.absorb_pending_dom_mutations_into_output_journal();
        self.record_document_title_change_if_needed();
        let publication = self.vm_mut().settle_renderer_output_prefix()?;
        let journal = self.vm().renderer_command_output_journal();
        journal.publish_resolved_prefix_and_declare_fence(publication)
    }

    fn record_document_title_change_if_needed(&mut self) {
        // A PageVm can exist without a DevTools-facing Page residence in
        // standalone embeddings and owner-boundary unit tests. Lifecycle
        // progress must not depend on an observer being installed. Keep the
        // last-published value untouched so a later binding still publishes
        // the current title on its first owner settlement.
        if !self.vm().has_renderer_output_journal() {
            return;
        }
        let title = self.vm().document_runtime.dom_host().dom().document_title();
        if title == self.last_published_document_title {
            return;
        }
        self.last_published_document_title.clone_from(&title);
        self.append_renderer_output_records(vec![PendingRendererOutputRecord::observation(
            None,
            RendererProtocolObservation::DocumentTitleChanged(RendererDocumentTitleChanged {
                source_document: self.document_lifecycle.identity(),
                title,
            }),
        )]);
    }

    pub(super) fn append_renderer_output_records(&self, records: Vec<PendingRendererOutputRecord>) {
        self.vm().append_renderer_output_records(records);
    }

    pub(super) fn append_renderer_command_output_records(
        &self,
        records: Vec<PendingRendererOutputRecord>,
    ) -> crate::runtime::RendererOutputCursor {
        self.vm().append_renderer_command_output_records(records)
    }

    pub(super) fn renderer_output_tail_cursor(
        &self,
    ) -> Option<crate::runtime::RendererOutputCursor> {
        self.vm().renderer_output_tail_cursor()
    }

    pub(super) fn declare_renderer_output_fence(
        &self,
        cursor: crate::runtime::RendererOutputCursor,
    ) -> crate::runtime::RendererOutputFence {
        self.vm().declare_renderer_output_fence(cursor)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn devtools_target(&self) -> crate::devtools::target::RendererDevToolsTargetHandle {
        self.vm().devtools_target()
    }

    pub(super) fn close_for_context_teardown(&mut self) {
        let _ = self.document_lifecycle.request_termination(
            self.document_lifecycle.identity(),
            RendererDocumentTerminationReason::Detached,
        );
        let Some(vm) = self.vm.as_mut() else {
            return;
        };
        vm.detach_default_inspector_context_for_context_teardown();
        vm.close_page_context_resources_for_context_teardown();
    }

    pub(super) fn take_page_creation_artifacts(&self) -> RendererPageCreationArtifacts {
        self.document_lifecycle.take_page_creation_artifacts()
    }

    #[cfg(test)]
    pub(super) fn drain_document_lifecycle_events(&self) -> Vec<RendererDocumentLifecycleEvent> {
        self.document_lifecycle.drain_live_events()
    }

    pub(super) fn stop_document_lifecycle(&mut self) -> Result<()> {
        let _ = self.document_lifecycle.request_termination(
            self.document_lifecycle.identity(),
            RendererDocumentTerminationReason::Stopped,
        );
        self.vm_mut().stop_current_main_document_loading()
    }

    pub(crate) fn document_lifecycle_wait_outcome(
        &self,
        milestone: RendererDocumentLifecycleMilestone,
    ) -> RendererDocumentLifecycleWaitOutcome {
        RendererDocumentLifecycleWaiter::from_snapshot(
            self.document_lifecycle.current_snapshot(),
            milestone,
        )
        .outcome()
    }

    fn request_pending_cross_document_navigation_termination(&self) -> bool {
        if !self.vm().has_pending_location_navigation()
            || self.vm().has_pending_javascript_location_navigation()
        {
            return false;
        }
        let transition = self.document_lifecycle.request_termination(
            self.document_lifecycle.identity(),
            RendererDocumentTerminationReason::SupersededByCrossDocumentNavigation,
        );
        debug_assert!(
            matches!(
                transition,
                RendererDocumentLifecycleTransition::Recorded(_)
                    | RendererDocumentLifecycleTransition::Deferred
                    | RendererDocumentLifecycleTransition::Duplicate
            ),
            "pending cross-document navigation should terminate the active renderer document: {transition:?}"
        );
        true
    }

    fn ensure_document_replacement_lifecycle_journal_is_valid(&self) -> Result<()> {
        if let Some(transition) = self.document_lifecycle.take_pending_document_open_error() {
            anyhow::bail!(
                "renderer document lifecycle rejected document.open restart: {transition:?}"
            );
        }
        Ok(())
    }

    #[cfg(feature = "devtools-protocol")]
    fn pending_runtime_command_lifecycle_document(
        &self,
    ) -> Result<RendererDocumentLifecycleIdentity> {
        self.ensure_document_replacement_lifecycle_journal_is_valid()?;
        let current_document = self.document_lifecycle.identity();
        let scope = self
            .pending_runtime_command_output
            .as_ref()
            .ok_or_else(|| {
                anyhow!(
                    "renderer runtime command lifecycle continuation has no active output scope"
                )
            })?;
        let document = match scope.lifecycle_target {
            PageVmRuntimeCommandLifecycleTarget::Exact(document) => document,
            PageVmRuntimeCommandLifecycleTarget::AwaitingExplicitDocumentReplacement => {
                anyhow::bail!(
                    "runtime command lifecycle observer was not bound at the explicit Document replacement boundary"
                )
            }
        };
        ensure!(
            document == current_document,
            "runtime command lifecycle observer was replaced before command completion"
        );
        Ok(document)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn complete_pending_runtime_command_lifecycle(&mut self) -> Result<()> {
        self.ensure_document_replacement_lifecycle_journal_is_valid()?;
        let current_document = self.document_lifecycle.identity();
        let completion = self
            .pending_runtime_command_output
            .as_ref()
            .ok_or_else(|| {
                anyhow!(
                    "renderer runtime command lifecycle continuation has no active output scope"
                )
            })
            .and_then(|scope| match scope.lifecycle_target {
                // No explicit `document.open()` replacement was installed.
                // A location navigation requested by the command remains a
                // separate Page-owner action and must not turn the command's
                // already-produced inspector response into an error.
                PageVmRuntimeCommandLifecycleTarget::AwaitingExplicitDocumentReplacement => Ok(()),
                PageVmRuntimeCommandLifecycleTarget::Exact(document) => {
                    ensure!(
                        document == current_document,
                        "runtime command lifecycle observer was replaced before command completion"
                    );
                    Ok(())
                }
            });
        match completion {
            Ok(()) => {
                self.finish_pending_runtime_command_output(None, false);
                Ok(())
            }
            Err(error) => {
                let had_response =
                    self.finish_pending_runtime_command_output(Some(error.to_string()), true);
                if had_response { Ok(()) } else { Err(error) }
            }
        }
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) async fn advance_pending_runtime_command_lifecycle_one_turn(
        &mut self,
        expected_scope_id: PageVmRuntimeCommandOutputScopeId,
    ) -> Result<PageVmRuntimeCommandLifecycleAdvance> {
        ensure!(
            self.pending_runtime_command_output.is_some(),
            "renderer runtime command lifecycle continuation has no active output scope"
        );
        ensure!(
            self.pending_runtime_command_output
                .as_ref()
                .is_some_and(|scope| scope.id == expected_scope_id),
            "renderer runtime command lifecycle continuation does not own the active output scope"
        );

        let observation: Result<PageVmRuntimeCommandLifecycleAdvance> = (|| {
            let _ = self.pending_runtime_command_lifecycle_document()?;
            match self.document_lifecycle_wait_outcome(RendererDocumentLifecycleMilestone::Load) {
                RendererDocumentLifecycleWaitOutcome::Pending => {
                    Ok(PageVmRuntimeCommandLifecycleAdvance::Pending)
                }
                RendererDocumentLifecycleWaitOutcome::Reached(_) => {
                    Ok(PageVmRuntimeCommandLifecycleAdvance::Completed)
                }
                RendererDocumentLifecycleWaitOutcome::Interrupted(termination) => Err(anyhow!(
                    "runtime command Document was interrupted before Load: {:?}",
                    termination.reason
                )),
            }
        })();

        match observation {
            Ok(PageVmRuntimeCommandLifecycleAdvance::Pending) => {
                Ok(PageVmRuntimeCommandLifecycleAdvance::Pending)
            }
            Ok(PageVmRuntimeCommandLifecycleAdvance::Completed) => {
                self.finish_pending_runtime_command_output(None, false);
                Ok(PageVmRuntimeCommandLifecycleAdvance::Completed)
            }
            Err(error) => {
                let had_response =
                    self.finish_pending_runtime_command_output(Some(error.to_string()), true);
                if had_response {
                    Ok(PageVmRuntimeCommandLifecycleAdvance::Completed)
                } else {
                    Err(error)
                }
            }
        }
    }

    fn repeated_document_lifecycle_load_is_pending(&self) -> bool {
        self.document_lifecycle
            .active_document_replacement_drive_identity()
            == Some(self.document_lifecycle.identity())
            && matches!(
                self.document_lifecycle_wait_outcome(RendererDocumentLifecycleMilestone::Load,),
                RendererDocumentLifecycleWaitOutcome::Pending
            )
    }

    pub(super) fn take_renderer_document_isolate_reservation_for_attach(
        &mut self,
    ) -> Option<RendererDocumentIsolateReservation> {
        self.runtime_hooks
            .renderer_document_isolate_reservation
            .as_ref()
            .filter(|reservation| reservation.is_active())
            .cloned()
    }

    pub(super) fn renderer_page_script_environment(
        &self,
    ) -> Option<crate::script_vm::RendererPageScriptEnvironment> {
        self.runtime_hooks.renderer_page_script_environment.clone()
    }

    pub(super) fn javascript_dialog_broker(&self) -> RendererJavaScriptDialogBroker {
        self.runtime_hooks.javascript_dialog_runtime.broker()
    }

    pub(super) fn has_live_script_vm(&self) -> bool {
        self.vm.is_some()
    }

    /// Low-level parser tests intentionally drive a tokenizer step without
    /// installing the phase-one residence that production uses. Only that
    /// explicit standalone fixture may continue directly when no continuation
    /// producer is active.
    #[cfg(test)]
    pub(in crate::runtime) fn permits_direct_parser_budget_continuation_for_test(&self) -> bool {
        self.runtime_hooks
            .standalone_page_task_residence()
            .is_some()
    }

    pub(super) fn has_page_resource_completion_route(&self) -> bool {
        self.page_task_queue.resource_completion_sender().is_some()
    }

    pub(super) fn has_ready_page_networking_task(&self) -> bool {
        let current_document = self.document_lifecycle.identity().document;
        #[cfg(test)]
        if let Some(residence) = self.runtime_hooks.standalone_page_task_residence() {
            return residence
                .task_sources()
                .has_ready_networking_task_for(current_document);
        }
        self.runtime_hooks.owner_wake().is_some_and(|owner_wake| {
            super::owner_local_store::has_ready_page_networking_task_on_bound_owner_local_store(
                owner_wake.token(),
                current_document,
            )
        })
    }

    #[cfg(test)]
    pub(super) fn page_task_executor_sources_for_test(
        &self,
    ) -> crate::page_task_queue::RendererPageOwnedTaskSourcesTestHarness {
        self.runtime_hooks
            .standalone_page_task_residence()
            .expect("direct PageVm executor tests require an explicit Page task residence")
            .task_sources()
    }

    #[cfg(test)]
    pub(super) fn service_worker_task_sender_for_root_for_test(
        &self,
        root_document: RendererDocumentToken,
    ) -> crate::page_task_queue::RendererPageServiceWorkerTaskSender {
        self.runtime_hooks
            .standalone_page_task_residence()
            .expect("direct PageVm executor tests require an explicit Page task residence")
            .service_worker_task_sender_for_root(root_document)
    }

    #[cfg(test)]
    pub(super) fn has_ready_child_frame_semantic_turn_for_test(
        &self,
        expected: crate::frame_owner_model::ChildFrameSemanticTurnKind,
    ) -> bool {
        use crate::{
            frame_owner_model::ChildFrameSemanticTurnKind,
            page_task_queue::RendererPageChildFrameTaskTarget,
        };

        let Some(target) = self
            .page_task_executor_sources_for_test()
            .next_child_frame_task_target()
        else {
            return false;
        };
        matches!(
            (expected, target),
            (
                ChildFrameSemanticTurnKind::RealmMaterialization,
                RendererPageChildFrameTaskTarget::RealmMaterialization(_)
            ) | (
                ChildFrameSemanticTurnKind::DocumentLifecycle,
                RendererPageChildFrameTaskTarget::DocumentLifecycle(_)
            ) | (
                ChildFrameSemanticTurnKind::DocumentScriptReady,
                RendererPageChildFrameTaskTarget::DocumentScriptReady(_)
            ) | (
                ChildFrameSemanticTurnKind::HostLoad,
                RendererPageChildFrameTaskTarget::HostLoad(_)
            ) | (
                ChildFrameSemanticTurnKind::ClassicScriptSourceLoad,
                RendererPageChildFrameTaskTarget::ClassicScriptSourceLoad(_)
            ) | (
                ChildFrameSemanticTurnKind::ParserModuleRootStart,
                RendererPageChildFrameTaskTarget::ParserModuleRootStart(_)
            )
        )
    }

    #[cfg(test)]
    pub(super) fn page_resource_completion_queue(
        &self,
    ) -> crate::page_task_queue::RendererPageResourceCompletionTestSource {
        self.page_task_executor_sources_for_test()
            .resource_completion()
    }

    #[cfg(test)]
    pub(in crate::runtime) async fn wait_for_page_resource_completion_for_test(&mut self) -> bool {
        let source = self.page_resource_completion_queue();
        loop {
            if source.has_ready_completion() {
                return true;
            }
            self.page_task_queue.wait_for_page_runtime_wake().await;
        }
    }

    pub(super) async fn wait_for_initial_page_runtime_wake(&mut self) -> bool {
        if !self.has_page_resource_completion_route() {
            return std::future::pending().await;
        }
        self.page_task_queue.wait_for_page_runtime_wake().await;
        true
    }

    pub(super) fn page_task_producer_routes_match(
        &self,
        sources: &crate::page_task_queue::RendererPageOwnedTaskSources,
    ) -> bool {
        self.page_task_queue
            .page_task_producer_routes_match(sources)
    }

    fn prepare_main_window_proxy_navigation(
        &mut self,
        page_id: PageId,
    ) -> Result<crate::script_vm::MainWindowProxyNavigationCommit> {
        let vm = self.vm.as_mut().ok_or_else(|| {
            anyhow::anyhow!("main navigation attempted to commit an already retired PageVm")
        })?;
        vm.prepare_main_window_proxy_navigation_commit(page_id.as_u64())
    }

    pub(in crate::runtime) fn record_main_navigation_commit(&mut self) {
        let termination = self.document_lifecycle.request_termination(
            self.document_lifecycle.identity(),
            RendererDocumentTerminationReason::SupersededByCrossDocumentNavigation,
        );
        debug_assert!(
            matches!(
                termination,
                RendererDocumentLifecycleTransition::Recorded(_)
                    | RendererDocumentLifecycleTransition::Deferred
                    | RendererDocumentLifecycleTransition::Duplicate
            ),
            "cross-document navigation should terminate the active renderer document: {termination:?}"
        );
    }

    pub(in crate::runtime) fn retire_committed_main_script_vm(&mut self) {
        let mut vm = self
            .vm
            .take()
            .expect("committed main navigation must retain its source ScriptVm until retirement");
        vm.detach_default_inspector_context_for_context_teardown();
        vm.close_page_context_resources_for_context_teardown();
        drop(vm);
    }

    // Fresh PageVm bootstrap is a special V8-entry boundary.
    //
    // The direct V8 call does not happen here; it happens further down in:
    // - runtime owner / navigation rebuild bootstrap call sites
    // - PageVm::new(...)
    // - ScriptVmDefaultWorldBootstrap standalone test bootstrap / explicit document-isolate bootstrap
    // - ScriptVmContextBootstrap::new_main_default()
    // - v8::Context::new(...)
    //
    // But this seam is where we still know two critical things at once:
    // 1. a fresh bootstrap V8 entry is about to happen
    // 2. which JsLocalExecutor / owner lane must host that entry
    //
    // That makes this the correct layer to enforce the "fresh local task"
    // policy. Pushing the policy down into script_vm would make the V8/bootstrap
    // layer depend on runtime scheduling decisions it should not know about.
    //
    // We also require an already-boxed future here. Bootstrap/navigation paths
    // can recurse back into PageVm construction, so keeping the future behind a
    // Pin<Box<_>> prevents recursive async-future sizing from leaking back into
    // callers. Keep this as the local explanation instead of relying on deleted
    // investigation notes.
    pub(in crate::runtime) async fn run_bootstrap_future_on_fresh_local_task<R>(
        local_executor: JsLocalExecutor,
        closed_message: &'static str,
        future: std::pin::Pin<Box<dyn std::future::Future<Output = Result<R>> + 'static>>,
    ) -> Result<R>
    where
        R: 'static,
    {
        run_named_owner_local_task(local_executor, closed_message, future).await
    }

    fn ensure_named_world_ready_for_document_start_script(
        &mut self,
        script: &DocumentStartScript,
    ) -> Result<i64> {
        let world_name = script
            .world_name
            .as_deref()
            .expect("named-world document-start script must carry its world name");
        let execution_context_id = self.vm_mut().ensure_isolated_world_for_owner(
            #[cfg(feature = "devtools-protocol")]
            script.devtools_session.as_ref(),
            world_name,
            false,
        )?;
        #[cfg(feature = "devtools-protocol")]
        let matching_bindings = self
            .runtime_bindings
            .iter()
            .filter(|binding| {
                binding.devtools_session.as_ref() == script.devtools_session.as_ref()
                    && binding.execution_context_name.as_deref() == Some(world_name)
            })
            .cloned()
            .collect::<Vec<_>>();
        #[cfg(feature = "devtools-protocol")]
        for binding in &matching_bindings {
            self.vm_mut().install_runtime_binding(
                &binding.name,
                binding.execution_context_name.as_deref(),
                Some(execution_context_id),
            )?;
        }
        Ok(execution_context_id)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn install_stored_runtime_bindings_on_named_owner_lane(&mut self) -> Result<()> {
        debug_assert!(
            is_on_named_owner_execution_lane_for(&self.local_executor),
            "runtime binding replay must execute on the matching named owner lane"
        );
        let runtime_bindings = self.runtime_bindings.clone();
        for binding in runtime_bindings
            .into_iter()
            .filter(|binding| binding.devtools_session.is_none())
        {
            self.vm_mut().install_runtime_binding(
                &binding.name,
                binding.execution_context_name.as_deref(),
                None,
            )?;
        }
        Ok(())
    }

    pub(super) fn install_stored_runtime_isolated_worlds_on_named_owner_lane(
        &mut self,
    ) -> Result<()> {
        debug_assert!(
            is_on_named_owner_execution_lane_for(&self.local_executor),
            "isolated world restore must execute on the matching named owner lane"
        );
        let worlds = self.runtime_isolated_worlds.clone();
        for world in worlds {
            self.create_isolated_world(&world.name, world.grant_universal_access)?;
        }
        Ok(())
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn restore_runtime_inspector_sessions_on_named_owner_lane(
        &mut self,
        restores: &[RendererInspectorSessionRestoreSnapshot],
    ) -> Result<()> {
        debug_assert!(
            restores.is_empty() || is_on_named_owner_execution_lane_for(&self.local_executor),
            "runtime inspector session restore must execute on the matching named owner lane"
        );
        for restore in restores {
            self.vm_mut().initialize_inspector_session_after_attach(
                restore.inspector_session_id.as_deref(),
                &restore.protocol_configuration,
                &restore.v8_attach,
            )?;
        }
        // A committed WebMCP continuation can publish an immediate failure.
        // Restore the enabled sessions before handing it to the new Document.
        if let Some(id) = self.runtime_hooks.web_mcp_navigation.take() {
            self.vm_mut().receive_web_mcp_navigation(id);
        }
        Ok(())
    }

    #[cfg(feature = "devtools-protocol")]
    fn runtime_inspector_session_restore_snapshots(
        &self,
    ) -> Vec<RendererInspectorSessionRestoreSnapshot> {
        let mut snapshots = self
            .runtime_inspector_protocol_configurations
            .iter()
            .map(|(session_key, protocol_configuration)| {
                (
                    session_key.clone(),
                    RendererInspectorSessionRestoreSnapshot {
                        inspector_session_id: session_key.wire_session_id().map(str::to_owned),
                        protocol_configuration: protocol_configuration.clone(),
                        ..RendererInspectorSessionRestoreSnapshot::default()
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        for (session_key, state) in self.vm().inspector_v8_session_states() {
            snapshots
                .entry(session_key.clone())
                .or_insert_with(|| RendererInspectorSessionRestoreSnapshot {
                    inspector_session_id: session_key.wire_session_id().map(str::to_owned),
                    ..RendererInspectorSessionRestoreSnapshot::default()
                })
                .v8_attach = V8InspectorSessionAttach::Reattach(state);
        }
        snapshots.into_values().collect()
    }

    pub(super) fn run_document_start_scripts_on_named_owner_lane<F, S>(
        &mut self,
        document_start_scripts: &[S],
        mut after_each_script: F,
    ) -> Result<bool>
    where
        F: FnMut(&PageVm),
        S: std::borrow::Borrow<DocumentStartScript>,
    {
        debug_assert!(
            is_on_named_owner_execution_lane_for(&self.local_executor),
            "document-start scripts must execute on the matching named owner lane"
        );
        if self.script_execution_disabled() {
            return Ok(false);
        }
        for script in document_start_scripts {
            let script = script.borrow();
            if !script.runs_in_documents() { continue; }
            let script_started = Instant::now();
            match script.world_name.as_deref() {
                Some(_) => {
                    let execution_context_id =
                        self.ensure_named_world_ready_for_document_start_script(script)?;
                    self.vm_mut()
                        .exec_in_execution_context(execution_context_id, &script.source)?;
                }
                None => self
                    .vm_mut()
                    .exec_document_start_script_turn(&script.source)?,
            }
            tracing::debug!(
                phase = "document start script",
                elapsed_ms = script_started.elapsed().as_millis(),
                "document start script executed"
            );
            after_each_script(self);
            if self.vm().has_pending_location_navigation() {
                return Ok(true);
            }
        }

        Ok(false)
    }

    pub(super) async fn drain_deferred_page_tasks_on_named_owner_local_task(
        &mut self,
    ) -> Result<()> {
        let local_executor = self.local_executor.clone();
        let mut page_vm_ref = AwaitedOwnerLocalPageVm::new(self);
        run_named_owner_local_task(
            local_executor,
            "phase-one deferred page-task local task channel closed",
            async move {
                let page_vm = page_vm_ref.get_mut();
                page_vm.vm_mut().drain_deferred_page_tasks_best_effort();
                Ok(())
            },
        )
        .await
    }

    pub(super) async fn perform_script_task_checkpoint_on_named_owner_local_task(
        &mut self,
        script_url: Option<Url>,
    ) -> Result<()> {
        let local_executor = self.local_executor.clone();
        let mut page_vm_ref = AwaitedOwnerLocalPageVm::new(self);
        run_named_owner_local_task(
            local_executor,
            "phase-one script-task checkpoint local task channel closed",
            async move {
                let page_vm = page_vm_ref.get_mut();
                page_vm
                    .vm_mut()
                    .perform_script_task_checkpoint(script_url.as_ref())?;
                page_vm.absorb_parser_no_execution_runs();
                Ok(())
            },
        )
        .await
    }

    pub(super) async fn construct_parser_custom_element_handoff_on_named_owner_local_task(
        &mut self,
        handoff: crate::parser::ParserCustomElementConstructionHandoff,
    ) -> Result<()> {
        let local_executor = self.local_executor.clone();
        let mut page_vm_ref = AwaitedOwnerLocalPageVm::new(self);
        run_named_owner_local_task(
            local_executor,
            "phase-one parser custom-element construction local task channel closed",
            async move {
                let page_vm = page_vm_ref.get_mut();
                page_vm
                    .vm_mut()
                    .construct_parser_custom_element_handoff(&handoff)
            },
        )
        .await
    }

    async fn execute_post_parse_page_owned_task_on_named_owner_lane(
        &mut self,
        loader: &ResourceRequestClient,
        work: PostParsePageOwnedWork,
    ) -> Result<parser_completion::SelectedPostParsePageOwnedCompletion> {
        let local_executor = self.local_executor.clone();
        let loader = loader.clone();
        let page_vm_ptr: *mut PageVm = self;
        run_named_owner_local_task(
            local_executor,
            "post-parse page-owned task local task channel closed",
            async move {
                // SAFETY: the caller awaits this local task before touching `page_vm`
                // again, and the task stays on the same render thread/local runtime.
                let page_vm = unsafe { &mut *page_vm_ptr };
                let execution =
                    execute_page_owned_work_on_script_execution_lane(&loader, page_vm, work)
                        .await?;
                let completion = match execution {
                    parser_continuation::PostParsePageOwnedExecution::Ordinary(run) => {
                        if let Some(run) = run {
                            page_vm.report.runs.push(run);
                            page_vm
                                .vm_mut()
                                .prime_document_lifecycle_processing_and_record_stylesheet_network_results();
                        }
                        parser_completion::SelectedPostParsePageOwnedCompletion::Ordinary
                    }
                    parser_continuation::PostParsePageOwnedExecution::DocumentScript(execution) => {
                        let run = page_vm
                            .finish_main_page_owned_document_script_execution(execution)?;
                        page_vm.report.runs.push(run);
                        parser_completion::SelectedPostParsePageOwnedCompletion::Ordinary
                    }
                    parser_continuation::PostParsePageOwnedExecution::MainDocumentPostParse(
                        execution,
                    ) => {
                        parser_completion::SelectedPostParsePageOwnedCompletion::MainDocumentPostParse(
                            execution,
                        )
                    }
                    parser_continuation::PostParsePageOwnedExecution::MainParserContinuation(
                        execution,
                    ) => {
                        let (run, completion) = execution.into_parts();
                        if let Some(run) = run {
                            page_vm.report.runs.push(run);
                        }
                        parser_completion::SelectedPostParsePageOwnedCompletion::MainParser(
                            completion,
                        )
                    }
                };
                Ok(completion)
            },
        )
        .await
    }

    #[cfg(test)]
    async fn execute_ordinary_post_parse_page_owned_task_on_named_owner_lane(
        &mut self,
        loader: &ResourceRequestClient,
        work: PostParsePageOwnedWork,
    ) -> Result<()> {
        match self
            .execute_post_parse_page_owned_task_on_named_owner_lane(loader, work)
            .await?
        {
            parser_completion::SelectedPostParsePageOwnedCompletion::Ordinary => Ok(()),
            parser_completion::SelectedPostParsePageOwnedCompletion::MainDocumentPostParse(
                execution,
            ) => self.finish_main_document_post_parse_execution(execution),
            parser_completion::SelectedPostParsePageOwnedCompletion::MainParser(_) => {
                anyhow::bail!(
                    "main-parser continuation escaped its lifecycle-aware completion boundary"
                )
            }
        }
    }
}
