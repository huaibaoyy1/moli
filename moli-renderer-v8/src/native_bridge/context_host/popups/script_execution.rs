impl JsContextHost {
    fn install_lightweight_popup_document_projection<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        window: v8::Local<'s, v8::Object>,
        source: LightweightPopupDocumentProjectionSource<'_>,
    ) -> Option<LightweightPopupDocumentProjectionApplication> {
        let popup_id = source.task.popup_id();
        let document = crate::dom_parser::parse_browsing_context_document_projection_from_source(
            scope,
            source.document_url.clone(),
            source.markup,
            source.content_type,
            source.character_set,
            crate::parser::HtmlParser::with_scripting_enabled(
                self.lightweight_popup_scripting_enabled(popup_id),
            ),
        )?;
        let host_ptr = self as *mut JsContextHost;
        let document_base_url = lightweight_popup_parsed_document_base_url(
            host_ptr,
            scope,
            document,
            source.document_url,
        );
        if let Some(document_record) = self.lightweight_popup_document_record_mut(popup_id) {
            document_record.state.base_url = document_base_url.clone();
        }
        // The committed record owns the navigation-derived referrer. The
        // response policy container only carries response-derived policy and
        // can still have an empty referrer here.
        let document_referrer = self
            .lightweight_popup_document_record(popup_id)
            .map(|document| document.state.policy_container.document_referrer.clone())
            .unwrap_or_default();
        sync_lightweight_popup_document_window_slots(
            scope,
            document,
            window,
            &document_base_url,
            &document_referrer,
        );
        set_object_slot(scope, window, "document", document.into());
        self.forget_lightweight_popup_document_handle(popup_id);
        let document_handle =
            self.remember_lightweight_popup_document_handle(scope, popup_id, document);
        if let Some(document_handle) = document_handle {
            let _ = crate::context_bootstrap::install_css_runtime_state_for_document(
                scope,
                window,
                Some(document_handle),
            );
            install_lightweight_popup_get_computed_style(scope, window, document_handle);
        }
        let _ =
            self.set_lightweight_popup_document_wrapper(popup_id, v8::Global::new(scope, document));
        let script_advance = self.execute_lightweight_popup_document_scripts(
            scope,
            source.task,
            document_handle,
            source.policy_container.sandbox.allows_scripts,
            &source.policy_container.response_content_security_policies,
            &source
                .policy_container
                .response_content_security_report_only_policies,
            &source.policy_container.content_security_reporting_endpoints,
        );
        let (body_activity, classic_script_load_pending) = match script_advance {
            LightweightPopupClassicScriptAdvance::Completed(activity) => (activity, false),
            LightweightPopupClassicScriptAdvance::Pending(activity) => (activity, true),
        };
        Some(LightweightPopupDocumentProjectionApplication {
            document_handle,
            body_activity,
            classic_script_load_pending,
        })
    }

    fn execute_lightweight_popup_document_scripts(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        task: LightweightPopupNavigationTaskToken,
        document_handle: Option<DomHandle>,
        scripting_enabled: bool,
        response_content_security_policies: &[String],
        response_content_security_report_only_policies: &[String],
        response_content_security_reporting_endpoints:
            &crate::content_security_policy::ContentSecurityPolicyReportingEndpoints,
    ) -> LightweightPopupClassicScriptAdvance {
        let Some(document_handle) = document_handle else {
            return LightweightPopupClassicScriptAdvance::Completed(
                PopupDocumentLoadBodyActivity::NoPageCodeOrEventDispatch,
            );
        };
        if !scripting_enabled {
            return LightweightPopupClassicScriptAdvance::Completed(
                PopupDocumentLoadBodyActivity::NoPageCodeOrEventDispatch,
            );
        }
        let Some(document) = self.lightweight_popup_document_record(task.popup_id()) else {
            return LightweightPopupClassicScriptAdvance::Completed(
                PopupDocumentLoadBodyActivity::NoPageCodeOrEventDispatch,
            );
        };
        let continuation = LightweightPopupClassicScriptContinuation {
            task,
            document_handle,
            document_url: document.url.clone(),
            scripts: self.dom_host().script_handles_in_subtree(document_handle),
            next_script_index: 0,
            response_content_security_policies: response_content_security_policies.to_vec(),
            response_content_security_report_only_policies:
                response_content_security_report_only_policies.to_vec(),
            response_content_security_reporting_endpoints:
                response_content_security_reporting_endpoints.clone(),
        };
        self.advance_lightweight_popup_classic_scripts(
            scope,
            continuation,
            PopupDocumentLoadBodyActivity::NoPageCodeOrEventDispatch,
        )
    }

    fn advance_lightweight_popup_classic_scripts(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        mut continuation: LightweightPopupClassicScriptContinuation,
        mut body_activity: PopupDocumentLoadBodyActivity,
    ) -> LightweightPopupClassicScriptAdvance {
        let task = continuation.task;
        let popup_id = task.popup_id();
        while let Some(&script) = continuation.scripts.get(continuation.next_script_index) {
            continuation.next_script_index += 1;
            if !self.lightweight_popup_committed_navigation_task_is_current(task) {
                return LightweightPopupClassicScriptAdvance::Completed(body_activity);
            }
            let script_type = self
                .child_document_native_script_attribute(script, "type")
                .unwrap_or_default();
            if !script_type.is_empty()
                && !script_type.eq_ignore_ascii_case("text/javascript")
                && !script_type.eq_ignore_ascii_case("application/javascript")
            {
                continue;
            }

            let script_src = self.child_document_native_script_attribute(script, "src");
            let source = if let Some(src) = script_src.as_deref() {
                if src.is_empty() {
                    continue;
                }
                let base_url = self
                    .lightweight_popup_document_record(popup_id)
                    .map(|document| &document.state.base_url)
                    .unwrap_or(&continuation.document_url);
                let Ok(script_url) = Url::options().base_url(Some(base_url)).parse(src) else {
                    continue;
                };
                if let Some(violation) = unsafe { &*self.runtime }
                    .script_element_request_csp_report_only_violation_for_document(
                        &continuation.document_url,
                        &continuation.response_content_security_report_only_policies,
                        &continuation.response_content_security_reporting_endpoints,
                        &script_url,
                    )
                {
                    body_activity = PopupDocumentLoadBodyActivity::PageCodeOrEventDispatchAttempted;
                    self.dispatch_lightweight_popup_content_security_policy_violation_event_best_effort(
                        scope, popup_id, &violation,
                    );
                    if !self.lightweight_popup_committed_navigation_task_is_current(task) {
                        return LightweightPopupClassicScriptAdvance::Completed(body_activity);
                    }
                }
                if let Some(violation) = unsafe { &*self.runtime }
                    .script_element_request_csp_violation_for_document(
                        Some(continuation.document_handle),
                        &continuation.document_url,
                        &continuation.response_content_security_policies,
                        &continuation.response_content_security_reporting_endpoints,
                        &script_url,
                    )
                {
                    tracing::debug!(
                        popup_id,
                        url = %continuation.document_url,
                        blocked_uri = violation.blocked_uri.as_str(),
                        policy = violation.original_policy.as_str(),
                        "lightweight popup external script blocked by CSP"
                    );
                    continue;
                }
                self.mark_child_document_native_script_already_started(script);
                if let Some(source) =
                    self.materialize_local_lightweight_popup_script_source(&script_url)
                {
                    source
                } else {
                    let Some((loader, request)) = self
                        .prepare_lightweight_popup_classic_script_load(&continuation, &script_url)
                    else {
                        continue;
                    };
                    self.start_lightweight_popup_classic_script_load(
                        continuation,
                        script,
                        script_url,
                        loader,
                        request,
                    );
                    return LightweightPopupClassicScriptAdvance::Pending(body_activity);
                }
            } else {
                self.child_document_native_script_text_content(script)
            };

            if source.trim().is_empty() {
                continue;
            }
            if script_src.is_none()
                && let Some(violation) = unsafe { &*self.runtime }
                    .inline_script_csp_report_only_violation_for_document(
                        &continuation.document_url,
                        &continuation.response_content_security_report_only_policies,
                        &continuation.response_content_security_reporting_endpoints,
                    )
            {
                body_activity = PopupDocumentLoadBodyActivity::PageCodeOrEventDispatchAttempted;
                self.dispatch_lightweight_popup_content_security_policy_violation_event_best_effort(
                    scope, popup_id, &violation,
                );
                if !self.lightweight_popup_committed_navigation_task_is_current(task) {
                    return LightweightPopupClassicScriptAdvance::Completed(body_activity);
                }
            }
            if script_src.is_none()
                && let Some(violation) = unsafe { &*self.runtime }
                    .inline_script_csp_violation_for_document(
                        Some(continuation.document_handle),
                        &continuation.document_url,
                        &continuation.response_content_security_policies,
                        &continuation.response_content_security_reporting_endpoints,
                    )
            {
                tracing::debug!(
                    popup_id,
                    url = %continuation.document_url,
                    blocked_uri = violation.blocked_uri.as_str(),
                    policy = violation.original_policy.as_str(),
                    "lightweight popup inline script blocked by CSP"
                );
                continue;
            }
            if !self.lightweight_popup_committed_navigation_task_is_current(task) {
                return LightweightPopupClassicScriptAdvance::Completed(body_activity);
            }
            self.mark_child_document_native_script_already_started(script);
            body_activity = PopupDocumentLoadBodyActivity::PageCodeOrEventDispatchAttempted;
            self.execute_lightweight_popup_classic_script_source(
                scope,
                task,
                script,
                &continuation.document_url,
                &source,
            );
        }
        LightweightPopupClassicScriptAdvance::Completed(body_activity)
    }

    fn execute_lightweight_popup_classic_script_source(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        task: LightweightPopupNavigationTaskToken,
        script: DomHandle,
        document_url: &Url,
        source: &str,
    ) {
        let popup_id = task.popup_id();
        let Some(window) = self.lightweight_popup_window(scope, popup_id) else {
            return;
        };
        let Some(document) = self
            .lightweight_popup_document_record(popup_id)
            .and_then(|record| record.wrapper.as_ref())
            .map(|wrapper| v8::Local::new(scope, wrapper))
        else {
            return;
        };
        let current_script = crate::native_bridge::document::detached_native_object_for_handle(
            scope,
            self as *mut JsContextHost,
            script,
        );
        if let Err(error) = self.execute_lightweight_popup_window_script_source(
            scope,
            popup_id,
            task.document_owner(),
            window,
            document,
            current_script,
            source,
        ) {
            tracing::debug!(
                popup_id,
                url = %document_url,
                error = %error,
                "lightweight popup script execution failed"
            );
        }
    }

    fn child_document_native_script_attribute(
        &self,
        script: DomHandle,
        name: &str,
    ) -> Option<String> {
        self.dom_host()
            .node(script)
            .and_then(crate::dom::native::Node::as_element)
            .and_then(|element| {
                let normalized_name = element.normalized_attribute_name(name);
                element.attribute(&normalized_name).map(str::to_owned)
            })
    }

    fn child_document_native_script_text_content(&self, script: DomHandle) -> String {
        self.dom_host().text_content(script).unwrap_or_default()
    }

    fn mark_child_document_native_script_already_started(&mut self, script: DomHandle) {
        let _ = self.dom_host_mut().set_script_already_started(script, true);
    }

    fn materialize_local_lightweight_popup_script_source(&self, url: &Url) -> Option<String> {
        match url.scheme() {
            "http" | "https" => None,
            "blob" => {
                let (body, _) = crate::blob::object_url_body_and_type(url.as_str())?;
                Some(body)
            }
            _ => None,
        }
    }

    fn prepare_lightweight_popup_classic_script_load(
        &self,
        continuation: &LightweightPopupClassicScriptContinuation,
        script_url: &Url,
    ) -> Option<(crate::network::context::DocumentResourceLoader, Request)> {
        let task = continuation.task;
        if !self.lightweight_popup_committed_navigation_task_is_current(task) {
            return None;
        }
        let loader = self.document_resource_loader_for_window_owner(
            super::WindowDocumentOwner::LightweightPopup(task.document_owner()),
        )?;
        let request = Request::new("GET", script_url.as_str(), None, vec![])
            .ok()?
            .with_page_network_policy()
            .with_initiator_url(&continuation.document_url)
            .with_request_origin(moli_url::WebOrigin::from_url(&continuation.document_url))
            .with_script_fetch_metadata(Default::default());
        Some((loader, request))
    }

    fn start_lightweight_popup_classic_script_load(
        &mut self,
        continuation: LightweightPopupClassicScriptContinuation,
        script_handle: DomHandle,
        script_url: Url,
        loader: crate::network::context::DocumentResourceLoader,
        request: Request,
    ) {
        let task = continuation.task;
        let load_id = self.next_lightweight_popup_classic_script_load_id;
        self.next_lightweight_popup_classic_script_load_id = self
            .next_lightweight_popup_classic_script_load_id
            .wrapping_add(1);
        let target = LightweightPopupClassicScriptFetchTarget::new(load_id, task);
        let cancel_handle = moli_fetch::FetchCancelHandle::new();
        self.pending_lightweight_popup_classic_script_loads.insert(
            load_id,
            PendingLightweightPopupClassicScriptLoad {
                target,
                script_handle,
                request_url: script_url.clone(),
                continuation,
                cancel_handle: cancel_handle.clone(),
            },
        );

        let request_client = loader.request_client().clone();
        let completion_tx = self.resource_completion_tx.clone();
        loader.spawn_resource_task(async move {
            let result = async {
                let response = request_client
                    .fetch_text_stream_with_cancel(request, cancel_handle)
                    .await
                    .map_err(|error| {
                        format!("failed to fetch popup script `{script_url}`: {error}")
                    })?;
                moli_fetch::ensure_http_status_success(
                    response.final_url.as_str(),
                    response.status,
                    false,
                )
                .map_err(|error| error.to_string())?;
                let (head, source) = response.into_text_parts();
                Ok(LoadedChildScriptSource {
                    final_url: head.final_url,
                    redirected: head.redirected,
                    source,
                })
            }
            .await;
            let _ = completion_tx
                .send_popup_classic_script(PopupClassicScriptLoadCompletion::new(target, result));
        });
    }

    pub(crate) fn apply_lightweight_popup_classic_script_load_completion(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        completion: PopupClassicScriptLoadCompletion,
    ) -> PopupClassicScriptLoadApplication {
        let target = completion.target();
        let Some(pending) = self
            .pending_lightweight_popup_classic_script_loads
            .get(&target.load_id())
        else {
            return PopupClassicScriptLoadApplication::NotApplied;
        };
        if pending.target != target
            || !self.lightweight_popup_committed_navigation_task_is_current(target.task())
        {
            return PopupClassicScriptLoadApplication::NotApplied;
        }
        let pending = self
            .pending_lightweight_popup_classic_script_loads
            .remove(&target.load_id())
            .expect("authorized popup script terminal must retain its exact pending load");
        let mut body_activity = PopupDocumentLoadBodyActivity::NoPageCodeOrEventDispatch;
        let task = pending.continuation.task;
        let popup_id = task.popup_id();

        match completion.result {
            Ok(fetched_source) => {
                let (blocked, csp_event_attempted) = self
                    .lightweight_popup_script_redirect_final_url_blocked_by_csp(
                        scope,
                        popup_id,
                        Some(pending.continuation.document_handle),
                        &pending.continuation.document_url,
                        &pending.continuation.response_content_security_policies,
                        &pending
                            .continuation
                            .response_content_security_report_only_policies,
                        &pending
                            .continuation
                            .response_content_security_reporting_endpoints,
                        &fetched_source,
                    );
                if csp_event_attempted {
                    body_activity = PopupDocumentLoadBodyActivity::PageCodeOrEventDispatchAttempted;
                }
                if !blocked
                    && !fetched_source.source.trim().is_empty()
                    && self.lightweight_popup_committed_navigation_task_is_current(task)
                {
                    body_activity = PopupDocumentLoadBodyActivity::PageCodeOrEventDispatchAttempted;
                    self.execute_lightweight_popup_classic_script_source(
                        scope,
                        task,
                        pending.script_handle,
                        &pending.continuation.document_url,
                        &fetched_source.source,
                    );
                }
            }
            Err(error) => {
                tracing::debug!(
                    popup_id,
                    url = %pending.request_url,
                    error,
                    "lightweight popup external script load failed"
                );
            }
        }

        if !self.lightweight_popup_committed_navigation_task_is_current(task) {
            return PopupClassicScriptLoadApplication::Applied { body_activity };
        }
        match self.advance_lightweight_popup_classic_scripts(
            scope,
            pending.continuation,
            body_activity,
        ) {
            LightweightPopupClassicScriptAdvance::Pending(activity) => {
                PopupClassicScriptLoadApplication::Applied {
                    body_activity: activity,
                }
            }
            LightweightPopupClassicScriptAdvance::Completed(activity) => {
                if self.lightweight_popup_committed_navigation_task_is_current(task) {
                    if let Some(document_handle) = self.lightweight_popup_document_handle(popup_id)
                    {
                        self.sync_child_browsing_context_subtree(scope, document_handle);
                    }
                    if self.lightweight_popup_committed_navigation_task_is_current(task) {
                        self.queue_lightweight_popup_load_event(task);
                        self.finish_service_worker_clients_open_window_popup(task.document_owner());
                    }
                }
                PopupClassicScriptLoadApplication::Applied {
                    body_activity: activity,
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn lightweight_popup_script_redirect_final_url_blocked_by_csp(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        popup_id: u64,
        document_handle: Option<crate::document_runtime::DomHandle>,
        document_url: &Url,
        response_content_security_policies: &[String],
        response_content_security_report_only_policies: &[String],
        response_content_security_reporting_endpoints:
            &crate::content_security_policy::ContentSecurityPolicyReportingEndpoints,
        fetched_source: &LoadedChildScriptSource,
    ) -> (bool, bool) {
        if !fetched_source.redirected {
            return (false, false);
        }
        let mut event_dispatch_attempted = false;
        let redirect_status =
            crate::content_security_policy::ContentSecurityPolicyRedirectStatus::FollowedRedirect;
        if let Some(violation) = unsafe { &*self.runtime }
            .script_element_request_csp_report_only_violation_for_document_with_redirect_status(
                document_url,
                response_content_security_report_only_policies,
                response_content_security_reporting_endpoints,
                &fetched_source.final_url,
                redirect_status,
                None,
            )
        {
            event_dispatch_attempted = true;
            self.dispatch_lightweight_popup_content_security_policy_violation_event_best_effort(
                scope, popup_id, &violation,
            );
        }
        if let Some(violation) = unsafe { &*self.runtime }
            .script_element_request_csp_violation_for_document_with_redirect_status(
                document_handle,
                document_url,
                response_content_security_policies,
                response_content_security_reporting_endpoints,
                &fetched_source.final_url,
                redirect_status,
                None,
            )
        {
            event_dispatch_attempted = true;
            tracing::debug!(
                popup_id,
                url = %document_url,
                blocked_uri = violation.blocked_uri.as_str(),
                policy = violation.original_policy.as_str(),
                "lightweight popup external script redirect final URL blocked by CSP"
            );
            self.dispatch_lightweight_popup_content_security_policy_violation_event_best_effort(
                scope, popup_id, &violation,
            );
            return (true, event_dispatch_attempted);
        }
        (false, event_dispatch_attempted)
    }

    fn execute_lightweight_popup_window_script_source<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        script_document_owner: LightweightPopupDocumentOwner,
        window: v8::Local<'s, v8::Object>,
        document: v8::Local<'s, v8::Object>,
        current_script: Option<v8::Local<'s, v8::Object>>,
        source: &str,
    ) -> Result<()> {
        let Some(context) = window.get_creation_context(scope) else {
            anyhow::bail!("popup window has no creation context");
        };
        let context = v8::Global::new(scope, context);
        let window = v8::Global::new(scope, window);
        let document = v8::Global::new(scope, document);
        let current_script = current_script.map(|script| v8::Global::new(scope, script));
        let context = v8::Local::new(scope, &context);
        let popup_scope = &mut v8::ContextScope::new(scope, context);
        let window = v8::Local::new(popup_scope, &window);
        let document = v8::Local::new(popup_scope, &document);
        let current_script = current_script
            .as_ref()
            .map(|script| v8::Local::new(popup_scope, script));
        if !self.register_lightweight_popup_execution_context(popup_scope, popup_id) {
            anyhow::bail!("popup execution context owner is not current");
        }
        self.execute_lightweight_popup_window_script_source_in_context(
            popup_scope,
            popup_id,
            script_document_owner,
            window,
            document,
            current_script,
            source,
        )
    }

    fn execute_lightweight_popup_window_script_source_in_context<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        script_document_owner: LightweightPopupDocumentOwner,
        window: v8::Local<'s, v8::Object>,
        document: v8::Local<'s, v8::Object>,
        current_script: Option<v8::Local<'s, v8::Object>>,
        source: &str,
    ) -> Result<()> {
        if !self.lightweight_popup_document_owner_is_current(script_document_owner) {
            anyhow::bail!("popup script document owner is no longer current");
        }
        let current_script = current_script
            .map(|script| script.into())
            .unwrap_or_else(|| v8::null(scope).into());
        let scope_bindings = ObjectLiteralDeclaration::bind(scope).into_object();
        if let Some(document) = self
            .lightweight_popup_document_record(popup_id)
            .filter(|document| document.owner == script_document_owner)
        {
            for (name, value) in &document.script_globals {
                set_object_value(scope, scope_bindings, name, v8::Local::new(scope, value));
            }
        }
        let exported_global_names = child_script_declared_global_names(source);
        let exported_global_names_for_persist = exported_global_names.clone();
        let predeclared_globals = exported_global_names
            .iter()
            .map(|name| format!("var {name};"))
            .collect::<Vec<_>>()
            .join("");
        let exported_globals = exported_global_names
            .into_iter()
            .map(|name| {
                format!(
                    "{{\
                        let __moliExportedValue = typeof {name} !== 'undefined' ? {name} : window[{name:?}];\
                        if (typeof __moliExportedValue !== 'undefined') {{ {name} = __moliExportedValue; __scope[{name:?}] = __moliExportedValue; window[{name:?}] = __moliExportedValue; }}\
                    }}"
                )
            })
            .collect::<Vec<_>>()
            .join("");
        let wrapped_source = format!(
            "(function(__scope, window, document, currentScript, __moliNativeEnterActivePopup, __moliNativeRestoreActivePopup) {{\
                const __prevCurrentScript = document.currentScript ?? null;\
                const __previousActivePopupForScript = __moliNativeEnterActivePopup();\
                try {{\
                    Object.defineProperty(document, 'currentScript', {{ configurable: true, enumerable: false, writable: true, value: currentScript }});\
                    if (!('onload' in window)) {{ window.onload = null; }}\
                    with (__scope) {{\
                        with (window) {{\
                            {predeclared_globals}\ntry {{\n{source}\n{exported_globals}\n}} finally {{\n{exported_globals}\n}}\
                        }}\
                    }}\
                }} finally {{\
                    __moliNativeRestoreActivePopup(__previousActivePopupForScript);\
                    Object.defineProperty(document, 'currentScript', {{ configurable: true, enumerable: false, writable: true, value: __prevCurrentScript }});\
                }}\
            }})"
        );
        let Some(source) = v8_string(scope, &wrapped_source) else {
            anyhow::bail!("failed to allocate popup script wrapper source");
        };
        let Some(function) = v8::Script::compile(scope, source, None)
            .and_then(|script| crate::script_execution::execute_compiled_script(scope, script))
            .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
        else {
            anyhow::bail!("v8 failed to materialize popup script wrapper");
        };
        let popup_id_value = v8::BigInt::new_from_u64(scope, popup_id);
        let Some(enter_active_popup) =
            v8::Function::builder(enter_active_lightweight_popup_callback)
                .data(popup_id_value.into())
                .build(scope)
        else {
            anyhow::bail!("v8 failed to materialize popup active-window enter callback");
        };
        let Some(restore_active_popup) =
            v8::Function::builder(restore_active_lightweight_popup_callback).build(scope)
        else {
            anyhow::bail!("v8 failed to materialize popup active-window restore callback");
        };
        let previous_message_source = self.enter_window_message_source_scope(
            super::PendingWindowMessageEndpoint::LightweightPopup(popup_id),
        );
        let run_succeeded = crate::util::call_script_visible_function(
            scope,
            function,
            window.into(),
            &[
                scope_bindings.into(),
                window.into(),
                document.into(),
                current_script,
                enter_active_popup.into(),
                restore_active_popup.into(),
            ],
            "popup classic script",
        )
        .is_some();
        self.restore_window_message_source_scope(previous_message_source);

        if !self.lightweight_popup_document_owner_is_current(script_document_owner) {
            if !run_succeeded {
                anyhow::bail!("v8 failed to execute popup script");
            }
            return Ok(());
        }
        let mut popup_bindings = {
            let Some(document) = self
                .lightweight_popup_document_record_mut(popup_id)
                .filter(|document| document.owner == script_document_owner)
            else {
                if !run_succeeded {
                    anyhow::bail!("v8 failed to execute popup script");
                }
                return Ok(());
            };
            std::mem::take(&mut document.script_globals)
        };
        let mut persisted_names = popup_bindings
            .keys()
            .cloned()
            .collect::<std::collections::HashSet<_>>();
        persisted_names.extend(exported_global_names_for_persist.iter().cloned());
        let mut document_remained_current = true;
        for name in persisted_names {
            if !self.lightweight_popup_document_owner_is_current(script_document_owner) {
                document_remained_current = false;
                break;
            }
            if !object_has_own_named_property(scope, scope_bindings, &name) {
                popup_bindings.remove(&name);
                if let Some(key) = v8_string(scope, &name) {
                    let _ = window.delete(scope, key.into());
                }
                if !self.lightweight_popup_document_owner_is_current(script_document_owner) {
                    document_remained_current = false;
                    break;
                }
                continue;
            }
            let Some(key) = v8_string(scope, &name) else {
                continue;
            };
            if let Some(value) = scope_bindings.get(scope, key.into()) {
                if !self.lightweight_popup_document_owner_is_current(script_document_owner) {
                    document_remained_current = false;
                    break;
                }
                set_object_slot(scope, window, &name, value);
                if !self.lightweight_popup_document_owner_is_current(script_document_owner) {
                    document_remained_current = false;
                    break;
                }
                popup_bindings.insert(name, v8::Global::new(scope, value));
            }
        }
        if document_remained_current {
            for name in exported_global_names_for_persist {
                if !self.lightweight_popup_document_owner_is_current(script_document_owner) {
                    document_remained_current = false;
                    break;
                }
                let Some(key) = v8_string(scope, &name) else {
                    continue;
                };
                let Some(value) = window.get(scope, key.into()) else {
                    continue;
                };
                if !self.lightweight_popup_document_owner_is_current(script_document_owner) {
                    document_remained_current = false;
                    break;
                }
                if value.is_undefined() {
                    continue;
                }
                set_object_slot(scope, window, &name, value);
                if !self.lightweight_popup_document_owner_is_current(script_document_owner) {
                    document_remained_current = false;
                    break;
                }
                popup_bindings.insert(name, v8::Global::new(scope, value));
            }
        }
        if document_remained_current
            && let Some(document) = self
                .lightweight_popup_document_record_mut(popup_id)
                .filter(|document| document.owner == script_document_owner)
        {
            document.script_globals = popup_bindings;
        }
        if !run_succeeded {
            anyhow::bail!("v8 failed to execute popup script");
        }
        Ok(())
    }

    fn execute_lightweight_popup_window_javascript_url_source(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        task: LightweightPopupNavigationTaskToken,
        source: &str,
    ) -> Result<()> {
        let popup_id = task.popup_id();
        let Some(window) = self.lightweight_popup_window(scope, popup_id) else {
            anyhow::bail!("popup javascript URL has no window");
        };
        let Some(context) = window.get_creation_context(scope) else {
            anyhow::bail!("popup window has no creation context");
        };
        let context = v8::Global::new(scope, context);
        let window = v8::Global::new(scope, window);
        let context = v8::Local::new(scope, &context);
        let popup_scope = &mut v8::ContextScope::new(scope, context);
        let window = v8::Local::new(popup_scope, &window);
        if !self.register_lightweight_popup_execution_context(popup_scope, popup_id) {
            anyhow::bail!("popup execution context owner is not current");
        }
        self.execute_lightweight_popup_window_javascript_url_source_in_context(
            popup_scope,
            task,
            window,
            source,
        )
    }

    fn execute_lightweight_popup_window_javascript_url_source_in_context<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        task: LightweightPopupNavigationTaskToken,
        window: v8::Local<'s, v8::Object>,
        source: &str,
    ) -> Result<()> {
        let popup_id = task.popup_id();
        let owner = OwnerDispatchScope::LightweightPopup(popup_id);
        let Some(source) = self.prepare_javascript_url_source_for_execution(scope, owner, source)
        else {
            return Ok(());
        };
        let Some(source_value) = v8_string(scope, &source) else {
            anyhow::bail!("failed to allocate popup javascript URL source");
        };
        let Some(wrapper_source) = v8_string(
            scope,
            "(function(window, __moliSource) { with (window) { return eval(__moliSource); } })",
        ) else {
            anyhow::bail!("failed to allocate popup javascript URL wrapper");
        };
        let Some(function) = v8::Script::compile(scope, wrapper_source, None)
            .and_then(|script| crate::script_execution::execute_compiled_script(scope, script))
            .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
        else {
            anyhow::bail!("v8 failed to compile popup javascript URL wrapper");
        };
        let previous_popup = enter_active_lightweight_popup_scope(scope, popup_id);
        let previous_message_source = self.enter_window_message_source_scope(
            super::PendingWindowMessageEndpoint::LightweightPopup(popup_id),
        );
        let eval_permit = crate::context_bootstrap::arm_internal_javascript_url_eval(scope);
        let completion = crate::util::call_script_visible_function(
            scope,
            function,
            window.into(),
            &[window.into(), source_value.into()],
            "popup javascript URL",
        );
        crate::context_bootstrap::restore_internal_javascript_url_eval(scope, eval_permit);
        self.restore_window_message_source_scope(previous_message_source);
        restore_active_lightweight_popup_scope(scope, previous_popup);
        let Some(completion) = completion else {
            anyhow::bail!("v8 failed to execute popup javascript URL");
        };
        if completion.is_string()
            && self.lightweight_popup_committed_navigation_task_is_current(task)
        {
            let markup = completion
                .to_string(scope)
                .map(|value| value.to_rust_string_lossy(scope))
                .unwrap_or_default();
            self.commit_lightweight_popup_javascript_url_string_completion(
                scope, task, window, markup,
            );
        }
        Ok(())
    }

    fn commit_lightweight_popup_javascript_url_string_completion<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        task: LightweightPopupNavigationTaskToken,
        window: v8::Local<'s, v8::Object>,
        markup: String,
    ) -> bool {
        if !self.lightweight_popup_committed_navigation_task_is_current(task) {
            return false;
        }
        let popup_id = task.popup_id();
        let Some(document_url) = self
            .lightweight_popup_document_record(popup_id)
            .map(|document| document.url.clone())
        else {
            return false;
        };
        let Some((document_state, storage_scope)) =
            self.lightweight_popup_document_commit_seed(popup_id)
        else {
            return false;
        };
        let policy_container = document_state.policy_container.clone();
        if !self.commit_lightweight_popup_document(
            scope,
            window,
            LightweightPopupDocumentCommit {
                owner: task.document_owner(),
                location_url: document_url.clone(),
                origin: LightweightPopupDocumentCommitOrigin::RetainCurrent,
                state: document_state,
                storage_scope,
                navigation_loader: None,
            },
        ) || !self.lightweight_popup_committed_navigation_task_is_current(task)
        {
            return false;
        }
        let base_url = self
            .lightweight_popup_base_url(scope, popup_id)
            .unwrap_or_else(|| document_url.clone());
        sync_lightweight_popup_window_location(
            scope,
            window,
            document_url.as_str(),
            &base_url,
            &policy_container.document_referrer,
        );
        let Some(application) = self.install_lightweight_popup_document_projection(
            scope,
            window,
            LightweightPopupDocumentProjectionSource {
                task,
                document_url: &document_url,
                markup: &markup,
                content_type: Some("text/html"),
                character_set: Some("UTF-8"),
                policy_container: &policy_container,
            },
        ) else {
            return false;
        };
        if !self.lightweight_popup_committed_navigation_task_is_current(task) {
            return true;
        }
        if !application.classic_script_load_pending {
            if let Some(document_handle) = application.document_handle {
                self.sync_child_browsing_context_subtree(scope, document_handle);
            }
            if self.lightweight_popup_committed_navigation_task_is_current(task) {
                self.queue_lightweight_popup_load_event(task);
            }
        }
        true
    }


}
