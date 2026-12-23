impl CdpConnection {
    /// Returns a task-local handle to the NavigationEngine retained by the
    /// target owner. `NavigationEngine::clone` shares the target's Page policy
    /// and renderer owner, so a background load never has to return or replace
    /// the resident engine when it completes.
    pub(super) fn navigation_engine_handle_for_load_inputs(
        &mut self,
        load_inputs: &TargetNavigationLoadInputs,
    ) -> NavigationEngine {
        let mut engine = self
            .configured_navigation_engine_for_load_inputs_mut(load_inputs)
            .expect("navigation load target must retain its resident NavigationEngine")
            .clone();
        engine.set_document_activity(load_inputs.document_activity);
        // The handle may publish lifecycle or resource activity before the
        // DCL-bound navigation result is committed into a target slot.
        self.apply_scheduler_senders_to_navigation_engine(&engine);
        engine
    }

    fn page_navigation_engine_for_load_inputs(
        &self,
        load_inputs: &TargetNavigationLoadInputs,
    ) -> Option<&NavigationEngine> {
        let browser_context_id = load_inputs.browser_context_id.as_deref()?;
        let target_id = load_inputs.root_frame_id.as_deref()?;
        self.browser_context_by_id(browser_context_id)?
            .page_navigation_engine(target_id)
    }

    fn shared_resource_runtime_for_navigation_load_inputs(
        &mut self,
        load_inputs: &TargetNavigationLoadInputs,
    ) -> Option<moli_core::network::BrowserResourceRuntime> {
        if !self.page_resource_runtime_matches_navigation_load_inputs(load_inputs) {
            return None;
        }
        let resource_storage = load_inputs.resource_storage_handles();
        let browser_context_id = load_inputs.browser_context_id.as_deref()?;
        let target_id = load_inputs.root_frame_id.as_deref()?;
        let engine = self
            .browser_context_by_id_mut(browser_context_id)?
            .page_navigation_engine_mut(target_id)?;
        engine
            .ensure_resource_runtime_ready_for_navigation_storage(
                resource_storage.into_navigation_storage(),
            )
            .ok()?;
        engine
            .resource_request_client()
            .map(|client| client.browser_resource_runtime())
    }

    fn page_resource_runtime_matches_navigation_load_inputs(
        &self,
        load_inputs: &TargetNavigationLoadInputs,
    ) -> bool {
        let Some(engine) = self.page_navigation_engine_for_load_inputs(load_inputs) else {
            return false;
        };
        if !engine
            .browser_context_runtime()
            .shares_state_with(&load_inputs.renderer_runtime.runtime())
        {
            return false;
        }
        let fetch_config = self.fetch_config_for_load_inputs(load_inputs);
        fetch_config.browser_identity() == engine.fetch_config().browser_identity()
            && fetch_config.http_proxy() == engine.fetch_config().http_proxy()
            && fetch_config.http_no_proxy() == engine.fetch_config().http_no_proxy()
            && fetch_config.tls_verify_host() == engine.fetch_config().tls_verify_host()
    }

    fn fetch_config_for_load_inputs(
        &self,
        load_inputs: &TargetNavigationLoadInputs,
    ) -> FetchConfig {
        let mut fetch_config = self.fetch_config().clone();
        fetch_config.set_browser_identity(
            load_inputs
                .browser_identity_override
                .clone()
                .or_else(|| self.global_browser_identity_override.clone())
                .unwrap_or_else(|| self.base_browser_identity.clone()),
        );
        fetch_config.set_http_proxy(
            load_inputs
                .http_proxy_override
                .clone()
                .or_else(|| self.base_http_proxy.clone()),
        );
        fetch_config.set_http_no_proxy(
            load_inputs
                .http_no_proxy_override
                .clone()
                .or_else(|| self.base_http_no_proxy.clone()),
        );
        fetch_config.set_tls_verify_host(
            load_inputs
                .tls_verify_host_override
                .unwrap_or(self.base_tls_verify_host),
        );
        fetch_config
    }

    pub async fn load_page_via_runtime_async(&mut self, raw_url: &str) -> anyhow::Result<Page> {
        let navigation = self.load_navigation_via_runtime_async(raw_url).await?;
        Ok(navigation.page)
    }

    async fn load_inline_html_navigation_async(
        &mut self,
        page_reservation: RendererDocumentPreparationTarget,
        load_inputs: &TargetNavigationLoadInputs,
        method: &str,
        raw_url: &str,
        request_headers: moli_fetch::RequestHeaders,
    ) -> Option<anyhow::Result<NavigationLoadOutcome>> {
        load_inline_html_navigation_with_engine_async(
            self.standalone_navigation_engine.ensure_mut(),
            page_reservation,
            load_inputs,
            method,
            raw_url,
            request_headers,
            RendererReplyBoundary::Stage,
        )
        .await
    }

    async fn load_inline_html_navigation_with_engine_async(
        &mut self,
        engine: &mut NavigationEngine,
        page_reservation: RendererDocumentPreparationTarget,
        load_inputs: &TargetNavigationLoadInputs,
        method: &str,
        raw_url: &str,
        request_headers: moli_fetch::RequestHeaders,
        reply_boundary: RendererReplyBoundary,
    ) -> Option<anyhow::Result<NavigationLoadOutcome>> {
        load_inline_html_navigation_with_engine_async(
            engine,
            page_reservation,
            load_inputs,
            method,
            raw_url,
            request_headers,
            reply_boundary,
        )
        .await
    }

    /// Builds a loaded document from an already-buffered text response.
    ///
    /// This path is for synthetic or in-memory document sources, including
    /// initial document page build and test/setup helpers. It still uses the
    /// phase-one HTML parser; it is not the old NativeDom static builder and
    /// should not be used for real network document streaming.
    pub async fn build_loaded_navigation_from_buffered_response_async(
        &mut self,
        requested_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: String,
    ) -> anyhow::Result<LoadedNavigation> {
        let load_inputs = self.navigation_load_inputs_for_session_owner(None);
        let initial_request_cookie_report =
            load_inputs.request_cookie_report_for_navigation(&requested_url, &request_method, true);
        self.build_loaded_navigation_from_buffered_response_with_request_cookie_report_async(
            &load_inputs,
            requested_url,
            request_method,
            request_headers,
            response_status,
            response_headers,
            response_body,
            None,
            initial_request_cookie_report,
        )
        .await
    }

    #[cfg(test)]
    pub(crate) async fn build_loaded_navigation_from_buffered_response_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        requested_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: String,
    ) -> anyhow::Result<LoadedNavigation> {
        let owner = CommandOwnerScope::capture(self, session_id);
        let load_inputs = self.navigation_fixture_load_inputs_for_session_owner(session_id)?;
        let initial_request_cookie_report =
            load_inputs.request_cookie_report_for_navigation(&requested_url, &request_method, true);
        let navigation = self
            .build_navigation_from_buffered_body_source_with_load_inputs_async(
                &owner,
                &load_inputs,
                requested_url.clone(),
                requested_url,
                request_method,
                request_headers,
                response_status,
                response_headers,
                CapturedBody::from_string(response_body),
                initial_request_cookie_report,
                NetworkObservationJournal::default(),
                MainDocumentBodyProgressSource::default(),
            )
            .await?;
        self.commit_navigation_load_outcome_for_owner_async(&owner, navigation)
            .await
    }

    #[cfg(test)]
    fn navigation_fixture_load_inputs_for_session_owner(
        &self,
        session_id: Option<&str>,
    ) -> anyhow::Result<TargetNavigationLoadInputs> {
        let load_inputs = self.navigation_load_inputs_for_session_owner(session_id);
        let frame_id = load_inputs
            .root_frame_id
            .clone()
            .context("navigation fixture requires an installed target root frame")?;
        Ok(load_inputs.with_main_document_commit_seed(
            RendererMainDocumentCommitSeed::from_navigation_fixture(
                frame_id,
                DEFAULT_LOADER_ID.to_owned(),
                monotonic_timestamp_seconds(),
            ),
        ))
    }

    /// Replays an already-buffered document response into the phase-one parser
    /// while preserving the request-cookie report captured before a CDP pause.
    ///
    /// This is for synthetic/buffered inputs such as `Fetch.fulfillRequest`,
    /// `Fetch.getResponseBody` materialization, or data URL response-stage
    /// replay. Real network document navigation should prefer the streaming
    /// raw response builders below.
    #[cfg(test)]
    pub(crate) async fn build_loaded_navigation_from_buffered_response_preserving_request_cookie_report_async(
        &mut self,
        requested_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: String,
        initial_request_cookie_report: Option<StoredCookieQueryReport>,
    ) -> anyhow::Result<LoadedNavigation> {
        let load_inputs = self.navigation_load_inputs_for_session_owner(None);
        self.build_loaded_navigation_from_buffered_response_with_request_cookie_report_async(
            &load_inputs,
            requested_url,
            request_method,
            request_headers,
            response_status,
            response_headers,
            response_body,
            None,
            initial_request_cookie_report,
        )
        .await
    }

    pub(crate) async fn build_navigation_from_buffered_body_source_for_navigation_async(
        &mut self,
        token: Option<&DocumentNavigationToken>,
        navigation: &NavigationDispatchState,
        final_url: Url,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: CapturedBody,
        initial_request_cookie_report: Option<StoredCookieQueryReport>,
        network_observation_journal: NetworkObservationJournal,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let load_inputs = self.navigation_load_inputs_for_navigation(token, navigation)?;
        self.build_navigation_from_buffered_body_source_with_load_inputs_async(
            &navigation.owner,
            &load_inputs,
            navigation.requested_url.clone(),
            final_url,
            navigation.request_method.clone(),
            navigation.request_headers.clone(),
            response_status,
            response_headers,
            response_body,
            initial_request_cookie_report,
            network_observation_journal,
            body_progress_source,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn build_navigation_from_buffered_body_source_with_load_inputs_async(
        &mut self,
        owner: &CommandOwnerScope,
        load_inputs: &TargetNavigationLoadInputs,
        requested_url: Url,
        final_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: CapturedBody,
        initial_request_cookie_report: Option<StoredCookieQueryReport>,
        network_observation_journal: NetworkObservationJournal,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let response_cookie_reports =
            load_inputs.store_response_cookie_reports(&final_url, &response_headers);
        let head = ResponseHead {
            final_url,
            status: response_status,
            headers: response_headers,
            request_cookie_report: initial_request_cookie_report,
            cookie_set_reports: response_cookie_reports,
            redirected: false,
            redirect_chain: Vec::new(),
            from_cache: false,
            negotiated_http_version: None,
        };
        self.build_navigation_from_captured_raw_response_with_load_inputs_async(
            owner,
            load_inputs,
            requested_url,
            request_method,
            request_headers,
            head,
            response_body,
            network_observation_journal,
            body_progress_source,
        )
        .await
    }

    async fn build_loaded_navigation_from_buffered_response_with_request_cookie_report_async(
        &mut self,
        load_inputs: &TargetNavigationLoadInputs,
        requested_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: String,
        captured_response_body: Option<CapturedBody>,
        initial_request_cookie_report: Option<StoredCookieQueryReport>,
    ) -> anyhow::Result<LoadedNavigation> {
        let response_cookie_reports =
            load_inputs.store_response_cookie_reports(&requested_url, &response_headers);
        let (fetch_subresource_interception_enabled, fetch_subresource_interception_resource_type) =
            load_inputs.fetch_subresource_interception;
        let page_storage = load_inputs.page_storage_handles();
        let response_start_millis = moli_time::monotonic_timestamp_seconds() * 1_000.0;
        let body_bytes = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(response_body.len() as u64));
        let main_document_commit = load_inputs
            .main_document_commit_for_final_url(&requested_url, None)
            .map(|mut commit| {
                let navigation_start_millis = commit.timestamp * 1_000.0;
                commit.navigation_response_timing = Some(moli_core::page::RendererNavigationResponseTiming::new(navigation_start_millis, response_start_millis, moli_core::page::navigation_response(response_status, &response_headers, None, body_bytes)));
                Arc::new(commit)
            });
        let built = self
            .navigation_engine_for_load_inputs_mut(load_inputs)
            .context("navigation Page engine unavailable")?
            .build_html_page_from_response_with_storage_and_inspector_session_restores_async(
                page_storage.into_navigation_storage(),
                requested_url.clone(),
                requested_url.clone(),
                load_inputs.navigation_initiator_url.clone(),
                false,
                0,
                response_status,
                response_headers.clone(),
                response_body.clone(),
                load_inputs.document_start_scripts.clone(),
                load_inputs.runtime_bindings.clone(),
                load_inputs
                    .runtime_inspector_session_restore_snapshots
                    .clone(),
                load_inputs.extra_http_headers.clone(),
                load_inputs.script_execution_disabled,
                load_inputs.bypass_content_security_policy,
                load_inputs.emulated_media.clone(),
                load_inputs.viewport_surface,
                load_inputs.network_offline,
                load_inputs.blocked_url_patterns.clone(),
                fetch_subresource_interception_enabled,
                fetch_subresource_interception_resource_type,
                load_inputs.root_frame_id.clone(),
                main_document_commit.as_deref().cloned(),
            )
            .await
            .with_context(|| {
                format!(
                    "failed to execute scripts for synthetic response `{}`",
                    requested_url
                )
            })?;
        let diagnostics = loaded_page_creation_diagnostics_parts(built.page_creation_diagnostics);
        let mut page = built.page;
        apply_navigation_load_input_overrides_async(
            &mut page,
            load_inputs,
            NavigationLoadInputOverrideMode::FreshlyBuiltPage,
        )
        .await?;
        let redirect_chain = Vec::new();
        let network_progress = MainDocumentBodyNetworkProgress::CompletedBody(Box::new(
            CompletedMainDocumentNetworkEvents::new(
                request_method.clone(),
                request_headers.to_byte_strings(),
                initial_request_cookie_report.clone(),
                response_status,
                response_headers.clone(),
                response_cookie_reports.clone(),
                redirect_chain.clone(),
                false,
                false,
            ),
        ));

        Ok(LoadedNavigation {
            page,
            pending_download: built.pending_download,
            page_creation_artifacts: built.page_creation_artifacts,
            requested_url: requested_url.clone(),
            final_url: requested_url,
            request_method,
            request_headers,
            response_status,
            response_headers,
            response_from_cache: false,
            initial_runtime_realms: diagnostics.initial_runtime_realms,
            renderer_output_predecessor: diagnostics.renderer_output_predecessor,
            main_document_commit,
            document_progress_transfer: CompletedDocumentProgressTransfer::new_captured(
                captured_response_body.unwrap_or_else(|| CapturedBody::from_string(response_body)),
                false,
                network_progress,
            ),
            network_error_page: None,
        })
    }

    pub async fn fetch_navigation_response_async(
        &mut self,
        method: &str,
        raw_url: &str,
        body: Option<String>,
        request_headers: moli_fetch::RequestHeaders,
        auth: Option<SubresourceAuthCredentials>,
    ) -> anyhow::Result<NetworkFetchResult<NavigationResponse>> {
        let load_inputs = self.navigation_load_inputs_for_session_owner(None);
        validate_navigation_network_request(&load_inputs, method, raw_url, &request_headers)?;
        let resource_storage = load_inputs.resource_storage_handles();
        let engine = self
            .navigation_engine_for_load_inputs_mut(&load_inputs)
            .context("navigation Page engine unavailable")?;
        engine.set_bypass_service_worker(load_inputs.bypass_service_worker);
        engine.set_cache_disabled(load_inputs.cache_disabled);
        engine
            .fetch_navigation_response_with_storage_async(
                resource_storage.into_navigation_storage(),
                load_inputs.navigation_initiator_url.as_ref(),
                load_inputs.browser_navigation_kind,
                load_inputs.infer_navigation_referrer,
                load_inputs.navigation_request_metadata.clone(),
                load_inputs.navigation_request_origin.clone(),
                method,
                raw_url,
                body,
                request_headers,
                auth,
            )
            .await
            .with_context(|| format!("failed to fetch page `{raw_url}`"))
    }

    pub(crate) async fn fetch_navigation_auth_raw_response_for_navigation_async(
        &mut self,
        navigation: &NavigationDispatchState,
        auth: SubresourceAuthCredentials,
    ) -> anyhow::Result<NetworkFetchResult<RawResponse>> {
        let load_inputs = self.navigation_request_load_inputs(navigation);
        let raw_url = navigation.requested_url.as_str();
        let request = build_navigation_network_request(
            &load_inputs,
            &navigation.request_method,
            raw_url,
            navigation.clone_request_body_bytes(),
            navigation.request_headers.clone(),
            Some(auth),
        )?;

        let loader = self
            .ensure_resource_request_client_for_navigation_load_inputs(&load_inputs)?
            .clone();
        loader
            .fetch_raw_with_network_metadata(request)
            .await
            .with_context(|| format!("failed to fetch page `{raw_url}`"))
    }

    pub async fn fetch_navigation_streaming_raw_response_async(
        &mut self,
        method: &str,
        raw_url: &str,
        body: Option<String>,
        request_headers: moli_fetch::RequestHeaders,
        auth: Option<SubresourceAuthCredentials>,
    ) -> anyhow::Result<NetworkFetchResult<StreamingRawResponse>> {
        let load_inputs = self.navigation_load_inputs_for_session_owner(None);
        self.fetch_navigation_streaming_raw_response_with_load_inputs_async(
            &load_inputs,
            method,
            raw_url,
            body.map(String::into_bytes),
            request_headers,
            auth,
        )
        .await
    }

    pub(crate) async fn fetch_navigation_streaming_raw_response_for_navigation_async(
        &mut self,
        navigation: &NavigationDispatchState,
        auth: Option<SubresourceAuthCredentials>,
    ) -> anyhow::Result<NetworkFetchResult<StreamingRawResponse>> {
        let load_inputs = self.navigation_request_load_inputs(navigation);
        self.fetch_navigation_streaming_raw_response_with_load_inputs_async(
            &load_inputs,
            &navigation.request_method,
            navigation.requested_url.as_str(),
            navigation.clone_request_body_bytes(),
            navigation.request_headers.clone(),
            auth,
        )
        .await
    }

    async fn fetch_navigation_streaming_raw_response_with_load_inputs_async(
        &mut self,
        load_inputs: &TargetNavigationLoadInputs,
        method: &str,
        raw_url: &str,
        body: Option<Vec<u8>>,
        request_headers: moli_fetch::RequestHeaders,
        auth: Option<SubresourceAuthCredentials>,
    ) -> anyhow::Result<NetworkFetchResult<StreamingRawResponse>> {
        let request = build_navigation_network_request(
            load_inputs,
            method,
            raw_url,
            body,
            request_headers,
            auth,
        )?;

        let loader = self
            .ensure_resource_request_client_for_navigation_load_inputs(load_inputs)?
            .clone();
        loader
            .fetch_raw_stream_with_cancel_and_network_metadata(request, FetchCancelHandle::new())
            .await
            .with_context(|| format!("failed to fetch page `{raw_url}`"))
    }

    pub async fn build_navigation_from_network_response_async(
        &mut self,
        requested_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response: NetworkFetchResult<NavigationResponse>,
    ) -> anyhow::Result<LoadedNavigation> {
        self.build_navigation_from_network_response_for_session_owner_async(
            None,
            requested_url,
            request_method,
            request_headers,
            response,
        )
        .await
    }

    pub(crate) async fn build_navigation_from_network_response_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        requested_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response: NetworkFetchResult<NavigationResponse>,
    ) -> anyhow::Result<LoadedNavigation> {
        let load_inputs = self.navigation_load_inputs_for_session_owner(session_id);
        let (response, network_observation_journal) =
            response.into_parts_with_observation_journal();
        let network_extra_info_available = !network_observation_journal.is_empty();
        let (fetch_subresource_interception_enabled, fetch_subresource_interception_resource_type) =
            load_inputs.fetch_subresource_interception;
        let (response_head, response_body, response_body_bytes) = response.into_parts();
        let final_url = response_head.final_url.clone();
        let response_status = response_head.status;
        let response_headers = response_head.headers.clone();
        let captured_response_body = CapturedBody::from_bytes(response_body_bytes);
        let initial_request_cookie_report = response_head.request_cookie_report.clone();
        let response_cookie_reports = response_head.cookie_set_reports.clone();
        let response_from_cache = response_head.from_cache;
        let negotiated_http_version = response_head.negotiated_http_version;
        let redirected = response_head.redirected;
        let redirect_chain: Vec<_> = response_head
            .redirect_chain
            .clone()
            .into_iter()
            .map(Into::into)
            .collect();
        let page_storage = load_inputs.page_storage_handles();
        let response_start_millis = moli_time::monotonic_timestamp_seconds() * 1_000.0;
        let body_bytes = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(response_body.len() as u64));
        let main_document_commit = load_inputs
            .main_document_commit_for_final_url(&final_url, None)
            .map(|mut commit| {
                let navigation_start_millis = commit.timestamp * 1_000.0;
                commit.navigation_response_timing = Some(moli_core::page::RendererNavigationResponseTiming::new(navigation_start_millis, response_start_millis, moli_core::page::navigation_response(response_status, &response_headers, negotiated_http_version, body_bytes)));
                Arc::new(commit)
            });
        let built = self
            .navigation_engine_for_load_inputs_mut(&load_inputs)
            .context("navigation Page engine unavailable")?
            .build_html_page_from_response_with_storage_and_inspector_session_restores_async(
                page_storage.into_navigation_storage(),
                requested_url.clone(),
                final_url.clone(),
                load_inputs.navigation_initiator_url.clone(),
                redirected,
                redirect_chain.len(),
                response_status,
                response_headers.clone(),
                response_body,
                load_inputs.document_start_scripts.clone(),
                load_inputs.runtime_bindings.clone(),
                load_inputs
                    .runtime_inspector_session_restore_snapshots
                    .clone(),
                load_inputs.extra_http_headers.clone(),
                load_inputs.script_execution_disabled,
                load_inputs.bypass_content_security_policy,
                load_inputs.emulated_media.clone(),
                load_inputs.viewport_surface,
                load_inputs.network_offline,
                load_inputs.blocked_url_patterns.clone(),
                fetch_subresource_interception_enabled,
                fetch_subresource_interception_resource_type,
                load_inputs.root_frame_id.clone(),
                main_document_commit.as_deref().cloned(),
            )
            .await
            .with_context(|| format!("failed to execute scripts for page `{}`", requested_url))?;
        let diagnostics = loaded_page_creation_diagnostics_parts(built.page_creation_diagnostics);
        let mut page = built.page;
        apply_navigation_load_input_overrides_async(
            &mut page,
            &load_inputs,
            NavigationLoadInputOverrideMode::FreshlyBuiltPage,
        )
        .await?;
        let network_progress = MainDocumentBodyNetworkProgress::CompletedBody(Box::new(
            CompletedMainDocumentNetworkEvents::new(
                request_method.clone(),
                request_headers.to_byte_strings(),
                initial_request_cookie_report.clone(),
                response_status,
                response_headers.clone(),
                response_cookie_reports.clone(),
                redirect_chain.clone(),
                network_extra_info_available,
                response_from_cache,
            )
            .with_negotiated_http_version(negotiated_http_version)
            .with_network_observation_journal(network_observation_journal),
        ));

        Ok(LoadedNavigation {
            page,
            pending_download: built.pending_download,
            page_creation_artifacts: built.page_creation_artifacts,
            requested_url,
            final_url,
            request_method,
            request_headers,
            response_status,
            response_headers,
            response_from_cache,
            initial_runtime_realms: diagnostics.initial_runtime_realms,
            renderer_output_predecessor: diagnostics.renderer_output_predecessor,
            main_document_commit,
            document_progress_transfer: CompletedDocumentProgressTransfer::new_captured(
                captured_response_body,
                false,
                network_progress,
            ),
            network_error_page: None,
        })
    }

    pub(crate) async fn build_navigation_from_buffered_raw_response_for_navigation_async(
        &mut self,
        token: Option<&DocumentNavigationToken>,
        navigation: &NavigationDispatchState,
        response: NetworkFetchResult<RawResponse>,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let load_inputs = self.navigation_load_inputs_for_navigation(token, navigation)?;
        self.build_navigation_from_buffered_raw_response_with_load_inputs_async(
            &navigation.owner,
            &load_inputs,
            navigation.requested_url.clone(),
            navigation.request_method.clone(),
            navigation.request_headers.clone(),
            response,
        )
        .await
    }

    async fn build_navigation_from_buffered_raw_response_with_load_inputs_async(
        &mut self,
        owner: &CommandOwnerScope,
        load_inputs: &TargetNavigationLoadInputs,
        requested_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response: NetworkFetchResult<RawResponse>,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let (response, network_observation_journal) =
            response.into_parts_with_observation_journal();
        if super::downloads::response_headers_indicate_download(&response.headers) {
            complete_auxiliary_download_response(load_inputs, response.head());
            return Ok(NavigationLoadOutcome::download(
                self.build_download_from_raw_response(
                    request_method,
                    request_headers,
                    response,
                    network_observation_journal,
                ),
            ));
        }

        let head = response.head();
        let body = CapturedBody::from_bytes(response.clone_body_bytes());
        self.build_navigation_from_captured_raw_response_with_load_inputs_async(
            owner,
            load_inputs,
            requested_url,
            request_method,
            request_headers,
            head,
            body,
            network_observation_journal,
            MainDocumentBodyProgressSource::default(),
        )
        .await
    }

    pub(crate) async fn build_navigation_from_captured_raw_response_for_navigation_async(
        &mut self,
        token: Option<&DocumentNavigationToken>,
        navigation: &NavigationDispatchState,
        head: ResponseHead,
        body: CapturedBody,
        network_observation_journal: NetworkObservationJournal,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let load_inputs = self.navigation_load_inputs_for_navigation(token, navigation)?;
        self.build_navigation_from_captured_raw_response_with_load_inputs_async(
            &navigation.owner,
            &load_inputs,
            navigation.requested_url.clone(),
            navigation.request_method.clone(),
            navigation.request_headers.clone(),
            head,
            body,
            network_observation_journal,
            body_progress_source,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn build_navigation_from_captured_raw_response_with_load_inputs_async(
        &mut self,
        owner: &CommandOwnerScope,
        load_inputs: &TargetNavigationLoadInputs,
        requested_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        head: ResponseHead,
        body: CapturedBody,
        network_observation_journal: NetworkObservationJournal,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        if super::downloads::response_headers_indicate_download(&head.headers) {
            complete_auxiliary_download_response(load_inputs, head.clone());
            let body_bytes = body
                .materialize_bytes()
                .context("failed to materialize captured download body")?;
            return Ok(NavigationLoadOutcome::download(
                self.build_download_from_raw_response(
                    request_method,
                    request_headers,
                    RawResponse::from_head_and_body(head, body_bytes),
                    network_observation_journal,
                ),
            ));
        }

        if response_status_has_no_content(head.status) {
            let network_progress = body_progress_source.body_network_progress_for_response_head(
                &request_method,
                &request_headers,
                &head,
                network_observation_journal,
            );
            return Ok(NavigationLoadOutcome::NoContent(Box::new(
                NoContentNavigation {
                    final_url: head.final_url,
                    network_progress,
                },
            )));
        }

        if load_inputs.browser_context_id.is_none() {
            let page_reservation = self
                .standalone_navigation_engine
                .ensure()
                .reserve_page_for_creation();
            return prepare_navigation_from_captured_raw_response_with_engine_async(
                self.standalone_navigation_engine.ensure_mut(),
                page_reservation.into(),
                load_inputs,
                requested_url,
                request_method,
                request_headers,
                head,
                body,
                body_progress_source,
                network_observation_journal,
                None,
                false,
                RendererReplyBoundary::Stage,
            )
            .await
            .map(NavigationLoadOutcome::response_commit_ready);
        }

        let mut engine = self.navigation_engine_handle_for_load_inputs(load_inputs);
        let page_reservation = self.reserve_renderer_page_for_owner(owner, load_inputs, &engine);
        let navigation = prepare_navigation_from_captured_raw_response_with_engine_async(
            &mut engine,
            page_reservation,
            load_inputs,
            requested_url,
            request_method,
            request_headers,
            head,
            body,
            body_progress_source,
            network_observation_journal,
            None,
            false,
            RendererReplyBoundary::Stage,
        )
        .await?;
        Ok(NavigationLoadOutcome::response_commit_ready(navigation))
    }

    pub(crate) async fn build_navigation_from_streaming_raw_response_for_navigation_async(
        &mut self,
        token: Option<&DocumentNavigationToken>,
        navigation: &NavigationDispatchState,
        response: NetworkFetchResult<StreamingRawResponse>,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let load_inputs = self.navigation_load_inputs_for_navigation(token, navigation)?;
        self.build_navigation_from_streaming_raw_response_with_load_inputs_async(
            &navigation.owner,
            &load_inputs,
            navigation.requested_url.clone(),
            navigation.request_method.clone(),
            navigation.request_headers.clone(),
            response,
            None,
            Vec::new(),
            body_progress_source,
        )
        .await
    }

    pub(crate) async fn build_navigation_from_streaming_raw_response_with_response_override_for_navigation_async(
        &mut self,
        token: Option<&DocumentNavigationToken>,
        navigation: &NavigationDispatchState,
        response: NetworkFetchResult<StreamingRawResponse>,
        response_code: Option<u16>,
        response_headers_override: Vec<(String, Vec<u8>)>,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let load_inputs = self.navigation_load_inputs_for_navigation(token, navigation)?;
        self.build_navigation_from_streaming_raw_response_with_load_inputs_async(
            &navigation.owner,
            &load_inputs,
            navigation.requested_url.clone(),
            navigation.request_method.clone(),
            navigation.request_headers.clone(),
            response,
            response_code,
            response_headers_override,
            body_progress_source,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn build_navigation_from_streaming_raw_response_with_load_inputs_async(
        &mut self,
        owner: &CommandOwnerScope,
        load_inputs: &TargetNavigationLoadInputs,
        requested_url: Url,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response: NetworkFetchResult<StreamingRawResponse>,
        response_code: Option<u16>,
        response_headers_override: Vec<(String, Vec<u8>)>,
        body_progress_source: MainDocumentBodyProgressSource,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let (response, network_observation_journal) =
            response.into_parts_with_observation_journal();
        if load_inputs.browser_context_id.is_none() {
            let page_reservation = self
                .standalone_navigation_engine
                .ensure()
                .reserve_page_for_creation();
            return build_navigation_from_streaming_raw_response_with_engine_async(
                self.standalone_navigation_engine.ensure_mut(),
                page_reservation.into(),
                load_inputs,
                requested_url,
                request_method,
                request_headers,
                response,
                network_observation_journal,
                response_code,
                response_headers_override,
                body_progress_source,
                None,
                None,
                CommittedDocumentResourceSource::Synthetic,
                RendererReplyBoundary::Stage,
            )
            .await;
        }

        let mut engine = self.navigation_engine_handle_for_load_inputs(load_inputs);
        let page_reservation = self.reserve_renderer_page_for_owner(owner, load_inputs, &engine);
        let navigation = build_navigation_from_streaming_raw_response_with_engine_async(
            &mut engine,
            page_reservation,
            load_inputs,
            requested_url,
            request_method,
            request_headers,
            response,
            network_observation_journal,
            response_code,
            response_headers_override,
            body_progress_source,
            None,
            None,
            CommittedDocumentResourceSource::Synthetic,
            RendererReplyBoundary::Stage,
        )
        .await?;
        Ok(navigation)
    }

    pub(crate) async fn collect_navigation_streaming_raw_response_async(
        &mut self,
        response: NetworkFetchResult<StreamingRawResponse>,
    ) -> anyhow::Result<NetworkFetchResult<RawResponse>> {
        let (response, network_observation_journal) =
            response.into_parts_with_observation_journal();
        let response = response
            .into_materialized_raw_response()
            .await
            .context("failed to read page body from stream")?;
        Ok(NetworkFetchResult::with_observation_journal(
            response,
            network_observation_journal,
        ))
    }

    fn build_download_from_raw_response(
        &self,
        request_method: String,
        request_headers: moli_fetch::RequestHeaders,
        response: RawResponse,
        network_observation_journal: NetworkObservationJournal,
    ) -> DownloadNavigation {
        let network_extra_info_available = !network_observation_journal.is_empty();
        let (head, body) = response.into_body();
        let body = body
            .try_into_materialized_bytes()
            .expect("RawResponse body should remain materialized at the download boundary");
        let response_from_cache = head.from_cache;
        let negotiated_http_version = head.negotiated_http_version;
        let final_url = head.final_url;
        let network_events = CompletedMainDocumentNetworkEvents::new(
            request_method,
            request_headers.to_byte_strings(),
            head.request_cookie_report,
            head.status,
            head.headers,
            head.cookie_set_reports,
            head.redirect_chain.into_iter().map(Into::into).collect(),
            network_extra_info_available,
            response_from_cache,
        )
        .with_negotiated_http_version(negotiated_http_version)
        .with_network_observation_journal(network_observation_journal);
        DownloadNavigation {
            final_url,
            progress_transfer: CompletedDownloadProgressTransfer::new(body, network_events),
        }
    }

    #[cfg(test)]
    pub(crate) fn current_navigation_initiator_url(&self) -> Option<Url> {
        let browser_context = self.browser_context.as_ref()?;

        if let Some(loaded_page) = browser_context.loaded_page() {
            let url = loaded_page.final_url().clone();
            if url.host_str().is_some() {
                return Some(url);
            }
        }

        let url = Url::parse(browser_context.target_url()).ok()?;
        url.host_str().is_some().then_some(url)
    }
}

