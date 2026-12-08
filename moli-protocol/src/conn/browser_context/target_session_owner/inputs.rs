#[derive(Clone)]
pub(crate) struct TargetNavigationLoadInputs {
    pub(crate) auxiliary_document_response:
        Option<moli_core::page::RendererAuxiliaryDocumentResponse>,
    pub(crate) redirect_chain: Vec<moli_fetch::RedirectInfo>,
    pub(crate) redirect_headers: Option<moli_fetch::RequestHeaders>,
    pub(crate) browser_context_id: Option<String>,
    storage_handles: TargetNavigationStorageHandles,
    pub(crate) root_frame_id: Option<String>,
    pub(crate) renderer_runtime: RendererBrowserContextRuntimeOwnerAccess,
    /// Browser-side identity used for navigation request headers.
    pub(crate) browser_identity_override: Option<moli_browser_profile::BrowserIdentityProfile>,
    /// Renderer-agent identity exposed through the committed Document's Navigator.
    pub(crate) navigator_identity_override: Option<moli_browser_profile::BrowserIdentityProfile>,
    pub(crate) huaibao_fingerprint_profile:
        Option<Arc<moli_browser_profile::HuaibaoFingerprintProfile>>,
    pub(crate) memory_heap_size_limit: Option<u64>,
    pub(crate) worker_global_count: Option<u32>,
    pub(crate) canvas_backend: Option<moli_browser_profile::CanvasBackend>,
    pub(crate) audio_rendering: bool,
    pub(crate) rendering: moli_browser_profile::PageRenderingOptions,
    pub(crate) auto_advance_clock: bool,
    native_file_checksum: bool,
    pub(crate) country_environment: Option<std::sync::Arc<moli_browser_profile::PageEnvironmentSnapshot>>,
    pub(crate) http_proxy_override: Option<String>,
    pub(crate) http_no_proxy_override: Option<String>,
    pub(crate) tls_verify_host_override: Option<bool>,
    pub(crate) navigation_initiator_url: Option<Url>,
    pub(crate) navigation_request_metadata: Option<moli_fetch::SubresourceRequestMetadata>,
    pub(crate) navigation_request_origin: Option<moli_url::WebOrigin>,
    pub(crate) browser_navigation_kind: BrowserNavigationRequestKind,
    pub(crate) infer_navigation_referrer: bool,
    pub(crate) document_start_scripts: Vec<DocumentStartScript>,
    pub(crate) runtime_bindings: Vec<RuntimeBindingDefinition>,
    pub(crate) runtime_inspector_session_restore_snapshots:
        Vec<RendererInspectorSessionRestoreSnapshot>,
    pub(crate) extra_http_headers: moli_fetch::RequestHeaders,
    pub(crate) script_execution_disabled: bool,
    pub(crate) scrollbars_hidden: bool,
    pub(crate) bypass_content_security_policy: bool,
    pub(crate) emulated_media: moli_core::page::EmulatedMediaOverrides,
    pub(crate) viewport_surface: Option<moli_core::page::ViewportSurface>,
    pub(crate) document_activity: moli_page_types::DocumentActivity,
    pub(crate) network_offline: bool,
    pub(crate) navigator_overrides: moli_page_types::NavigatorOverrides,
    pub(crate) bypass_service_worker: bool,
    pub(crate) cache_disabled: bool,
    pub(crate) blocked_url_patterns: Vec<String>,
    pub(crate) fetch_subresource_interception:
        (bool, Option<moli_core::page::SubresourceResourceType>),
    pub(crate) permission_overrides: Vec<moli_core::page::PermissionOverrideRegistration>,
    main_document_commit_seed: Option<RendererMainDocumentCommitSeed>,
    session_history_position: Option<moli_session_history::SessionHistoryPosition>,
    pub(crate) document_replacement: Option<crate::conn::CapturedPageReplacement>,
}

