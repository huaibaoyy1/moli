impl PageVm {
    pub(super) fn capture_page_state_on_named_owner_lane(&mut self) -> Result<PageVmStateCapture> {
        self.capture_page_state_on_named_owner_lane_with_policy(
            super::RendererPageStateCapturePolicy::FullReport,
        )
    }

    pub(super) fn capture_page_state_on_named_owner_lane_with_policy(
        &mut self,
        capture_policy: super::RendererPageStateCapturePolicy,
    ) -> Result<PageVmStateCapture> {
        debug_assert!(
            is_on_named_owner_execution_lane_for(&self.local_executor),
            "page state capture refresh must execute on the matching named owner lane"
        );
        if self.vm().has_pending_location_navigation() {
            // Snapshot the current document before the queued location change
            // commits; wait/navigation code observes the follow-up page separately.
            tracing::debug!("capturing page state while a location navigation is pending");
        }
        debug_assert!(
            is_on_named_owner_execution_lane_for(&self.local_executor),
            "document URL refresh must execute on the matching named owner lane"
        );
        self.refresh_document_url_from_location();
        self.capture_page_state_with_policy(capture_policy)
    }

    /// A debugger callback already holds the document isolate. The nested
    /// handler can capture native metadata/reports, but must not read JS
    /// location objects or snapshot globals through another isolate borrow.
    #[cfg(feature = "devtools-protocol")]
    pub(super) fn capture_nested_page_state(&mut self) -> Result<PageVmStateCapture> {
        self.capture_page_state_with_policy(super::RendererPageStateCapturePolicy::ProtocolTurn)
    }

    #[cfg(test)]
    fn capture_page_state(&mut self) -> Result<PageVmStateCapture> {
        self.refresh_document_url_from_location();
        self.capture_page_state_with_policy(super::RendererPageStateCapturePolicy::FullReport)
    }

    fn capture_page_state_with_policy(
        &mut self,
        _capture_policy: super::RendererPageStateCapturePolicy,
    ) -> Result<PageVmStateCapture> {
        let profile_enabled = moli_trace::cpu_profile_enabled();
        let total_started = profile_enabled.then(Instant::now);
        self.absorb_parser_no_execution_runs();
        let globals_started = profile_enabled.then(Instant::now);
        #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
        match _capture_policy {
            super::RendererPageStateCapturePolicy::FullReport => {
                if let Some(globals) = self.vm_mut().snapshot_globals()?
                    && self.report.replace_globals_snapshot(globals)
                {
                    self.report_snapshot_cache = None;
                }
            }
            super::RendererPageStateCapturePolicy::ProtocolTurn => {
                if self.report.mark_globals_snapshot_dirty() {
                    self.report_snapshot_cache = None;
                }
            }
        }
        let globals_us = globals_started
            .map(|started| started.elapsed().as_micros())
            .unwrap_or_default();
        let output_started = profile_enabled.then(Instant::now);
        #[cfg(feature = "devtools-protocol")]
        self.absorb_pending_inspector_issues();
        let observable_output = self.vm_mut().take_runtime_observable_report_output()?;
        if !observable_output.is_empty() {
            self.report.extend_observable_output(observable_output);
        }
        let network_output = self.vm_mut().take_network_output();
        if !network_output.is_empty() {
            self.report.extend_network_output(network_output);
        }
        let output_us = output_started
            .map(|started| started.elapsed().as_micros())
            .unwrap_or_default();
        let final_url = self.vm().document_runtime.host_document().url().clone();
        let document_title = self.vm().document_runtime.dom_host().dom().document_title();
        let report_started = profile_enabled.then(Instant::now);
        let report = self.report_snapshot();
        let report_us = report_started
            .map(|started| started.elapsed().as_micros())
            .unwrap_or_default();
        #[cfg(feature = "devtools-protocol")]
        let dedicated_worker_running_worker_isolate_count = self
            .vm()
            .dedicated_worker_running_worker_isolate_count_for_diagnostics();
        #[cfg(feature = "devtools-protocol")]
        let performance_metric_snapshot = self.vm().performance_metric_snapshot_without_script(
            self.document_lifecycle.current_snapshot(),
            report.subresource_network_records().len(),
        );

        if let Some(started) = total_started {
            tracing::info!(
                target: "moli_cpu_profile",
                stage = "page_state_capture",
                page_id = self.page_id.as_u64(),
                node_count = self.vm().document_runtime.dom_host().dom().nodes().len(),
                globals_us,
                output_us,
                report_us,
                total_us = started.elapsed().as_micros(),
            );
        }

        self.state_capture_sequence = self
            .state_capture_sequence
            .checked_add(1)
            .expect("Page state capture sequence exhausted");
        Ok(PageVmStateCapture {
            snapshot_revision: super::RendererPageStateRevision::new(
                self.creation_id,
                self.state_capture_sequence,
            ),
            final_url,
            document_title,
            document_activity: self.document_settings.document_activity,
            report,
            navigation_response: self.navigation_response.clone(),
            idle_override: self.document_settings.idle_override,
            service_worker_client_id: self.vm().service_worker_client_id().as_u64(),
            document_isolate_identity: self.vm().document_isolate_identity_for_diagnostics(),
            #[cfg(feature = "devtools-protocol")]
            dedicated_worker_running_worker_isolate_count,
            #[cfg(feature = "devtools-protocol")]
            performance_metric_snapshot,
        })
    }

    /// Move parser-local diagnostics into the externally reported execution
    /// history without manufacturing an HTML task for bookkeeping. Producers
    /// append to the DocumentRuntime side channel while they are inside V8 or
    /// a parser adapter; PageVm absorbs it only at an existing checkpoint or
    /// snapshot boundary.
    pub(super) fn absorb_parser_no_execution_runs(&mut self) {
        let runs = self.vm().document_runtime.take_parser_no_execution_runs();
        if !runs.is_empty() {
            self.report.runs.extend(runs);
        }
    }

    #[cfg(feature = "devtools-protocol")]
    fn take_pending_inspector_issues(&mut self) -> Vec<InspectorIssueSnapshot> {
        let pending = self
            .vm_mut()
            .document_runtime
            .take_pending_inspector_issues();
        pending
            .into_iter()
            .filter_map(|issue| match issue {
                crate::document_runtime::PendingInspectorIssue::QuirksMode {
                    document,
                    is_limited_quirks_mode,
                    url,
                } => {
                    let document_node_id =
                        self.renderer_backend_node_id_for_live_handle(document)?;
                    Some(InspectorIssueSnapshot::QuirksMode(QuirksModeIssueSnapshot::new(
                        is_limited_quirks_mode,
                        document_node_id,
                        url,
                    )))
                }
                crate::document_runtime::PendingInspectorIssue::ContentSecurityPolicy {
                    target,
                    violation,
                } => {
                    let violation_type = content_security_policy_violation_type(&violation);
                    let blocked_url = (violation_type == ContentSecurityPolicyViolationType::Url
                        || violation.effective_directive == "frame-ancestors")
                        .then_some(violation.blocked_uri.clone());
                    let source_code_location = (!violation.source_file.is_empty()).then(|| {
                        InspectorSourceCodeLocationSnapshot::new(
                            violation.source_file.clone(),
                            u32::try_from(violation.line_number)
                                .unwrap_or_default()
                                .saturating_sub(1),
                            u32::try_from(violation.column_number).unwrap_or_default(),
                        )
                    });
                    let violating_node_id = target
                        .and_then(|target| self.renderer_backend_node_id_for_live_handle(target));
                    Some(InspectorIssueSnapshot::ContentSecurityPolicy(
                        ContentSecurityPolicyIssueSnapshot::new(
                            violation.disposition
                                == crate::content_security_policy::ContentSecurityPolicyDisposition::Report,
                            violation.effective_directive.to_owned(),
                            violation_type,
                        )
                        .with_blocked_url(blocked_url)
                        .with_source_code_location(source_code_location)
                        .with_violating_node_id(violating_node_id),
                    ))
                }
            })
            .collect()
    }

    /// Freezes Inspector issues in the current Page stream while retaining a
    /// second copy in the execution report used by CLI and benchmark callers.
    ///
    /// `DocumentRuntime` initially stores DOM handles because the backend node
    /// id is only available from `PageVm`. Resolve that representation at this
    /// existing owner-turn state boundary; protocol delivery must never wait
    /// for a later wake to rediscover the issue from the accumulated report.
    #[cfg(feature = "devtools-protocol")]
    fn absorb_pending_inspector_issues(&mut self) {
        let issues = self.take_pending_inspector_issues();
        if issues.is_empty() {
            return;
        }
        let source_document = self.document_lifecycle.identity();
        self.append_renderer_output_records(
            issues
                .iter()
                .cloned()
                .map(|issue| {
                    PendingRendererOutputRecord::observation(
                        None,
                        RendererProtocolObservation::InspectorIssue {
                            source_document,
                            issue,
                        },
                    )
                })
                .collect(),
        );
        self.report
            .extend_observable_output(ScriptObservableOutput::from_items(
                issues
                    .into_iter()
                    .map(|issue| ScriptObservableOutputItem::InspectorIssue(Box::new(issue))),
            ));
        self.report_snapshot_cache = None;
    }

    fn report_snapshot(&mut self) -> Arc<ScriptExecutionReport> {
        let signature = ScriptExecutionReportSnapshotSignature::from_report(&self.report);
        if let Some((cached_signature, cached_report)) = self.report_snapshot_cache.as_ref()
            && *cached_signature == signature
        {
            return cached_report.clone();
        }
        let report = Arc::new(self.report.clone());
        self.report_snapshot_cache = Some((signature, report.clone()));
        report
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn page_diagnostics_snapshot(&mut self) -> Result<RendererPageDiagnosticsSnapshot> {
        self.request_pending_cross_document_navigation_termination();
        self.ensure_document_replacement_lifecycle_journal_is_valid()?;
        self.drain_network_output_into_report();
        #[cfg(feature = "devtools-protocol")]
        self.absorb_pending_inspector_issues();
        let document_lifecycle_identity = self.document_lifecycle.identity();
        let mut snapshot = self.vm_mut().page_diagnostics_snapshot()?;
        snapshot.set_document_lifecycle_identity(document_lifecycle_identity);
        let default_execution_context_id = self.vm_mut().default_execution_context_id();
        let report_lifecycle_errors = snapshot.append_report_observable_items(
            default_execution_context_id,
            self.report.observable_output_items(),
        );
        snapshot.set_document_input_stream_opened(
            self.vm().document_runtime.document_input_stream_opened(),
        );
        snapshot.diagnostics.runtime_lifecycle_errors += report_lifecycle_errors;
        Ok(snapshot)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn take_runtime_command_settlement(
        &mut self,
    ) -> (
        RendererRuntimeCommandOutput,
        Option<super::RendererRuntimeInspectorResponsePublication>,
    ) {
        std::mem::take(&mut self.runtime_command_settlement).into_parts()
    }

    fn refresh_document_url_from_location(&mut self) {
        self.vm_mut()
            .refresh_top_level_document_url_from_world_locations();
    }

    #[cfg(test)]
    pub(super) fn new(
        page_id: PageId,
        local_executor: JsLocalExecutor,
        loader: &ResourceRequestClient,
        env: &PageVmEnvConfig,
        runtime_hooks: PageVmRuntimeHooks,
        bootstrap_document: DomHost,
        started: Instant,
    ) -> Result<Self> {
        let mut page_vm = Self::new_with_bootstrap_document_recovery(
            page_id,
            local_executor,
            loader,
            env,
            runtime_hooks,
            bootstrap_document,
            started,
        )
        .map_err(|error| {
            let (error, _) = *error;
            error
        })?;
        page_vm
            .vm_mut()
            .set_wpt_extensions_enabled(env.wpt_extensions_enabled)?;
        #[cfg(feature = "devtools-protocol")]
        page_vm.restore_runtime_inspector_sessions_on_named_owner_lane(
            #[cfg(feature = "devtools-protocol")]
            &env.runtime_inspector_session_restore_snapshots,
        )?;
        Ok(page_vm)
    }

    fn new_with_bootstrap_document_recovery(
        page_id: PageId,
        local_executor: JsLocalExecutor,
        loader: &ResourceRequestClient,
        env: &PageVmEnvConfig,
        mut runtime_hooks: PageVmRuntimeHooks,
        bootstrap_document: DomHost,
        started: Instant,
    ) -> std::result::Result<Self, ScriptVmBootstrapError> {
        let (document_lifecycle, document_lifecycle_identity) = runtime_hooks
            .install_document_lifecycle(page_id)
            .map_err(|error| Box::new((error, bootstrap_document.clone())))?;
        let page_runtime_task_source = runtime_hooks
            .renderer_page_script_environment
            .as_ref()
            .map(|environment| environment.page_runtime_task_source());
        #[cfg(test)]
        let page_runtime_task_source = page_runtime_task_source.or_else(|| {
            runtime_hooks
                .standalone_page_task_residence()
                .map(crate::page_task_queue::RendererPageTaskTestResidence::runtime_source)
        });
        let page_runtime_task_source = page_runtime_task_source.unwrap_or_else(|| {
            crate::page_task_queue::PageRuntimeTaskSource::new(runtime_hooks.owner_wake.clone())
        });
        let page_task_queue =
            PageTaskQueue::new_with_page_runtime_task_source(page_runtime_task_source.clone());
        let page_vm_isolate_bootstrap = match runtime_hooks
            .create_renderer_document_isolate_bootstrap(page_runtime_task_source.clone())
        {
            Ok(result) => result,
            Err(error) => return Err(Box::new((error, bootstrap_document))),
        };
        // The owner-reserved isolate bootstrap is allowed to create the Page
        // script environment lazily. Bind lifecycle output only after that
        // boundary, when the concrete Page stream is guaranteed to exist.
        // Binding during `install_document_lifecycle()` would work only for
        // prepared replacements and leave newly created Pages on the legacy
        // in-memory lifecycle queue.
        if let Some(environment) = runtime_hooks.renderer_page_script_environment.as_ref() {
            document_lifecycle.bind_output_journal(environment.output_journal());
        }
        // Initial Page creation binds the stable owner-local producer routes
        // while reserving the document isolate above. Resolve every typed
        // sender only after that boundary; replacements already carry the
        // same bound source through their page script environment.
        let Some(task_producer_senders) = page_runtime_task_source
            .bound_task_producer_senders(document_lifecycle_identity.document)
        else {
            return Err(Box::new((
                anyhow::anyhow!("PageVm is missing its complete typed Page producer route set"),
                bootstrap_document,
            )));
        };
        let (
            page_task_capabilities,
            main_document_runtime,
            resource_completion,
            main_parser_continuation,
            stylesheet,
            service_worker,
        ) = task_producer_senders.into_parts();
        let resource_task_runner = runtime_hooks.resource_task_runner.clone().ok_or_else(|| {
            Box::new((
                anyhow::anyhow!("PageVm is missing its resource task runner"),
                bootstrap_document.clone(),
            ))
        })?;
        let post_domcontentloaded_page_task_sender = page_task_queue
            .owner_attached_post_domcontentloaded_runtime_page_task_sender(
                main_document_runtime,
                main_parser_continuation,
                stylesheet,
                service_worker,
            );
        let script_event_parser_boundary_sender = page_task_queue.parser_boundary_sender();
        let resource_completion_sender = RendererResourceCompletionSender::for_page_scheduler(
            resource_completion,
            document_lifecycle_identity.document,
        );
        let PageVmRendererDocumentIsolateBootstrap {
            renderer_document_isolate_bootstrap,
        } = page_vm_isolate_bootstrap;
        let inherited_env = renderer_document_isolate_bootstrap
            .initial_document_environment
            .as_ref()
            .map(|environment| {
                let mut env = env.clone();
                env.document_policy_container = environment.policy_container.clone();
                env
            });
        let env = inherited_env.as_ref().unwrap_or(env);
        let backend_node_registry = new_shared_renderer_backend_node_registry();
        let initial_document_loader_bootstrap =
            crate::network::context::DocumentResourceLoaderBootstrap::new(
                loader.clone(),
                resource_task_runner,
            );
        let mut vm = if let Some(reused) = runtime_hooks.reused_initial_window.take() {
            let mut vm = reused.borrow_mut().take().ok_or_else(|| {
                Box::new((
                    anyhow!("initial Window was already consumed"),
                    bootstrap_document.clone(),
                ))
            })?;
            vm.commit_initial_empty_document_in_current_window(
                &bootstrap_document,
                post_domcontentloaded_page_task_sender,
                script_event_parser_boundary_sender,
                resource_completion_sender,
                initial_document_loader_bootstrap,
                env,
                renderer_document_isolate_bootstrap,
            )
            .map_err(|error| Box::new((error, bootstrap_document)))?;
            vm
        } else {
            let vm_bootstrap = ScriptVmDefaultWorldBootstrap::from_dom_host_with_resource_completion_sender_browser_context_runtime_and_document_isolate(
            bootstrap_document,
            env.document_settings.bypass_content_security_policy,
            post_domcontentloaded_page_task_sender,
            script_event_parser_boundary_sender,
            resource_completion_sender,
            initial_document_loader_bootstrap,
            runtime_hooks.browser_context_runtime.clone(),
            runtime_hooks.javascript_dialog_runtime.clone(),
            renderer_document_isolate_bootstrap,
            #[cfg(feature = "devtools-protocol")]
            &env.runtime_inspector_session_restore_snapshots,
            backend_node_registry.clone(),
            env.root_frame_id.clone(),
            env.main_document_commit.clone(),
            env.top_level_storage_key.clone(),
            env.reserved_service_worker_client_id,
        )?;
            vm_bootstrap.finish()?
        };
        vm.set_document_navigator_identity(&env.navigator_identity);
        vm.set_layout_policy(env.layout_configuration.policy);
        vm.set_scrollbars_hidden(
            env.layout_configuration
                .scrollbars_hidden_for(env.document_settings.scrollbars_hidden),
        );
        vm.install_page_task_capabilities(page_task_capabilities);
        vm.set_root_document_lifecycle(document_lifecycle.clone());
        let mut page_vm = Self::finish_construction(
            page_id,
            local_executor,
            env,
            runtime_hooks,
            document_lifecycle,
            page_task_queue,
            vm,
            started,
        );
        page_vm
            .apply_environment_config(
                env,
                if inherited_env.is_some() {
                    AuxiliaryEnvironmentApply::InheritedNavigation
                } else {
                    AuxiliaryEnvironmentApply::Navigation
                },
            )
            .map_err(|error| Box::new((error, page_vm.vm().document_runtime.dom_host().clone())))?;
        Ok(page_vm)
    }

    fn finish_construction(
        page_id: PageId,
        local_executor: JsLocalExecutor,
        env: &PageVmEnvConfig,
        runtime_hooks: PageVmRuntimeHooks,
        document_lifecycle: RendererDocumentLifecycleJournalHandle,
        page_task_queue: PageTaskQueue,
        vm: ScriptVm,
        started: Instant,
    ) -> Self {
        let dom_agent_state = vm.renderer_dom_agent_state();
        let report = ScriptExecutionReport::default();
        let creation_id = register_page_vm_creation();
        let document_loader = vm
            .current_main_document_resource_loader()
            .expect("PageVm bootstrap must publish the committed Document resource authority");
        let page_vm = Self {
            page_id,
            creation_id,
            state_capture_sequence: 0,
            document_lifecycle,
            #[cfg(feature = "devtools-protocol")]
            runtime_command_settlement: super::RendererRuntimeCommandOutputSettlement::default(),
            #[cfg(feature = "devtools-protocol")]
            pending_runtime_command_output: None,
            #[cfg(feature = "devtools-protocol")]
            next_runtime_command_output_scope_id: 1,
            vm: Some(vm),
            report,
            report_snapshot_cache: None,
            dom_agent_state,
            #[cfg(feature = "devtools-protocol")]
            pending_dom_mutation_event_batches: Vec::new(),
            last_published_document_title: String::new(),
            #[cfg(feature = "devtools-protocol")]
            css_agent_sessions: HashMap::new(),
            page_task_queue,
            clock_synchronization: None,
            page_action_window: page_action_window::RendererPageActionWindow::default(),
            next_module_script_evaluation_reaction_id: 0,
            target_stage: PageVmInitStage::Load,
            request_client: document_loader.request_client().clone(),
            navigator_identity: env.navigator_identity.clone(),
            runtime_isolated_worlds: env.runtime_isolated_worlds.clone(),
            permission_overrides: env.permission_overrides.clone(),
            document_start_scripts: env.document_start_scripts.iter().cloned().map(std::sync::Arc::new).collect(),
            #[cfg(feature = "devtools-protocol")]
            runtime_bindings: env.runtime_bindings.clone(),
            #[cfg(feature = "devtools-protocol")]
            runtime_inspector_protocol_configurations: env.inspector_protocol_configurations(),
            extra_http_headers: env.extra_http_headers.clone(),
            document_settings: env.document_settings.clone(),
            network_offline: env.network_offline,
            blocked_url_patterns: env.blocked_url_patterns.clone(),
            indexed_db_manager: env.indexed_db_manager.clone(),
            storage_bucket_store: env.storage_bucket_store.clone(),
            fetch_subresource_interception_enabled: env.fetch_subresource_interception_enabled,
            fetch_subresource_interception_resource_type: env
                .fetch_subresource_interception_resource_type,
            layout_configuration: env.layout_configuration,
            wpt_extensions_enabled: env.wpt_extensions_enabled,
            runtime_hooks,
            navigation_response: None,
            replacement_document_commit_handoff: None,
            local_executor,
        };
        debug!(
            phase = "runtime setup",
            elapsed_ms = started.elapsed().as_millis(),
            "page vm runtime initialized"
        );
        page_vm
    }

    fn apply_environment_config(
        &mut self,
        env: &PageVmEnvConfig,
        mode: AuxiliaryEnvironmentApply,
    ) -> Result<()> {
        if mode != AuxiliaryEnvironmentApply::InitialRealm {
            self.vm_mut()
                .set_indexed_db_manager(env.indexed_db_manager.clone());
            if let Some(storage_bucket_store) = env.storage_bucket_store.clone() {
                self.vm_mut().set_storage_bucket_store(storage_bucket_store);
            }
        }
        self.vm_mut().set_web_storage_handles(&env.web_storage);
        if mode == AuxiliaryEnvironmentApply::InitialRealm {
            self.vm_mut().initialize_native_document_settings(&env.document_settings, env.layout_configuration)?;
        } else {
            self.vm_mut().initialize_document_settings(&env.document_settings, env.layout_configuration)?;
            self.document_settings.canvas_backend = Some(self.vm_mut().selected_canvas_backend()?);
        }
        self.vm_mut()
            .set_permission_overrides(&env.permission_overrides);
        self.vm_mut()
            .set_extra_http_headers(&env.extra_http_headers);
        if mode != AuxiliaryEnvironmentApply::Adoption {
            if matches!(
                mode,
                AuxiliaryEnvironmentApply::InitialRealm
                    | AuxiliaryEnvironmentApply::InheritedNavigation
            ) {
                self.vm_mut()
                    .document_runtime
                    .set_initial_document_policy_container(env.document_policy_container.clone());
            } else {
                self.vm_mut()
                    .set_main_navigation_policy_container(env.document_policy_container.clone());
            }
            self.vm_mut()
                .document_runtime
                .set_document_default_language(env.document_default_language.clone());
            self.vm_mut()
                .document_runtime
                .set_document_source_last_modified(env.document_last_modified);
        }
        if mode != AuxiliaryEnvironmentApply::InitialRealm { self.vm_mut().install_shared_buffer_policy()?; }
        if mode == AuxiliaryEnvironmentApply::Adoption {
            self.document_start_scripts = env.document_start_scripts.iter().cloned().map(std::sync::Arc::new).collect();
        }
        let scripts = self.document_start_scripts.clone();
        self.vm_mut().set_shared_document_start_scripts(scripts);
        #[cfg(feature = "devtools-protocol")]
        self.vm_mut()
            .set_stored_runtime_bindings(&env.runtime_bindings);
        self.vm_mut().set_network_offline(env.network_offline);
        self.vm_mut()
            .set_blocked_url_patterns(&env.blocked_url_patterns);
        self.vm_mut().set_fetch_subresource_interception(
            env.fetch_subresource_interception_enabled,
            env.fetch_subresource_interception_resource_type,
        );
        if matches!(
            mode,
            AuxiliaryEnvironmentApply::Navigation | AuxiliaryEnvironmentApply::InheritedNavigation
        ) {
            self.vm_mut()
                .install_navigation_bootstrap_entry(env.navigation_bootstrap_entry.clone());
            if env.navigation_bootstrap_entry.is_none()
                && let Some(position) = env
                    .main_document_commit
                    .as_ref()
                    .and_then(|commit| commit.session_history_position)
            {
                self.vm_mut().install_session_history_position(position);
            }
        }
        Ok(())
    }

    pub(super) fn new_from_parser_stream_and_run_document_start(
        page_id: PageId,
        local_executor: JsLocalExecutor,
        loader: &ResourceRequestClient,
        env: &PageVmEnvConfig,
        runtime_hooks: PageVmRuntimeHooks,
        parser_session: &mut DocumentParserSession,
        started: Instant,
        before_document_start: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<(Self, bool)> {
        let mut page_vm = Self::bootstrap_page_vm_from_stream(
            page_id,
            local_executor,
            loader,
            env,
            runtime_hooks,
            parser_session,
            started,
        )?;
        page_vm.install_stored_runtime_isolated_worlds_on_named_owner_lane()?;
        #[cfg(feature = "devtools-protocol")]
        page_vm.install_stored_runtime_bindings_on_named_owner_lane()?;
        let null_custom_element_registry_elements =
            parser_session.take_parser_stream_null_custom_element_registry_elements();
        page_vm
            .vm_mut()
            .apply_parser_created_null_registry_associations_in_default_context(
                &null_custom_element_registry_elements,
            )?;
        before_document_start(&mut page_vm)?;
        // Run document-start scripts directly on the runtime's live document.
        // The DomHost stays in the runtime; the next parser step borrows its
        // runtime DOM consumer instead of taking DOM ownership away.
        let document_start_scripts = page_vm.document_start_scripts.clone();
        page_vm.run_document_start_scripts_on_named_owner_lane(&document_start_scripts, |_| {})?;
        let navigation_triggered = page_vm.vm_mut().has_pending_location_navigation();
        Ok((page_vm, navigation_triggered))
    }

    pub(super) fn admit_scanned_stylesheet_preload(
        &mut self,
        request_url: Url,
        media: Option<&str>,
        options: crate::stylesheet_blocking::StylesheetFetchOptions,
        request_resource_type: moli_fetch::RequestResourceType,
        link_preload: bool,
    ) -> ScannedStylesheetAdmission {
        if self.vm().fetch_subresource_interception_matches(
            crate::types::SubresourceResourceType::Stylesheet,
        ) {
            return ScannedStylesheetAdmission::DeferredToParser(
                ScannedStylesheetDeferral::FetchInterception,
            );
        }
        if !self.vm().stylesheet_preload_media_matches(media) {
            return ScannedStylesheetAdmission::DeferredToParser(
                ScannedStylesheetDeferral::MediaMismatch,
            );
        }

        let (_, enforced_violation) = self
            .vm()
            .document_runtime
            .style_element_request_csp_check(
                &request_url,
                crate::content_security_policy::ContentSecurityPolicyStyleElementRequest {
                    nonce: options.nonce(),
                },
            )
            .into_violations();
        if enforced_violation.is_some() {
            return ScannedStylesheetAdmission::DeferredToParser(
                ScannedStylesheetDeferral::ContentSecurityPolicy,
            );
        }

        match self
            .vm_mut()
            .document_runtime
            .preload_stylesheet_with_request_metadata(
                request_url,
                options,
                request_resource_type,
                link_preload,
            ) {
            Ok(_) => ScannedStylesheetAdmission::Admitted,
            Err(
                crate::document_runtime::OwnerlessStylesheetAdmissionError::ContentSecurityPolicy,
            ) => ScannedStylesheetAdmission::DeferredToParser(
                ScannedStylesheetDeferral::ContentSecurityPolicy,
            ),
        }
    }

    pub(super) fn admit_scanned_image_preload(
        &mut self,
        request_url: Url,
        fetch_priority: Option<moli_fetch::FetchPriorityHint>,
        small: bool,
    ) -> ScannedImageAdmission {
        if self
            .vm()
            .fetch_subresource_interception_matches(crate::types::SubresourceResourceType::Image)
        {
            return ScannedImageAdmission::DeferredToParser(
                ScannedImageDeferral::FetchInterception,
            );
        }
        let (_, enforced_violation) = self
            .vm()
            .document_runtime
            .document_subresource_csp_check(
                &request_url,
                crate::document_runtime::DocumentSubresourceCspKind::Image,
            )
            .into_violations();
        if enforced_violation.is_some() {
            return ScannedImageAdmission::DeferredToParser(
                ScannedImageDeferral::ContentSecurityPolicy,
            );
        }
        let start = self
            .vm_mut()
            .start_scanned_image_preload(request_url, fetch_priority, small);
        match start {
            Ok(crate::network_host::ScannedImagePreloadStart::Admitted) => {
                ScannedImageAdmission::Admitted
            }
            Ok(crate::network_host::ScannedImagePreloadStart::ServiceWorker) => {
                ScannedImageAdmission::DeferredToParser(ScannedImageDeferral::ServiceWorker)
            }
            Ok(crate::network_host::ScannedImagePreloadStart::Disabled) | Err(_) => {
                ScannedImageAdmission::DeferredToParser(ScannedImageDeferral::Disabled)
            }
        }
    }

    pub(super) fn admit_scanned_script_preload(
        &self,
        request_url: &Url,
        fetch_metadata: &crate::planning::ScriptFetchMetadata,
    ) -> ScannedScriptAdmission {
        if !self.main_document_scripting_enabled() {
            return ScannedScriptAdmission::DeferredToParser(
                ScannedScriptDeferral::ScriptExecutionDisabled,
            );
        }
        if self
            .vm()
            .fetch_subresource_interception_matches(crate::types::SubresourceResourceType::Script)
        {
            return ScannedScriptAdmission::DeferredToParser(
                ScannedScriptDeferral::FetchInterception,
            );
        }
        if self
            .vm()
            .document_runtime
            .script_element_request_csp_violation_with_request(
                request_url,
                crate::content_security_policy::ContentSecurityPolicyScriptElementRequest {
                    nonce: fetch_metadata.nonce.as_deref(),
                    integrity: fetch_metadata.integrity.as_deref(),
                    parser_inserted: true,
                },
            )
            .is_some()
        {
            return ScannedScriptAdmission::DeferredToParser(
                ScannedScriptDeferral::ContentSecurityPolicy,
            );
        }
        ScannedScriptAdmission::Admitted
    }

    fn bootstrap_page_vm_from_stream(
        page_id: PageId,
        local_executor: JsLocalExecutor,
        loader: &ResourceRequestClient,
        env: &PageVmEnvConfig,
        runtime_hooks: PageVmRuntimeHooks,
        parser_session: &mut DocumentParserSession,
        started: Instant,
    ) -> Result<PageVm> {
        let reuses_initial_window = runtime_hooks.reused_initial_window.is_some();
        let mut page_vm =
            parser_session.with_parser_stream_dom_host_for_bootstrap(|bootstrap_document| {
                PageVm::new_with_bootstrap_document_recovery(
                    page_id,
                    local_executor,
                    loader,
                    env,
                    runtime_hooks,
                    bootstrap_document,
                    started,
                )
            })?;
        if reuses_initial_window {
            crate::runtime::phase_one::rebind_main_document_parser_before_parsing(
                parser_session,
                page_vm.vm_mut(),
                crate::runtime::phase_one::main_document_parser_scripting_enabled(env),
            );
        }
        {
            let fallback = env.document_default_language.as_deref();
            let dom_host = page_vm.vm_mut().document_runtime.dom_host_mut();
            crate::document_language::sync_document_default_language_from_meta(dom_host, fallback);
        }
        page_vm
            .vm_mut()
            .set_wpt_extensions_enabled(env.wpt_extensions_enabled)?;
        #[cfg(feature = "devtools-protocol")]
        page_vm.restore_runtime_inspector_sessions_on_named_owner_lane(
            #[cfg(feature = "devtools-protocol")]
            &env.runtime_inspector_session_restore_snapshots,
        )?;
        Ok(page_vm)
    }
}
