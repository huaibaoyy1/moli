use super::*;

/// Configuration copied into each Page-owned or standalone NavigationEngine.
#[derive(Debug, Clone)]
pub struct NavigationRuntimeConfig {
    pub(super) fetch_config: FetchConfig,
    pub(super) optional_resource_fetch_mask: OptionalResourceFetchMask,
    pub(super) subframe_loading_enabled: bool,
    pub(super) layout_configuration: LayoutConfiguration,
}

impl NavigationRuntimeConfig {
    pub fn new(
        fetch_config: FetchConfig,
        optional_resource_fetch_mask: OptionalResourceFetchMask,
        subframe_loading_enabled: bool,
        layout_policy: LayoutPolicy,
    ) -> Self {
        Self::new_with_layout_configuration(
            fetch_config,
            optional_resource_fetch_mask,
            subframe_loading_enabled,
            LayoutConfiguration {
                policy: layout_policy,
                ..LayoutConfiguration::default()
            },
        )
    }

    pub fn new_with_layout_configuration(
        fetch_config: FetchConfig,
        optional_resource_fetch_mask: OptionalResourceFetchMask,
        subframe_loading_enabled: bool,
        layout_configuration: LayoutConfiguration,
    ) -> Self {
        Self {
            fetch_config,
            optional_resource_fetch_mask,
            subframe_loading_enabled,
            layout_configuration,
        }
    }

    pub fn fetch_config(&self) -> &FetchConfig {
        &self.fetch_config
    }

    pub fn fetch_config_mut(&mut self) -> &mut FetchConfig {
        &mut self.fetch_config
    }

    pub fn optional_resource_fetch_mask(&self) -> OptionalResourceFetchMask {
        self.optional_resource_fetch_mask
    }

    pub fn subframe_loading_enabled(&self) -> bool {
        self.subframe_loading_enabled
    }

    pub fn layout_policy(&self) -> LayoutPolicy {
        self.layout_configuration.policy
    }

    pub fn scrollbars_hidden(&self) -> bool {
        self.layout_configuration.scrollbars_hidden
    }

    pub fn with_scrollbars_hidden(mut self, hidden: bool) -> Self {
        self.layout_configuration.scrollbars_hidden = hidden;
        self
    }

    pub fn layout_configuration(&self) -> LayoutConfiguration {
        self.layout_configuration
    }
}

impl Default for NavigationRuntimeConfig {
    fn default() -> Self {
        Self::new(
            FetchConfig::default(),
            OptionalResourceFetchMask::NONE,
            true,
            LayoutPolicy::default(),
        )
    }
}

impl From<&crate::config::BrowserConfig> for NavigationRuntimeConfig {
    fn from(config: &crate::config::BrowserConfig) -> Self {
        Self::new_with_layout_configuration(
            config.fetch().clone(),
            config.optional_resource_fetch_mask(),
            config.subframe_loading_enabled(),
            config.layout_configuration(),
        )
    }
}

#[derive(Debug, Clone)]
pub struct NavigationEngine {
    pub(super) fetch_config: FetchConfig,
    pub(super) page_network_policy: PageNetworkPolicy,
    pub(super) layout_configuration: LayoutConfiguration,
    pub(super) emulated_scrollbars_hidden: bool,
    pub(super) js_runtime: JsRuntime,
    pub(super) resource_runtime: Option<BrowserResourceRuntime>,
    pub(super) browser_context_access: RendererBrowserContextRuntimeOwnerAccess,
    pub(super) document_activity: moli_page_types::DocumentActivity,
    // Standalone engines share this last-drop owner. BrowserContext engines
    // leave it empty and borrow only the context's weak, bound access.
    pub(super) standalone_lifetime_owner: Option<Rc<NavigationEngineLifetimeOwner>>,
}

#[derive(Debug)]
pub(super) struct NavigationEngineLifetimeOwner {
    pub(super) js_runtime: Option<JsRuntime>,
    pub(super) browser_context_owner: RendererBrowserContextRuntimeOwner,
}

