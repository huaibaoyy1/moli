impl TargetSessionStateMut<'_> {
    pub(super) fn devtools_session_state_mut(&mut self) -> &mut DevToolsSessionState {
        self.devtools_session_state
    }

    pub(super) fn page_session_state_mut(&mut self) -> &mut TargetPageSessionState {
        &mut self.devtools_session_state.page_session_state
    }

    pub(super) fn runtime_session_state_mut(&mut self) -> &mut TargetRuntimeSessionState {
        &mut self.devtools_session_state.runtime_session_state
    }

    pub(super) fn network_policy_mut(&mut self) -> &mut TargetNetworkPolicyState {
        self.network_policy
    }

    pub(super) fn tls_verify_host_override_mut(&mut self) -> &mut Option<bool> {
        self.tls_verify_host_override
    }
}

impl<'a> TargetSessionOwnerMut<'a> {
    fn target(&self) -> &crate::conn::PageTargetHost {
        self.browser_context
            .page_target(&self.target_id)
            .expect("resolved Page target owner must remain live")
    }

    pub(super) fn effective_policy(&self) -> crate::conn::state::EffectiveTargetPolicy {
        self.target().effective_policy()
    }

    fn target_mut(&mut self) -> &mut crate::conn::PageTargetHost {
        self.browser_context
            .page_target_mut(&self.target_id)
            .expect("resolved Page target owner must remain live")
    }