impl TargetNavigationLoadInputs {
    /// 冻结当前导航的文档配置；参数为空闲覆盖，返回含独立堆上限的快照，无错误；不读取后续Context变更或profile旧内存字段。
    pub(crate) fn document_settings_snapshot(
        &self,
        idle_override: Option<moli_page_types::EmulatedIdleOverride>,
    ) -> moli_page_types::DocumentSettings {
        let mut navigator_overrides = self.navigator_overrides.clone();
        if let Some(points) = self
            .huaibao_fingerprint_profile
            .as_ref()
            .and_then(|profile| {
                profile
                    .section("navigator")?
                    .get("maxTouchPoints")?
                    .as_u64()
            })
            .filter(|points| *points <= 16)
        {
            navigator_overrides.max_touch_points = points as u32;
        }
        moli_page_types::DocumentSettings {
            script_execution_disabled: self.script_execution_disabled,
            scrollbars_hidden: self.scrollbars_hidden,
            bypass_content_security_policy: self.bypass_content_security_policy,
            emulated_media: self.emulated_media.clone(),
            idle_override,
            navigator_overrides,
            viewport_surface: self.viewport_surface,
            document_activity: self.document_activity,
            huaibao_fingerprint_profile: self.huaibao_fingerprint_profile.clone(),
            memory_heap_size_limit: self.memory_heap_size_limit,
            worker_global_count: self.worker_global_count,
            canvas_backend: self.canvas_backend,
            audio_rendering: Some(self.audio_rendering),
            rendering: self.rendering,
            auto_advance_clock: self.auto_advance_clock,
            native_file_checksum: self.native_file_checksum,
            file_checksum_observer: None,
            country_environment: self.country_environment.clone(),
        }
    }

    pub(crate) fn with_main_document_commit_seed(
        mut self,
        seed: RendererMainDocumentCommitSeed,
    ) -> Self {
        self.main_document_commit_seed = Some(seed);
        self
    }

    pub(crate) fn main_document_commit_for_final_url(
        &self,
        final_url: &Url,
        network_error_page: Option<&NetworkErrorPageNavigation>,
    ) -> Option<RendererMainDocumentCommit> {
        self.main_document_commit_seed.as_ref().map(|seed| {
            let mut commit = seed.resolve(final_url, network_error_page);
            commit.session_history_position = self.session_history_position;
            commit
        })
    }

    pub(crate) fn page_storage_handles(&self) -> BrowserContextPageStorageHandles {
        self.storage_handles.page_storage_handles()
    }

    pub(crate) fn resource_storage_handles(&self) -> BrowserContextResourceStorageHandles {
        self.storage_handles.resource_storage_handles()
    }

    pub(crate) fn store_response_cookie_reports(
        &self,
        response_url: &Url,
        response_headers: &[(String, Vec<u8>)],
    ) -> Vec<StoredCookieSetReport> {
        let mut cookie_store = self.storage_handles.page_handles.cookie_store.lock();
        cookie_store.store_response_headers_with_reports(response_url, response_headers)
    }

    pub(crate) fn request_cookie_report_for_navigation(
        &self,
        requested_url: &Url,
        request_method: &str,
        update_access_time: bool,
    ) -> Option<StoredCookieQueryReport> {
        let request_context = crate::domains::network::navigation_cookie_request_context(
            requested_url,
            request_method,
            None,
            self.navigation_initiator_url.as_ref(),
        );
        let mut cookie_store = self.storage_handles.page_handles.cookie_store.lock();
        let report = if update_access_time {
            cookie_store.cookie_access_report_for_request(requested_url, request_context)
        } else {
            cookie_store.observe_cookie_access_report_for_request(requested_url, request_context)
        };
        (!report.included_cookies.is_empty() || !report.excluded_cookies.is_empty())
            .then_some(report)
    }

