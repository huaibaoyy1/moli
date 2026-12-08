impl JsContextHost {
    fn start_lightweight_popup_document_load(
        &mut self,
        task: LightweightPopupNavigationTaskToken,
        request: Request,
        previous_url: Url,
        document_state: LightweightPopupDocumentState,
        response: Option<crate::runtime::AuxiliaryDocumentResponseReceiver>,
    ) -> Option<u64> {
        let popup_id = task.popup_id();
        if !self.lightweight_popup_navigation_attempt_is_current(task) {
            return None;
        }
        let load_id = self.next_lightweight_popup_document_load_id;
        self.next_lightweight_popup_document_load_id =
            self.next_lightweight_popup_document_load_id.wrapping_add(1);
        let target = LightweightPopupDocumentFetchTarget::new(load_id, task);
        let target_url = request.url.clone();
        let local_snapshot = (request.method == "GET")
            .then(|| self.materialize_local_child_snapshot_for_url(&target_url))
            .flatten();
        let (resource_loader, request_origin) = if local_snapshot.is_none() {
            let source_owner = self.current_lightweight_popup_document_owner(popup_id)?;
            let initiating_loader = self.document_resource_loader_for_window_owner(
                super::WindowDocumentOwner::LightweightPopup(source_owner),
            )?;
            let origin =
                moli_url::WebOrigin::from_serialized(initiating_loader.fetch_context().origin());
            (
                Some(crate::network::navigation::NavigationResourceLoader::new(
                    initiating_loader.request_client().clone(),
                    target_url.clone(),
                    initiating_loader.task_runner(),
                )),
                origin,
            )
        } else {
            (None, moli_url::WebOrigin::Opaque)
        };
        self.pending_lightweight_popup_document_loads.insert(
            load_id,
            PendingLightweightPopupDocumentLoad {
                target_url: target_url.clone(),
                previous_url,
                target,
                document_state: document_state.clone(),
                resource_loader: resource_loader.clone(),
                history_traversal: false,
            },
        );
        if let Some(snapshot) = local_snapshot {
            let mut policy_container = snapshot.policy_container.clone();
            if policy_container
                .document_content_security_policies
                .is_empty()
            {
                policy_container.document_content_security_policies =
                    policy_container.response_content_security_policies.clone();
            }
            let loaded = LoadedChildDocument {
                final_url: snapshot.url,
                policy_container,
                content_type: snapshot.content_type,
                character_set: snapshot.character_set,
                markup: snapshot.markup,
                document_network: None,
            };
            let completion = PopupDocumentLoadCompletion::new(
                target,
                Ok(PopupDocumentLoadOutcome::Loaded(Box::new(loaded))),
            );
            if self
                .resource_completion_tx
                .send_popup_document(completion)
                .is_ok()
            {
                return Some(load_id);
            }
            self.pending_lightweight_popup_document_loads
                .remove(&load_id);
            return None;
        }
        let resource_loader =
            resource_loader.expect("remote popup navigation requires its captured loader");
        let completion_tx = self.resource_completion_tx.clone();
        let opener_character_set = self.document_character_set().to_owned();
        let task_resource_loader = resource_loader.clone();
        resource_loader.spawn_resource_task(async move {
            let result = async {
                let response = match response {
                    Some(receiver) => {
                        let response = receiver
                            .await
                            .map_err(|_| "auxiliary navigation was cancelled".to_owned())??;
                        task_resource_loader
                            .note_external_response_ready()
                            .map_err(|error| error.to_string())?;
                        response
                    }
                    None => task_resource_loader
                        .fetch(
                            request
                                .with_request_origin(request_origin)
                                .with_page_network_policy()
                                .with_top_level_navigation_cookie_context(),
                        )
                        .await
                        .map(|response| {
                            moli_fetch::RawResponse::from_head_and_body(
                                response.head(),
                                response.body_bytes().to_vec(),
                            )
                        })
                        .map_err(|error| error.to_string())?,
                };
                let head = response.head();
                if popup_document_response_should_ignore_navigation(response.status, &head.headers)
                {
                    return Ok(PopupDocumentLoadOutcome::IgnoredNavigation);
                }
                moli_fetch::ensure_http_status_success(
                    response.final_url.as_str(),
                    response.status,
                    false,
                )
                .map_err(|error| error.to_string())?;
                let content_type =
                    super::child_documents::child_document_content_type_from_headers(&head.headers);
                let fallback = if content_type
                    .as_deref()
                    .is_some_and(moli_web_mime::is_xml_document_mime)
                {
                    "UTF-8".to_owned()
                } else {
                    opener_character_set.clone()
                };
                let (markup, character_set) = decode_html_document_with_fallback(
                    response.body_bytes(),
                    &head.headers,
                    Some(&fallback),
                );
                let policy_container = DocumentPolicyContainer::from_navigation_response_headers(
                    &head.headers,
                    &head.final_url,
                );
                Ok(PopupDocumentLoadOutcome::Loaded(Box::new(
                    LoadedChildDocument {
                        final_url: head.final_url,
                        policy_container,
                        content_type,
                        character_set: character_set.to_owned(),
                        markup,
                        document_network: None,
                    },
                )))
            }
            .await;
            let _ =
                completion_tx.send_popup_document(PopupDocumentLoadCompletion::new(target, result));
        });
        Some(load_id)
    }

    pub(crate) fn current_lightweight_popup_document_fetch_target(
        &self,
        load_id: u64,
    ) -> Option<LightweightPopupDocumentFetchTarget> {
        let target = self
            .pending_lightweight_popup_document_loads
            .get(&load_id)?
            .target;
        self.lightweight_popup_navigation_attempt_is_current(target.task())
            .then_some(target)
    }

    pub(crate) fn current_lightweight_popup_classic_script_fetch_target(
        &self,
        load_id: u64,
    ) -> Option<LightweightPopupClassicScriptFetchTarget> {
        let target = self
            .pending_lightweight_popup_classic_script_loads
            .get(&load_id)?
            .target;
        self.lightweight_popup_committed_navigation_task_is_current(target.task())
            .then_some(target)
    }

    pub(crate) fn discard_stale_lightweight_popup_classic_script_completion(
        &mut self,
        target: LightweightPopupClassicScriptFetchTarget,
    ) {
        let should_remove = self
            .pending_lightweight_popup_classic_script_loads
            .get(&target.load_id())
            .is_some_and(|pending| pending.target == target);
        if should_remove
            && let Some(pending) = self
                .pending_lightweight_popup_classic_script_loads
                .remove(&target.load_id())
        {
            pending.cancel_handle.cancel();
        }
    }

    pub(crate) fn apply_lightweight_popup_document_load_completion(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        completion: PopupDocumentLoadCompletion,
    ) -> PopupDocumentLoadApplication {
        let target = completion.target();
        let Some(pending) = self
            .pending_lightweight_popup_document_loads
            .get(&target.load_id())
        else {
            return PopupDocumentLoadApplication::NotApplied;
        };
        let task = pending.target.task();
        if pending.target != target || !self.lightweight_popup_navigation_attempt_is_current(task) {
            return PopupDocumentLoadApplication::NotApplied;
        }
        let pending = self
            .pending_lightweight_popup_document_loads
            .remove(&target.load_id())
            .expect("authorized popup terminal must retain its exact pending load");
        let popup_id = task.popup_id();
        let document_owner = task.document_owner();
        let Some(window) = self.lightweight_popup_window(scope, popup_id) else {
            return PopupDocumentLoadApplication::NotApplied;
        };
        let mut body_activity = PopupDocumentLoadBodyActivity::NoPageCodeOrEventDispatch;
        let mut load_event_task = task;
        let mut classic_script_load_pending = false;
        match completion.result {
            Ok(PopupDocumentLoadOutcome::IgnoredNavigation) => {
                if let Some(record) = self.lightweight_popup_record_mut(popup_id) {
                    record.location_url = pending.previous_url.clone();
                }
                self.update_service_worker_popup_client_if_registered(
                    popup_id,
                    pending.previous_url.clone(),
                );
                let base_url = self
                    .lightweight_popup_base_url(scope, popup_id)
                    .unwrap_or_else(|| pending.previous_url.clone());
                let document_referrer = self
                    .lightweight_popup_document_record(popup_id)
                    .map(|document| document.state.policy_container.document_referrer.clone())
                    .unwrap_or_default();
                sync_lightweight_popup_window_location(
                    scope,
                    window,
                    pending.previous_url.as_str(),
                    &base_url,
                    &document_referrer,
                );
                if !self.lightweight_popup_has_document_projection(popup_id)
                    && moli_url::is_about_blank(&pending.previous_url)
                {
                    self.install_lightweight_popup_empty_document(
                        scope,
                        popup_id,
                        window,
                        pending.previous_url,
                    );
                }
                self.finish_service_worker_clients_open_window_popup(document_owner);
                return PopupDocumentLoadApplication::Applied { body_activity };
            }
            Ok(PopupDocumentLoadOutcome::Loaded(loaded)) => {
                let mut loaded = *loaded;
                let opener_sandbox = self
                    .lightweight_popup_record(popup_id)
                    .and_then(|record| record.opener_sandbox_policy);
                inherit_lightweight_popup_opener_sandbox(
                    &mut loaded.policy_container.sandbox,
                    opener_sandbox,
                );
                let final_url = popup_document_final_url_with_request_fragment(
                    loaded.final_url,
                    &pending.target_url,
                );
                let storage_scope = self.lightweight_popup_response_storage_scope(
                    &final_url,
                    &loaded.policy_container.response_content_security_policies,
                    loaded.policy_container.sandbox.forces_opaque_origin,
                );
                let committed_state = pending
                    .document_state
                    .clone()
                    .apply_navigation_response(final_url.clone(), loaded.policy_container.clone());
                if !self.commit_lightweight_popup_document(
                    scope,
                    window,
                    LightweightPopupDocumentCommit {
                        owner: document_owner,
                        location_url: final_url.clone(),
                        origin: LightweightPopupDocumentCommitOrigin::FromNavigationResponse(
                            storage_scope.origin().to_owned(),
                        ),
                        state: committed_state,
                        storage_scope,
                        navigation_loader: pending.resource_loader.clone(),
                    },
                ) {
                    return PopupDocumentLoadApplication::NotApplied;
                }
                if !self.lightweight_popup_committed_navigation_task_is_current(task) {
                    return PopupDocumentLoadApplication::Applied { body_activity };
                }
                if matches!(final_url.scheme(), "http" | "https") {
                    let _ = self.register_or_update_service_worker_popup_client(
                        document_owner,
                        final_url.clone(),
                    );
                } else {
                    self.unregister_service_worker_popup_client(popup_id);
                }
                let base_url = self
                    .lightweight_popup_base_url(scope, popup_id)
                    .unwrap_or_else(|| final_url.clone());
                let document_referrer = self
                    .lightweight_popup_document_record(popup_id)
                    .map(|document| document.state.policy_container.document_referrer.clone())
                    .unwrap_or_default();
                sync_lightweight_popup_window_location(
                    scope,
                    window,
                    final_url.as_str(),
                    &base_url,
                    &document_referrer,
                );
                if let Some(application) = self.install_lightweight_popup_document_projection(
                    scope,
                    window,
                    LightweightPopupDocumentProjectionSource {
                        task,
                        document_url: &final_url,
                        markup: &loaded.markup,
                        content_type: loaded.content_type.as_deref(),
                        character_set: Some(&loaded.character_set),
                        policy_container: &loaded.policy_container,
                    },
                ) {
                    body_activity = application.body_activity;
                    classic_script_load_pending = application.classic_script_load_pending;
                    if !self.lightweight_popup_committed_navigation_task_is_current(task) {
                        return PopupDocumentLoadApplication::Applied { body_activity };
                    }
                    if !classic_script_load_pending
                        && let Some(document_handle) = application.document_handle
                    {
                        self.sync_child_browsing_context_subtree(scope, document_handle);
                    }
                    if !self.lightweight_popup_committed_navigation_task_is_current(task) {
                        return PopupDocumentLoadApplication::Applied { body_activity };
                    }
                }
            }
            Err(error) => {
                self.finish_service_worker_clients_open_window_popup_with_null_for_owner(
                    document_owner,
                );
                self.unregister_service_worker_popup_client(popup_id);
                tracing::debug!(
                    popup_id,
                    navigation_id = task.navigation_id(),
                    url = %pending.target_url,
                    error,
                    "lightweight popup document load failed"
                );
                let Some(current_owner) = self.current_lightweight_popup_document_owner(popup_id)
                else {
                    return PopupDocumentLoadApplication::Applied { body_activity };
                };
                load_event_task = LightweightPopupNavigationTaskToken::from_parts(
                    current_owner,
                    task.navigation_id,
                );
            }
        }
        if classic_script_load_pending {
            return PopupDocumentLoadApplication::Applied { body_activity };
        }
        self.queue_lightweight_popup_load_event(load_event_task);
        self.finish_service_worker_clients_open_window_popup(document_owner);
        PopupDocumentLoadApplication::Applied { body_activity }
    }

    pub(crate) fn lightweight_popup_id_for_document_handle(
        &self,
        document_handle: DomHandle,
    ) -> Option<u64> {
        let popup_id = self
            .lightweight_popup_document_handles
            .get(&document_handle)
            .copied()?;
        (self.lightweight_popup_document_handle(popup_id) == Some(document_handle))
            .then_some(popup_id)
    }

    pub(crate) fn lightweight_popup_document_handle(&self, popup_id: u64) -> Option<DomHandle> {
        self.lightweight_popup_document_record(popup_id)
            .and_then(|document| document.handle)
    }

    pub(crate) fn lightweight_popup_referrer_for_document_handle(
        &self,
        document_handle: DomHandle,
    ) -> Option<&str> {
        self.lightweight_popup_id_for_document_handle(document_handle)
            .and_then(|popup_id| self.lightweight_popup_document_record(popup_id))
            .map(|document| document.state.policy_container.document_referrer.as_str())
    }

    pub(crate) fn lightweight_popup_referrer_policy_for_document_handle(
        &self,
        document_handle: DomHandle,
    ) -> Option<&str> {
        self.lightweight_popup_id_for_document_handle(document_handle)
            .and_then(|popup_id| self.lightweight_popup_document_record(popup_id))
            .and_then(|document| document.state.policy_container.referrer_policy.as_deref())
    }

    pub(crate) fn lightweight_popup_document_domain_override(
        &self,
        popup_id: u64,
    ) -> Option<String> {
        self.lightweight_popup_document_record(popup_id)
            .and_then(|document| document.state.document_domain_override.clone())
    }

    pub(crate) fn lightweight_popup_document_domain_is_sandboxed(&self, popup_id: u64) -> bool {
        self.lightweight_popup_document_record(popup_id)
            .is_some_and(|document| {
                document
                    .state
                    .policy_container
                    .sandbox
                    .sandboxes_document_domain
            })
    }

    pub(crate) fn set_lightweight_popup_document_domain_override(
        &mut self,
        popup_id: u64,
        domain: String,
    ) -> bool {
        let Some(serialized_origin) = self
            .lightweight_popup_document_record(popup_id)
            .map(|document| document.access_origin.serialized_origin())
        else {
            return false;
        };
        let Some(access_origin) =
            super::window_security_tokens::WindowAccessOrigin::from_serialized_origin(
                serialized_origin,
                Some(domain.clone()),
            )
        else {
            return false;
        };
        let Some(document) = self.lightweight_popup_document_record_mut(popup_id) else {
            return false;
        };
        document.state.document_domain_override = Some(domain);
        document.access_origin = access_origin;
        true
    }

    pub(crate) fn lightweight_popup_id_for_node_owner_document(
        &self,
        handle: DomHandle,
    ) -> Option<u64> {
        self.dom_host()
            .node(handle)
            .and_then(|node| node.owner_document())
            .and_then(|document_handle| {
                self.lightweight_popup_id_for_document_handle(document_handle)
            })
    }

    fn remember_lightweight_popup_document_handle<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        document: v8::Local<'s, v8::Object>,
    ) -> Option<DomHandle> {
        if let Ok((_runtime_ptr, document_handle)) =
            crate::native_bridge::node::node_runtime_and_handle_from_object_or_detached(
                scope, document,
            )
        {
            if self.lightweight_popup_document_handle(popup_id) != Some(document_handle) {
                self.forget_lightweight_popup_document_handle(popup_id);
            }
            let inherited_base_url = self
                .lightweight_popup_document_record(popup_id)
                .filter(|document| moli_url::is_about_blank(&document.url))
                .and_then(|document| {
                    self.document_resource_loader_for_window_owner(
                        super::WindowDocumentOwner::LightweightPopup(document.owner),
                    )
                })
                .map(|loader| loader.fetch_context().base_url().clone());
            if let Some(base_url) = inherited_base_url {
                // Native URL resolution needs the inherited fallback too;
                // the Document's live <base> element can still override it.
                self.dom_host_mut()
                    .set_document_fallback_base_url_for_handle(document_handle, Some(base_url));
            }
            self.initialize_style_element_sources_for_document(document_handle);
            self.dom_host_mut()
                .mark_subtree_connected_preserving_owner_document(document_handle);
            self.lightweight_popup_document_handles
                .insert(document_handle, popup_id);
            if let Some(current_document) = self.lightweight_popup_document_record_mut(popup_id) {
                current_document.handle = Some(document_handle);
            }
            return Some(document_handle);
        }
        None
    }

    fn forget_lightweight_popup_document_handle(&mut self, popup_id: u64) {
        let document_handle = self
            .lightweight_popup_document_record_mut(popup_id)
            .and_then(|document| document.handle.take());
        if let Some(document_handle) = document_handle {
            self.retire_lightweight_popup_document_handle(popup_id, document_handle);
        }
    }

    fn retire_lightweight_popup_document_handle(
        &mut self,
        popup_id: u64,
        document_handle: DomHandle,
    ) {
        if self
            .lightweight_popup_document_handles
            .get(&document_handle)
            == Some(&popup_id)
        {
            self.lightweight_popup_document_handles
                .remove(&document_handle);
        }
        self.note_style_subtree_context_change(document_handle);
        self.dom_host_mut()
            .mark_subtree_disconnected_preserving_owner_document(document_handle);
        self.style_engine
            .retire_document_style_world(document_handle);
    }

    pub(crate) fn dispatch_lightweight_popup_window_event<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        event_type: &str,
        event: v8::Local<'s, v8::Object>,
    ) -> bool {
        let Some(window) = self.lightweight_popup_window(scope, popup_id) else {
            return true;
        };
        let Some(context) = window.get_creation_context(scope) else {
            return true;
        };
        let context = v8::Global::new(scope, context);
        let window = v8::Global::new(scope, window);
        let event = v8::Global::new(scope, event);
        let context = v8::Local::new(scope, &context);
        let popup_scope = &mut v8::ContextScope::new(scope, context);
        let window = v8::Local::new(popup_scope, &window);
        let event = v8::Local::new(popup_scope, &event);
        if !self.register_lightweight_popup_execution_context(popup_scope, popup_id) {
            return true;
        }
        let previous = enter_lightweight_popup_event_dispatch(popup_scope, popup_id);
        let previous_message_source = self.enter_window_message_source_scope(
            super::PendingWindowMessageEndpoint::LightweightPopup(popup_id),
        );
        let allows_default = dispatch_simple_event_target_event(
            popup_scope,
            window,
            LIGHTWEIGHT_POPUP_EVENT_LISTENERS_SLOT,
            event_type,
            event,
        );
        self.restore_window_message_source_scope(previous_message_source);
        restore_lightweight_popup_event_dispatch(popup_scope, previous);
        allows_default
    }

    pub(crate) fn dispatch_lightweight_popup_content_security_policy_violation_event_best_effort<
        's,
    >(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        violation: &crate::document_runtime::DocumentContentSecurityPolicyViolation,
    ) {
        self.dispatch_lightweight_popup_content_security_policy_violation_event_with_reporting(
            scope, popup_id, violation, true,
        );
    }

    pub(crate) fn dispatch_lightweight_popup_content_security_policy_violation_event_without_report_best_effort<
        's,
    >(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        violation: &crate::document_runtime::DocumentContentSecurityPolicyViolation,
    ) {
        self.dispatch_lightweight_popup_content_security_policy_violation_event_with_reporting(
            scope, popup_id, violation, false,
        );
    }

    fn dispatch_lightweight_popup_content_security_policy_violation_event_with_reporting<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        violation: &crate::document_runtime::DocumentContentSecurityPolicyViolation,
        send_report: bool,
    ) {
        let Some(window) = self.lightweight_popup_window(scope, popup_id) else {
            return;
        };
        if send_report {
            let fields =
                crate::content_security_policy::ContentSecurityPolicyViolationEventFields::from(
                    violation,
                );
            let Some(document_owner) = self.current_lightweight_popup_document_owner(popup_id)
            else {
                tracing::debug!(popup_id, "discarded CSP report for retired popup document");
                return;
            };
            crate::network_host::send_content_security_policy_reports_for_lightweight_popup(
                scope,
                self,
                popup_id,
                document_owner,
                &fields,
                &violation.report_uri_endpoints,
                &violation.report_to_endpoints,
            );
        }
        match create_content_security_policy_violation_event(
            scope,
            window.into(),
            window.into(),
            violation,
        ) {
            Ok(event) => {
                self.dispatch_lightweight_popup_window_event(
                    scope,
                    popup_id,
                    "securitypolicyviolation",
                    event,
                );
            }
            Err(error) => {
                tracing::error!(
                    popup_id,
                    blocked_uri = violation.blocked_uri.as_str(),
                    message = error.to_string().as_str(),
                    "lightweight popup securitypolicyviolation dispatch failed"
                );
            }
        }
    }

    pub(crate) fn dispatch_lightweight_popup_load_event(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        popup_id: u64,
    ) {
        let window = self
            .lightweight_popup_window(scope, popup_id)
            .expect("authorized popup load event must retain its WindowProxy");
        let event = lightweight_popup_event(scope, window, "load")
            .expect("authorized popup load event must materialize its Event");
        self.dispatch_lightweight_popup_window_event(scope, popup_id, "load", event);
    }


}