    fn into_target_mut(self) -> &'a mut crate::conn::PageTargetHost {
        self.browser_context
            .page_target_mut(&self.target_id)
            .expect("resolved Page target owner must remain live")
    }

    fn page_snapshot(&self) -> Option<(String, String)> {
        let target = self.target();
        target
            .runtime_slot()
            .loaded_page()
            .map(|page| (target.target_url().to_owned(), page.document_title()))
    }

    pub(super) fn target_url(&self) -> String {
        self.target().target_url().to_owned()
    }

    pub(super) fn runtime_slot_ref(&self) -> &TargetRuntimeSlot {
        self.target().runtime_slot()
    }

    pub(super) fn mutate_session_state_ref<T>(
        &mut self,
        f: impl FnOnce(TargetSessionStateMut<'_>) -> T,
    ) -> T {
        let target = self
            .browser_context
            .page_target_mut(&self.target_id)
            .expect("resolved Page target owner must remain live");
        let devtools_session_state = target.devtools_sessions.ensure_session(&self.session_key);
        f(TargetSessionStateMut {
            devtools_session_state,
            network_policy: &mut target.network_policy,
            tls_verify_host_override: &mut target.tls_verify_host_override,
        })
    }

    pub(super) fn mutate_page_state<T>(
        &mut self,
        f: impl FnOnce(&mut PageTargetHost, &DevToolsSessionKey) -> T,
    ) -> T {
        let session_key = self.session_key.clone();
        f(self.target_mut(), &session_key)
    }

    pub(super) fn mutate_session_state<T>(
        mut self,
        f: impl FnOnce(TargetSessionStateMut<'_>) -> T,
    ) -> T {
        self.mutate_session_state_ref(f)
    }

    pub(super) fn mutate_target_owner_state<T>(
        &mut self,
        f: impl FnOnce(&mut TargetOwnerState) -> T,
    ) -> T {
        f(&mut self.target_mut().owner_state)
    }

    pub(super) fn configure_fetch(
        &mut self,
        command_session_id: Option<String>,
        handle_auth_requests: bool,
        patterns: Vec<FetchInterceptionPattern>,
    ) -> (bool, Option<moli_core::page::SubresourceResourceType>) {
        let target = self.target_mut();
        target
            .fetch_owner
            .configure(command_session_id, handle_auth_requests, patterns);
        target.fetch_owner.subresource_interception_config()
    }

    pub(super) fn add_network_intercept(
        &mut self,
        intercept_id: String,
        command_session_id: Option<String>,
        handle_auth_requests: bool,
        auth_url_patterns: Vec<String>,
        patterns: Vec<FetchInterceptionPattern>,
    ) -> (bool, Option<moli_core::page::SubresourceResourceType>) {
        let target = self.target_mut();
        target.fetch_owner.add_network_intercept(
            intercept_id,
            command_session_id,
            handle_auth_requests,
            auth_url_patterns,
            patterns,
        );
        target.fetch_owner.subresource_interception_config()
    }

    pub(super) fn remove_network_intercept(
        &mut self,
        intercept_id: &str,
    ) -> Option<(bool, Option<moli_core::page::SubresourceResourceType>)> {
        let target = self.target_mut();
        target
            .fetch_owner
            .remove_network_intercept(intercept_id)
            .then(|| target.fetch_owner.subresource_interception_config())
    }

    pub(super) fn reset_fetch_config_for_session_and_drain_pending_state(
        &mut self,
        session_id: Option<&str>,
    ) -> FetchDisableStateWithSubresourceConfig {
        let target = self.target_mut();
        let previous_subresource_config = target.fetch_owner.subresource_interception_config();
        let removed = target.fetch_owner.remove_fetch_session(session_id);
        let subresource_config = target.fetch_owner.subresource_interception_config();
        let pending = if removed {
            target
                .fetch_owner
                .drain_pending_requests_for_disable_session(session_id)
        } else {
            empty_pending_fetch_state()
        };
        let page_update_required = removed && previous_subresource_config != subresource_config;
        (pending, subresource_config, page_update_required)
    }

    pub(super) fn drain_fetch_pending_state(
        &mut self,
    ) -> (
        Vec<PendingFetchNavigation>,
        Vec<PendingFetchAuthNavigation>,
        Vec<PausedDocumentTransfer>,
        Vec<(String, PendingSubresourceFetchRequest)>,
        Vec<(String, PendingSubresourceFetchAuthRequest)>,
        Vec<(String, PendingSubresourceFetchResponseRequest)>,
    ) {
        self.target_mut().fetch_owner.drain_pending_requests()
    }

    pub(super) async fn mark_target_crashed_async(&mut self) -> Option<()> {
        let target = self.target_mut();
        target.owner_state.target_crash_state.mark_crashed();
        target.owner_state.navigation_history_state.clear();
        target.owner_state.clear_loaded_document_context_state();
        clear_page_loaded_document_session_state(target);
        target.fetch_owner.clear_pending();
        target.runtime_slot.clear_document_navigation_state();
        let previous = target
            .runtime_slot
            .clear_loaded_page_with_reason(TargetPageAbsenceReason::TargetCrashed);
        target.runtime_slot.reset_subresource_cursor();
        target
            .runtime_slot
            .reset_all_target_scoped_network_artifacts();
        if let Some(page) = previous {
            let _ = page.close_async().await;
        }
        Some(())
    }

    pub(super) async fn discard_loaded_page_after_failed_navigation_async(
        &mut self,
        final_url: &Url,
    ) -> Option<()> {
        let next_url = final_url.to_string();
        let security_origin = final_url.origin().ascii_serialization();
        let target = self.target_mut();
        target.set_target_url(next_url);
        target.set_target_security_origin(security_origin);
        target.owner_state.mark_initial_empty_document_exited();
        target
            .owner_state
            .clear_committed_document_navigation_state();
        clear_page_loaded_document_session_state(target);
        target.runtime_slot.clear_document_navigation_state();
        let previous = target
            .runtime_slot
            .clear_loaded_page_with_reason(TargetPageAbsenceReason::NavigationFailed);
        target.runtime_slot.reset_subresource_cursor();
        target.runtime_slot.clear_websocket_artifacts();
        if let Some(page) = previous {
            let _ = page.close_async().await;
        }
        Some(())
    }

    pub(super) fn runtime_slot_mut(&mut self) -> &mut TargetRuntimeSlot {
        &mut self.target_mut().runtime_slot
    }

    pub(super) fn into_runtime_slot_mut(self) -> &'a mut TargetRuntimeSlot {
        &mut self.into_target_mut().runtime_slot
    }

    pub(super) fn navigation_history_snapshot(
        &mut self,
    ) -> Option<(usize, Vec<PageNavigationHistoryEntry>)> {
        let page_snapshot = self.page_snapshot();
        Some(
            self.target_mut()
                .owner_state
                .navigation_history_snapshot(page_snapshot),
        )
    }

    pub(super) fn apply_renderer_document_title(&mut self, title: String) -> Option<bool> {
        Some(self.target_mut().owner_state.commit_document_title(title))
    }

    pub(super) fn navigation_history_entry_url(&mut self, entry_id: i32) -> Option<String> {
        let page_snapshot = self.page_snapshot();
        self.target_mut()
            .owner_state
            .navigation_history_entry_url(page_snapshot, entry_id)
    }

    pub(super) fn can_reset_navigation_history(&mut self) -> Option<bool> {
        let page_snapshot = self.page_snapshot();
        Some(
            self.target_mut()
                .owner_state
                .can_reset_navigation_history(page_snapshot),
        )
    }

    pub(super) fn mark_next_navigation_history_replace_current(&mut self) -> Option<()> {
        self.target_mut()
            .owner_state
            .mark_next_navigation_history_replace_current();
        Some(())
    }

    pub(super) fn mark_next_navigation_history_traverse_to_entry(
        &mut self,
        entry_id: i32,
    ) -> Option<()> {
        self.target_mut()
            .owner_state
            .mark_next_navigation_history_traverse_to_entry(entry_id);
        Some(())
    }

    pub(super) fn record_session_history_update(
        &mut self,
        url: &Url,
        history_update: moli_core::page::SessionHistoryUpdateKind,
    ) -> Option<String> {
        let next_url = url.to_string();
        let security_origin = url.origin().ascii_serialization();
        let page_snapshot = self.page_snapshot();
        let title = page_snapshot
            .as_ref()
            .map(|(_, title)| title.clone())
            .unwrap_or_default();
        let target = self.target_mut();
        target.owner_state.record_session_history_update(
            page_snapshot,
            next_url.clone(),
            title,
            history_update,
        );
        target.set_target_url(next_url);
        target.set_target_security_origin(security_origin);
        Some(target.target_id().to_owned())
    }

    pub(super) fn effective_extra_headers_for_target_policy(
        &self,
        headers: moli_fetch::RequestHeaders,
    ) -> moli_fetch::RequestHeaders {
        self.browser_context
            .merged_extra_headers_for_target_policy(&headers)
    }

    pub(super) fn prepare_navigation_request(
        &mut self,
        requested_url: &Url,
        referrer: Option<&str>,
        is_data_url: bool,
        fallback_browser_identity: &moli_browser_profile::BrowserIdentityProfile,
        network_request_id_allocator: &mut ConnectionNetworkRequestIdAllocator,
    ) -> Option<TargetNavigationRequestPreflight> {
        {
            let target = self.target();
            let frame_id = self.target_id.clone();
            let target_session_id = target.session_id().map(str::to_owned);
            let inherited_security_origin = target.target_identity().security_origin().to_owned();
            let inherited_secure_context_type =
                target.target_identity().secure_context_type().to_owned();
            let target_has_network_event_listeners =
                target.runtime_slot().has_network_event_listeners();
            let effective_policy = target.effective_policy();
            let mut request_headers = self
                .browser_context
                .merged_extra_headers_for_target_policy(effective_policy.extra_headers());
            let user_agent = effective_policy
                .browser_identity_override()
                .or_else(|| self.browser_context.default_browser_identity_override())
                .unwrap_or(fallback_browser_identity)
                .user_agent();
            apply_user_agent_header(&mut request_headers, user_agent);
            apply_referrer_header(&mut request_headers, referrer);
            let fetch_config = target.fetch_owner.config_snapshot();
            let fetch_snapshot = fetch_config.subresource_interception_snapshot();
            let document_request_pause = (!is_data_url)
                .then(|| {
                    fetch_snapshot
                        .matching_request_stage_pause_sessions(
                            target_session_id.as_deref(),
                            DevToolsNetworkResourceType::Document,
                            requested_url,
                        )
                        .into_iter()
                        .next()
                })
                .flatten();
            let document_response_pause = (!is_data_url)
                .then(|| {
                    fetch_snapshot
                        .matching_response_stage_pause_sessions(
                            target_session_id.as_deref(),
                            DevToolsNetworkResourceType::Document,
                            requested_url,
                        )
                        .into_iter()
                        .next()
                })
                .flatten();
            let document_fetch_response_stage_candidate =
                !is_data_url && fetch_config.has_document_response_stage_candidate();
            let document_fetch_request_stage = document_request_pause
                .as_ref()
                .map(|_| FetchRequestStage::Request)
                .or_else(|| {
                    document_response_pause
                        .as_ref()
                        .map(|_| FetchRequestStage::Response)
                })
                .or_else(|| {
                    document_fetch_response_stage_candidate.then_some(FetchRequestStage::Response)
                });
            let document_fetch_event_session_id = document_request_pause
                .as_ref()
                .and_then(|pause| pause.session_id.clone())
                .or_else(|| {
                    document_response_pause
                        .as_ref()
                        .and_then(|pause| pause.session_id.clone())
                });
            let document_auth_required =
                !is_data_url && fetch_config.matches_auth_required(requested_url);
            let document_auth_required_blocked_intercepts = if document_auth_required {
                fetch_config.matching_auth_required_network_intercepts(requested_url)
            } else {
                Vec::new()
            };
            let observes_document_request = target_has_network_event_listeners
                || (!is_data_url && (fetch_config.is_enabled() || document_auth_required));
            let needs_fetch_navigation_request_id =
                document_fetch_request_stage.is_some() || document_auth_required;
            let (document_loader_id, document_request_id, fetch_navigation_request_id) = self
                .browser_context
                .page_target_mut(&self.target_id)
                .expect("resolved Page target owner must remain live")
                .prepare_document_navigation_request_ids(
                    network_request_id_allocator,
                    target_has_network_event_listeners,
                    observes_document_request,
                    needs_fetch_navigation_request_id,
                );
            Some(TargetNavigationRequestPreflight {
                frame_id,
                session_id: target_session_id,
                document_fetch_event_session_id,
                inherited_security_origin,
                inherited_secure_context_type,
                request_headers,
                document_fetch_request_stage,
                document_fetch_response_stage_candidate,
                document_auth_required,
                document_auth_required_blocked_intercepts,
                document_loader_id,
                document_request_id,
                fetch_navigation_request_id,
            })
        }
    }

    pub(super) fn prepare_loaded_navigation_commit(
        &mut self,
    ) -> Option<TargetLoadedNavigationCommitState> {
        {
            let target = self.target();
            let page_state = target;
            let devtools_session_state = page_state.devtools_sessions.session(&self.session_key);
            Some(TargetLoadedNavigationCommitState {
                browser_context_id: self.browser_context.id.clone(),
                runtime_frontend_enabled: devtools_session_state
                    .map(|state| state.runtime_session_state.runtime_frontend_enabled)
                    .unwrap_or_default(),
                renderer_runtime_inspector_session_id: renderer_runtime_inspector_session_id(
                    &self.session_key,
                ),
                runtime_inspector_session_restore_snapshots: page_state
                    .devtools_sessions
                    .runtime_inspector_restore_snapshots(),
                stored_runtime_bindings: page_state
                    .devtools_sessions
                    .runtime_bindings_for_renderer(),
                session_runtime_bindings: devtools_session_state
                    .map(|state| state.runtime_bindings.clone())
                    .unwrap_or_default(),
                fetch_subresource_config: target.fetch_owner.subresource_interception_config(),
            })
        }
    }

    pub(super) fn commit_loaded_navigation_target_identity(
        &mut self,
        main_document_commit: &RendererMainDocumentCommit,
        target_url: &Url,
    ) -> Option<()> {
        let next_url = target_url.to_string();
        let security_origin = main_document_commit.security_origin.clone();
        let secure_context_type = main_document_commit.secure_context_type.clone();
        let target = self.target_mut();
        target.set_target_url(next_url);
        target.set_target_security_origin(security_origin);
        target.set_target_secure_context_type(secure_context_type);
        target.owner_state.mark_initial_empty_document_exited();
        Some(())
    }

    pub(super) fn clear_pending_navigation_history_update(&mut self) -> Option<()> {
        self.target_mut()
            .owner_state
            .clear_pending_navigation_history_update();
        Some(())
    }

    pub(super) async fn commit_loaded_navigation_page_async(
        &mut self,
        page: Page,
        renderer_attachment_commit: LoadedNavigationRendererAttachmentCommit,
        history_url: &Url,
    ) -> Option<anyhow::Result<LoadedNavigationPageCommit>> {
        let browser_context_id = self.browser_context.id.clone();
        let group = self
            .browser_context
            .renderer_runtime()
            .browsing_context_name(&self.target_id)
            .group();
        Some(
            self.browser_context
                .page_target_mut(&self.target_id)
                .expect("resolved Page target owner must remain live")
                .commit_loaded_navigation_page_async(
                    &browser_context_id,
                    page,
                    renderer_attachment_commit,
                    history_url,
                    group,
                )
                .await,
        )
    }
}