    fn from_browser_context_target(browser_context: &BrowserContext, target_id: &str) -> Self {
        let target = browser_context
            .page_target(target_id)
            .expect("resolved Page target owner must remain live");
        let page_state = target;
        let mut document_start_scripts = Vec::new();
        document_start_scripts.extend(browser_context.default_document_start_script_descriptors());
        document_start_scripts.extend(target.owner_state.document_start_scripts.iter().map(
            |(identifier, script)| {
                BrowserContext::target_document_start_script_descriptor(
                    Some(target_id),
                    identifier,
                    script,
                )
            },
        ));

        let effective_network_conditions = page_state
            .effective_emulation_state
            .network_conditions
            .or(browser_context.default_network_conditions)
            .or(browser_context.global_network_conditions);
        let emulated_device_metrics = page_state
            .effective_emulation_state
            .emulated_device_metrics
            .clone()
            .or_else(|| browser_context.default_emulated_device_metrics.clone());
        let effective_policy = page_state.effective_policy();
        let document_activity = browser_context
            .document_activity_for_target(target_id)
            .expect("resolved Page target retains document activity");

        Self {
            auxiliary_document_response: None,
            redirect_chain: Vec::new(),
            redirect_headers: None,
            browser_context_id: Some(browser_context.id.clone()),
            storage_handles: TargetNavigationStorageHandles::from_page_handles(
                browser_context
                    .page_storage_handles_for_target(target_id)
                    .expect("resolved Page target must own session storage"),
            ),
            root_frame_id: Some(target_id.to_owned()),
            renderer_runtime: browser_context.renderer_runtime_owner_access(),
            browser_identity_override: effective_policy
                .browser_identity_override()
                .cloned()
                .or_else(|| browser_context.default_browser_identity_override_owned()),
            navigator_identity_override: page_state
                .effective_renderer_browser_identity_override_owned()
                .or_else(|| browser_context.default_browser_identity_override_owned()),
            huaibao_fingerprint_profile: browser_context
                .default_huaibao_fingerprint_profile_owned(),
            memory_heap_size_limit: browser_context.default_memory_heap_size_limit(),
            worker_global_count: browser_context.default_worker_global_count(),
            canvas_backend: browser_context.default_canvas_backend(),
            audio_rendering: browser_context.default_audio_rendering(),
            rendering: browser_context.default_rendering(),
            auto_advance_clock: browser_context.default_auto_advance_clock(),
            native_file_checksum: target.native_file_checksum,
            country_environment: browser_context.default_country_environment_owned(),
            http_proxy_override: page_state
                .http_proxy_override
                .clone()
                .or_else(|| browser_context.default_http_proxy_override.clone()),
            http_no_proxy_override: page_state
                .http_no_proxy_override
                .clone()
                .or_else(|| browser_context.default_http_no_proxy_override.clone()),
            tls_verify_host_override: page_state
                .tls_verify_host_override
                .or(browser_context.default_tls_verify_host_override),
            navigation_initiator_url: target_navigation_initiator_url(
                target.target_url(),
                target.loaded_page(),
            ),
            navigation_request_metadata: None,
            navigation_request_origin: None,
            browser_navigation_kind: BrowserNavigationRequestKind::Navigate,
            infer_navigation_referrer: true,
            document_start_scripts,
            runtime_bindings: page_state.devtools_sessions.runtime_bindings_for_renderer(),
            runtime_inspector_session_restore_snapshots: page_state
                .devtools_sessions
                .runtime_inspector_restore_snapshots(),
            extra_http_headers: browser_context
                .merged_extra_headers_for_target_policy(effective_policy.extra_headers()),
            script_execution_disabled: page_state
                .effective_emulation_state
                .script_execution_disabled,
            scrollbars_hidden: page_state.effective_emulation_state.scrollbars_hidden,
            bypass_content_security_policy: page_state.devtools_sessions.page_bypass_csp_enabled(),
            emulated_media: (&page_state.effective_emulation_state.emulated_media).into(),
            viewport_surface: emulated_device_metrics
                .as_ref()
                .map(|metrics| metrics.viewport_surface()),
            document_activity,
            network_offline: page_state.network_policy.network_offline()
                || effective_network_conditions
                    .is_some_and(|conditions| !conditions.navigator_online()),
            navigator_overrides: browser_context
                .navigator_overrides_for_target(target_id)
                .expect("resolved Page target retains its navigator state"),
            bypass_service_worker: effective_policy.bypass_service_worker(),
            cache_disabled: effective_policy.cache_disabled(),
            blocked_url_patterns: effective_policy.blocked_url_patterns().to_vec(),
            fetch_subresource_interception: page_state
                .fetch_owner
                .subresource_interception_config(),
            permission_overrides: Vec::new(),
            main_document_commit_seed: None,
            session_history_position: Some(
                target
                    .owner_state
                    .navigation_history_state
                    .position_after_navigation(),
            ),
            document_replacement: None,
        }
    }