impl Drop for NavigationEngineLifetimeOwner {
    fn drop(&mut self) {
        if let Some(js_runtime) = self.js_runtime.take() {
            js_runtime.terminate_resource_producers_for_owner_shutdown();
            drop(js_runtime);
        }
        self.browser_context_owner.shutdown_and_join();
    }
}

impl Default for NavigationEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl NavigationEngine {
    pub(in crate::runtime) fn page_network_policy(&self) -> &PageNetworkPolicy {
        &self.page_network_policy
    }

    /// Reserves a renderer Page identity before the corresponding creation
    /// command is enqueued.
    ///
    /// A protocol owner can bind this identity to its pending target before
    /// parser or author-script output becomes publishable.
    pub fn reserve_page_for_creation(&self) -> moli_renderer_v8::RendererPageReservationToken {
        self.js_runtime.reserve_page_for_creation()
    }

    pub fn new() -> Self {
        Self::new_with_runtime_config(NavigationRuntimeConfig::default())
    }

    pub fn new_with_fetch_config(fetch_config: FetchConfig) -> Self {
        Self::new_with_runtime_config(NavigationRuntimeConfig::new(
            fetch_config,
            OptionalResourceFetchMask::NONE,
            true,
            LayoutPolicy::default(),
        ))
    }

    pub fn new_with_fetch_config_and_image_fetch_enabled(
        fetch_config: FetchConfig,
        image_fetch_enabled: bool,
    ) -> Self {
        let mask = if image_fetch_enabled {
            OptionalResourceFetchMask::IMAGE
        } else {
            OptionalResourceFetchMask::NONE
        };
        Self::new_with_fetch_config_and_resource_loading(fetch_config, mask, true)
    }

    pub fn new_with_fetch_config_and_resource_loading(
        fetch_config: FetchConfig,
        optional_resource_fetch_mask: OptionalResourceFetchMask,
        subframe_loading_enabled: bool,
    ) -> Self {
        Self::new_with_runtime_config(NavigationRuntimeConfig::new(
            fetch_config,
            optional_resource_fetch_mask,
            subframe_loading_enabled,
            LayoutPolicy::default(),
        ))
    }

    pub fn new_with_runtime_config(config: NavigationRuntimeConfig) -> Self {
        let resource_runtime = BrowserResourceRuntimeOwner::new(
            config.fetch_config(),
            new_shared_browser_cookie_store(),
        );
        let browser_context_owner =
            RendererBrowserContextRuntime::new_owned_with_service_worker_resource_store_and_browser_resource_runtime(
                moli_renderer_v8::new_shared_service_worker_resource_store(),
                resource_runtime,
            );
        let browser_context_access = browser_context_owner.owner_access();
        Self::new_with_runtime_config_and_browser_context_access_inner(
            config,
            browser_context_access,
            Some(browser_context_owner),
            None,
        )
        .expect("standalone browser context owner must remain live during construction")
    }

    pub fn new_with_fetch_config_and_browser_context_access(
        fetch_config: FetchConfig,
        browser_context_access: RendererBrowserContextRuntimeOwnerAccess,
        optional_resource_fetch_mask: OptionalResourceFetchMask,
        subframe_loading_enabled: bool,
    ) -> Result<Self> {
        Self::new_with_runtime_config_and_browser_context_access(
            NavigationRuntimeConfig::new(
                fetch_config,
                optional_resource_fetch_mask,
                subframe_loading_enabled,
                LayoutPolicy::default(),
            ),
            browser_context_access,
        )
    }

    pub fn new_with_runtime_config_and_browser_context_access(
        config: NavigationRuntimeConfig,
        browser_context_access: RendererBrowserContextRuntimeOwnerAccess,
    ) -> Result<Self> {
        Self::new_with_runtime_config_and_browser_context_access_inner(
            config,
            browser_context_access,
            None,
            None,
        )
    }

    pub fn new_for_pending_auxiliary_page(
        config: NavigationRuntimeConfig,
        browser_context_access: RendererBrowserContextRuntimeOwnerAccess,
        page: &moli_renderer_v8::RendererPendingAuxiliaryPage,
    ) -> Result<Self> {
        Self::new_with_runtime_config_and_browser_context_access_inner(
            config,
            browser_context_access,
            None,
            Some(page.renderer_runtime()),
        )
    }

