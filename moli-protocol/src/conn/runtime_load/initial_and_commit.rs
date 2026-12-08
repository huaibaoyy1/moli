impl CdpConnection {
    pub(crate) async fn commit_existing_page_navigation_document(
        &mut self,
        owner: &CommandOwnerScope,
        expected: &StablePageNavigationCommitTarget,
        navigation: ResponseCommitReady,
        permit: PreparedDocumentPageCommitPermit,
    ) -> Result<LoadedNavigation<StablePageNavigationCommitTarget>, RendererPageReplacementError>
    {
        if self
            .target_page_residence_identity_for_owner(owner)
            .as_ref()
            != Some(&expected.target_page)
            || self.renderer_page_residence_identity_for_owner(owner)
                != Some(expected.renderer_page)
        {
            return Err(RendererPageReplacementError::document_preserved(
                anyhow::anyhow!("navigation's Page residence was replaced"),
            ));
        }
        let slot = self
            .runtime_session_owner_slot_mut_for_owner(owner)
            .map_err(|error| {
                RendererPageReplacementError::document_preserved(anyhow::anyhow!(error))
            })?;
        let page = slot.loaded_page_mut().ok_or_else(|| {
            RendererPageReplacementError::document_preserved(anyhow::anyhow!(
                "navigation's Page was removed"
            ))
        })?;
        navigation.commit_page_replacement(permit, page).await
    }

    fn claim_background_navigation(
        &mut self,
        token: &DocumentNavigationToken,
        navigation: &NavigationDispatchState,
        additional_cancellation: Option<FetchCancelHandle>,
    ) -> Result<BackgroundNavigationClaim, BackgroundNavigationClaimError> {
        if token.target_id != navigation.frame_id || token.loader_id != navigation.loader_id {
            return Err(BackgroundNavigationClaimError::Stale);
        }
        let (browser_context_id, _) = self
            .target_owner_identity_for_owner(&navigation.owner)
            .filter(|(_, target_id)| target_id.as_deref() == Some(token.target_id.as_str()))
            .ok_or(BackgroundNavigationClaimError::Stale)?;
        let target_page = self.target_page_residence_identity_for_owner(&navigation.owner);
        let slot = &mut self
            .browser_context_by_id_mut(&browser_context_id)
            .and_then(|context| context.page_target_mut(&token.target_id))
            .ok_or(BackgroundNavigationClaimError::Stale)?
            .runtime_slot;
        // This is the only pending-request lookup. Capture replacement authority
        // from its returned cancellation handle, never from an ambient request.
        let cancellation =
            slot.claim_background_navigation_completion(token, additional_cancellation)?;
        let document_replacement =
            slot.loaded_page()
                .zip(target_page)
                .map(|(page, target_page)| CapturedPageReplacement {
                    target: document_replacement_for_navigation(
                        page.document_replacement_target(cancellation.clone()),
                        navigation.request_load_policy,
                        navigation.initial_document_environment.clone(),
                    ),
                    identity: StablePageNavigationCommitTarget {
                        target_page,
                        renderer_page: RendererPageResidenceIdentity::from_page(page),
                    },
                });
        let mut load_inputs = self.navigation_request_load_inputs(navigation);
        load_inputs.document_replacement = document_replacement;
        Ok(BackgroundNavigationClaim {
            load_inputs,
            cancellation,
        })
    }

    fn navigation_load_inputs_for_navigation(
        &self,
        token: Option<&DocumentNavigationToken>,
        navigation: &NavigationDispatchState,
    ) -> anyhow::Result<TargetNavigationLoadInputs> {
        let token = token
            .filter(|token| {
                token.target_id == navigation.frame_id
                    && token.loader_id == navigation.loader_id
                    && self.accepts_pending_document_navigation_for_owner(&navigation.owner, token)
            })
            .ok_or(moli_fetch::FetchCancelled)?;
        let mut inputs = self.navigation_request_load_inputs(navigation);
        inputs.document_replacement = self
            .runtime_session_owner_slot_for_owner(&navigation.owner)
            .ok()
            .and_then(|slot| {
                let page_slot = slot.page_slot();
                let cancellation = page_slot.document_navigation_cancellation_handle(token)?;
                let page = page_slot.loaded_page()?;
                Some(CapturedPageReplacement {
                    target: document_replacement_for_navigation(
                        page.document_replacement_target(cancellation),
                        navigation.request_load_policy,
                        navigation.initial_document_environment.clone(),
                    ),
                    identity: StablePageNavigationCommitTarget {
                        target_page: self
                            .target_page_residence_identity_for_owner(&navigation.owner)?,
                        renderer_page: RendererPageResidenceIdentity::from_page(page),
                    },
                })
            });
        Ok(inputs)
    }

    fn navigation_request_load_inputs(
        &self,
        navigation: &NavigationDispatchState,
    ) -> TargetNavigationLoadInputs {
        let group = self.navigation_browsing_context_group_for_owner(
            &navigation.owner,
            navigation.request_load_policy == NavigationRequestLoadPolicy::BrowserInitiated,
        );
        let mut inputs = apply_navigation_request_load_policy(
            self.navigation_load_inputs_for_owner(&navigation.owner),
            navigation.request_load_policy,
        )
        .with_main_document_commit_seed(
            RendererMainDocumentCommitSeed::from_navigation(navigation)
                .with_browsing_context_group(group),
        );
        inputs.auxiliary_document_response = navigation.auxiliary_document_response.clone();
        if let Some(initiator) = navigation.navigation_initiator.as_ref() {
            inputs.navigation_initiator_url = Some(initiator.url().clone());
            inputs.navigation_request_metadata = Some(initiator.request_metadata());
            inputs.navigation_request_origin = Some(initiator.origin());
        }
        inputs.redirect_headers = navigation.redirect_headers.clone();
        inputs.redirect_chain = navigation.redirect_chain.clone();
        inputs
    }

    pub(crate) fn prepared_document_commit_configuration_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        final_url: &Url,
    ) -> anyhow::Result<PreparedDocumentPageCommitConfiguration> {
        let idle_override = self.idle_override_for_navigation(owner, final_url);
        let selected_backend = self.resolve_canvas_backend_for_owner(owner)?;
        let mut load_inputs = self.navigation_load_inputs_for_owner(owner);
        load_inputs.canvas_backend = Some(selected_backend);
        let document_settings = load_inputs.document_settings_snapshot(idle_override);
        // The renderer runtime is shared by the BrowserContext, but each Page
        // target owns its NavigationEngine and may have a different transport
        // identity. Resolve through that target's engine at the commit
        // boundary instead of copying whichever runtime another target most
        // recently registered on the shared renderer context.
        let browser_resource_runtime = self
            .ensure_resource_request_client_for_navigation_load_inputs(&load_inputs)?
            .browser_resource_runtime();
        let navigator_identity = load_inputs
            .navigator_identity_override
            .clone()
            .or_else(|| self.global_browser_identity_override.clone())
            .unwrap_or_else(|| self.base_browser_identity.clone());
        Ok(PreparedDocumentPageCommitConfiguration {
            web_mcp_invocation: None,
            document_start_scripts: load_inputs.document_start_scripts,
            runtime_bindings: load_inputs.runtime_bindings,
            runtime_inspector_session_restore_snapshots: load_inputs
                .runtime_inspector_session_restore_snapshots,
            // `Page.createIsolatedWorld` is Document-scoped. Only renderer
            // inspector restore snapshots recreate persistent utility worlds;
            // bare worlds must not cross a navigation.
            runtime_isolated_worlds: Vec::new(),
            permission_overrides: load_inputs.permission_overrides,
            extra_http_headers: load_inputs.extra_http_headers,
            document_settings,
            browser_resource_runtime,
            navigator_identity,
            network_offline: load_inputs.network_offline,
            bypass_service_worker: load_inputs.bypass_service_worker,
            cache_disabled: load_inputs.cache_disabled,
            blocked_url_patterns: load_inputs.blocked_url_patterns,
            fetch_subresource_interception: load_inputs.fetch_subresource_interception,
        })
    }

    fn idle_override_for_navigation(
        &mut self,
        owner: &CommandOwnerScope,
        final_url: &Url,
    ) -> Option<moli_core::page::EmulatedIdleOverride> {
        // Chromium stores this override on RenderFrameHostImpl's IdleManager,
        // not on the DevTools target. Preserve it only while a same-site
        // navigation can retain that frame-host state; a cross-site renderer
        // replacement must start with the actual idle state.
        let page = self
            .runtime_session_owner_slot_for_owner(owner)
            .ok()?
            .loaded_page()?;
        moli_site::same_site_urls(page.final_url(), final_url, true)
            .then(|| page.idle_override())
            .flatten()
    }

    pub(crate) fn start_initial_document_page_ensure_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
    ) -> Result<Option<PendingInitialDocumentPageBuild>, String> {
        let runtime_slot = match self.runtime_session_owner_slot_for_owner(owner) {
            Ok(slot) => slot,
            Err(_) => return Ok(None),
        };
        if runtime_slot.has_loaded_page() {
            return Ok(None);
        }
        if !self.runtime_session_owner_target_is_initial_about_blank_for_owner(owner) {
            return Ok(None);
        }
        // Session attachment is a target operation, not a Document command.
        // Chromium's Target.attachToTarget binds to the existing
        // DevToolsAgentHost even while its frame is navigating. If the target
        // already has a replacement navigation, that navigation owns the next
        // Page installation; starting an initial about:blank build would race
        // it, while rejecting the ensure would incorrectly reject attachment.
        // Treat this as an already-satisfied ensure and let the exact
        // target-owned navigation install the replacement Document.
        if self.has_pending_document_navigation_for_owner(owner) {
            return Ok(None);
        }

        self.start_initial_empty_document_page_build_for_owner(owner)
    }

    pub(crate) fn runtime_session_owner_target_is_initial_about_blank(
        &self,
        session_id: Option<&str>,
    ) -> bool {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.runtime_session_owner_target_is_initial_about_blank_for_owner(&owner)
    }

    fn runtime_session_owner_target_is_initial_about_blank_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> bool {
        if let Some(is_on_initial_empty_document) =
            self.runtime_session_owner_record_is_on_initial_empty_document_for_owner(owner)
        {
            return is_on_initial_empty_document;
        }
        self.runtime_session_owner_target_url_for_owner(owner)
            .as_deref()
            .and_then(|raw_url| Url::parse(raw_url).ok())
            .as_ref()
            .is_some_and(moli_url::is_about_blank)
    }

    /// Returns whether the materialized initial `about:blank` still needs to
    /// be replaced by the target URL.
    ///
    /// This is a structural lifecycle query.  It deliberately does not look
    /// at `waitForDebuggerOnStart`: the explicit debugger-resume path uses it
    /// after the paused session has been released.
    pub(crate) fn runtime_session_owner_needs_initial_document_navigation_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> bool {
        if !self.runtime_session_owner_initial_empty_document_has_replacement_url_for_owner(owner) {
            return false;
        }
        if self
            .runtime_session_owner_initial_empty_document_has_pending_cross_document_navigation_for_owner(owner)
        {
            return false;
        }
        true
    }

    /// Returns whether an ordinary Page/Target command may opportunistically
    /// start the initial target-URL navigation.
    ///
    /// A target created with `waitForDebuggerOnStart` must remain on its
    /// initial document until `Runtime.runIfWaitingForDebugger` has published
    /// its terminal response.  Keeping that admission rule here prevents
    /// commands such as `Page.enable` and `Page.createIsolatedWorld` from
    /// racing each other into replacing the paused renderer attachment.
    pub(crate) fn runtime_session_owner_can_start_initial_document_navigation(
        &self,
        session_id: Option<&str>,
    ) -> bool {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.runtime_session_owner_can_start_initial_document_navigation_for_owner(&owner)
    }

    pub(crate) fn runtime_session_owner_can_start_initial_document_navigation_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> bool {
        !self.owner_target_has_waiting_for_debugger_session(owner)
            && self.runtime_session_owner_needs_initial_document_navigation_for_owner(owner)
    }

    pub(crate) fn runtime_session_owner_initial_empty_document_has_replacement_url(
        &self,
        session_id: Option<&str>,
    ) -> bool {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.runtime_session_owner_initial_empty_document_has_replacement_url_for_owner(&owner)
    }

    pub(crate) fn runtime_session_owner_initial_empty_document_has_replacement_url_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> bool {
        if !self.runtime_session_owner_target_is_initial_about_blank_for_owner(owner) {
            return false;
        }
        let Some(target_url) = self.runtime_session_owner_target_url_for_owner(owner) else {
            return false;
        };
        let Some(initial_url) =
            self.runtime_session_owner_record_initial_empty_document_url_for_owner(owner)
        else {
            return false;
        };
        target_url != initial_url
    }

    fn start_initial_empty_document_page_build_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
    ) -> Result<Option<PendingInitialDocumentPageBuild>, String> {
        let runtime_slot = match self.runtime_session_owner_slot_for_owner(owner) {
            Ok(slot) => slot,
            Err(_) => return Ok(None),
        };
        if runtime_slot.has_loaded_page() {
            return Ok(None);
        }
        if runtime_slot.has_initial_document_page_build_in_progress() {
            let waiter = runtime_slot
                .initial_document_page_build_waiter()
                .ok_or_else(|| "InitialDocumentPageBuildInProgressWithoutWaiter".to_owned())?;
            return Ok(Some(PendingInitialDocumentPageBuild {
                kind: PendingInitialDocumentPageBuildKind::Join { waiter },
            }));
        }

        let page_owner = self
            .initial_document_page_owner_for_owner(owner)
            .ok_or_else(|| "TargetNotLoaded".to_owned())?;
        let selected_backend = self.resolve_canvas_backend_for_owner(owner).map_err(|error| error.to_string())?;
        let mut load_inputs = self.navigation_load_inputs_for_owner(owner);
        load_inputs.canvas_backend = Some(selected_backend);
        let requested_url = self
            .runtime_session_owner_initial_empty_document_url_for_owner(owner)
            .unwrap_or_else(|| Url::parse("about:blank").expect("about:blank should be valid"));
        let (fetch_subresource_interception_enabled, fetch_subresource_interception_resource_type) =
            load_inputs.fetch_subresource_interception;
        let mut engine = self.navigation_engine_handle_for_load_inputs(&load_inputs);
        let page_storage = load_inputs.page_storage_handles();
        let top_level_storage_key =
            self.runtime_session_owner_initial_empty_document_storage_key_for_owner(owner);
        self.runtime_session_owner_slot_mut_for_owner(owner)?
            .start_initial_document_page_build();
        let pending_auxiliary_page = self
            .runtime_session_owner_slot_mut_for_owner(owner)?
            .take_auxiliary_page();
        let page_reservation = pending_auxiliary_page
            .as_ref()
            .map(|page| page.page_reservation())
            .unwrap_or_else(|| engine.reserve_page_for_creation());
        let renderer_page = RendererPageResidenceIdentity::from_parts(
            page_reservation.local_host_id(),
            page_reservation.page_id(),
        );
        if !self
            .runtime_session_owner_slot_mut_for_owner(owner)?
            .bind_initial_document_page_build_renderer_page(renderer_page)
        {
            let message =
                "initial document Page reservation no longer matches its target build".to_owned();
            let _ = self
                .runtime_session_owner_slot_mut_for_owner(owner)
                .map(|slot| {
                    slot.fail_initial_document_page_build(message.clone());
                    slot.mark_loaded_page_absent(
                        TargetPageAbsenceReason::InitialDocumentPageBuildPending,
                    );
                });
            return Err(message);
        }
        // The renderer command below can open the Page output stream and
        // publish bootstrap observations before this protocol turn regains
        // control. Bind the reserved Page to its target before enqueueing that
        // command; binding after `start_*` would leave a real cross-thread race
        // where the concrete FIFO receives its first publication ownerless.
        let renderer_page_owner = self
            .pending_target_page_residence_identity_for_owner(owner)
            .ok_or_else(|| "initial document Page reservation lost its target owner".to_owned())?;
        self.bind_renderer_page_output_owner(renderer_page, renderer_page_owner);
        let pending = engine
            .start_build_html_page_from_response_with_storage_and_inspector_session_restores(
                page_reservation,
                page_storage.into_navigation_storage(),
                requested_url.clone(),
                requested_url,
                load_inputs.navigation_initiator_url.clone(),
                false,
                0,
                200,
                vec![("content-type".into(), "text/html".into())],
                ABOUT_BLANK_DOCUMENT_HTML.into(),
                load_inputs.document_start_scripts.clone(),
                load_inputs.runtime_bindings.clone(),
                load_inputs
                    .runtime_inspector_session_restore_snapshots
                    .clone(),
                load_inputs.extra_http_headers.clone(),
                load_inputs.network_offline,
                load_inputs.blocked_url_patterns.clone(),
                fetch_subresource_interception_enabled,
                fetch_subresource_interception_resource_type,
                load_inputs.root_frame_id.clone(),
                top_level_storage_key,
                None,
                load_inputs.document_settings_snapshot(None),
            )
            .map_err(|error| {
                let message = format!("failed to start initial document page build: {error}");
                let _ = self
                    .runtime_session_owner_slot_mut_for_owner(owner)
                    .map(|slot| {
                        slot.fail_initial_document_page_build(message.clone());
                        slot.mark_loaded_page_absent(
                            TargetPageAbsenceReason::InitialDocumentPageBuildPending,
                        );
                    });
                message
            })?;
        Ok(Some(PendingInitialDocumentPageBuild {
            kind: PendingInitialDocumentPageBuildKind::Build {
                owner: page_owner,
                load_inputs: Box::new(load_inputs),
                override_mode: NavigationLoadInputOverrideMode::FreshlyBuiltPage,
                pending,
                // The owner may yield before it takes the staged Page. Keep
                // the cancellation lease until adoption actually finishes.
                auxiliary_page: pending_auxiliary_page,
            },
        }))
    }

    pub(crate) fn reset_failed_initial_document_page_build_for_owner(
        &mut self,
        failed: FailedInitialDocumentPageBuild,
    ) -> String {
        let message = failed.message().to_owned();
        if let Some(owner) = failed.build_owner()
            && let Some(browser_context) = self.browser_context_by_id_mut(&owner.browser_context_id)
        {
            if browser_context.active_target_id() == Some(owner.target_id.as_str()) {
                if browser_context
                    .active_page_target()
                    .runtime_slot
                    .has_initial_document_page_build_in_progress()
                {
                    browser_context
                        .active_page_target_mut()
                        .runtime_slot
                        .fail_initial_document_page_build(message.clone());
                    browser_context
                        .active_page_target_mut()
                        .runtime_slot
                        .mark_loaded_page_absent(
                            TargetPageAbsenceReason::InitialDocumentPageBuildPending,
                        );
                }
            } else if let Some(target) = browser_context.background_target_mut(&owner.target_id)
                && target
                    .runtime_slot
                    .has_initial_document_page_build_in_progress()
            {
                target
                    .runtime_slot
                    .fail_initial_document_page_build(message.clone());
                target.runtime_slot.mark_loaded_page_absent(
                    TargetPageAbsenceReason::InitialDocumentPageBuildPending,
                );
            }
        }
        failed.into_message()
    }

    fn runtime_session_owner_initial_empty_document_url_for_owner(
        &self,
        owner: &CommandOwnerScope,
    ) -> Option<Url> {
        if let Some(raw_url) =
            self.runtime_session_owner_record_initial_empty_document_url_for_owner(owner)
        {
            return Url::parse(&raw_url).ok().filter(moli_url::is_about_blank);
        }
        self.runtime_session_owner_target_url_for_owner(owner)
            .as_deref()
            .and_then(|raw_url| Url::parse(raw_url).ok())
            .filter(moli_url::is_about_blank)
    }

    fn complete_initial_document_page_build_for_page_owner(
        &mut self,
        owner: &InitialDocumentPageOwner,
    ) {
        if let Some(browser_context) = self.browser_context_by_id_mut(&owner.browser_context_id) {
            if browser_context.active_target_id() == Some(owner.target_id.as_str()) {
                browser_context
                    .active_page_target_mut()
                    .runtime_slot
                    .complete_initial_document_page_build();
            } else if let Some(target) = browser_context.background_target_mut(&owner.target_id) {
                target.runtime_slot.complete_initial_document_page_build();
            }
        }
    }

    fn complete_stale_initial_document_page_build_for_page_owner(
        &mut self,
        owner: &InitialDocumentPageOwner,
    ) {
        self.complete_initial_document_page_build_for_page_owner(owner);
    }

    fn initial_document_page_owner_can_install_current_page(
        &self,
        owner: &InitialDocumentPageOwner,
    ) -> bool {
        self.browser_context_by_id(&owner.browser_context_id)
            .is_some_and(|browser_context| {
                browser_context.can_install_current_initial_empty_document_page(&owner.target_id)
            })
    }

    fn fail_initial_document_page_build_for_owner(
        &mut self,
        owner: &InitialDocumentPageOwner,
        message: String,
    ) {
        if let Some(browser_context) = self.browser_context_by_id_mut(&owner.browser_context_id) {
            if browser_context.active_target_id() == Some(owner.target_id.as_str()) {
                let runtime_slot = &mut browser_context.active_page_target_mut().runtime_slot;
                if runtime_slot.has_initial_document_page_build_in_progress() {
                    runtime_slot.fail_initial_document_page_build(message);
                    runtime_slot.mark_loaded_page_absent(
                        TargetPageAbsenceReason::InitialDocumentPageBuildPending,
                    );
                }
            } else if let Some(target) = browser_context.background_target_mut(&owner.target_id) {
                let runtime_slot = &mut target.runtime_slot;
                if runtime_slot.has_initial_document_page_build_in_progress() {
                    runtime_slot.fail_initial_document_page_build(message);
                    runtime_slot.mark_loaded_page_absent(
                        TargetPageAbsenceReason::InitialDocumentPageBuildPending,
                    );
                }
            }
        }
    }

    pub(crate) async fn complete_initial_document_page_build_for_owner(
        &mut self,
        completed: CompletedInitialDocumentPageBuild,
    ) -> Result<(), String> {
        self.complete_initial_document_page_build_for_owner_with_creation_diagnostics(completed)
            .await
            .map(|_| ())
    }

    pub(crate) async fn complete_initial_document_page_build_for_owner_with_creation_diagnostics(
        &mut self,
        completed: CompletedInitialDocumentPageBuild,
    ) -> Result<LoadedPageCreationDiagnosticsParts, String> {
        let CompletedInitialDocumentPageBuild::Built {
            owner,
            load_inputs,
            override_mode,
            built,
        } = completed
        else {
            return Ok(LoadedPageCreationDiagnosticsParts::default());
        };
        let load_inputs = *load_inputs;
        let built = *built;
        let diagnostics = loaded_page_creation_diagnostics_parts(built.page_creation_diagnostics);
        let page_creation_artifacts = built.page_creation_artifacts;
        let mut page = built.page;
        if !self.initial_document_page_owner_can_install_current_page(&owner) {
            let _ = page.close_async().await;
            self.complete_stale_initial_document_page_build_for_page_owner(&owner);
            return Ok(LoadedPageCreationDiagnosticsParts::default());
        }
        apply_navigation_load_input_overrides_async(&mut page, &load_inputs, override_mode)
            .await
            .map_err(|error| format!("{error:#}"))
            .inspect_err(|message| {
                self.fail_initial_document_page_build_for_owner(&owner, message.clone());
            })?;
        let install_result = self
            .install_initial_loaded_page_for_page_owner_async(&owner, page, page_creation_artifacts)
            .await
            .inspect_err(|message| {
                self.fail_initial_document_page_build_for_owner(&owner, message.clone());
            })?;
        if install_result == InitialDocumentPageInstallResult::Stale {
            self.complete_stale_initial_document_page_build_for_page_owner(&owner);
            return Ok(LoadedPageCreationDiagnosticsParts::default());
        }
        self.complete_initial_document_page_build_for_page_owner(&owner);
        Ok(diagnostics)
    }

    pub async fn load_navigation_via_runtime_async(
        &mut self,
        raw_url: &str,
    ) -> anyhow::Result<LoadedNavigation> {
        let owner = CommandOwnerScope::capture(self, None);
        let load_inputs = self.navigation_load_inputs_for_owner(&owner);
        self.load_navigation_via_runtime_with_load_inputs_async(&owner, raw_url, load_inputs)
            .await
    }

    /// Builds a complete navigation fixture through the exact target/session
    /// policy path used by a real `Page.navigate` command.
    ///
    /// Protocol tests use this instead of constructing a `Page` off-owner and
    /// inserting it later. The latter cannot model renderer output ownership:
    /// the Page stream is opened while the page is built and must already be
    /// bound to its target before any concrete publication is consumed.
    #[cfg(test)]
    pub(crate) async fn load_navigation_via_runtime_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        raw_url: &str,
    ) -> anyhow::Result<LoadedNavigation> {
        let owner = CommandOwnerScope::capture(self, session_id);
        let load_inputs = self.navigation_fixture_load_inputs_for_session_owner(session_id)?;
        self.load_navigation_via_runtime_with_load_inputs_async(&owner, raw_url, load_inputs)
            .await
    }

    async fn load_navigation_via_runtime_with_load_inputs_async(
        &mut self,
        owner: &CommandOwnerScope,
        raw_url: &str,
        load_inputs: TargetNavigationLoadInputs,
    ) -> anyhow::Result<LoadedNavigation> {
        let request_headers = load_inputs.extra_http_headers.clone();
        let navigation = Box::pin(
            self.load_navigation_request_via_runtime_with_network_events_and_load_inputs_async(
                owner,
                load_inputs,
                "GET",
                raw_url,
                None,
                request_headers,
                MainDocumentBodyProgressSource::default(),
            ),
        )
        .await?;
        self.commit_navigation_load_outcome_for_owner_async(owner, navigation)
            .await
    }

    async fn commit_navigation_load_outcome_for_owner_async(
        &mut self,
        owner: &CommandOwnerScope,
        navigation: NavigationLoadOutcome,
    ) -> anyhow::Result<LoadedNavigation> {
        match navigation {
            NavigationLoadOutcome::ResponseCommitReady(navigation) => {
                let navigation = *navigation;
                let configuration = self.prepared_document_commit_configuration_for_owner(
                    owner,
                    navigation.final_url(),
                )?;
                navigation
                    .update_commit_configuration(configuration)
                    .await?;
                let permit = navigation.issue_commit_permit();
                navigation.commit(permit).await
            }
            NavigationLoadOutcome::Loaded(navigation) => Ok(*navigation),
            NavigationLoadOutcome::Download(_) => {
                Err(anyhow::anyhow!("navigation resolved to a download"))
            }
            NavigationLoadOutcome::NoContent(_) => {
                Err(anyhow::Error::msg(moli_fetch::NET_ERR_ABORTED_ERROR_TEXT))
            }
            NavigationLoadOutcome::NetworkFailure(error_text) => {
                Err(anyhow::Error::msg(error_text))
            }
        }
    }

    pub async fn load_navigation_request_via_runtime_async(
        &mut self,
        method: &str,
        raw_url: &str,
        body: Option<String>,
        request_headers: moli_fetch::RequestHeaders,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        self.load_navigation_request_via_runtime_with_network_events_async(
            None,
            method,
            raw_url,
            body,
            request_headers,
            MainDocumentBodyProgressSource::default(),
            NavigationRequestLoadPolicy::DocumentInitiated,
        )
        .await
    }

    pub(crate) async fn load_navigation_request_via_runtime_with_network_events_async(
        &mut self,
        session_id: Option<&str>,
        method: &str,
        raw_url: &str,
        body: Option<String>,
        request_headers: moli_fetch::RequestHeaders,
        body_progress_source: MainDocumentBodyProgressSource,
        request_load_policy: NavigationRequestLoadPolicy,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let owner = CommandOwnerScope::capture(self, session_id);
        let load_inputs = apply_navigation_request_load_policy(
            self.navigation_load_inputs_for_owner(&owner),
            request_load_policy,
        );
        self.load_navigation_request_via_runtime_with_network_events_and_load_inputs_async(
            &owner,
            load_inputs,
            method,
            raw_url,
            body.map(String::into_bytes),
            request_headers,
            body_progress_source,
        )
        .await
    }

    pub(crate) async fn load_navigation_request_via_runtime_with_network_events_for_navigation_async(
        &mut self,
        token: Option<&DocumentNavigationToken>,
        navigation: &NavigationDispatchState,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        self.load_navigation_request_via_runtime_with_network_events_and_load_inputs_async(
            &navigation.owner,
            self.navigation_load_inputs_for_navigation(token, navigation)?,
            &navigation.request_method,
            navigation.requested_url.as_str(),
            navigation.clone_request_body_bytes(),
            navigation.request_headers.clone(),
            body_progress_source,
        )
        .await
        .context("failed to load document")
    }

    pub(crate) async fn prepare_navigation_load_error_for_navigation_async(
        &mut self,
        token: Option<&DocumentNavigationToken>,
        navigation: &NavigationDispatchState,
        error: anyhow::Error,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let Some(network_error) = error.downcast_ref::<NavigationNetworkError>() else {
            return Err(error);
        };

        let load_inputs = self.navigation_load_inputs_for_navigation(token, navigation)?;
        let mut engine = self.navigation_engine_handle_for_load_inputs(&load_inputs);
        let page_reservation =
            self.reserve_renderer_page_for_owner(&navigation.owner, &load_inputs, &engine);
        prepare_network_error_page_navigation_with_engine_async(
            &mut engine,
            page_reservation,
            &load_inputs,
            network_error.unreachable_url.clone(),
            network_error.request_method.clone(),
            network_error.request_headers.clone(),
            network_error.kind.error_text().to_owned(),
            RendererReplyBoundary::Stage,
        )
        .await
        .context("failed to prepare network error document")
    }

    #[allow(clippy::too_many_arguments)]
    async fn load_navigation_request_via_runtime_with_network_events_and_load_inputs_async(
        &mut self,
        owner: &CommandOwnerScope,
        load_inputs: TargetNavigationLoadInputs,
        method: &str,
        raw_url: &str,
        body: Option<Vec<u8>>,
        request_headers: moli_fetch::RequestHeaders,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        if load_inputs.browser_context_id.is_none() {
            let page_reservation = self
                .standalone_navigation_engine
                .ensure()
                .reserve_page_for_creation();
            if let Some(navigation) = self
                .load_inline_html_navigation_async(
                    page_reservation.into(),
                    &load_inputs,
                    method,
                    raw_url,
                    request_headers.clone(),
                )
                .await
            {
                return navigation;
            }
            if let Some(navigation) = load_data_url_navigation_with_engine_async(
                self.standalone_navigation_engine.ensure_mut(),
                page_reservation.into(),
                &load_inputs,
                method,
                raw_url,
                request_headers.clone(),
                RendererReplyBoundary::Stage,
            )
            .await
            {
                return navigation;
            }
        } else {
            let mut inline_engine = self.navigation_engine_handle_for_load_inputs(&load_inputs);
            let page_reservation =
                self.reserve_renderer_page_for_owner(owner, &load_inputs, &inline_engine);
            if let Some(navigation) = self
                .load_inline_html_navigation_with_engine_async(
                    &mut inline_engine,
                    page_reservation.clone(),
                    &load_inputs,
                    method,
                    raw_url,
                    request_headers.clone(),
                    RendererReplyBoundary::Stage,
                )
                .await
            {
                return navigation;
            }
            if let Some(navigation) = load_data_url_navigation_with_engine_async(
                &mut inline_engine,
                page_reservation,
                &load_inputs,
                method,
                raw_url,
                request_headers.clone(),
                RendererReplyBoundary::Stage,
            )
            .await
            {
                return navigation;
            }
        }

        validate_navigation_network_request(&load_inputs, method, raw_url, &request_headers)?;
        let requested_url = Url::parse(raw_url)
            .with_context(|| format!("failed to parse request url `{raw_url}`"))?;
        let response = self
            .fetch_navigation_streaming_raw_response_with_load_inputs_async(
                &load_inputs,
                method,
                raw_url,
                body,
                request_headers.clone(),
                None,
            )
            .await?;
        self.build_navigation_from_streaming_raw_response_with_load_inputs_async(
            owner,
            &load_inputs,
            requested_url,
            method.to_owned(),
            request_headers,
            response,
            None,
            Vec::new(),
            body_progress_source,
        )
        .await
    }

    pub(crate) fn navigation_load_job_for_navigation(
        &mut self,
        token: &DocumentNavigationToken,
        navigation: &NavigationDispatchState,
        body_progress_source: MainDocumentBodyProgressSource,
        early_result: Option<BackgroundNavigationEarlyResult>,
    ) -> Option<BackgroundNavigationLoadJob> {
        let cancellation = self.document_navigation_cancellation_handle(token)?;
        let load_inputs = self
            .navigation_load_inputs_for_navigation(Some(token), navigation)
            .ok()?;
        Some(self.navigation_load_job_with_inputs(
            navigation,
            load_inputs,
            cancellation,
            body_progress_source,
            early_result,
        ))
    }

    fn navigation_load_job_with_inputs(
        &mut self,
        navigation: &NavigationDispatchState,
        load_inputs: TargetNavigationLoadInputs,
        cancellation: FetchCancelHandle,
        body_progress_source: MainDocumentBodyProgressSource,
        early_result: Option<BackgroundNavigationEarlyResult>,
    ) -> BackgroundNavigationLoadJob {
        // Ensure the target's resident browser resource runtime exists before
        // cloning its engine handle. The job shares the target Page policy and
        // retains this exact transport/cache owner for the captured navigation.
        let shared_resource_runtime =
            self.shared_resource_runtime_for_navigation_load_inputs(&load_inputs);
        let engine = self.navigation_engine_handle_for_load_inputs(&load_inputs);
        let page_reservation =
            self.reserve_renderer_page_for_owner(&navigation.owner, &load_inputs, &engine);
        BackgroundNavigationLoadJob {
            engine,
            page_reservation,
            cancellation,
            early_result,
            load_inputs,
            method: navigation.request_method.clone(),
            raw_url: navigation.requested_url.as_str().to_owned(),
            body: navigation.clone_request_body_bytes(),
            request_headers: navigation.request_headers.clone(),
            body_progress_source,
            shared_resource_runtime,
        }
    }

    pub(crate) fn background_navigation_load_job_for_navigation(
        &mut self,
        token: &DocumentNavigationToken,
        navigation: &NavigationDispatchState,
        body_progress_source: MainDocumentBodyProgressSource,
        early_result: Option<BackgroundNavigationEarlyResult>,
    ) -> Result<BackgroundNavigationLoadJob, BackgroundNavigationClaimError> {
        let BackgroundNavigationClaim {
            load_inputs,
            cancellation,
        } = self.claim_background_navigation(token, navigation, None)?;
        Ok(self.navigation_load_job_with_inputs(
            navigation,
            load_inputs,
            cancellation,
            body_progress_source,
            early_result,
        ))
    }

    pub(crate) fn background_streaming_response_navigation_load_job_for_navigation(
        &mut self,
        token: &DocumentNavigationToken,
        navigation: &NavigationDispatchState,
        response: StreamingRawResponse,
        network_observation_journal: NetworkObservationJournal,
        response_code: Option<u16>,
        response_headers_override: Vec<(String, Vec<u8>)>,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> Result<BackgroundStreamingResponseNavigationLoadJob, BackgroundNavigationClaimError> {
        // Reject stale or duplicate work before reserving a renderer Page.
        // Dropping the rejected response cancels only its own transport.
        let BackgroundNavigationClaim { load_inputs, .. } = self.claim_background_navigation(
            token,
            navigation,
            Some(response.cancellation_handle()),
        )?;
        let shared_resource_runtime =
            self.shared_resource_runtime_for_navigation_load_inputs(&load_inputs);
        let engine = self.navigation_engine_handle_for_load_inputs(&load_inputs);
        let page_reservation =
            self.reserve_renderer_page_for_owner(&navigation.owner, &load_inputs, &engine);
        Ok(BackgroundStreamingResponseNavigationLoadJob {
            engine,
            page_reservation,
            load_inputs,
            requested_url: navigation.requested_url.clone(),
            request_method: navigation.request_method.clone(),
            request_headers: navigation.request_headers.clone(),
            response,
            network_observation_journal,
            response_code,
            response_headers_override,
            body_progress_source,
            shared_resource_runtime,
        })
    }

    /// Reserves and binds the exact future Page before detached navigation work
    /// can enqueue a renderer prepare command.
    ///
    /// A prepared document may open its concrete output stream while the
    /// navigation future is still running. The protocol target therefore must
    /// own the reservation at job construction time rather than trying to infer
    /// it from `ResponseCommitReady` after the future completes.
    fn reserve_renderer_page_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        load_inputs: &TargetNavigationLoadInputs,
        engine: &NavigationEngine,
    ) -> RendererDocumentPreparationTarget {
        if let Some(replacement) = &load_inputs.document_replacement {
            return replacement.target.clone().into();
        }
        let page_reservation = engine.reserve_page_for_creation();
        self.bind_renderer_page_reservation_for_owner(owner, load_inputs, page_reservation);
        page_reservation.into()
    }

    fn bind_renderer_page_reservation_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        load_inputs: &TargetNavigationLoadInputs,
        page_reservation: RendererPageReservationToken,
    ) {
        if load_inputs.browser_context_id.is_none() {
            return;
        }
        // A browser-context fixture without a concrete target is not yet a
        // Page owner. Its eventual target installation must bind the
        // reservation; recording `target_id: None` here would conflict with
        // that exact owner when the stream-open control is later consumed.
        if let Some((browser_context_id, Some(_target_id))) =
            self.target_owner_identity_for_owner(owner)
        {
            assert_eq!(
                load_inputs.browser_context_id.as_deref(),
                Some(browser_context_id.as_str()),
                "navigation Page reservation must bind inside its captured browser context"
            );
            let renderer_page = RendererPageResidenceIdentity::from_parts(
                page_reservation.local_host_id(),
                page_reservation.page_id(),
            );
            let page_owner = self
                .reserve_target_page_residence_identity_for_owner(owner, renderer_page)
                .expect("navigation Page reservation must retain its target owner");
            self.bind_renderer_page_output_owner(renderer_page, page_owner);
        }
    }

}
