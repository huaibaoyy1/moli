impl CdpConnection {
    pub(crate) fn navigation_browsing_context_group_for_owner(
        &self,
        owner: &CommandOwnerScope,
        browser_initiated: bool,
    ) -> Option<crate::conn::state::NavigationBrowsingContextGroup> {
        Some(
            self.target_session_owner_ref_for_owner(owner)?
                .navigation_browsing_context_group(browser_initiated),
        )
    }

    pub(crate) fn effective_page_bypass_csp_enabled_for_session_owner(
        &self,
        session_id: Option<&str>,
    ) -> Option<bool> {
        self.target_session_owner_ref(session_id)
            .map(|owner| owner.effective_page_bypass_csp_enabled())
    }

    pub(crate) fn navigation_load_inputs_for_session_owner(
        &self,
        session_id: Option<&str>,
    ) -> TargetNavigationLoadInputs {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.navigation_load_inputs_for_owner(&owner)
    }

    pub(crate) fn navigation_load_inputs_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> TargetNavigationLoadInputs {
        let mut inputs = match self.target_session_owner_ref_for_owner(owner) {
            None => self
                .browser_context
                .as_ref()
                .map(TargetNavigationLoadInputs::from_browser_context_fallback)
                .unwrap_or_else(|| {
                    TargetNavigationLoadInputs::no_loaded_browser_context(
                        self.initial_storage_partition.page_storage_handles(),
                        self.standalone_navigation_engine
                            .ensure()
                            .browser_context_owner_access(),
                    )
                }),
            Some(owner) => owner.navigation_load_inputs(),
        };
        if let Some(browser_context_id) = inputs.browser_context_id.as_deref() {
            inputs.permission_overrides =
                self.effective_permission_overrides_for_browser_context_id(browser_context_id);
        }
        inputs
    }

    pub(crate) fn navigation_initiator_url_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<Url> {
        self.target_session_owner_ref_for_owner(owner)
            .and_then(|owner| owner.navigation_initiator_url())
    }

    pub(crate) fn prepare_navigation_request_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        requested_url: &Url,
        referrer: Option<&str>,
        is_data_url: bool,
    ) -> Option<TargetNavigationRequestPreflight> {
        let fallback_browser_identity = self
            .global_browser_identity_override
            .clone()
            .unwrap_or_else(|| self.base_browser_identity.clone());
        let mut network_request_id_allocator =
            std::mem::take(&mut self.network_request_id_allocator);
        let result = self
            .target_session_owner_mut_for_owner(owner)
            .and_then(|mut resolved| {
                resolved.prepare_navigation_request(
                    requested_url,
                    referrer,
                    is_data_url,
                    &fallback_browser_identity,
                    &mut network_request_id_allocator,
                )
            });
        self.network_request_id_allocator = network_request_id_allocator;
        result
    }

    pub(crate) fn register_pending_fetch_navigation_request_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        pending: PendingFetchNavigation,
    ) -> Option<()> {
        self.target_session_owner_mut_for_owner(owner)?
            .register_pending_fetch_navigation_request(pending)
    }

    pub(crate) fn prepare_loaded_navigation_commit_for_owner(
        &mut self,
        owner: &crate::conn::CommandOwnerScope,
    ) -> Option<TargetLoadedNavigationCommitState> {
        self.target_session_owner_mut_for_owner(owner)?
            .prepare_loaded_navigation_commit()
    }

    pub(crate) fn commit_loaded_navigation_target_identity_for_owner(
        &mut self,
        owner: &crate::conn::CommandOwnerScope,
        main_document_commit: &RendererMainDocumentCommit,
        target_url: &Url,
    ) -> Option<()> {
        self.target_session_owner_mut_for_owner(owner)?
            .commit_loaded_navigation_target_identity(main_document_commit, target_url)
    }

    pub(crate) async fn commit_loaded_navigation_page_for_owner_async(
        &mut self,
        owner: &crate::conn::CommandOwnerScope,
        page: Page,
        renderer_attachment_commit: LoadedNavigationRendererAttachmentCommit,
        history_url: &Url,
    ) -> Option<anyhow::Result<LoadedNavigationPageCommit>> {
        self.target_session_owner_mut_for_owner(owner)?
            .commit_loaded_navigation_page_async(page, renderer_attachment_commit, history_url)
            .await
    }

    pub(crate) fn commit_existing_page_navigation_for_owner(
        &mut self,
        owner: &crate::conn::CommandOwnerScope,
        expected: &crate::conn::StablePageNavigationCommitTarget,
        transaction: crate::conn::CommittedRendererAgentAttachment,
        history_url: &Url,
    ) -> Option<anyhow::Result<LoadedNavigationPageCommit>> {
        if self
            .target_page_residence_identity_for_owner(owner)
            .as_ref()
            != Some(&expected.target_page)
        {
            return None;
        }
        let mut resolved = self.target_session_owner_mut_for_owner(owner)?;
        let group = resolved
            .browser_context
            .renderer_runtime()
            .browsing_context_name(&resolved.target_id)
            .group();
        Some(resolved.target_mut().commit_existing_page_navigation(
            expected,
            transaction,
            history_url,
            group,
        ))
    }

    pub(crate) fn initial_document_page_owner_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<InitialDocumentPageOwner> {
        let (browser_context_id, target_id) = self.target_owner_identity_for_owner(owner)?;
        Some(InitialDocumentPageOwner {
            browser_context_id,
            target_id: target_id?,
        })
    }

    pub(crate) async fn install_initial_loaded_page_for_page_owner_async(
        &mut self,
        owner: &InitialDocumentPageOwner,
        page: Page,
        page_creation_artifacts: RendererPageCreationArtifacts,
    ) -> Result<InitialDocumentPageInstallResult, String> {
        let Some(browser_context) = self.browser_context_by_id_mut(&owner.browser_context_id)
        else {
            let _ = page.close_async().await;
            return Ok(InitialDocumentPageInstallResult::Stale);
        };
        if !browser_context.can_install_current_initial_empty_document_page(&owner.target_id) {
            let _ = page.close_async().await;
            return Ok(InitialDocumentPageInstallResult::Stale);
        }
        let Some(target) = browser_context.page_target_mut(&owner.target_id) else {
            let _ = page.close_async().await;
            return Err("TargetNotLoaded".to_owned());
        };
        let loader_id = target
            .owner_state
            .initial_empty_document_loader_id_if_current()
            .map(str::to_owned);
        target
            .owner_state
            .mark_initial_empty_document_materialized();
        target
            .owner_state
            .clear_committed_document_navigation_state();
        clear_page_loaded_document_session_state(target);
        let previous = target.replace_loaded_page(Some(page));
        target.runtime_slot.reset_subresource_cursor();
        target.runtime_slot.clear_websocket_artifacts();
        if let Some(loader_id) = loader_id {
            let _ = target
                .runtime_slot
                .page_slot_mut()
                .bind_renderer_document_lifecycle(
                    page_creation_artifacts,
                    None,
                    owner.target_id.clone(),
                    loader_id,
                );
        }
        browser_context
            .assert_target_materialized_initial_empty_document_has_page(&owner.target_id)?;
        if let Some(page) = previous {
            let _ = page.close_async().await;
        }
        Ok(InitialDocumentPageInstallResult::Installed)
    }

    pub(crate) fn clear_pending_navigation_history_update_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
    ) -> Option<()> {
        self.target_session_owner_mut_for_owner(owner)?
            .clear_pending_navigation_history_update()
    }

    pub(crate) async fn mark_target_crashed_for_owner_async(
        &mut self,
        owner: &CommandOwnerScope,
    ) -> Option<()> {
        self.target_session_owner_mut_for_owner(owner)?
            .mark_target_crashed_async()
            .await
    }

    pub(crate) async fn discard_loaded_page_after_failed_navigation_for_owner_async(
        &mut self,
        owner: &CommandOwnerScope,
        final_url: &Url,
    ) -> Option<()> {
        self.target_session_owner_mut_for_owner(owner)?
            .discard_loaded_page_after_failed_navigation_async(final_url)
            .await
    }

    async fn close_page_target_for_target_close_async(
        &mut self,
        target_id: &str,
        out: &mut Vec<BackgroundProtocolEvent>,
        reason: &'static str,
    ) -> Option<ClosedPageTarget> {
        let primary_route = self.target_session_route_for_target_id(target_id)?;
        let primary_owner = CommandOwnerScope::for_route(primary_route);
        let session_owners = self
            .page_event_session_ids_for_owner(&primary_owner)
            .into_iter()
            .map(|session_id| {
                session_id
                    .as_deref()
                    .map(CommandOwnerScope::for_session)
                    .unwrap_or_else(|| primary_owner.clone())
            })
            .collect::<Vec<_>>();
        let mut claimed_await_events = Vec::new();
        for owner in &session_owners {
            self.fail_pending_inspector_awaits_for_owner_background_events_into(
                out,
                &mut claimed_await_events,
                owner,
                reason,
            );
        }
        out.extend(claimed_await_events);

        let (
            mut target,
            primary_session_id,
            attached_session_ids,
            collected_network_data_artifacts,
        ) = {
            let browser_context = self.browser_context.as_mut()?;
            let target = browser_context.take_page_target_for_close(target_id)?;
            let collected_network_data_artifacts =
                target.runtime_slot.collected_network_data_artifacts();
            let attached_session_ids = target
                .devtools_sessions
                .attached_session_ids()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            let primary_session_id = target.session_id().map(str::to_owned);
            (
                target,
                primary_session_id,
                attached_session_ids,
                collected_network_data_artifacts,
            )
        };
        target.close_page_async().await;
        self.record_collected_network_data_artifacts(collected_network_data_artifacts);

        Some(ClosedPageTarget {
            target_id: target_id.to_owned(),
            primary_session_id,
            attached_session_ids,
        })
    }

    pub(crate) async fn close_background_page_target_for_target_close_async(
        &mut self,
        target_id: &str,
        out: &mut Vec<BackgroundProtocolEvent>,
        reason: &'static str,
    ) -> Option<ClosedPageTarget> {
        let is_background = self
            .browser_context
            .as_ref()
            .is_some_and(|browser_context| {
                browser_context.page_target(target_id).is_some()
                    && !browser_context.is_active_target(target_id)
            });
        if !is_background {
            return None;
        }
        let closed = self
            .close_page_target_for_target_close_async(target_id, out, reason)
            .await;
        self.restore_browser_focus_after_removal_async().await;
        closed
    }

    pub(crate) async fn close_active_page_target_for_target_close_async(
        &mut self,
        out: &mut Vec<BackgroundProtocolEvent>,
        reason: &'static str,
    ) -> Option<ClosedPageTarget> {
        let target_id = self.browser_context.as_ref()?.active_target_id_owned()?;
        let next_target_id = self
            .browser_context
            .as_ref()?
            .page_targets
            .adjacent_target_id(&target_id)
            .map(str::to_owned);
        let closed = self
            .close_page_target_for_target_close_async(&target_id, out, reason)
            .await?;
        let selected_target_id = if let Some(browser_context) = self.browser_context.as_mut()
            && let Some(next_target_id) = next_target_id
        {
            browser_context
                .select_page_target_async(&next_target_id)
                .await
                .expect("applying selected target visibility should succeed")
                .then_some(next_target_id)
        } else {
            None
        };
        self.refresh_active_browser_context_loader_async().await;
        if let Some(selected_target_id) = selected_target_id {
            self.notify_target_host_activated(&selected_target_id);
            out.extend(
                self.page_screencast_session_ids_for_target(&selected_target_id)
                    .into_iter()
                    .map(|session_id| {
                        BackgroundProtocolEvent::page_screencast_visibility_changed(
                            session_id.as_deref(),
                            true,
                        )
                    }),
            );
        }
        self.restore_browser_focus_after_removal_async().await;
        Some(closed)
    }

    pub(crate) async fn rollback_incomplete_popup_target_without_event_async(
        &mut self,
        browser_context_id: Option<&str>,
        target_id: &str,
    ) {
        self.rollback_top_level_target_tab_sessions_without_event(target_id);

        let browser_context_id = browser_context_id.map(str::to_owned).or_else(|| {
            self.browser_contexts()
                .find(|browser_context| {
                    browser_context.is_active_target(target_id)
                        || browser_context.background_target(target_id).is_some()
                })
                .map(|browser_context| browser_context.id.clone())
        });

        let mut page_session_ids = Vec::new();
        if let Some(browser_context_id) = browser_context_id {
            let target = self
                .browser_context_by_id_mut(&browser_context_id)
                .and_then(|browser_context| browser_context.take_page_target_for_close(target_id));
            if let Some(mut target) = target {
                page_session_ids.extend(
                    target
                        .devtools_sessions
                        .attached_session_ids()
                        .map(str::to_owned),
                );
                if let Some(session_id) = target.session_id() {
                    page_session_ids.push(session_id.to_owned());
                }
                target.close_page_async().await;
            }
        }

        for session_id in page_session_ids {
            self.rollback_attached_session_without_event(&session_id);
        }
    }

    pub(crate) fn target_session_owner_aggregate_fetch_config_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<TargetFetchConfig> {
        Some(
            self.target_session_owner_ref_for_owner(owner)?
                .aggregate_fetch_config(),
        )
    }

    pub(crate) fn target_page_session_state_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<&TargetPageSessionState> {
        self.target_session_owner_ref(session_id)?
            .page_session_state()
    }

    pub(crate) fn target_page_session_state_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<&TargetPageSessionState> {
        self.target_session_owner_ref_for_owner(owner)?
            .page_session_state()
    }

    pub(crate) fn target_devtools_session_state_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<&DevToolsSessionState> {
        self.target_session_owner_ref(session_id)?
            .devtools_session_state()
    }

    pub(crate) fn target_devtools_session_state_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<&DevToolsSessionState> {
        self.target_session_owner_ref_for_owner(owner)?
            .devtools_session_state()
    }

    pub(crate) fn target_runtime_session_state_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<&TargetRuntimeSessionState> {
        self.target_session_owner_ref(session_id)?
            .runtime_session_state()
    }

    pub(crate) fn target_runtime_session_state_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<&TargetRuntimeSessionState> {
        self.target_session_owner_ref_for_owner(owner)?
            .runtime_session_state()
    }

    pub(crate) fn target_runtime_bindings_for_renderer_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Vec<RuntimeBindingDefinition> {
        self.target_session_owner_ref_for_owner(owner)
            .map(|owner| owner.runtime_bindings_for_renderer())
            .unwrap_or_default()
    }

    pub(crate) fn target_runtime_bindings_for_current_inspector_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Vec<RuntimeBindingDefinition> {
        self.target_session_owner_ref_for_owner(owner)
            .and_then(|owner| owner.devtools_session_state())
            .map(|state| state.runtime_bindings.clone())
            .unwrap_or_default()
    }

    pub(crate) fn target_renderer_runtime_inspector_session_id_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<String> {
        self.target_session_owner_ref(session_id)
            .and_then(|owner| owner.renderer_runtime_inspector_session_id())
    }

    pub(crate) fn target_renderer_runtime_inspector_session_id_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<String> {
        self.target_session_owner_ref_for_owner(owner)
            .and_then(|owner| owner.renderer_runtime_inspector_session_id())
    }

    pub(crate) fn target_owner_state_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<&TargetOwnerState> {
        Some(
            self.target_session_owner_ref(session_id)?
                .target_owner_state(),
        )
    }

    pub(crate) fn target_owner_state_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<&TargetOwnerState> {
        Some(
            self.target_session_owner_ref_for_owner(owner)?
                .target_owner_state(),
        )
    }

    pub(crate) fn target_owner_has_bidi_channel_preload_script_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> bool {
        let target_owner_has_script = self
            .target_owner_state_for_owner(owner)
            .is_some_and(TargetOwnerState::has_bidi_channel_preload_script);
        if target_owner_has_script {
            return true;
        }
        self.target_owner_identity_for_owner(owner)
            .and_then(|(browser_context_id, _)| self.browser_context_by_id(&browser_context_id))
            .is_some_and(|browser_context| {
                browser_context.has_default_bidi_channel_preload_script()
            })
    }

    pub(crate) fn target_owner_bidi_channel_preload_handoffs_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Vec<BidiPreloadChannelHandoff> {
        let mut handoffs = Vec::new();
        if let Some(owner_state) = self.target_owner_state_for_owner(owner) {
            handoffs.extend(
                owner_state
                    .document_start_scripts
                    .iter()
                    .flat_map(|(_, script)| script.bidi_channel_handoffs.clone()),
            );
        }
        if let Some(browser_context) = self
            .target_owner_identity_for_owner(owner)
            .and_then(|(browser_context_id, _)| self.browser_context_by_id(&browser_context_id))
        {
            handoffs.extend(
                browser_context
                    .default_document_start_scripts
                    .iter()
                    .flat_map(|(_, script)| script.bidi_channel_handoffs.clone()),
            );
        }
        handoffs
    }

    pub(crate) fn with_target_owner_state_for_session_mut<R>(
        &mut self,
        session_id: Option<&str>,
        f: impl FnOnce(&mut TargetOwnerState) -> R,
    ) -> Option<R> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.with_target_owner_state_for_owner_mut(&owner, f)
    }

    pub(crate) fn with_target_owner_state_for_owner_mut<R>(
        &mut self,
        owner: &CommandOwnerScope,
        f: impl FnOnce(&mut TargetOwnerState) -> R,
    ) -> Option<R> {
        Some(
            self.target_session_owner_mut_for_owner(owner)?
                .mutate_target_owner_state(f),
        )
    }

    pub(crate) fn with_target_devtools_session_state_for_session_mut<R>(
        &mut self,
        session_id: Option<&str>,
        f: impl FnOnce(&mut DevToolsSessionState) -> R,
    ) -> Option<R> {
        self.target_session_owner_mut(session_id)?
            .mutate_session_state(|mut state| Some(f(state.devtools_session_state_mut())))
    }

    pub(crate) fn with_target_devtools_session_state_for_owner_mut<R>(
        &mut self,
        owner: &CommandOwnerScope,
        f: impl FnOnce(&mut DevToolsSessionState) -> R,
    ) -> Option<R> {
        self.target_session_owner_mut_for_owner(owner)?
            .mutate_session_state(|mut state| Some(f(state.devtools_session_state_mut())))
    }

    pub(crate) fn target_owner_identity_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<(String, Option<String>)> {
        Some(self.target_session_owner_ref(session_id)?.owner_identity())
    }

    pub(crate) fn target_owner_identity_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<(String, Option<String>)> {
        if owner.session_id().is_none()
            && let Some(CdpSessionRoute::BrowserContext { browser_context_id }) =
                owner.explicit_route()
        {
            return self
                .browser_context_by_id(browser_context_id)
                .map(|_| (browser_context_id.clone(), None));
        }
        Some(
            self.target_session_owner_ref_for_owner(owner)?
                .owner_identity(),
        )
    }

    /// Captures the exact target-local Page residence currently addressed by
    /// `session_id`.
    ///
    /// The connection actor is mutably borrowed while a renderer output is
    /// taken, so callers can capture this identity immediately before starting
    /// that Page command and attach it to the returned prepared payload. A
    /// target without an installed Page has no current Page residence.
    pub(crate) fn target_page_residence_identity_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<TargetPageResidenceIdentity> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.target_page_residence_identity_for_owner(&owner)
    }

    pub(crate) fn target_page_residence_identity_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<TargetPageResidenceIdentity> {
        let (browser_context_id, routed_target_id) = self.target_owner_identity_for_owner(owner)?;
        // Context-scoped work may not carry a Page id. Freeze its concrete
        // active target before an async boundary so later foreground changes
        // cannot redirect output from the old Page.
        let target_id = routed_target_id.or_else(|| {
            self.browser_context_by_id(&browser_context_id)
                .and_then(|browser_context| browser_context.active_target_id())
                .map(str::to_owned)
        });
        let page_attachment_id = self
            .runtime_session_owner_slot_for_owner(owner)
            .ok()?
            .page_attachment_id()?;
        Some(TargetPageResidenceIdentity::new(
            browser_context_id,
            target_id,
            page_attachment_id,
        ))
    }

    /// Captures the reserved residence of the Page currently being built for
    /// `session_id`.
    ///
    /// Renderer construction can open and publish into its output stream
    /// before protocol commits that Page into the target slot. The reservation
    /// therefore owns an explicit attachment id before renderer work starts;
    /// callers never predict that identity from mutable current-Page state.
    pub(crate) fn pending_target_page_residence_identity_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<TargetPageResidenceIdentity> {
        let (browser_context_id, routed_target_id) = self.target_owner_identity_for_owner(owner)?;
        let target_id = routed_target_id.or_else(|| {
            self.browser_context_by_id(&browser_context_id)
                .and_then(|browser_context| browser_context.active_target_id())
                .map(str::to_owned)
        });
        let page_attachment_id = self
            .runtime_session_owner_slot_for_owner(owner)
            .ok()?
            .pending_page_attachment_id()?;
        Some(TargetPageResidenceIdentity::new(
            browser_context_id,
            target_id,
            page_attachment_id,
        ))
    }

    pub(crate) fn reserve_target_page_residence_identity_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        renderer_page: crate::conn::RendererPageResidenceIdentity,
    ) -> Option<TargetPageResidenceIdentity> {
        let (browser_context_id, routed_target_id) = self.target_owner_identity_for_owner(owner)?;
        let target_id = routed_target_id.or_else(|| {
            self.browser_context_by_id(&browser_context_id)
                .and_then(|browser_context| browser_context.active_target_id())
                .map(str::to_owned)
        });
        let page_attachment_id = self
            .runtime_session_owner_slot_mut_for_owner(owner)
            .ok()?
            .reserve_renderer_page_attachment(renderer_page);
        Some(TargetPageResidenceIdentity::new(
            browser_context_id,
            target_id,
            page_attachment_id,
        ))
    }

    /// Checks that deferred Page-owned work still addresses the same target
    /// Page-slot residence from which it was captured.
    pub(crate) fn target_page_residence_identity_is_current(
        &self,
        expected: &TargetPageResidenceIdentity,
    ) -> bool {
        self.browser_context_by_id(expected.browser_context_id())
            .is_some_and(|browser_context| {
                browser_context.target_page_residence_is_current(expected)
            })
    }

    pub(crate) fn capture_target_page_residence_token_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
    ) -> Option<crate::conn::TargetPageResidenceToken> {
        self.runtime_session_owner_slot_mut_for_owner(owner)
            .ok()?
            .page_slot_mut()
            .page_residence_token()
    }

    /// Captures the exact protocol attachment currently addressing a Page.
    pub(crate) fn target_page_protocol_attachment_identity_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<crate::conn::TargetPageProtocolAttachmentIdentity> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.target_page_protocol_attachment_identity_for_owner(&owner)
    }

    pub(crate) fn target_page_protocol_attachment_identity_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<crate::conn::TargetPageProtocolAttachmentIdentity> {
        Some(crate::conn::TargetPageProtocolAttachmentIdentity::new(
            self.target_page_residence_identity_for_owner(owner)?,
            owner.session_id().map(str::to_owned),
        ))
    }

    /// Captures the renderer-side identity of the Page currently addressed by
    /// `session_id`.
    ///
    /// The returned identity is self-contained and must not be reconstructed
    /// later from a session that may then address another Page.
    #[cfg(test)]
    pub(crate) fn renderer_page_residence_identity_for_session_owner(
        &self,
        session_id: Option<&str>,
    ) -> Option<crate::conn::RendererPageResidenceIdentity> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.renderer_page_residence_identity_for_owner(&owner)
    }

    pub(crate) fn renderer_page_residence_identity_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<crate::conn::RendererPageResidenceIdentity> {
        self.runtime_session_owner_slot_for_owner(owner)
            .ok()?
            .loaded_page()
            .map(crate::conn::RendererPageResidenceIdentity::from_page)
    }

    /// Resolves the exact protocol attachment named by one renderer inspector
    /// output route, while proving that it still belongs to the Page whose
    /// source snapshot is being captured.
    ///
    /// The renderer uses `None` for the target's primary inspector session and
    /// the concrete CDP session id for attached sessions. Deferred protocol
    /// output must translate that renderer-local convention once, at capture
    /// time. Looking it up again during drain could route an old Page's
    /// response or notification through a replacement Page or an unrelated
    /// contextual command session.
    pub(crate) fn target_page_protocol_attachment_identity_for_renderer_inspector_owner(
        &self,
        source_owner: &crate::conn::CommandOwnerScope,
        renderer_inspector_session_id: Option<&str>,
    ) -> Option<crate::conn::TargetPageProtocolAttachmentIdentity> {
        let source = self.target_page_protocol_attachment_identity_for_owner(source_owner)?;
        let protocol_session_id = renderer_inspector_session_id
            .map(str::to_owned)
            .or_else(|| self.runtime_session_owner_primary_session_id_for_owner(source_owner));
        let protocol_owner = protocol_session_id
            .as_deref()
            .map(CommandOwnerScope::for_session)
            .unwrap_or_else(|| source_owner.clone());
        let attachment =
            self.target_page_protocol_attachment_identity_for_owner(&protocol_owner)?;
        if attachment.page_owner() != source.page_owner()
            || self
                .target_renderer_runtime_inspector_session_id_for_owner(&protocol_owner)
                .as_deref()
                != renderer_inspector_session_id
        {
            return None;
        }
        Some(attachment)
    }

    /// Checks both the target Page residence and the session that originally
    /// captured an attachment-sensitive output.
    pub(crate) fn target_page_protocol_attachment_identity_is_current(
        &self,
        expected: &crate::conn::TargetPageProtocolAttachmentIdentity,
    ) -> bool {
        if let Some(session_id) = expected.session_id() {
            return self
                .target_page_protocol_attachment_identity_for_session(Some(session_id))
                .as_ref()
                == Some(expected);
        }
        self.target_page_residence_identity_is_current(expected.page_owner())
    }

    /// Binds renderer-produced child-frame activity to the Page attachment
    /// that captured it and to the exact root Document reported by the same
    /// renderer snapshot.
    pub(crate) fn target_root_document_protocol_attachment_identity_for_session(
        &self,
        session_id: Option<&str>,
        root_document: moli_core::RendererDocumentLifecycleIdentity,
    ) -> Option<crate::conn::TargetRootDocumentProtocolAttachmentIdentity> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.target_root_document_protocol_attachment_identity_for_owner(&owner, root_document)
    }

    pub(crate) fn target_root_document_protocol_attachment_identity_for_owner(
        &self,
        owner: &CommandOwnerScope,
        root_document: moli_core::RendererDocumentLifecycleIdentity,
    ) -> Option<crate::conn::TargetRootDocumentProtocolAttachmentIdentity> {
        let binding = crate::conn::TargetRootDocumentProtocolAttachmentIdentity::new(
            self.target_page_protocol_attachment_identity_for_owner(owner)?,
            root_document,
        );
        self.target_root_document_protocol_attachment_identity_is_current(&binding)
            .then_some(binding)
    }

    /// Authorizes deferred child-frame owner actions only while both the
    /// protocol attachment and the root renderer Document remain exact.
    pub(crate) fn target_root_document_protocol_attachment_identity_is_current(
        &self,
        expected: &crate::conn::TargetRootDocumentProtocolAttachmentIdentity,
    ) -> bool {
        if !self.target_page_protocol_attachment_identity_is_current(expected.attachment()) {
            return false;
        }
        // An implicit attachment may belong to an unattached background Page.
        // Its frozen residence, not the currently selected Page for session=None,
        // determines which renderer Document has authority over this output.
        let residence = expected.attachment().page_owner();
        let route = match residence.target_id() {
            Some(target_id) => CdpSessionRoute::PageTarget {
                browser_context_id: residence.browser_context_id().to_owned(),
                target_id: target_id.to_owned(),
                session_key: moli_page_types::DevToolsSessionKey::Primary,
            },
            None => CdpSessionRoute::BrowserContext {
                browser_context_id: residence.browser_context_id().to_owned(),
            },
        };
        self.runtime_session_owner_slot_for_owner(&CommandOwnerScope::for_route(route))
            .ok()
            .and_then(|slot| slot.page_slot().renderer_document_lifecycle_binding())
            .map(crate::conn::CommittedRendererDocumentBinding::renderer_document_identity)
            == Some(expected.root_document())
    }

    pub(crate) fn target_root_document_lifecycle_identity_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<moli_core::RendererDocumentLifecycleIdentity> {
        self.runtime_session_owner_slot_for_owner(owner)
            .ok()?
            .page_slot()
            .renderer_document_lifecycle_binding()
            .map(crate::conn::CommittedRendererDocumentBinding::renderer_document_identity)
    }

    /// Resolves one concrete Page attachment for a target-owned event.
    ///
    /// The primary Page session is preferred, followed by a stable attached
    /// session. The implicit `None` attachment is valid only for the currently
    /// active browser context and target; an unattached background target has
    /// no protocol destination.
    pub(crate) fn target_page_protocol_attachment_identity_for_target(
        &self,
        browser_context_id: &str,
        target_id: &str,
    ) -> Option<crate::conn::TargetPageProtocolAttachmentIdentity> {
        let browser_context = self.browser_context_by_id(browser_context_id)?;
        let primary_session_id = if browser_context.is_active_target(target_id) {
            browser_context.active_session_id_owned()
        } else {
            browser_context
                .background_target(target_id)?
                .session_id()
                .map(str::to_owned)
        };
        let session_id = primary_session_id
            .or_else(|| {
                browser_context
                    .attached_session_ids_for_target(target_id)
                    .into_iter()
                    .next()
            })
            .map(Some)
            .or_else(|| {
                (browser_context.is_active_target(target_id)
                    && self
                        .browser_context
                        .as_ref()
                        .is_some_and(|active| active.id == browser_context_id))
                .then_some(None)
            })?;
        let attachment =
            self.target_page_protocol_attachment_identity_for_session(session_id.as_deref())?;
        (attachment.page_owner().browser_context_id() == browser_context_id
            && attachment.page_owner().target_id() == Some(target_id))
        .then_some(attachment)
    }

    pub(crate) fn runtime_context_owner_identity_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<(String, Option<String>)> {
        if let Some(
            CdpSessionRoute::SharedWorkerTarget {
                browser_context_id,
                target_id,
            }
            | CdpSessionRoute::DedicatedWorkerTarget {
                browser_context_id,
                target_id,
            }
            | CdpSessionRoute::ServiceWorkerTarget {
                browser_context_id,
                target_id,
            },
        ) = self.session_route(session_id)
        {
            return Some((browser_context_id, Some(target_id)));
        }
        self.target_owner_identity_for_session(session_id)
    }

    pub(crate) fn target_devtools_attached_session_id_for_session(
        &self,
        session_id: Option<&str>,
    ) -> Option<Option<String>> {
        let owner = self.target_session_owner(session_id)?;
        Some(owner.session_key.wire_session_id().map(str::to_owned))
    }

    pub(crate) fn runtime_session_owner_slot_mut(
        &mut self,
        session_id: Option<&str>,
    ) -> Result<&mut TargetRuntimeSlot, String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.runtime_session_owner_slot_mut_for_owner(&owner)
    }

    pub(crate) fn runtime_session_owner_slot_mut_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
    ) -> Result<&mut TargetRuntimeSlot, String> {
        let renderer_inspector_session_id =
            self.target_renderer_runtime_inspector_session_id_for_owner(owner);
        let slot = self
            .target_session_owner_mut_for_owner(owner)
            .map(TargetSessionOwnerMut::into_runtime_slot_mut)
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        if let Some(page) = slot.loaded_page_mut() {
            page.set_renderer_devtools_command_session_id(renderer_inspector_session_id);
        }
        Ok(slot)
    }

    pub(crate) fn runtime_session_owner_slot(
        &self,
        session_id: Option<&str>,
    ) -> Result<&TargetRuntimeSlot, String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.runtime_session_owner_slot_for_owner(&owner)
    }

    pub(crate) fn runtime_session_owner_slot_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Result<&TargetRuntimeSlot, String> {
        self.target_session_owner_ref_for_owner(owner)
            .map(|owner| owner.runtime_slot())
            .ok_or_else(|| "NoDocumentLoaded".to_owned())
    }

    pub(crate) fn runtime_session_owner_primary_session_id(
        &self,
        session_id: Option<&str>,
    ) -> Option<String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.runtime_session_owner_primary_session_id_for_owner(&owner)
    }

    pub(crate) fn runtime_session_owner_primary_session_id_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<String> {
        self.target_session_owner_ref_for_owner(owner)?
            .primary_session_id()
    }

    pub(crate) fn page_event_session_ids_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Vec<Option<String>> {
        let Some((browser_context_id, target_id)) = self.target_owner_identity_for_owner(owner)
        else {
            return vec![owner.session_id().map(str::to_owned)];
        };
        let Some(browser_context) = self.browser_context_by_id(&browser_context_id) else {
            return vec![owner.session_id().map(str::to_owned)];
        };
        let Some(target_id) = target_id else {
            return vec![owner.session_id().map(str::to_owned)];
        };

        let mut session_ids = Vec::new();
        let primary_session_id = if browser_context.active_target_id() == Some(target_id.as_str()) {
            browser_context.active_session_id_owned()
        } else {
            browser_context
                .background_target(&target_id)
                .and_then(|target| target.session_id().map(str::to_owned))
        };
        let primary_event_session_id =
            primary_session_id.or_else(|| owner.session_id().map(str::to_owned));
        session_ids.push(primary_event_session_id.clone());
        for attached_session_id in browser_context.attached_session_ids_for_target(&target_id) {
            if primary_event_session_id.as_deref() != Some(attached_session_id.as_str()) {
                session_ids.push(Some(attached_session_id));
            }
        }
        session_ids
    }

    pub(crate) fn subscribed_page_event_session_ids_for_session_owner(
        &self,
        session_id: Option<&str>,
    ) -> Vec<Option<String>> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.subscribed_page_event_session_ids_for_owner(&owner)
    }

    pub(crate) fn subscribed_page_event_session_ids_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Vec<Option<String>> {
        self.page_event_session_ids_for_owner(owner)
            .into_iter()
            .filter(|event_session_id| {
                let event_owner = event_session_id
                    .as_deref()
                    .map(CommandOwnerScope::for_session)
                    .unwrap_or_else(|| owner.clone());
                self.target_page_session_state_for_owner(&event_owner)
                    .is_some_and(|state| state.page_domain_enabled)
            })
            .collect()
    }

    /// Captures every exact Page attachment that should observe one Page
    /// event produced for `session_id`'s owner.
    ///
    /// The returned identities freeze both the capture-time session and the
    /// Page-slot residence. A deferred output may later authorize these
    /// identities, but must never call `page_event_session_ids_for_session_owner`
    /// again: doing so could route an old Page's historical event through a
    /// replacement Page or a newly active implicit attachment.
    pub(crate) fn page_event_protocol_attachments_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<Vec<crate::conn::TargetPageProtocolAttachmentIdentity>> {
        let source = self.target_page_protocol_attachment_identity_for_owner(owner)?;
        let attachments = self
            .subscribed_page_event_session_ids_for_owner(owner)
            .into_iter()
            .map(|event_session_id| {
                let event_owner = event_session_id
                    .as_deref()
                    .map(CommandOwnerScope::for_session)
                    .unwrap_or_else(|| owner.clone());
                self.target_page_protocol_attachment_identity_for_owner(&event_owner)
            })
            .collect::<Option<Vec<_>>>()?;
        (!attachments.is_empty()
            && attachments
                .iter()
                .all(|attachment| attachment.page_owner() == source.page_owner()))
        .then_some(attachments)
    }

    /// Captures every exact attachment that had enabled the CDP `Runtime`
    /// domain when one target-owned Runtime fact was ingested.
    ///
    /// The renderer publishes asynchronous exceptions once per target, not
    /// once per Inspector session. Freeze the audience at ingress so a later
    /// detach, target replacement, or `Runtime.enable` cannot retarget that
    /// historical fact.
    pub(crate) fn runtime_event_protocol_attachments_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<Vec<crate::conn::TargetPageProtocolAttachmentIdentity>> {
        let source = self.target_page_protocol_attachment_identity_for_owner(owner)?;
        let attachments = self
            .page_event_session_ids_for_owner(owner)
            .into_iter()
            .filter(|event_session_id| {
                let event_owner = event_session_id
                    .as_deref()
                    .map(CommandOwnerScope::for_session)
                    .unwrap_or_else(|| owner.clone());
                self.target_runtime_session_state_for_owner(&event_owner)
                    .is_some_and(|state| state.runtime_frontend_enabled)
            })
            .map(|event_session_id| {
                let event_owner = event_session_id
                    .as_deref()
                    .map(CommandOwnerScope::for_session)
                    .unwrap_or_else(|| owner.clone());
                self.target_page_protocol_attachment_identity_for_owner(&event_owner)
            })
            .collect::<Option<Vec<_>>>()?;
        attachments
            .iter()
            .all(|attachment| attachment.page_owner() == source.page_owner())
            .then_some(attachments)
    }

    pub(crate) fn runtime_session_owner_target_url(
        &self,
        session_id: Option<&str>,
    ) -> Option<String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.runtime_session_owner_target_url_for_owner(&owner)
    }

    pub(crate) fn runtime_session_owner_target_url_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<String> {
        Some(self.target_session_owner_ref_for_owner(owner)?.target_url())
    }

    pub(crate) fn runtime_session_owner_record_initial_empty_document_url_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<String> {
        self.target_session_owner_ref_for_owner(owner)?
            .initial_empty_document_url_if_current()
    }

    pub(crate) fn runtime_session_owner_initial_empty_document_storage_key(
        &self,
        session_id: Option<&str>,
    ) -> Option<moli_storage_key::MoliStorageKey> {
        self.target_session_owner_ref(session_id)?
            .initial_empty_document_storage_key_if_current()
    }

    pub(crate) fn runtime_session_owner_initial_empty_document_storage_key_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<moli_storage_key::MoliStorageKey> {
        self.target_session_owner_ref_for_owner(owner)?
            .initial_empty_document_storage_key_if_current()
    }

    pub(crate) fn runtime_session_owner_record_is_on_initial_empty_document_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<bool> {
        self.target_session_owner_ref_for_owner(owner)?
            .is_on_initial_empty_document()
    }

    pub(crate) fn runtime_session_owner_initial_empty_document_has_pending_cross_document_navigation_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> bool {
        self.target_session_owner_ref_for_owner(owner)
            .is_some_and(|owner| {
                owner.initial_empty_document_has_pending_cross_document_navigation()
            })
    }

    pub(crate) fn target_session_owner_frame_tree_identity(
        &self,
        session_id: Option<&str>,
    ) -> Option<(String, String, String, String)> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.target_session_owner_frame_tree_identity_for_owner(&owner)
    }

    pub(crate) fn target_session_owner_frame_tree_identity_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<(String, String, String, String)> {
        Some(
            self.target_session_owner_ref_for_owner(owner)?
                .frame_tree_identity(),
        )
    }

    pub(crate) fn target_session_owner_frame_tree_loader_id_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<String> {
        self.target_session_owner_ref_for_owner(owner)?
            .frame_tree_loader_id()
    }

    pub(crate) fn target_session_owner_emulated_device_metrics_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<crate::conn::EmulatedDeviceMetrics> {
        self.target_session_owner_ref_for_owner(owner)?
            .emulated_device_metrics()
    }

    pub(crate) fn target_session_owner_navigation_history_snapshot(
        &mut self,
        session_id: Option<&str>,
    ) -> Option<(usize, Vec<PageNavigationHistoryEntry>)> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.target_session_owner_navigation_history_snapshot_for_owner(&owner)
    }

    pub(crate) fn target_session_owner_navigation_history_snapshot_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
    ) -> Option<(usize, Vec<PageNavigationHistoryEntry>)> {
        self.target_session_owner_mut_for_owner(owner)?
            .navigation_history_snapshot()
    }

    pub(crate) fn apply_renderer_document_title_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        change: &moli_core::RendererDocumentTitleChanged,
    ) -> Option<bool> {
        self.target_root_document_protocol_attachment_identity_for_owner(
            owner,
            change.source_document,
        )?;
        self.target_session_owner_mut_for_owner(owner)?
            .apply_renderer_document_title(change.title.clone())
    }

    pub(crate) fn target_session_owner_navigation_history_entry_url(
        &mut self,
        session_id: Option<&str>,
        entry_id: i32,
    ) -> Option<String> {
        self.target_session_owner_mut(session_id)?
            .navigation_history_entry_url(entry_id)
    }

    pub(crate) fn can_reset_navigation_history_for_session_owner(
        &mut self,
        session_id: Option<&str>,
    ) -> Option<bool> {
        self.target_session_owner_mut(session_id)?
            .can_reset_navigation_history()
    }

    pub(crate) fn mark_next_navigation_history_replace_current_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
    ) -> Option<()> {
        self.target_session_owner_mut_for_owner(owner)?
            .mark_next_navigation_history_replace_current()
    }

    pub(crate) fn mark_next_auxiliary_navigation_history_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        kind: moli_core::page::RendererAuxiliaryNavigationKind,
    ) -> Option<()> {
        let mut target = self.target_session_owner_mut_for_owner(owner)?;
        let state = &mut target.target_mut().owner_state;
        if kind == moli_core::page::RendererAuxiliaryNavigationKind::Assign
            && (state
                .initial_empty_document_state()
                .is_some_and(|document| document.is_on_initial_empty_document())
                || state
                    .navigation_history_state
                    .has_initial_auxiliary_document_entry())
        {
            state
                .navigation_history_state
                .mark_replace_initial_empty_document("link");
        } else {
            state
                .navigation_history_state
                .mark_auxiliary_navigation(kind);
        }
        Some(())
    }

    pub(crate) fn mark_next_browser_navigation_from_initial_document_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
    ) {
        let Some(mut target) = self.target_session_owner_mut_for_owner(owner) else {
            return;
        };
        let state = &mut target.target_mut().owner_state;
        if state
            .navigation_history_state
            .has_initial_auxiliary_document_entry()
        {
            // Fragment and History API changes leave the initial Document in
            // place. Its placeholder must still be replaced by the first real
            // navigation, including one initiated through DevTools.
            state
                .navigation_history_state
                .mark_replace_initial_empty_document("typed");
        }
    }

    pub(crate) fn mark_next_navigation_history_traverse_to_entry_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        entry_id: i32,
    ) -> Option<()> {
        self.target_session_owner_mut_for_owner(owner)?
            .mark_next_navigation_history_traverse_to_entry(entry_id)
    }

    pub(crate) fn record_session_history_update_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        update: &moli_page_types::SessionHistoryUpdate,
    ) {
        let Ok(url) = Url::parse(&update.root_url) else {
            return;
        };
        let Some(mut target_owner) = self.target_session_owner_mut_for_owner(owner) else {
            return;
        };
        target_owner.record_session_history_update(&url, update.update);
        target_owner
            .target_mut()
            .owner_state
            .navigation_history_state
            .synchronize_root_entry_url(&update.root_entry_steps, &update.root_url);
        let (index, entries) = target_owner
            .target_mut()
            .owner_state
            .navigation_history_state
            .snapshot();
        if (index, entries.len()) != (update.position.index(), update.position.length()) {
            tracing::error!(
                browser_index = index,
                browser_length = entries.len(),
                renderer_index = update.position.index(),
                renderer_length = update.position.length(),
                "browser and renderer joint history positions diverged"
            );
        }
        debug_assert_eq!(
            (index, entries.len()),
            (update.position.index(), update.position.length()),
            "browser and renderer joint history positions must agree"
        );
    }

    pub(super) fn target_session_owner_mut(
        &mut self,
        session_id: Option<&str>,
    ) -> Option<TargetSessionOwnerMut<'_>> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.target_session_owner_mut_for_owner(&owner)
    }

    pub(super) fn target_session_owner_mut_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
    ) -> Option<TargetSessionOwnerMut<'_>> {
        let resolved = self.target_session_owner_for_owner(owner)?;
        self.browser_context_by_id_mut(&resolved.browser_context_id)
            .map(|browser_context| TargetSessionOwnerMut {
                browser_context,
                target_id: resolved.target_id,
                command_session_id: owner.session_id().map(str::to_owned),
                session_key: resolved.session_key,
            })
    }

    pub(super) fn target_session_owner_ref(
        &self,
        session_id: Option<&str>,
    ) -> Option<TargetSessionOwnerRef<'_>> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.target_session_owner_ref_for_owner(&owner)
    }

    pub(super) fn target_session_owner_ref_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<TargetSessionOwnerRef<'_>> {
        let resolved = self.target_session_owner_for_owner(owner)?;
        self.browser_context_by_id(&resolved.browser_context_id)
            .map(|browser_context| TargetSessionOwnerRef {
                browser_context,
                target_id: resolved.target_id,
                session_key: resolved.session_key,
            })
    }

    pub(super) fn with_target_session_owner_mut<R>(
        &mut self,
        session_id: Option<&str>,
        f: impl FnOnce(TargetSessionOwnerMut<'_>) -> R,
    ) -> Option<R> {
        self.target_session_owner_mut(session_id).map(f)
    }

    pub(super) fn with_target_session_owner_mut_for_owner<R>(
        &mut self,
        owner: &CommandOwnerScope,
        f: impl FnOnce(TargetSessionOwnerMut<'_>) -> R,
    ) -> Option<R> {
        self.target_session_owner_mut_for_owner(owner).map(f)
    }
}