    pub(super) fn new_with_runtime_config_and_browser_context_access_inner(
        config: NavigationRuntimeConfig,
        browser_context_access: RendererBrowserContextRuntimeOwnerAccess,
        standalone_browser_context_owner: Option<RendererBrowserContextRuntimeOwner>,
        existing_runtime: Option<JsRuntime>,
    ) -> Result<Self> {
        let NavigationRuntimeConfig {
            fetch_config,
            optional_resource_fetch_mask,
            subframe_loading_enabled,
            layout_configuration,
        } = config;
        let resource_runtime = browser_context_access
            .current_browser_resource_runtime()
            .map_err(|error| anyhow!("browser context resource owner unavailable: {error}"))?;
        let js_runtime = match existing_runtime {
            Some(runtime) => {
                anyhow::ensure!(
                    runtime
                        .browser_context_runtime()
                        .shares_state_with(&browser_context_access.runtime()),
                    "auxiliary Page cannot be adopted into a different browser context"
                );
                runtime
            }
            None => {
                JsRuntime::initialize_with_browser_context_owner_access(&browser_context_access)?
            }
        };
        js_runtime
            .renderer_owner_handle()
            .configure_layout_configuration(layout_configuration)?;
        let standalone_lifetime_owner = standalone_browser_context_owner.map(|owner| {
            Rc::new(NavigationEngineLifetimeOwner {
                js_runtime: Some(js_runtime.clone()),
                browser_context_owner: owner,
            })
        });
        Ok(Self {
            fetch_config,
            page_network_policy: PageNetworkPolicy::new(
                optional_resource_fetch_mask,
                subframe_loading_enabled,
                false,
            ),
            layout_configuration,
            emulated_scrollbars_hidden: false,
            js_runtime,
            resource_runtime: Some(resource_runtime),
            browser_context_access,
            document_activity: Default::default(),
            standalone_lifetime_owner,
        })
    }

    pub fn new_with_fetch_config_and_shared_renderer_owner(
        fetch_config: FetchConfig,
        renderer_owner_source: &Self,
        optional_resource_fetch_mask: OptionalResourceFetchMask,
        subframe_loading_enabled: bool,
    ) -> Result<Self> {
        Self::new_with_runtime_config_and_shared_renderer_owner(
            NavigationRuntimeConfig::new_with_layout_configuration(
                fetch_config,
                optional_resource_fetch_mask,
                subframe_loading_enabled,
                renderer_owner_source.layout_configuration,
            ),
            renderer_owner_source,
        )
    }

    pub fn new_with_runtime_config_and_shared_renderer_owner(
        config: NavigationRuntimeConfig,
        renderer_owner_source: &Self,
    ) -> Result<Self> {
        let NavigationRuntimeConfig {
            fetch_config,
            optional_resource_fetch_mask,
            subframe_loading_enabled,
            layout_configuration,
        } = config;
        renderer_owner_source
            .js_runtime
            .renderer_owner_handle()
            .configure_layout_configuration(layout_configuration)?;
        let resource_runtime = renderer_owner_source
            .browser_context_access
            .current_browser_resource_runtime()
            .map_err(|error| anyhow!("browser context resource owner unavailable: {error}"))?;
        Ok(Self {
            fetch_config,
            page_network_policy: PageNetworkPolicy::new(
                optional_resource_fetch_mask,
                subframe_loading_enabled,
                false,
            ),
            layout_configuration,
            emulated_scrollbars_hidden: false,
            js_runtime: renderer_owner_source.js_runtime.clone(),
            resource_runtime: Some(resource_runtime),
            browser_context_access: renderer_owner_source.browser_context_access.clone(),
            document_activity: Default::default(),
            standalone_lifetime_owner: renderer_owner_source.standalone_lifetime_owner.clone(),
        })
    }

    pub fn new_with_page_vm_document_isolate_for_diagnostics() -> Self {
        Self::new()
    }

    pub fn browser_context_runtime(&self) -> RendererBrowserContextRuntime {
        self.js_runtime.browser_context_runtime()
    }

    pub fn browser_context_owner_access(&self) -> RendererBrowserContextRuntimeOwnerAccess {
        self.browser_context_access.clone()
    }

