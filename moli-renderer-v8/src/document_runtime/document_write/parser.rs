impl DocumentRuntime {
    fn pump_document_write_parser_step(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        stream: &DocumentStream,
        input: DocumentWriteParserPumpInput<'_>,
    ) -> DocumentWriteParserPumpStep {
        let outcome =
            self.with_dom_host_parse_step(|runtime| {
                let mut mutation_owner = DocumentWriteParserMutationOwner {
                    runtime,
                    scope,
                    host_ptr,
                    target: DocumentWriteParserMutationTarget::LiveDocument,
                };
                match input {
                    DocumentWriteParserPumpInput::Inserted(chunk) => stream
                        .pump_parser_inserted_step_with_runtime_dom_consumer(
                            chunk,
                            &mut mutation_owner,
                        ),
                    DocumentWriteParserPumpInput::Ordinary(chunk) => stream
                        .pump_parser_step_with_runtime_dom_consumer(chunk, &mut mutation_owner),
                    DocumentWriteParserPumpInput::QueuedOrBuffered => stream
                        .pump_next_parser_step_with_runtime_dom_consumer(0, &mut mutation_owner),
                }
            });
        let null_custom_element_registry_elements =
            stream.take_parser_stream_null_custom_element_registry_elements();
        custom_elements::apply_parser_created_null_registry_associations(
            host_ptr,
            &null_custom_element_registry_elements,
        );
        unsafe { &mut *host_ptr }.resync_child_browsing_contexts(scope);
        DocumentWriteParserPumpStep { outcome }
    }

    fn take_suspended_document_write_insertion(
        &mut self,
        document_handle: DomHandle,
        parser_bridge: &ParserConnectedScriptBridge,
        cause: ParserSuspensionCause,
    ) -> SuspendedDocumentWriteInsertion {
        SuspendedDocumentWriteInsertion {
            document_handle,
            document_incarnation: self.document_incarnation.clone(),
            parser_bridge: parser_bridge.clone(),
            resume_permit: parser_bridge.suspend(cause),
            resume_permit_consumed: false,
        }
    }

    fn suspend_document_write_stylesheet_blocked_script(
        &mut self,
        document_handle: DomHandle,
        parser_bridge: &ParserConnectedScriptBridge,
        node: DomHandle,
        start_line: u64,
        start_column: u64,
        script: PreparedScript,
        blocking_signatures_before: HashSet<DocumentBlockingStylesheetSignature>,
    ) -> bool {
        self.note_parser_script_start_position(node, start_line, start_column);
        let _ = self.dom_host_mut().set_script_already_started(node, true);
        let insertion = self.take_suspended_document_write_insertion(
            document_handle,
            parser_bridge,
            ParserSuspensionCause::ParserClassicStylesheets { script: node },
        );
        self.install_pending_parser_insertion(PendingParserInsertion {
            insertion,
            blocking_signatures: blocking_signatures_before,
            work: ParserInsertionWork::Script {
                node,
                start_line,
                start_column,
                script,
            },
            resume_after_completion: VecDeque::new(),
        });
        true
    }

    fn suspend_document_write_stylesheet_parser_pause(
        &mut self,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        parser_bridge: &ParserConnectedScriptBridge,
        stylesheet_owner: DomHandle,
        blocking_signatures: HashSet<DocumentBlockingStylesheetSignature>,
    ) -> bool {
        let insertion = self.take_suspended_document_write_insertion(
            document_handle,
            parser_bridge,
            ParserSuspensionCause::ParserCreatedStylesheet {
                owner: stylesheet_owner,
            },
        );
        let preload_html = parser_bridge
            .insertion_controller()
            .with_parser_stream(DocumentStream::snapshot_pending_input);
        self.scan_document_write_script_preloads(host_ptr, &preload_html, true);
        self.install_pending_parser_insertion(PendingParserInsertion {
            insertion,
            blocking_signatures,
            work: ParserInsertionWork::StylesheetBoundary,
            resume_after_completion: VecDeque::new(),
        });
        true
    }

    fn start_document_write_stylesheet_blocked_external_script(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        parser_bridge: &ParserConnectedScriptBridge,
        node: DomHandle,
        start_line: u64,
        start_column: u64,
        script: PreparedScript,
        blocking_signatures_before: HashSet<DocumentBlockingStylesheetSignature>,
    ) -> bool {
        self.note_parser_script_start_position(node, start_line, start_column);
        let _ = self.dom_host_mut().set_script_already_started(node, false);
        let DocumentWriteScriptRunOutcome::Suspend(start) = self
            .run_prepared_document_write_connected_script(
                scope,
                host_ptr,
                node,
                script,
                Some(parser_bridge.clone()),
            )
        else {
            return false;
        };
        let insertion = self.take_suspended_document_write_insertion(
            document_handle,
            parser_bridge,
            ParserSuspensionCause::ParserClassicSource { script: node },
        );
        self.start_document_write_external_script_load(
            scope,
            host_ptr,
            *start,
            insertion,
            blocking_signatures_before,
        );
        true
    }

    pub(crate) fn resume_document_write_stylesheet_blocked_script(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
    ) -> bool {
        self.resume_ready_parser_insertion(scope, host_ptr)
            .is_some()
    }

    /// Resource notifications update the pending work, then enter this common
    /// gate. Neither source completion nor stylesheet completion can execute
    /// a script while the other prerequisite remains unresolved.
    fn resume_ready_parser_insertion(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
    ) -> Option<DocumentWriteExternalScriptLoadApplication> {
        let signatures = self.pending_parser_insertion()?.blocking_signatures.clone();
        if self.has_pending_parser_script_blocking_stylesheet_signatures(signatures.iter()) {
            return None;
        }
        let pending = self.pending_parser_insertion_mut()?;
        pending.blocking_signatures.clear();
        if matches!(
            &pending.work,
            ParserInsertionWork::ExternalScript {
                ready_completion: None,
                ..
            }
        ) {
            return (!signatures.is_empty())
                .then_some(DocumentWriteExternalScriptLoadApplication::Applied);
        }
        let pending = self.take_pending_parser_insertion()?;
        match &pending.work {
            ParserInsertionWork::ExternalScript { .. } => {
                Some(self.finish_document_write_external_script_load(scope, host_ptr, pending))
            }
            ParserInsertionWork::Script { .. } => {
                self.finish_stylesheet_blocked_parser_script(scope, host_ptr, pending);
                Some(DocumentWriteExternalScriptLoadApplication::Applied)
            }
            ParserInsertionWork::StylesheetBoundary => {
                self.document_write_script_preload_scanner = None;
                let _ = self.resume_suspended_document_write_insertion(
                    scope,
                    host_ptr,
                    pending.insertion,
                );
                let _ = self.resume_document_write_continuations(
                    scope,
                    host_ptr,
                    pending.resume_after_completion,
                );
                let _ = self.finish_root_document_parser_stream_if_ready(scope, host_ptr);
                Some(DocumentWriteExternalScriptLoadApplication::Applied)
            }
        }
    }

    fn finish_stylesheet_blocked_parser_script(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        pending: PendingParserInsertion,
    ) -> bool {
        let PendingParserInsertion {
            mut insertion,
            work,
            resume_after_completion,
            ..
        } = pending;
        let ParserInsertionWork::Script {
            node,
            start_line,
            start_column,
            script,
        } = work
        else {
            unreachable!()
        };
        if !Self::resume_document_write_insertion_permit(&mut insertion) {
            return false;
        }
        self.note_parser_script_start_position(node, start_line, start_column);
        let _ = self.dom_host_mut().set_script_already_started(node, false);
        match self.run_prepared_document_write_connected_script(
            scope,
            host_ptr,
            node,
            script,
            Some(insertion.parser_bridge.clone()),
        ) {
            DocumentWriteScriptRunOutcome::Complete => {
                if insertion.document_incarnation != self.document_incarnation {
                    return false;
                }
                let parser_bridge = insertion.parser_bridge.clone();
                self.set_current_script_context(CurrentScriptContextSpec {
                    handle: Some(node),
                    parser_write_insertion_point_active: true,
                    parser_bridge: Some(parser_bridge),
                });
                let _ = self.resume_suspended_document_write_insertion(scope, host_ptr, insertion);
                self.clear_current_script_handle();
                let _ = self.resume_document_write_continuations(
                    scope,
                    host_ptr,
                    resume_after_completion,
                );
                let _ = self.finish_root_document_parser_stream_if_ready(scope, host_ptr);
                true
            }
            DocumentWriteScriptRunOutcome::Suspend(start) => {
                if insertion.document_incarnation != self.document_incarnation {
                    return false;
                }
                Self::resuspend_document_write_insertion(
                    &mut insertion,
                    ParserSuspensionCause::ParserClassicSource { script: node },
                );
                self.start_document_write_external_script_load(
                    scope,
                    host_ptr,
                    *start,
                    insertion,
                    HashSet::new(),
                );
                let _ = self.resume_document_write_continuations(
                    scope,
                    host_ptr,
                    resume_after_completion,
                );
                true
            }
        }
    }

    fn run_prepared_document_write_parser_script(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        parser_bridge: &ParserConnectedScriptBridge,
        node: DomHandle,
        start_line: u64,
        start_column: u64,
        script: PreparedScript,
    ) -> bool {
        self.note_parser_script_start_position(node, start_line, start_column);
        let _ = self.dom_host_mut().set_script_already_started(node, false);
        match self.run_prepared_document_write_connected_script(
            scope,
            host_ptr,
            node,
            script,
            Some(parser_bridge.clone()),
        ) {
            DocumentWriteScriptRunOutcome::Complete => {
                self.has_pending_document_write_parser_blocking_work()
            }
            DocumentWriteScriptRunOutcome::Suspend(start) => self
                .suspend_document_write_parser_handoff(
                    scope,
                    host_ptr,
                    document_handle,
                    parser_bridge,
                    start,
                ),
        }
    }
    fn queue_document_write_parser_owned_post_parse_script(
        &mut self,
        host_ptr: *mut JsContextHost,
        node: DomHandle,
        start_line: u64,
        start_column: u64,
        blocking_signatures_before: HashSet<DocumentBlockingStylesheetSignature>,
        mut script: PreparedScript,
    ) {
        self.note_parser_script_start_position(node, start_line, start_column);
        if script.host_script_handle.is_none() {
            script.host_script_handle = Some(self.bind_parser_owned_script_handle_for_node(node));
        }
        let _ = self.dom_host_mut().set_script_already_started(node, true);

        if matches!(script.mode, ScriptMode::Defer | ScriptMode::ModuleDefer) {
            let script_node_id = script.node_id;
            let script_url = script.url.clone();
            let Some(task_owner) = (unsafe { &*host_ptr }).current_main_document_task_owner()
            else {
                debug!(
                    ?script_node_id,
                    url = %script_url,
                    "dropping document.write parser-deferred script without a main document owner"
                );
                return;
            };
            let Some(load_delay_token) = (unsafe { &mut *host_ptr })
                .acquire_current_main_parser_deferred_script_load_delay(task_owner)
            else {
                debug!(
                    ?task_owner,
                    ?script_node_id,
                    url = %script_url,
                    "dropping document.write parser-deferred script without lifecycle ownership"
                );
                return;
            };
            let shared_preload = self
                .main_document_script_preloads
                .shared_preload_for_script(&script);
            let document_character_set = self.document_character_set().to_owned();
            let Some(start) = self.accept_main_parser_deferred_script(
                task_owner,
                script,
                shared_preload,
                Some(&document_character_set),
                blocking_signatures_before,
                load_delay_token,
            ) else {
                let released = (unsafe { &mut *host_ptr })
                    .release_main_parser_deferred_script_load_delay(task_owner, load_delay_token);
                debug_assert!(
                    released,
                    "rejected document.write parser-deferred acceptance must release its lifecycle token"
                );
                return;
            };
            self.enqueue_main_parser_deferred_script_start(start);
            tracing::debug!(
                ?task_owner,
                ?load_delay_token,
                ?script_node_id,
                url = %script_url,
                "accepted document.write parser-deferred PendingScript before graph/source start"
            );
            return;
        }

        if script.mode == ScriptMode::Normal {
            self.send_parser_owned_pre_domcontentloaded_page_owned_work(vec![
                parser_prepared_script_page_owned_work(script, blocking_signatures_before),
            ]);
            return;
        }

        assert_eq!(
            script.mode,
            ScriptMode::Async,
            "defer-like parser scripts must enter the parser-deferred scheduler"
        );
        let task_owner = (unsafe { &*host_ptr })
            .current_main_document_task_owner()
            .expect("document.write async script requires the current main Document owner");
        let load_delay_kind = if script.kind == ScriptKind::Module {
            MainDocumentScriptLoadDelayKind::Module
        } else {
            MainDocumentScriptLoadDelayKind::Classic
        };
        let load_delay_binding = (unsafe { &mut *host_ptr })
            .acquire_current_main_document_script_load_delay(task_owner, load_delay_kind)
            .expect("document.write async script requires exact lifecycle ownership");

        if script.kind == ScriptKind::Module {
            let admission = MainParserAsyncModuleAdmission::new(script, load_delay_binding);
            let result = self.enqueue_main_parser_async_module_admission(admission);
            assert!(
                result.is_ok(),
                "a live document.write module must retain its exact main-runtime admission route"
            );
            return;
        }

        let resource_loader = (unsafe { &*host_ptr })
            .current_main_document_resource_loader()
            .expect("document.write async classic requires its exact Document resource loader");
        let source_load = SharedScriptSourceLoad::spawn_with_request_resource_type(
            script.clone(),
            resource_loader.fetch_context().request_origin(),
            resource_loader.request_client().clone(),
            resource_loader.task_runner(),
            Some(self.document_character_set().to_owned()),
            None,
        );
        let work = PostParsePageOwnedWork::document_script_work(
            PageOwnedDocumentScriptWork::parser_async_script_waiting_for_source(
                DocumentScriptExecutionLane::AsyncPhase,
                script,
                source_load,
                Some(load_delay_binding),
            ),
        );
        let result = self.enqueue_main_document_post_parse_work(work);
        assert!(
            result.is_ok(),
            "a live document.write async classic must retain its exact main-runtime route"
        );
    }

    fn run_prepared_document_write_import_map(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        node: DomHandle,
        start_line: u64,
        start_column: u64,
        import_map: PreparedImportMap,
    ) {
        self.note_parser_script_start_position(node, start_line, start_column);
        let host_script_handle = self.bind_parser_owned_script_handle_for_node(import_map.node_id);
        let _ = self.dom_host_mut().set_script_already_started(node, true);
        match import_map.source {
            PreparedImportMapSource::Inline(source) => {
                if let Err(message) =
                    self.register_import_map_source_with_base_url(&source, &import_map.base_url)
                    && let Err(error) = context_bootstrap::dispatch_window_report_error_message(
                        scope,
                        host_ptr,
                        &message,
                        Some(import_map.initiator_url.as_str()),
                    )
                {
                    debug!(
                        host_script_handle,
                        error, "document.write inline importmap window error dispatch failed"
                    );
                }
            }
            PreparedImportMapSource::ExternalUnsupported => {
                let _ = self.enqueue_script_event_lifecycle_work(
                    ScriptEventKind::Error,
                    &host_script_handle,
                );
            }
        }
    }

    fn suspend_document_write_parser_handoff(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        parser_bridge: &ParserConnectedScriptBridge,
        start: Box<DocumentWriteExternalScriptStart>,
    ) -> bool {
        let script = start.node;
        let insertion = self.take_suspended_document_write_insertion(
            document_handle,
            parser_bridge,
            ParserSuspensionCause::ParserClassicSource { script },
        );
        self.start_document_write_external_script_load(
            scope,
            host_ptr,
            *start,
            insertion,
            HashSet::new(),
        )
    }

    fn handle_document_write_parser_handoff(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        parser_bridge: &ParserConnectedScriptBridge,
        handoff: ParserScriptHandoff,
    ) -> bool {
        match handoff {
            ParserScriptHandoff::BlockingClassic {
                node_id,
                start_line,
                start_column,
                blocking_signatures_before,
                script,
            } => {
                if self.has_pending_parser_script_blocking_stylesheet_signatures(
                    blocking_signatures_before.iter(),
                ) {
                    if matches!(script.source, crate::planning::ScriptSource::External) {
                        self.start_document_write_stylesheet_blocked_external_script(
                            scope,
                            host_ptr,
                            document_handle,
                            parser_bridge,
                            node_id,
                            start_line,
                            start_column,
                            script,
                            blocking_signatures_before,
                        )
                    } else {
                        self.suspend_document_write_stylesheet_blocked_script(
                            document_handle,
                            parser_bridge,
                            node_id,
                            start_line,
                            start_column,
                            script,
                            blocking_signatures_before,
                        )
                    }
                } else {
                    self.run_prepared_document_write_parser_script(
                        scope,
                        host_ptr,
                        document_handle,
                        parser_bridge,
                        node_id,
                        start_line,
                        start_column,
                        script,
                    )
                }
            }
            ParserScriptHandoff::AsyncPostParse {
                node_id,
                start_line,
                start_column,
                script,
            } => {
                self.queue_document_write_parser_owned_post_parse_script(
                    host_ptr,
                    node_id,
                    start_line,
                    start_column,
                    HashSet::new(),
                    script,
                );
                false
            }
            ParserScriptHandoff::NonAsyncPostParse {
                node_id,
                start_line,
                start_column,
                blocking_signatures_before,
                script,
            } => {
                self.queue_document_write_parser_owned_post_parse_script(
                    host_ptr,
                    node_id,
                    start_line,
                    start_column,
                    blocking_signatures_before,
                    script,
                );
                false
            }
            ParserScriptHandoff::ImportMap {
                node_id,
                start_line,
                start_column,
                import_map,
            } => {
                self.run_prepared_document_write_import_map(
                    scope,
                    host_ptr,
                    node_id,
                    start_line,
                    start_column,
                    import_map,
                );
                false
            }
            ParserScriptHandoff::NoExecution {
                node_id, outcome, ..
            } => {
                crate::host::apply_parser_script_element_state_transition(
                    self.dom_host_mut(),
                    node_id,
                    outcome.element_state_transition(),
                );
                if let (_, _, Some(run)) = outcome.into_parts() {
                    self.record_parser_no_execution_run(run);
                }
                false
            }
            ParserScriptHandoff::PreparationFailure {
                node_id, failure, ..
            } => {
                crate::host::apply_parser_script_element_state_transition(
                    self.dom_host_mut(),
                    node_id,
                    failure.element_state_transition(),
                );
                self.send_parser_owned_pre_domcontentloaded_page_owned_work(vec![
                    parser_script_preparation_failure_page_owned_work(failure),
                ]);
                false
            }
        }
    }

    fn write_html_via_parser_stream(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        html: &str,
        resume_existing_insertion: bool,
        parser_bridge: &ParserConnectedScriptBridge,
    ) -> bool {
        let insertion_controller = parser_bridge.insertion_controller();
        let parser_input_session = insertion_controller.input_session();
        parser_input_session.enqueue_script_input_preload_html(html.to_owned());

        let mut chunk = parser_input_session.take_current_script_input_html();
        chunk.push_str(html);
        if chunk.is_empty() && !resume_existing_insertion {
            return true;
        }
        // One logical pump session includes processing the tokenizer yield and
        // any synchronous parser continuation it triggers. In particular, a
        // cache-hot external script can suspend and resume recursively before
        // this call returns. Parser finalization must wait for the outermost
        // pump frame, matching Blink's nested PumpTokenizer session boundary.
        let _pump_guard = parser_bridge.begin_pump();
        let _parser_insertion_session = self.enter_parser_insertion_session();
        let mut begin_insertion = !chunk.is_empty();

        loop {
            let parser_step = {
                let input = if begin_insertion {
                    DocumentWriteParserPumpInput::Inserted(chunk.as_str())
                } else if resume_existing_insertion && chunk.is_empty() {
                    // Resuming a parser-inserted frame can expose either the
                    // tokenizer's buffered parent frame or a later root input
                    // segment. The parser owns that ordering; selecting its
                    // next queued input is required to make progress once the
                    // tokenizer buffer itself is empty.
                    DocumentWriteParserPumpInput::QueuedOrBuffered
                } else {
                    DocumentWriteParserPumpInput::Ordinary(chunk.as_str())
                };
                insertion_controller.with_parser_stream(|stream| {
                    self.pump_document_write_parser_step(scope, host_ptr, stream, input)
                })
            };
            let DocumentWriteParserPumpStep {
                outcome:
                    ParserPumpOutcome {
                        result,
                        discovered_async_prefetch_scripts: _,
                        discovered_modulepreload_link_candidates,
                        discovered_blocking_stylesheet_inputs,
                    },
            } = parser_step;
            let discovered_parser_meta_csp_candidates = insertion_controller
                .with_parser_stream(DocumentStream::drain_discovered_parser_meta_csp_candidates);
            for handle in &discovered_parser_meta_csp_candidates {
                self.process_parser_meta_content_security_policy(*handle);
            }
            parser_input_session
                .note_processed_insertion_meta_csp(discovered_parser_meta_csp_candidates.len());
            self.accept_document_write_parser_modulepreloads(
                scope,
                host_ptr,
                discovered_modulepreload_link_candidates,
            );
            self.run_pending_parser_post_step_runtime_work(scope, host_ptr);
            chunk.clear();
            begin_insertion = false;

            let completed_stylesheet_clients = self
                .note_discovered_document_owned_blocking_stylesheet_inputs(
                    discovered_blocking_stylesheet_inputs.iter(),
                );
            self.settle_stylesheet_link_clients_in_current_scope(
                scope,
                host_ptr,
                completed_stylesheet_clients,
            );

            match result {
                ParserPumpStep::InputDrained
                | ParserPumpStep::Yield(ParserYield::OwnerInterrupted) => {
                    return true;
                }
                ParserPumpStep::Yield(ParserYield::CustomElementConstruction(_handoff)) => {
                    // The handoff data is parser-side infrastructure for the future token-time
                    // construction owner. document.write keeps current post-sync construction
                    // behavior until that owner can safely run constructors from a shallow V8
                    // entry.
                }
                ParserPumpStep::Yield(ParserYield::BlockingStylesheet(pause)) => {
                    if self.current_document_resource_loader().is_none() {
                        continue;
                    }
                    let blocking_signatures = discovered_blocking_stylesheet_inputs
                        .iter()
                        .map(|input| input.signature().clone())
                        .collect::<HashSet<_>>();
                    if !blocking_signatures.is_empty()
                        && self.has_pending_parser_script_blocking_stylesheet_signatures(
                            blocking_signatures.iter(),
                        )
                        && self.suspend_document_write_stylesheet_parser_pause(
                            host_ptr,
                            document_handle,
                            parser_bridge,
                            pause.node_id,
                            blocking_signatures,
                        )
                    {
                        return true;
                    }
                }
                ParserPumpStep::Yield(ParserYield::Script(handoff)) => {
                    if self.handle_document_write_parser_handoff(
                        scope,
                        host_ptr,
                        document_handle,
                        parser_bridge,
                        *handoff,
                    ) {
                        return true;
                    }
                }
            }
        }
    }

    /// Applies parser-discovered modulepreload insertion work before the
    /// document.write parser resumes. This mirrors the normal main-parser
    /// boundary: module-map registration and fetch start are synchronous with
    /// link insertion; only link errors and network terminals are queued.
    fn accept_document_write_parser_modulepreloads(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        link_handles: Vec<DomHandle>,
    ) {
        if link_handles.is_empty() {
            return;
        }
        let (document_owner, resource_scheduler) = unsafe {
            let host = &*host_ptr;
            let Some(document_owner) = host.current_main_document_task_owner() else {
                tracing::error!(
                    "document.write parser discovered modulepreload without a current Document owner"
                );
                return;
            };
            if host.current_main_document_resource_loader().is_none() {
                tracing::error!(
                    ?document_owner,
                    "document.write parser discovered modulepreload without a Document resource authority"
                );
                return;
            }
            (document_owner, host.resource_scheduler())
        };

        let (requests, runtime_warnings, _) = self
            .accept_parser_discovered_modulepreload_links(link_handles)
            .into_parts();
        for runtime_warning in runtime_warnings {
            record_document_write_modulepreload_warning(scope, host_ptr, runtime_warning);
        }
        for request in requests {
            match self.start_main_document_modulepreload_fetch(
                document_owner,
                &resource_scheduler,
                request,
            ) {
                Ok(outcome) => {
                    let (_, csp_violations, runtime_warning) = outcome.into_parts();
                    for violation in csp_violations {
                        self.queue_content_security_policy_violation_event_best_effort(
                            scope, host_ptr, &violation,
                        );
                    }
                    if let Some(runtime_warning) = runtime_warning {
                        record_document_write_modulepreload_warning(
                            scope,
                            host_ptr,
                            runtime_warning,
                        );
                    }
                }
                Err(error) => record_document_write_modulepreload_warning(
                    scope,
                    host_ptr,
                    format!(
                        "parser-discovered modulepreload failed before fetch scheduling: {}",
                        error.message()
                    ),
                ),
            }
        }
    }

    pub(crate) fn write_html(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        html: &str,
    ) -> bool {
        if self.has_pending_document_write_parser_blocking_work() {
            self.scan_document_write_script_preloads(host_ptr, html, false);
        }
        if self.append_to_pending_parser_insertion(html) {
            return true;
        }

        let parser_bridge = self
            .root_document_parser
            .as_ref()
            .and_then(ParserConnectedScriptBridge::for_session)
            .or_else(|| self.current_parser_bridge())
            .expect("document.write() must have a live root stream or parser insertion controller");
        self.write_html_via_parser_stream(
            scope,
            host_ptr,
            document_handle,
            html,
            false,
            &parser_bridge,
        )
    }
}
