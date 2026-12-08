impl DocumentRuntime {
    pub(crate) fn has_pending_document_write_external_script_load(&self) -> bool {
        self.document_write_external_script_fetch_target().is_some()
    }

    fn document_write_external_script_fetch_target(
        &self,
    ) -> Option<crate::types::DocumentWriteExternalScriptFetchTarget> {
        match &self.pending_parser_insertion()?.work {
            ParserInsertionWork::ExternalScript { target, .. } => Some(*target),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(crate) fn pending_document_write_external_script_fetch_target(
        &self,
    ) -> Option<crate::types::DocumentWriteExternalScriptFetchTarget> {
        self.document_write_external_script_fetch_target()
    }

    pub(crate) fn has_document_write_external_script_fetch_target(
        &self,
        target: crate::types::DocumentWriteExternalScriptFetchTarget,
    ) -> bool {
        self.document_write_external_script_fetch_target() == Some(target)
            || self
                .document_write_script_preloads
                .values()
                .any(|preload| preload.target == target)
    }

    pub(crate) fn has_pending_document_write_parser_blocking_work(&self) -> bool {
        self.pending_parser_insertion().is_some()
    }

    pub(crate) fn has_unfinished_root_document_parser_stream(&self) -> bool {
        self.root_document_parser.is_some()
    }

    pub(crate) fn has_pending_document_write_stylesheet_blocked_script(&self) -> bool {
        self.pending_parser_insertion()
            .is_some_and(|pending| !pending.blocking_signatures.is_empty())
    }

    pub(crate) fn document_write_stylesheet_blocked_script_is_ready(&mut self) -> bool {
        let Some(signatures) = self
            .pending_parser_insertion()
            .filter(|pending| !pending.blocking_signatures.is_empty())
            .map(|pending| pending.blocking_signatures.clone())
        else {
            return false;
        };
        !self.has_pending_parser_script_blocking_stylesheet_signatures(signatures.iter())
    }

    fn allocate_document_write_external_script_load_id(&mut self) -> u64 {
        let load_id = self.next_document_write_external_script_load_id;
        self.next_document_write_external_script_load_id = self
            .next_document_write_external_script_load_id
            .checked_add(1)
            .expect("document.write external-script load id space exhausted");
        load_id
    }

    fn scan_document_write_script_preloads(
        &mut self,
        host_ptr: *mut JsContextHost,
        html: &str,
        reset_scanner: bool,
    ) {
        if html.is_empty() || unsafe { &*host_ptr }.fetch_subresource_interception_enabled() {
            return;
        }
        let Some(resource_loader) = self.current_document_resource_loader() else {
            return;
        };
        let request_client = resource_loader.request_client().clone();
        if reset_scanner || self.document_write_script_preload_scanner.is_none() {
            let initiator_url = self
                .dom_host
                .document_base_url()
                .unwrap_or_else(|| self.document_url().clone());
            self.document_write_script_preload_scanner = Some(Box::new(
                crate::runtime::IncrementalBufferedScriptPreloadScanner::new(initiator_url),
            ));
        }
        let requests = self
            .document_write_script_preload_scanner
            .as_mut()
            .expect("document-write preload scanner must be installed")
            .push_html(html);
        let completion_tx = unsafe { &*host_ptr }.resource_completion_sender();
        let document_character_set = self.document_character_set().to_owned();
        let Some(task_owner) = unsafe { &*host_ptr }.current_main_document_task_owner() else {
            return;
        };
        let document_url = self.document_url().clone();
        for request in requests {
            if !request.is_parser_blocking_classic() {
                continue;
            }
            if self
                .script_element_request_csp_violation_with_request(
                    &request.url,
                    crate::content_security_policy::ContentSecurityPolicyScriptElementRequest {
                        nonce: request.fetch_metadata().nonce.as_deref(),
                        integrity: request.fetch_metadata().integrity.as_deref(),
                        parser_inserted: true,
                    },
                )
                .is_some()
            {
                // The real parser-owned script element remains responsible for
                // violation reporting and its eventual error transition.
                continue;
            }
            let key = request.cache_key();
            if self.document_write_script_preloads.contains_key(&key) {
                continue;
            }
            let load_id = self.allocate_document_write_external_script_load_id();
            let target =
                crate::types::DocumentWriteExternalScriptFetchTarget::new(task_owner, load_id);
            let script = request.to_preload_script();
            let resource_type_hint = request.resource_type_hint();
            self.document_write_script_preloads.insert(
                key,
                DocumentWriteScriptPreload {
                    request,
                    target,
                    ready_completion: None,
                },
            );
            let request_client = request_client.clone();
            let completion_tx = completion_tx.clone();
            let document_character_set = document_character_set.clone();
            let network_attribution =
                crate::types::DocumentWriteExternalScriptNetworkAttribution::new(
                    document_url.clone(),
                    script.url.clone(),
                );
            let request_origin = resource_loader.fetch_context().request_origin();
            resource_loader.spawn_resource_task(async move {
                let outcome = crate::planning::load_prepared_script_source_outcome_with_document_character_set(
                    &script,
&request_origin,
                    &request_client,
                    Some(&document_character_set),
                    Some(resource_type_hint),
                )
                .await;
                let _ = completion_tx.send_document_write_external_script(
                    crate::types::DocumentWriteExternalScriptLoadCompletion::new(
                        target,
                        outcome.source_result,
                        outcome.network_result,
                        network_attribution,
                    ),
                );
            });
        }
    }

    fn take_matching_document_write_script_preload(
        &mut self,
        script: &PreparedScript,
    ) -> Option<DocumentWriteScriptPreload> {
        let key = crate::runtime::BufferedScriptPreloadKey::from_script(script)?;
        let preload = self.document_write_script_preloads.remove(&key)?;
        if preload.request.matches_script(script) {
            Some(preload)
        } else {
            self.document_write_script_preloads.insert(key, preload);
            None
        }
    }

    fn append_to_pending_parser_insertion(&mut self, html: &str) -> bool {
        let Some(pending) = self.pending_parser_insertion() else {
            return false;
        };
        let input = pending
            .insertion
            .parser_bridge
            .insertion_controller()
            .input_session();
        input.enqueue_script_input_html(html.to_owned());
        input.enqueue_script_input_preload_html(html.to_owned());
        true
    }

    fn start_document_write_external_script_load(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        start: DocumentWriteExternalScriptStart,
        insertion: SuspendedDocumentWriteInsertion,
        blocking_signatures_before: HashSet<DocumentBlockingStylesheetSignature>,
    ) -> bool {
        if let Some(pending) = self.pending_parser_insertion_mut() {
            tracing::error!(
                queued_url = %start.script.url,
                "document.write external script load attempted while another parser blocker is pending"
            );
            pending.resume_after_completion.push_back(
                SuspendedDocumentWriteContinuation::StartExternal {
                    start,
                    insertion,
                    blocking_signatures_before,
                },
            );
            return true;
        }
        let Some(resource_loader) = unsafe { &*host_ptr }.current_main_document_resource_loader()
        else {
            return false;
        };
        let loader = resource_loader.request_client().clone();
        let preload = self.take_matching_document_write_script_preload(&start.script);
        let (target, preload_was_started, ready_completion) = match preload {
            Some(preload) => (preload.target, true, preload.ready_completion),
            None => {
                let Some(task_owner) = unsafe { &*host_ptr }.current_main_document_task_owner()
                else {
                    return false;
                };
                let load_id = self.allocate_document_write_external_script_load_id();
                (
                    crate::types::DocumentWriteExternalScriptFetchTarget::new(task_owner, load_id),
                    false,
                    None,
                )
            }
        };
        let network_attribution = crate::types::DocumentWriteExternalScriptNetworkAttribution::new(
            self.document_url().clone(),
            start.script.url.clone(),
        );
        let script_for_load = start.script.clone();
        let source_ready = ready_completion.is_some();
        self.install_pending_parser_insertion(PendingParserInsertion {
            insertion,
            blocking_signatures: blocking_signatures_before,
            work: ParserInsertionWork::ExternalScript {
                target,
                start,
                ready_completion: ready_completion.map(Box::new),
            },
            resume_after_completion: VecDeque::new(),
        });
        // Both source and stylesheet completion use the same readiness check.
        // Take the work before executing; nested writes may install a new one.
        if source_ready {
            let _ = self.resume_ready_parser_insertion(scope, host_ptr);
            return true;
        }
        if preload_was_started {
            return true;
        }
        let completion_tx = unsafe { &*host_ptr }.resource_completion_sender();
        let document_character_set = self.document_character_set().to_owned();
        let request_origin = resource_loader.fetch_context().request_origin();
        resource_loader.spawn_resource_task(async move {
            let outcome =
                crate::planning::load_prepared_script_source_outcome_with_document_character_set(
                    &script_for_load,
                    &request_origin,
                    &loader,
                    Some(&document_character_set),
                    None,
                )
                .await;
            let _ = completion_tx.send_document_write_external_script(
                crate::types::DocumentWriteExternalScriptLoadCompletion::new(
                    target,
                    outcome.source_result,
                    outcome.network_result,
                    network_attribution,
                ),
            );
        });
        true
    }

    fn queue_document_write_continuations_after_pending(
        &mut self,
        mut continuations: VecDeque<SuspendedDocumentWriteContinuation>,
    ) {
        let Some(pending) = self.pending_parser_insertion_mut() else {
            debug_assert!(
                continuations.is_empty(),
                "document.write continuations should only be queued behind an active pending load"
            );
            return;
        };
        pending.resume_after_completion.append(&mut continuations);
    }

    fn resume_document_write_continuation(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        continuation: SuspendedDocumentWriteContinuation,
    ) -> bool {
        match continuation {
            SuspendedDocumentWriteContinuation::ResumeAfterCompleted { start, insertion } => {
                let parser_bridge = insertion.parser_bridge.clone();
                self.set_current_script_context(CurrentScriptContextSpec {
                    handle: Some(start.node),
                    parser_write_insertion_point_active: true,
                    parser_bridge: Some(parser_bridge),
                });
                let changed =
                    self.resume_suspended_document_write_insertion(scope, host_ptr, insertion);
                self.clear_current_script_handle();
                changed
            }
            SuspendedDocumentWriteContinuation::StartExternal {
                start,
                insertion,
                blocking_signatures_before,
            } => self.start_document_write_external_script_load(
                scope,
                host_ptr,
                start,
                insertion,
                blocking_signatures_before,
            ),
        }
    }

    fn resume_document_write_continuations(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        mut remaining: VecDeque<SuspendedDocumentWriteContinuation>,
    ) -> bool {
        let mut changed = false;
        while let Some(continuation) = remaining.pop_front() {
            let insertion = match &continuation {
                SuspendedDocumentWriteContinuation::ResumeAfterCompleted { insertion, .. }
                | SuspendedDocumentWriteContinuation::StartExternal { insertion, .. } => insertion,
            };
            if insertion.document_incarnation != self.document_incarnation {
                continue;
            }
            if self.has_pending_document_write_parser_blocking_work() {
                remaining.push_front(continuation);
                self.queue_document_write_continuations_after_pending(remaining);
                return true;
            }
            changed |= self.resume_document_write_continuation(scope, host_ptr, continuation);
        }
        changed
    }

    fn resume_suspended_document_write_insertion(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        mut insertion: SuspendedDocumentWriteInsertion,
    ) -> bool {
        if insertion.document_incarnation != self.document_incarnation {
            return false;
        }
        if self.park_suspended_insertion_behind_reentrant_parser_work(&mut insertion) {
            return true;
        }
        if !Self::resume_document_write_insertion_permit(&mut insertion) {
            tracing::debug!(
                document_handle = ?insertion.document_handle,
                permit = ?insertion.resume_permit,
                run_state = ?insertion.parser_bridge.run_state(),
                "dropping stale document.write parser continuation"
            );
            return false;
        }
        let mut changed = false;

        let parser_input_session = insertion
            .parser_bridge
            .insertion_controller()
            .input_session();
        while let Some(script_input_html) = parser_input_session.take_next_script_input_html() {
            if self.write_html_via_parser_stream(
                scope,
                host_ptr,
                insertion.document_handle,
                &script_input_html,
                false,
                &insertion.parser_bridge,
            ) {
                changed = true;
            }
            if self.has_pending_document_write_parser_blocking_work() {
                return true;
            }
        }

        // The blocker yielded from an insertion frame that is still resident
        // in HtmlParserSession. Draining one frame restores its parent and
        // reports an input boundary before that parent is pumped. Keep driving
        // the parser-owned segment stack until the complete input is drained
        // or another parser-blocking boundary takes ownership.
        loop {
            if self.write_html_via_parser_stream(
                scope,
                host_ptr,
                insertion.document_handle,
                "",
                true,
                &insertion.parser_bridge,
            ) {
                changed = true;
            }
            if self.has_pending_document_write_parser_blocking_work() {
                return true;
            }
            if !insertion
                .parser_bridge
                .insertion_controller()
                .with_parser_stream(DocumentStream::has_pending_input)
            {
                break;
            }
        }

        changed
    }

    fn resume_document_write_insertion_permit(
        insertion: &mut SuspendedDocumentWriteInsertion,
    ) -> bool {
        if insertion.resume_permit_consumed {
            return insertion.parser_bridge.run_state() == DocumentParserRunState::Ready;
        }
        let resumed = match insertion.parser_bridge.run_state() {
            DocumentParserRunState::Ready => false,
            DocumentParserRunState::Suspended { .. } => {
                insertion.parser_bridge.resume(insertion.resume_permit)
            }
            DocumentParserRunState::Pumping { .. }
            | DocumentParserRunState::Finishing
            | DocumentParserRunState::Finished
            | DocumentParserRunState::Stopped(_) => false,
        };
        if resumed {
            insertion.resume_permit_consumed = true;
        }
        resumed
    }

    fn resuspend_document_write_insertion(
        insertion: &mut SuspendedDocumentWriteInsertion,
        cause: ParserSuspensionCause,
    ) {
        insertion.resume_permit = insertion.parser_bridge.suspend(cause);
        insertion.resume_permit_consumed = false;
    }

    /// A resumed parser script may synchronously create a newer blocking
    /// owner through document.write(). The older suspension's parser tail then
    /// belongs behind that new owner; consuming it immediately would parse
    /// past a stylesheet or script boundary that Blink keeps closed.
    fn park_suspended_insertion_behind_reentrant_parser_work(
        &mut self,
        _insertion: &mut SuspendedDocumentWriteInsertion,
    ) -> bool {
        // Every insertion frame and parent tail already resides in the shared
        // HtmlParserSession stack. A newer blocking owner therefore parks the
        // older continuation by ownership alone; there is no tail to move.
        self.has_pending_document_write_parser_blocking_work()
    }

    fn complete_document_write_script_preload(
        &mut self,
        completion: crate::types::DocumentWriteExternalScriptLoadCompletion,
    ) -> bool {
        let target = completion.target();
        let Some(preload) = self
            .document_write_script_preloads
            .values_mut()
            .find(|preload| preload.target == target)
        else {
            return false;
        };
        debug_assert!(
            preload.ready_completion.is_none(),
            "one speculative parser-script load must produce exactly one completion"
        );
        preload.ready_completion = Some(completion);
        true
    }

    pub(crate) fn complete_document_write_external_script_load(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        completion: crate::types::DocumentWriteExternalScriptLoadCompletion,
    ) -> super::DocumentWriteExternalScriptLoadApplication {
        let completion_target = completion.target();
        if self.document_write_external_script_fetch_target() != Some(completion_target) {
            return if self.complete_document_write_script_preload(completion) {
                super::DocumentWriteExternalScriptLoadApplication::Applied
            } else {
                super::DocumentWriteExternalScriptLoadApplication::RejectedStaleTarget
            };
        }
        if unsafe { &*host_ptr }.current_main_document_task_owner()
            != Some(completion_target.task_owner())
        {
            return super::DocumentWriteExternalScriptLoadApplication::RejectedStaleTarget;
        }
        let pending = self
            .pending_parser_insertion_mut()
            .expect("matching script completion must retain its pending owner");
        let ParserInsertionWork::ExternalScript {
            ready_completion, ..
        } = &mut pending.work
        else {
            unreachable!()
        };
        // A repeated delivery is stale even if stylesheets still keep the
        // first terminal parked. It must never replace an accepted result.
        if ready_completion.is_some() {
            return super::DocumentWriteExternalScriptLoadApplication::RejectedStaleTarget;
        }
        *ready_completion = Some(Box::new(completion));
        self.resume_ready_parser_insertion(scope, host_ptr)
            .unwrap_or(super::DocumentWriteExternalScriptLoadApplication::Applied)
    }

    fn finish_document_write_external_script_load(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        pending: PendingParserInsertion,
    ) -> super::DocumentWriteExternalScriptLoadApplication {
        let PendingParserInsertion {
            mut insertion,
            mut resume_after_completion,
            work,
            ..
        } = pending;
        let ParserInsertionWork::ExternalScript {
            start,
            ready_completion: Some(completion),
            ..
        } = work
        else {
            unreachable!("only a ready external source can be executed")
        };
        let completion_target = completion.target();
        if !Self::resume_document_write_insertion_permit(&mut insertion) {
            tracing::debug!(
                target = ?completion_target,
                permit = ?insertion.resume_permit,
                run_state = ?insertion.parser_bridge.run_state(),
                "rejecting document.write external-script terminal for a stale parser suspension"
            );
            return super::DocumentWriteExternalScriptLoadApplication::RejectedStaleTarget;
        }
        match completion.into_result() {
            Ok(source) => {
                let csp_request =
                    crate::content_security_policy::ContentSecurityPolicyScriptElementRequest {
                        nonce: start.script.fetch_metadata.nonce.as_deref(),
                        integrity: start.script.fetch_metadata.integrity.as_deref(),
                        parser_inserted: true,
                    };
                if let Some(violation) = self
                    .script_element_request_csp_report_only_violation_with_request(
                        &start.script.url,
                        csp_request,
                    )
                {
                    self.queue_content_security_policy_violation_event_best_effort(
                        scope, host_ptr, &violation,
                    );
                }
                if let Some(violation) = self.script_element_request_csp_violation_with_request(
                    &start.script.url,
                    csp_request,
                ) {
                    self.queue_content_security_policy_violation_event_best_effort(
                        scope, host_ptr, &violation,
                    );
                    let task =
                        ScriptEventTask::new(ScriptEventKind::Error, &start.host_script_handle);
                    if let Err(error) = self.host_dispatch_script_event(scope, host_ptr, &task) {
                        tracing::debug!(
                            host_script_handle = start.host_script_handle.as_str(),
                            url = %start.script.url,
                            error,
                            "document.write external script CSP error event dispatch failed"
                        );
                    }
                } else {
                    self.execute_document_write_immediate_script(
                        scope,
                        host_ptr,
                        start.node,
                        &start.host_script_handle,
                        source,
                        &start.script,
                        Some(insertion.parser_bridge.clone()),
                        DocumentWriteCurrentScriptEventBehavior::DispatchImmediately(
                            ScriptEventKind::Load,
                        ),
                    );
                }
            }
            Err(error_message) => {
                tracing::debug!(
                    host_script_handle = start.host_script_handle.as_str(),
                    url = %start.script.url,
                    error = error_message.as_str(),
                    "document.write external script load failed"
                );
                let task = ScriptEventTask::new(ScriptEventKind::Error, &start.host_script_handle);
                if let Err(error) = self.host_dispatch_script_event(scope, host_ptr, &task) {
                    tracing::debug!(
                        host_script_handle = start.host_script_handle.as_str(),
                        url = %start.script.url,
                        error,
                        "document.write external script error event dispatch failed"
                    );
                }
            }
        }

        if unsafe { &*host_ptr }.current_main_document_task_owner()
            != Some(completion_target.task_owner())
        {
            return super::DocumentWriteExternalScriptLoadApplication::SupersededDuringApplication;
        }

        resume_after_completion.push_front(
            SuspendedDocumentWriteContinuation::ResumeAfterCompleted { start, insertion },
        );
        let _ = self.resume_document_write_continuations(scope, host_ptr, resume_after_completion);
        let _ = self.finish_root_document_parser_stream_if_ready(scope, host_ptr);
        if unsafe { &*host_ptr }.current_main_document_task_owner()
            == Some(completion_target.task_owner())
        {
            super::DocumentWriteExternalScriptLoadApplication::Applied
        } else {
            super::DocumentWriteExternalScriptLoadApplication::SupersededDuringApplication
        }
    }
}