    pub fn terminate_renderer_producers_for_owner_shutdown(&self) {
        self.js_runtime
            .terminate_resource_producers_for_owner_shutdown();
    }

    pub fn set_document_activity(&mut self, activity: moli_page_types::DocumentActivity) {
        self.document_activity = activity;
    }

    /// Seeds target-local scrollbar emulation before the next Document starts.
    pub fn set_emulated_scrollbars_hidden(&mut self, hidden: bool) {
        self.emulated_scrollbars_hidden = hidden;
    }

    #[cfg(debug_assertions)]
    pub fn document_isolate_accounting_for_diagnostics(
        &self,
    ) -> crate::page::RendererDocumentIsolateAccountingDiagnostics {
        self.js_runtime
            .document_isolate_accounting_for_diagnostics()
    }

    #[cfg(debug_assertions)]
    pub fn document_isolate_model_for_diagnostics(&self) -> &'static str {
        self.js_runtime.document_isolate_model_for_diagnostics()
    }

    pub fn renderer_owner_id_for_diagnostics(&self) -> u64 {
        self.js_runtime.renderer_owner_id_for_diagnostics()
    }

    pub fn shares_renderer_owner_with(&self, other: &Self) -> bool {
        self.js_runtime
            .shares_renderer_owner_with(&other.js_runtime)
    }

    pub fn set_renderer_output_transport_sender(
        &self,
        sender: crate::RendererOutputTransportSender,
    ) {
        self.js_runtime.set_renderer_output_transport_sender(sender);
    }

    pub fn fetch_config(&self) -> &FetchConfig {
        &self.fetch_config
    }

    pub fn runtime_config(&self) -> NavigationRuntimeConfig {
        NavigationRuntimeConfig::new_with_layout_configuration(
            self.fetch_config.clone(),
            self.optional_resource_fetch_mask(),
            self.subframe_loading_enabled(),
            self.layout_configuration,
        )
    }

    pub fn layout_policy(&self) -> LayoutPolicy {
        self.layout_configuration.policy
    }

    pub fn image_fetch_enabled(&self) -> bool {
        self.page_network_policy
            .optional_resource_fetch_mask()
            .contains(OptionalResourceFetchMask::IMAGE)
    }

    pub fn optional_resource_fetch_mask(&self) -> OptionalResourceFetchMask {
        self.page_network_policy.optional_resource_fetch_mask()
    }

    pub fn subframe_loading_enabled(&self) -> bool {
        self.page_network_policy.subframe_loading_enabled()
    }

    pub fn set_bypass_service_worker(&mut self, bypass: bool) {
        self.page_network_policy.set_bypass_service_worker(bypass);
    }

    pub fn set_cache_disabled(&mut self, disabled: bool) {
        self.page_network_policy.set_cache_disabled(disabled);
    }

    pub fn set_extra_http_headers(&mut self, headers: &moli_fetch::RequestHeaders) {
        self.page_network_policy.set_extra_http_headers(headers);
    }

    pub fn set_network_offline(&mut self, offline: bool) {
        self.page_network_policy.set_network_offline(offline);
    }

    pub fn set_blocked_url_patterns(&mut self, patterns: &[String]) {
        self.page_network_policy.set_blocked_url_patterns(patterns);
    }

    pub(super) fn ensure_resource_runtime(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
    ) -> Result<BrowserResourceRuntime> {
        let current_runtime = self
            .browser_context_access
            .current_browser_resource_runtime()
            .map_err(|error| anyhow!("browser context resource owner unavailable: {error}"))?;
        if self
            .resource_runtime
            .as_ref()
            .is_none_or(|cached| !cached.shares_state_with(&current_runtime))
        {
            // An ambient NavigationEngine cache is not a Document lease. Once
            // another wrapper replaces the context binding, its next request
            // must converge on that current runtime instead of reviving a
            // retired backend merely because the cookie-store Arc matches.
            self.resource_runtime = Some(current_runtime);
        }
        let should_rebuild = self.resource_runtime.as_ref().is_none_or(|runtime| {
            !Arc::ptr_eq(&runtime.cookie_store(), &cookie_store)
                || !runtime.matches_fetch_config(&self.fetch_config)
        });
        if should_rebuild {
            let registration = BrowserResourceRuntimeOwner::new(&self.fetch_config, cookie_store);
            let resource_runtime = self
                .browser_context_access
                .replace_owned(registration)
                .map_err(|error| anyhow!("browser context resource owner unavailable: {error}"))?;
            self.resource_runtime = Some(resource_runtime);
            self.browser_context_access.reap_retired_resource_runtimes();
        }
        Ok(self
            .resource_runtime
            .as_ref()
            .expect("resource runtime must exist after ensure")
            .clone())
    }

    pub(super) fn ensure_resource_request_client(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
    ) -> Result<ResourceRequestClient> {
        Ok(
            ResourceRequestClient::from_browser_resource_runtime_with_page_network_policy(
                self.ensure_resource_runtime(cookie_store)?,
                self.page_network_policy.clone(),
            ),
        )
    }

    pub(super) fn resource_request_client_for_committed_document(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
        expected_final_url: &Url,
        source: CommittedDocumentResourceSource,
    ) -> Result<ResourceRequestClient> {
        let CommittedDocumentResourceSource::Navigation(seed) = source else {
            let expected_runtime = self.ensure_resource_runtime(cookie_store)?;
            return Ok(
                ResourceRequestClient::from_browser_resource_runtime_with_page_network_policy(
                    expected_runtime,
                    self.page_network_policy.clone(),
                ),
            );
        };
        if seed.final_url() != expected_final_url {
            anyhow::bail!(
                "navigation commit seed final URL `{}` does not match committed Document `{expected_final_url}`",
                seed.final_url(),
            );
        }
        let committed_runtime = seed.browser_resource_runtime();
        if self
            .browser_context_access
            .validate_registered(&committed_runtime)
            .is_err()
            || !Arc::ptr_eq(&committed_runtime.cookie_store(), &cookie_store)
            || !committed_runtime.matches_fetch_config(&self.fetch_config)
        {
            anyhow::bail!(
                "navigation commit seed does not belong to the NavigationEngine browser resource runtime"
            );
        }
        // Another target sharing this BrowserContext may replace the ambient
        // transport binding while this request is in flight. The immutable
        // navigation seed remains the exact authority for the committed
        // Document as long as its runtime is still registered under this
        // owner and matches the target's captured policy.
        self.resource_runtime = Some(committed_runtime.clone());
        Ok(
            ResourceRequestClient::from_browser_resource_runtime_with_page_network_policy(
                committed_runtime,
                seed.page_network_policy(),
            ),
        )
    }

    pub fn resource_request_client(&self) -> Option<ResourceRequestClient> {
        self.resource_runtime.as_ref().map(|runtime| {
            ResourceRequestClient::from_browser_resource_runtime_with_page_network_policy(
                runtime.clone(),
                self.page_network_policy.clone(),
            )
        })
    }

    /// Adopts only the browser-level transport/cache runtime. The target keeps
    /// its own Page network policy.
    pub fn adopt_registered_resource_runtime(
        &mut self,
        resource_runtime: BrowserResourceRuntime,
    ) -> Result<()> {
        self.browser_context_access
            .adopt_registered(resource_runtime.clone())
            .map_err(|error| anyhow!("browser context resource owner unavailable: {error}"))?;
        self.resource_runtime = Some(resource_runtime);
        self.browser_context_access.reap_retired_resource_runtimes();
        Ok(())
    }

    pub(super) fn ensure_resource_runtime_ready(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
    ) -> Result<()> {
        self.ensure_resource_runtime(cookie_store).map(|_| ())
    }

    pub fn ensure_resource_runtime_ready_for_navigation_storage(
        &mut self,
        storage: NavigationResourceStorageHandles,
    ) -> Result<()> {
        self.ensure_resource_runtime_ready(storage.cookie_store)
    }

    pub(super) fn ensure_resource_request_client_clone(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
    ) -> Result<ResourceRequestClient> {
        self.ensure_resource_request_client(cookie_store)
    }

    pub(super) fn rebuild_resource_request_client(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
    ) -> Result<ResourceRequestClient> {
        // Rebuild is an explicit transport/config replacement, not an
        // `ensure` cache miss. The cookie-store identity may be unchanged when
        // CDP updates only user agent, proxy, TLS, or another FetchConfig
        // field, so consulting the current binding here would incorrectly
        // preserve the old backend.
        let resource_runtime = self
            .browser_context_access
            .replace_owned(BrowserResourceRuntimeOwner::new(
                &self.fetch_config,
                cookie_store,
            ))
            .map_err(|error| anyhow!("browser context resource owner unavailable: {error}"))?;
        self.resource_runtime = Some(resource_runtime.clone());
        self.browser_context_access.reap_retired_resource_runtimes();
        Ok(
            ResourceRequestClient::from_browser_resource_runtime_with_page_network_policy(
                resource_runtime,
                self.page_network_policy.clone(),
            ),
        )
    }

    pub fn rebuild_resource_request_client_for_navigation_storage(
        &mut self,
        storage: NavigationResourceStorageHandles,
    ) -> Result<ResourceRequestClient> {
        self.rebuild_resource_request_client(storage.cookie_store)
    }

    pub(super) fn ensure_cookie_store(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
    ) -> Result<SharedBrowserCookieStore> {
        Ok(self.ensure_resource_runtime(cookie_store)?.cookie_store())
    }

    pub(super) fn navigation_resource_loader(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
        requested_url: Url,
        cancel_handle: FetchCancelHandle,
    ) -> Result<NavigationResourceLoader> {
        Ok(NavigationResourceLoader::new_with_cancel_handle(
            self.ensure_resource_request_client(cookie_store)?,
            requested_url,
            moli_renderer_v8::network::RendererResourceTaskRunner::from_current_tokio()?,
            cancel_handle,
        ))
    }

    pub fn ensure_cookie_store_for_navigation_storage(
        &mut self,
        storage: NavigationResourceStorageHandles,
    ) -> Result<SharedBrowserCookieStore> {
        self.ensure_cookie_store(storage.cookie_store)
    }

    pub(super) async fn fetch_navigation_response_async(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
        initiator_url: Option<&Url>,
        browser_navigation_kind: BrowserNavigationRequestKind,
        infer_referrer_from_initiator: bool,
        request_metadata: Option<moli_fetch::SubresourceRequestMetadata>,
        request_origin: Option<moli_url::WebOrigin>,
        method: &str,
        raw_url: &str,
        body: Option<Vec<u8>>,
        request_headers: moli_fetch::RequestHeaders,
        auth: Option<SubresourceAuthCredentials>,
    ) -> Result<NetworkFetchResult<NavigationResponse>> {
        let mut request = Request::new_browser_bytes(
            method,
            raw_url,
            body,
            request_headers,
            request_origin.unwrap_or_else(|| {
                initiator_url.map_or(moli_url::WebOrigin::Opaque, moli_url::WebOrigin::from_url)
            }),
        )
        .map(|request| {
            let request = request.with_top_level_navigation_cookie_context();
            let mut request = request.with_browser_navigation_kind(browser_navigation_kind);
            if !infer_referrer_from_initiator {
                request = request.without_inferred_referrer();
            }
            if let Some(metadata) = request_metadata {
                request = request.with_subresource_request_metadata(metadata);
            }
            if let Some(initiator_url) = initiator_url {
                request.with_initiator_url(initiator_url)
            } else {
                request
            }
        })
        .context("failed to build request")?;
        request.set_auth(auth.map(Into::into));
        let navigation_loader = self.navigation_resource_loader(
            cookie_store,
            request.url.clone(),
            FetchCancelHandle::new(),
        )?;
        navigation_loader
            .fetch_with_network_metadata(request)
            .await
            .map(|result| result.map_response(NavigationResponse::from))
    }

    pub async fn fetch_navigation_response_with_storage_async(
        &mut self,
        storage: NavigationResourceStorageHandles,
        initiator_url: Option<&Url>,
        browser_navigation_kind: BrowserNavigationRequestKind,
        infer_referrer_from_initiator: bool,
        request_metadata: Option<moli_fetch::SubresourceRequestMetadata>,
        request_origin: Option<moli_url::WebOrigin>,
        method: &str,
        raw_url: &str,
        body: Option<String>,
        request_headers: moli_fetch::RequestHeaders,
        auth: Option<SubresourceAuthCredentials>,
    ) -> Result<NetworkFetchResult<NavigationResponse>> {
        let cookie_store = storage.into_cookie_store();
        self.fetch_navigation_response_async(
            cookie_store,
            initiator_url,
            browser_navigation_kind,
            infer_referrer_from_initiator,
            request_metadata,
            request_origin,
            method,
            raw_url,
            body.map(String::into_bytes),
            request_headers,
            auth,
        )
        .await
    }

    pub(super) async fn fetch_navigation_streaming_raw_response_async(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
        initiator_url: Option<&Url>,
        browser_navigation_kind: BrowserNavigationRequestKind,
        infer_referrer_from_initiator: bool,
        request_metadata: Option<moli_fetch::SubresourceRequestMetadata>,
        request_origin: Option<moli_url::WebOrigin>,
        method: &str,
        raw_url: &str,
        body: Option<Vec<u8>>,
        request_headers: moli_fetch::RequestHeaders,
        auth: Option<SubresourceAuthCredentials>,
        cancel_handle: FetchCancelHandle,
    ) -> Result<NavigationStreamingRawResponse> {
        let mut request = Request::new_browser_bytes(
            method,
            raw_url,
            body,
            request_headers,
            request_origin.unwrap_or_else(|| {
                initiator_url.map_or(moli_url::WebOrigin::Opaque, moli_url::WebOrigin::from_url)
            }),
        )
        .map(|request| {
            let request = request.with_top_level_navigation_cookie_context();
            let mut request = request.with_browser_navigation_kind(browser_navigation_kind);
            if !infer_referrer_from_initiator {
                request = request.without_inferred_referrer();
            }
            if let Some(metadata) = request_metadata {
                request = request.with_subresource_request_metadata(metadata);
            }
            if let Some(initiator_url) = initiator_url {
                request.with_initiator_url(initiator_url)
            } else {
                request
            }
        })
        .context("failed to build request")?;
        request.set_auth(auth.map(Into::into));
        let navigation_loader =
            self.navigation_resource_loader(cookie_store, request.url.clone(), cancel_handle)?;
        let service_worker_fetch = self
            .browser_context_runtime()
            .fetch_service_worker_main_resource_for_navigation(&request, &navigation_loader)
            .await?;
        let RendererServiceWorkerMainResourceFetch {
            reserved_client,
            response,
        } = service_worker_fetch;
        if let Some(response) = response {
            navigation_loader.note_service_worker_response_ready()?;
            let final_url = response.final_url.clone();
            return Ok(NavigationStreamingRawResponse {
                fetch_result: NetworkFetchResult::without_request_observation(
                    streaming_raw_response_from_navigation_response(response)?,
                ),
                reserved_service_worker_client: reserved_client,
                document_fetch_context_seed: navigation_loader.commit(final_url)?,
            });
        }
        let fetch_result = navigation_loader
            .fetch_raw_stream_with_network_metadata(request)
            .await?;
        let final_url = fetch_result.response().final_url.clone();
        Ok(NavigationStreamingRawResponse {
            fetch_result,
            reserved_service_worker_client: reserved_client,
            document_fetch_context_seed: navigation_loader.commit(final_url)?,
        })
    }

    pub async fn fetch_navigation_streaming_raw_response_with_storage_async(
        &mut self,
        storage: NavigationResourceStorageHandles,
        initiator_url: Option<&Url>,
        browser_navigation_kind: BrowserNavigationRequestKind,
        infer_referrer_from_initiator: bool,
        request_metadata: Option<moli_fetch::SubresourceRequestMetadata>,
        request_origin: Option<moli_url::WebOrigin>,
        method: &str,
        raw_url: &str,
        body: Option<String>,
        request_headers: moli_fetch::RequestHeaders,
        auth: Option<SubresourceAuthCredentials>,
    ) -> Result<NavigationStreamingRawResponse> {
        let cookie_store = storage.into_cookie_store();
        self.fetch_navigation_streaming_raw_response_async(
            cookie_store,
            initiator_url,
            browser_navigation_kind,
            infer_referrer_from_initiator,
            request_metadata,
            request_origin,
            method,
            raw_url,
            body.map(String::into_bytes),
            request_headers,
            auth,
            FetchCancelHandle::new(),
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn fetch_navigation_streaming_raw_response_bytes_with_storage_async(
        &mut self,
        storage: NavigationResourceStorageHandles,
        initiator_url: Option<&Url>,
        browser_navigation_kind: BrowserNavigationRequestKind,
        infer_referrer_from_initiator: bool,
        request_metadata: Option<moli_fetch::SubresourceRequestMetadata>,
        request_origin: Option<moli_url::WebOrigin>,
        method: &str,
        raw_url: &str,
        body: Option<Vec<u8>>,
        request_headers: moli_fetch::RequestHeaders,
        auth: Option<SubresourceAuthCredentials>,
        cancel_handle: FetchCancelHandle,
    ) -> Result<NavigationStreamingRawResponse> {
        let cookie_store = storage.into_cookie_store();
        self.fetch_navigation_streaming_raw_response_async(
            cookie_store,
            initiator_url,
            browser_navigation_kind,
            infer_referrer_from_initiator,
            request_metadata,
            request_origin,
            method,
            raw_url,
            body,
            request_headers,
            auth,
            cancel_handle,
        )
        .await
    }

    pub fn ensure_navigation_response_status(
        &self,
        raw_url: &str,
        status: u16,
        allow_auth_challenge: bool,
    ) -> Result<()> {
        ensure_http_status_success(raw_url, status, allow_auth_challenge)
            .map_err(|error| anyhow!(error.to_string()))
    }

    pub async fn reset_resource_runtime_async(&mut self, loaded_page: Option<&mut Page>) {
        self.resource_runtime = None;
        self.browser_context_access.reap_retired_resource_runtimes();
        if let Some(page) = loaded_page {
            let _ = page.retire_document_resource_authorities_async().await;
            self.browser_context_access.reap_retired_resource_runtimes();
        }
    }

    pub fn reset_resource_runtime_without_loaded_page(&mut self) {
        self.resource_runtime = None;
        self.browser_context_access.reap_retired_resource_runtimes();
    }

    pub(super) async fn rebuild_resource_runtime_for_page_async(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
        loaded_page: Option<&mut Page>,
    ) -> Result<()> {
        let resource_runtime = self
            .rebuild_resource_request_client(cookie_store)?
            .browser_resource_runtime();
        if let Some(page) = loaded_page {
            let replacement = page
                .replace_browser_resource_runtime_async(&resource_runtime)
                .await;
            // The Page drops its old document authority at the completion
            // boundary. Reap after either terminal outcome; a still-live old
            // authority simply keeps its owner registered.
            self.browser_context_access.reap_retired_resource_runtimes();
            replacement?;
        }
        Ok(())
    }

    pub async fn rebuild_resource_runtime_for_page_with_storage_async(
        &mut self,
        storage: NavigationResourceStorageHandles,
        loaded_page: Option<&mut Page>,
    ) -> Result<()> {
        self.rebuild_resource_runtime_for_page_async(storage.into_cookie_store(), loaded_page)
            .await
    }

    pub fn set_tls_verify_host(&mut self, enabled: bool) {
        self.fetch_config.set_tls_verify_host(enabled);
    }

    pub fn tls_verify_host(&self) -> bool {
        self.fetch_config.tls_verify_host()
    }

    pub fn set_user_agent_override(&mut self, user_agent: impl Into<String>) {
        self.fetch_config.set_user_agent(user_agent);
    }

    pub fn set_browser_identity_override(
        &mut self,
        browser_identity: moli_browser_profile::BrowserIdentityProfile,
    ) {
        self.fetch_config.set_browser_identity(browser_identity);
    }

    pub fn set_http_proxy_override(&mut self, proxy: Option<String>) {
        self.fetch_config.set_http_proxy(proxy);
    }

    pub fn set_http_no_proxy_override(&mut self, no_proxy: Option<String>) {
        self.fetch_config.set_http_no_proxy(no_proxy);
    }
}