    fn from_browser_context_fallback(browser_context: &BrowserContext) -> Self {
        let mut inputs = TargetNavigationLoadInputs::no_loaded_browser_context(
            browser_context.page_storage_handles(),
            browser_context.renderer_runtime_owner_access(),
        );
        inputs.browser_context_id = Some(browser_context.id.clone());
        inputs.browser_identity_override =
            browser_context.effective_active_browser_identity_override_owned();
        inputs.navigator_identity_override =
            browser_context.effective_active_renderer_browser_identity_override_owned();
        inputs.huaibao_fingerprint_profile =
            browser_context.default_huaibao_fingerprint_profile_owned();
        inputs.memory_heap_size_limit = browser_context.default_memory_heap_size_limit();
        inputs.worker_global_count = browser_context.default_worker_global_count();
        inputs.canvas_backend = browser_context.default_canvas_backend();
        inputs.audio_rendering = browser_context.default_audio_rendering();
        inputs.rendering = browser_context.default_rendering();
        inputs.auto_advance_clock = browser_context.default_auto_advance_clock();
        inputs.country_environment = browser_context.default_country_environment_owned();
        inputs.http_proxy_override = browser_context.effective_active_http_proxy_override_owned();
        inputs.http_no_proxy_override =
            browser_context.effective_active_http_no_proxy_override_owned();
        inputs.tls_verify_host_override =
            browser_context.effective_active_tls_verify_host_override();
        inputs.document_start_scripts = browser_context.default_document_start_script_descriptors();
        inputs.extra_http_headers = browser_context.effective_extra_headers();
        inputs.viewport_surface = browser_context
            .default_emulated_device_metrics
            .as_ref()
            .map(|metrics| metrics.viewport_surface());
        inputs.document_activity = browser_context.active_document_activity();
        inputs.network_offline = browser_context.effective_active_network_offline();
        inputs
    }

    fn no_loaded_browser_context(
        page_handles: BrowserContextPageStorageHandles,
        renderer_runtime: RendererBrowserContextRuntimeOwnerAccess,
    ) -> Self {
        Self {
            auxiliary_document_response: None,
            redirect_chain: Vec::new(),
            redirect_headers: None,
            browser_context_id: None,
            storage_handles: TargetNavigationStorageHandles::from_page_handles(page_handles),
            root_frame_id: None,
            renderer_runtime,
            browser_identity_override: None,
            navigator_identity_override: None,
            huaibao_fingerprint_profile: None,
            memory_heap_size_limit: None,
            worker_global_count: None,
            canvas_backend: None,
            audio_rendering: false,
            rendering: Default::default(),
            auto_advance_clock: false,
            native_file_checksum: false,
            country_environment: None,
            http_proxy_override: None,
            http_no_proxy_override: None,
            tls_verify_host_override: None,
            navigation_initiator_url: None,
            navigation_request_metadata: None,
            navigation_request_origin: None,
            browser_navigation_kind: BrowserNavigationRequestKind::Navigate,
            infer_navigation_referrer: true,
            document_start_scripts: Vec::new(),
            runtime_bindings: Vec::new(),
            runtime_inspector_session_restore_snapshots: Vec::new(),
            extra_http_headers: Default::default(),
            script_execution_disabled: false,
            scrollbars_hidden: false,
            bypass_content_security_policy: false,
            emulated_media: Default::default(),
            viewport_surface: None,
            document_activity: Default::default(),
            network_offline: false,
            navigator_overrides: Default::default(),
            bypass_service_worker: false,
            cache_disabled: false,
            blocked_url_patterns: Vec::new(),
            fetch_subresource_interception: (false, None),
            permission_overrides: Vec::new(),
            main_document_commit_seed: None,
            session_history_position: None,
            document_replacement: None,
        }
    }

    pub(crate) fn without_inferred_referrer(mut self) -> Self {
        self.infer_navigation_referrer = false;
        self
    }

    pub(crate) fn with_browser_navigation_kind(
        mut self,
        kind: BrowserNavigationRequestKind,
    ) -> Self {
        self.browser_navigation_kind = kind;
        self
    }
}

