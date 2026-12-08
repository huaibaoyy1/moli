impl BrowserContext {
    pub(crate) fn active_page_target(&self) -> &PageTargetHost {
        self.page_targets
            .active()
            .expect("BrowserContext has no active page target")
    }

    pub(crate) fn active_page_target_mut(&mut self) -> &mut PageTargetHost {
        self.page_targets
            .active_mut()
            .expect("BrowserContext has no active page target")
    }

    /// Parks a dialog only until the matching lightweight-popup target obtains
    /// a concrete protocol attachment.
    ///
    /// This is not a generic activity backlog: every value owns one popup id
    /// and one one-shot renderer completion. Removing the browser context or
    /// forgetting the popup mapping drops and dismisses the value.
    pub(crate) fn park_pending_popup_javascript_dialog(
        &mut self,
        dialog: TargetPreparedJavaScriptDialog,
    ) {
        let popup_id = dialog
            .popup_id()
            .expect("only lightweight-popup dialogs may enter popup attachment residence");
        self.pending_popup_javascript_dialogs
            .entry(popup_id)
            .or_default()
            .push(dialog);
    }

    pub(crate) fn take_pending_popup_javascript_dialogs(
        &mut self,
        popup_id: u64,
    ) -> Vec<TargetPreparedJavaScriptDialog> {
        self.pending_popup_javascript_dialogs
            .remove(&popup_id)
            .unwrap_or_default()
    }

    pub(crate) fn dismiss_pending_popup_javascript_dialogs(&mut self, popup_id: u64) {
        drop(self.take_pending_popup_javascript_dialogs(popup_id));
    }

    pub fn new(id: String) -> Self {
        Self::new_with_initial_cookies(id, Vec::new())
    }

    #[cfg(test)]
    pub(crate) fn new_with_page_for_test(
        id: impl Into<String>,
        target_id: impl Into<String>,
    ) -> Self {
        let mut context = Self::new(id.into());
        context.set_active_target_id(target_id);
        context
    }

    pub(crate) fn new_with_initial_cookies(
        id: String,
        initial_cookies: impl IntoIterator<Item = StoredCookie>,
    ) -> Self {
        Self::new_with_storage_partition_and_http_cache(
            id,
            BrowserContextStoragePartitionHandles::with_initial_cookies(initial_cookies),
            None,
            None,
        )
    }

    pub(crate) fn new_ephemeral_with_storage_partition_handles(
        id: String,
        partition: BrowserContextStoragePartitionHandles,
        http_cache_root: Option<PathBuf>,
        http_cache_max_bytes: Option<u64>,
    ) -> Self {
        let storage_partition = BrowserContextStoragePartitionIdentity::ephemeral(id.as_str());
        Self::new_with_storage_partition_and_storage_partition_identity(
            id,
            partition,
            http_cache_root,
            http_cache_max_bytes,
            storage_partition,
        )
    }

    pub(crate) fn new_ephemeral_with_http_cache(
        id: String,
        http_cache_root: Option<PathBuf>,
        http_cache_max_bytes: Option<u64>,
    ) -> Self {
        Self::new_ephemeral_with_storage_partition_handles(
            id,
            BrowserContextStoragePartitionHandles::memory(),
            http_cache_root,
            http_cache_max_bytes,
        )
    }

    pub(crate) fn new_with_storage_partition_and_http_cache(
        id: String,
        partition: BrowserContextStoragePartitionHandles,
        http_cache_root: Option<PathBuf>,
        http_cache_max_bytes: Option<u64>,
    ) -> Self {
        Self::new_with_storage_partition_and_storage_partition_identity(
            id,
            partition,
            http_cache_root,
            http_cache_max_bytes,
            BrowserContextStoragePartitionIdentity::profile_backed_default(),
        )
    }

    pub(crate) fn new_with_storage_partition_handles_and_http_cache(
        id: String,
        partition: BrowserContextStoragePartitionHandles,
        http_cache_root: Option<PathBuf>,
        http_cache_max_bytes: Option<u64>,
    ) -> Self {
        Self::new_with_storage_partition_and_http_cache(
            id,
            partition,
            http_cache_root,
            http_cache_max_bytes,
        )
    }

    fn new_with_storage_partition_and_storage_partition_identity(
        id: String,
        partition: BrowserContextStoragePartitionHandles,
        http_cache_root: Option<PathBuf>,
        http_cache_max_bytes: Option<u64>,
        identity: BrowserContextStoragePartitionIdentity,
    ) -> Self {
        let storage_partition = BrowserContextStoragePartition::new(identity, partition);

        Self {
            id,
            storage_partition,
            page_targets: PageTargetRegistry::default(),
            window_is_focused: true,
            named_auxiliary_targets: Default::default(),
            default_document_cookie_manager_surface: BrowserContextCookieManagerSurface::default(),
            target_opener_ids: HashMap::new(),
            target_opener_frame_ids: HashMap::new(),
            target_can_access_opener: HashSet::new(),
            target_popup_ids: HashMap::new(),
            pending_popup_javascript_dialogs: HashMap::new(),
            shared_worker_targets: BTreeMap::new(),
            dedicated_worker_targets: BTreeMap::new(),
            service_worker_targets: BTreeMap::new(),
            service_worker_domain_sessions: BTreeSet::new(),
            default_extra_headers: Default::default(),
            global_extra_headers: Default::default(),
            default_browser_identity: super::BaseBrowserIdentityOverrideState::default(),
            default_huaibao_fingerprint_profile: None,
            default_memory_heap_size_limit: None,
            default_worker_global_count: None,
            default_canvas_backend: None,
            default_auto_advance_clock: false,
            default_audio_rendering: false,
            default_rendering: Default::default(),
            default_native_file_checksum: false,
            default_country_environment: None,
            environment_owner: Default::default(),
            default_network_conditions: None,
            default_geolocation_override: None,
            global_network_conditions: None,
            global_geolocation_override: None,
            global_cache_disabled: false,
            default_http_proxy_override: None,
            default_http_no_proxy_override: None,
            default_tls_verify_host_override: None,
            proxy_autoconfig_url: None,
            proxy_socks_version: None,
            default_emulated_device_metrics: None,
            next_default_document_start_script_id: 0,
            default_document_start_scripts: Vec::new(),
            storage_quota_overrides: HashMap::new(),
            http_cache_root,
            http_cache_max_bytes,
            page_navigation_runtime_config: None,
            renderer_output_transport_sender: None,
            renderer_runtime_owner: Some(RendererBrowserContextRuntime::new()),
        }
    }

    pub(crate) fn new_page_navigation_engine_for_auxiliary(
        &self,
        config: NavigationRuntimeConfig,
        pending: Option<&moli_core::page::RendererPendingAuxiliaryPage>,
    ) -> NavigationEngine {
        let engine = match pending {
            Some(page) => NavigationEngine::new_for_pending_auxiliary_page(
                config,
                self.renderer_runtime_owner_access(),
                page,
            ),
            None => NavigationEngine::new_with_runtime_config_and_browser_context_access(
                config,
                self.renderer_runtime_owner_access(),
            ),
        }
        .expect("live BrowserContext owner must accept a page engine");
        if let Some(sender) = self.renderer_output_transport_sender.clone() {
            self.renderer_runtime()
                .delegate_auxiliary_document_responses_to_browser();
            engine.set_renderer_output_transport_sender(sender);
        }
        engine
    }

    pub(crate) fn bind_page_navigation_engines(
        &mut self,
        config: NavigationRuntimeConfig,
        renderer_output_transport_sender: Option<moli_core::RendererOutputTransportSender>,
    ) {
        self.page_navigation_runtime_config = Some(config.clone());
        self.renderer_output_transport_sender = renderer_output_transport_sender;
        if self.renderer_output_transport_sender.is_some() {
            self.renderer_runtime()
                .delegate_auxiliary_document_responses_to_browser();
        }

        let renderer_runtime = self.renderer_runtime_owner_access();
        let sender = self.renderer_output_transport_sender.clone();
        for host in self.page_targets.iter_mut() {
            if host.navigation_engine().is_some() {
                continue;
            }
            let engine = match host.runtime_slot.pending_auxiliary_page() {
                Some(page) => NavigationEngine::new_for_pending_auxiliary_page(
                    config.clone(),
                    renderer_runtime.clone(),
                    page,
                ),
                None => NavigationEngine::new_with_runtime_config_and_browser_context_access(
                    config.clone(),
                    renderer_runtime.clone(),
                ),
            }
            .expect("live BrowserContext owner must accept a page engine");
            if let Some(sender) = sender.clone() {
                engine.set_renderer_output_transport_sender(sender);
            }
            host.install_navigation_engine(engine);
        }
    }

    pub(crate) fn set_renderer_output_transport_sender(
        &mut self,
        sender: moli_core::RendererOutputTransportSender,
    ) {
        self.renderer_runtime()
            .delegate_auxiliary_document_responses_to_browser();
        self.renderer_output_transport_sender = Some(sender.clone());
        for host in self.page_targets.iter() {
            if let Some(engine) = host.navigation_engine() {
                engine.set_renderer_output_transport_sender(sender.clone());
            }
        }
    }

    pub(crate) fn page_navigation_engine(&self, target_id: &str) -> Option<&NavigationEngine> {
        self.page_target(target_id)?.navigation_engine()
    }

    pub(crate) fn page_navigation_engine_mut(
        &mut self,
        target_id: &str,
    ) -> Option<&mut NavigationEngine> {
        self.page_target_mut(target_id)?.navigation_engine_mut()
    }

    pub(crate) fn renderer_runtime(&self) -> RendererBrowserContextRuntime {
        self.renderer_runtime_owner
            .as_ref()
            .expect("BrowserContext renderer owner was already taken for teardown")
            .handle()
    }

    pub(crate) fn renderer_runtime_owner_access(&self) -> RendererBrowserContextRuntimeOwnerAccess {
        self.renderer_runtime_owner
            .as_ref()
            .expect("BrowserContext renderer owner was already taken for teardown")
            .owner_access()
    }

    pub(crate) fn take_renderer_runtime_owner_for_teardown(
        &mut self,
    ) -> Option<RendererBrowserContextRuntimeOwner> {
        self.renderer_runtime_owner.take()
    }

    pub(crate) fn routes_renderer_browser_context_runtime(
        &self,
        runtime_id: moli_core::RendererBrowserContextRuntimeId,
    ) -> bool {
        self.renderer_runtime().id() == runtime_id
    }

    pub(crate) fn target_id_for_renderer_owner_local_host_id(
        &self,
        owner_local_host_id: moli_core::RendererOwnerLocalHostId,
    ) -> Option<String> {
        if self
            .loaded_page()
            .is_some_and(|page| page.renderer_owner_local_host_id() == owner_local_host_id)
        {
            return self.active_target_id_owned();
        }
        self.background_targets().find_map(|target| {
            target
                .loaded_page()
                .is_some_and(|page| page.renderer_owner_local_host_id() == owner_local_host_id)
                .then(|| target.target_id().to_owned())
        })
    }

    pub(crate) fn moli_memory_diagnostics(&self) -> Value {
        let target_infos = self.devtools_target_infos();
        let loaded_document_page_count = self.loaded_document_page_count();
        let pending_document_page_build_count = self.pending_document_page_build_count();
        let loaded_document_renderer_owner_count = self
            .loaded_document_renderer_owner_ids_for_diagnostics()
            .len();
        let estimated_document_isolate_count =
            self.loaded_document_isolate_ids_for_diagnostics().len()
                + pending_document_page_build_count;
        let page_target_pending_inspector_await_count =
            self.page_target_pending_inspector_await_count_for_diagnostics();
        let shared_worker_target_pending_inspector_await_count =
            self.shared_worker_target_pending_inspector_await_count_for_diagnostics();
        let service_worker_target_pending_inspector_await_count =
            self.service_worker_target_pending_inspector_await_count_for_diagnostics();
        let active_target = self.page_targets.active();
        let runtime_session_diagnostics = active_target
            .map(|target| {
                let primary = target.devtools_sessions.primary();
                let attached_pending_inspector_await_count: usize = target
                    .devtools_sessions
                    .attached_states()
                    .map(DevToolsSessionState::pending_inspector_await_count)
                    .sum();
                json!({
                    "runtimeEnabled": primary.runtime_session_state.runtime_frontend_enabled,
                    "inspectorEnabled": primary.runtime_session_state.inspector_enabled,
                    "inspectorTargetCrashedDelivered": primary.runtime_session_state.inspector_target_crashed_delivered(),
                    "profilerCommandStateSource": "renderer-v8-inspector-agent",
                    "v8InspectorStateBytes": primary.inspector_session_state.v8_state.as_ref().map_or(0, |state| state.len()),
                    "attachedDevToolsSessionStateCount": target.devtools_sessions.attached_len(),
                    "pendingInspectorAwaitCount": target.devtools_sessions.pending_inspector_await_count(),
                    "primaryPendingInspectorAwaitCount": primary.pending_inspector_await_count(),
                    "attachedPendingInspectorAwaitCount": attached_pending_inspector_await_count,
                })
            })
            .unwrap_or(Value::Null);
        let page_session_diagnostics = active_target
            .map(|target| {
                let primary = target.devtools_sessions.primary();
                json!({
                    "pageLifecycleEvents": primary.page_session_state.page_lifecycle_events,
                    "logEnabled": primary.page_session_state.log_enabled,
                    "consoleEnabled": primary.console_output_session_state.console_enabled,
                    "performanceEnabled": primary
                        .page_session_state
                        .performance
                        .enabled(),
                    "performanceTimeDomain": primary
                        .page_session_state
                        .performance
                        .time_domain()
                        .as_str(),
                    "pageFontFamilyCount": primary.page_session_state.page_font_families.len(),
                })
            })
            .unwrap_or(Value::Null);
        let target_host_state_diagnostics = json!({
            "targetHostCount": self.page_targets.len(),
            "pageSessionStateCount": self.page_targets.iter()
                .filter(|target| target.has_non_default_session_state())
                .count(),
            "targetOwnerStateWithPendingInspectorAwaitCount": self.page_targets.iter()
                .filter(|target| target.has_pending_inspector_awaits())
                .count(),
            "pendingInspectorAwaitCount": self.page_targets.iter()
                .map(|target| target.pending_inspector_await_count())
                .sum::<usize>(),
            "nonEmptyFetchStateCount": self.page_targets.iter()
                .filter(|target| !target.fetch_owner.pending_state().is_empty())
                .count(),
            "ownerStates": self.page_targets.iter().map(|target| json!({
                "targetId": target.target_id(),
                "ownerState": target.owner_state.moli_memory_diagnostics(),
            })).collect::<Vec<_>>(),
        });
        json!({
            "id": self.id,
            "storagePartition": {
                "kind": self.storage_partition_kind_label(),
                "id": self.storage_partition_id(),
            },
            "hasActiveTarget": self.has_active_target(),
            "activeTargetId": self.active_target_id(),
            "hasActiveSession": self.has_active_session(),
            "activeLoadedPage": self.has_loaded_page(),
            "activePageAttachment": self.page_attachment_id().map(|attachment_id| json!({
                "id": attachment_id.get(),
                "targetId": self.active_target_id(),
            })),
            "backgroundTargetCount": self.background_target_count(),
            "backgroundLoadedPageCount": self
                .background_targets()
                .filter(|target| target.has_loaded_page())
                .count(),
            "targetInfoCount": target_infos.len(),
            "attachedTargetInfoCount": target_infos
                .iter()
                .filter(|info| info.attached)
                .count(),
            "attachedTargetSessionCount": self
                .page_targets
                .iter()
                .map(|target| target.devtools_sessions.attached_len())
                .sum::<usize>(),
            "targetOpenerCount": self.target_opener_ids.len(),
            "targetOpenerFrameCount": self.target_opener_frame_ids.len(),
            "targetCanAccessOpenerCount": self.target_can_access_opener.len(),
            "targetWindowNameCount": self.named_auxiliary_targets.len(),
            "defaultDocumentStartScriptCount": self.default_document_start_scripts.len(),
            "domRemoteObjectNodeCacheCount": active_target
                .map_or(0, |target| target.dom_remote_object_node_cache.len()),
            "sharedWorkerTargetCount": self.shared_worker_targets.len(),
            "serviceWorkerTargetCount": self.service_worker_targets.len(),
            "pendingInspectorAwaitCount": page_target_pending_inspector_await_count
                + shared_worker_target_pending_inspector_await_count
                + service_worker_target_pending_inspector_await_count,
            "pageTargetPendingInspectorAwaitCount": page_target_pending_inspector_await_count,
            "pageTargetWithPendingInspectorAwaitCount": self
                .page_target_with_pending_inspector_await_count_for_diagnostics(),
            "sharedWorkerTargetPendingInspectorAwaitCount": shared_worker_target_pending_inspector_await_count,
            "sharedWorkerTargetWithPendingInspectorAwaitCount": self
                .shared_worker_target_with_pending_inspector_await_count_for_diagnostics(),
            "serviceWorkerTargetPendingInspectorAwaitCount": service_worker_target_pending_inspector_await_count,
            "serviceWorkerTargetWithPendingInspectorAwaitCount": self
                .service_worker_target_with_pending_inspector_await_count_for_diagnostics(),
            "isolateScope": {
                "documentPageAccountingModel": "distinct-loaded-isolates-plus-pending-pages",
                "loadedDocumentPageCount": loaded_document_page_count,
                "loadedDocumentRendererOwnerCount": loaded_document_renderer_owner_count,
                "pendingDocumentPageBuildCount": pending_document_page_build_count,
                "estimatedDocumentIsolateCount": estimated_document_isolate_count,
                "sharedWorkerTargetCount": self.shared_worker_targets.len(),
                "serviceWorkerTargetCount": self.service_worker_targets.len(),
                "browserContextRuntime": self.renderer_runtime().moli_memory_diagnostics(),
            },
            "runtimeSession": runtime_session_diagnostics,
            "pageSession": page_session_diagnostics,
            "activeRuntimeSlot": active_target
                .map(|target| target.runtime_slot.moli_memory_diagnostics()),
            "activeFetch": active_target
                .map(|target| target.fetch_owner.moli_memory_diagnostics()),
            "activeOwnerState": active_target
                .map(|target| target.owner_state.moli_memory_diagnostics()),
            "targetHosts": target_host_state_diagnostics,
        })
    }

    pub(crate) fn loaded_document_page_count(&self) -> usize {
        self.page_targets
            .iter()
            .filter(|target| target.has_loaded_page())
            .count()
    }

    pub(crate) fn pending_document_page_build_count(&self) -> usize {
        self.page_targets
            .iter()
            .filter(|target| {
                target
                    .runtime_slot()
                    .has_pending_initial_document_page_build()
            })
            .count()
    }

    pub(crate) fn target_has_pending_initial_document_page_build(&self, target_id: &str) -> bool {
        self.page_target(target_id).is_some_and(|target| {
            target
                .runtime_slot()
                .has_pending_initial_document_page_build()
        })
    }

    pub(crate) fn target_transient_no_page_reason_for_protocol_output(
        &self,
        target_id: &str,
    ) -> Option<&'static str> {
        self.page_target(target_id).and_then(|target| {
            target
                .runtime_slot()
                .transient_no_page_reason_for_protocol_output()
        })
    }

    pub(crate) fn assert_target_materialized_initial_empty_document_has_page(
        &self,
        target_id: &str,
    ) -> Result<(), String> {
        let Some(target) = self.page_target(target_id) else {
            return Ok(());
        };
        materialized_initial_empty_document_missing_page_error(
            target_id,
            &target.owner_state,
            target.has_loaded_page(),
        )
        .map_or(Ok(()), Err)
    }

    pub(crate) fn can_install_current_initial_empty_document_page(&self, target_id: &str) -> bool {
        let Some(target) = self.page_target(target_id) else {
            return false;
        };
        !target.has_loaded_page()
            && target
                .owner_state
                .can_install_current_initial_empty_document_page()
    }

    /// Reports whether one exact Page target is still on its materialized
    /// initial empty Document and has a non-empty target URL left to load.
    ///
    /// This target-addressed query is used when the last debugger barrier is
    /// released by detaching its session, after that session can no longer be
    /// used as a routing key.
    pub(crate) fn target_needs_initial_document_navigation(&self, target_id: &str) -> bool {
        let Some(target) = self.page_target(target_id) else {
            return false;
        };
        let owner_state = &target.owner_state;
        let Some(initial_url) = owner_state.initial_empty_document_url_if_current() else {
            return false;
        };
        target.target_url() != initial_url
            && !owner_state.initial_empty_document_pending_cross_document_navigation()
    }

    pub(crate) fn loaded_document_isolate_ids_for_diagnostics(&self) -> HashSet<usize> {
        self.loaded_pages_for_diagnostics()
            .map(moli_core::page::Page::document_isolate_identity_for_diagnostics)
            .collect()
    }

    pub(crate) fn loaded_document_renderer_owner_ids_for_diagnostics(&self) -> HashSet<u64> {
        let mut owner_ids = HashSet::new();
        if let Some(page) = self.loaded_page() {
            owner_ids.insert(page.renderer_owner_local_host_id().as_u64());
        }
        for target in self.background_targets() {
            if let Some(page) = target.loaded_page() {
                owner_ids.insert(page.renderer_owner_local_host_id().as_u64());
            }
        }
        owner_ids
    }

    pub(crate) fn pending_document_renderer_owner_ids_for_diagnostics(&self) -> HashSet<u64> {
        HashSet::new()
    }

    pub(crate) fn document_renderer_owner_ids_for_diagnostics(&self) -> HashSet<u64> {
        let mut owner_ids = self.loaded_document_renderer_owner_ids_for_diagnostics();
        owner_ids.extend(self.pending_document_renderer_owner_ids_for_diagnostics());
        owner_ids
    }

    pub(crate) fn dedicated_worker_running_worker_isolate_count_for_diagnostics(&self) -> usize {
        self.loaded_pages_for_diagnostics()
            .map(
                moli_core::page::Page::dedicated_worker_running_worker_isolate_count_for_diagnostics,
            )
            .sum()
    }

    fn loaded_pages_for_diagnostics(&self) -> impl Iterator<Item = &moli_core::page::Page> {
        self.loaded_page().into_iter().chain(
            self.background_targets()
                .filter_map(|target| target.loaded_page()),
        )
    }

    pub(crate) fn page_target_pending_inspector_await_count_for_diagnostics(&self) -> usize {
        self.page_targets
            .iter()
            .map(|target| target.pending_inspector_await_count())
            .sum()
    }

    pub(crate) fn has_pending_javascript_dialog(&self) -> bool {
        self.page_targets
            .iter()
            .any(PageTargetHost::has_pending_javascript_dialog)
    }

    pub(crate) fn page_target_with_pending_inspector_await_count_for_diagnostics(&self) -> usize {
        self.page_targets
            .iter()
            .filter(|target| target.has_pending_inspector_awaits())
            .count()
    }

    pub(crate) fn shared_worker_target_pending_inspector_await_count_for_diagnostics(
        &self,
    ) -> usize {
        self.shared_worker_targets
            .values()
            .map(SharedWorkerTargetState::pending_inspector_await_count_all_sessions)
            .sum()
    }

    pub(crate) fn shared_worker_target_with_pending_inspector_await_count_for_diagnostics(
        &self,
    ) -> usize {
        self.shared_worker_targets
            .values()
            .filter(|target| target.has_pending_inspector_awaits())
            .count()
    }

    pub(crate) fn service_worker_target_pending_inspector_await_count_for_diagnostics(
        &self,
    ) -> usize {
        self.service_worker_targets
            .values()
            .map(ServiceWorkerTargetState::pending_inspector_await_count_all_sessions)
            .sum()
    }

    pub(crate) fn service_worker_target_with_pending_inspector_await_count_for_diagnostics(
        &self,
    ) -> usize {
        self.service_worker_targets
            .values()
            .filter(|target| target.has_pending_inspector_awaits())
            .count()
    }

    pub(crate) fn shared_worker_runtime_diagnostics_for_diagnostics(
        &self,
    ) -> RendererSharedWorkerRuntimeDiagnostics {
        self.renderer_runtime()
            .shared_worker_runtime_diagnostics_for_diagnostics()
    }

    #[cfg(test)]
    pub(crate) fn start_document_navigation_for_active_target(
        &mut self,
        loader_id: String,
    ) -> Option<DocumentNavigationToken> {
        let target_id = self.active_target_id()?.to_owned();
        self.start_document_navigation_for_target(&target_id, loader_id)
    }

    pub(crate) fn start_document_navigation_for_target(
        &mut self,
        target_id: &str,
        loader_id: String,
    ) -> Option<DocumentNavigationToken> {
        let target = self.page_target_mut(target_id)?;
        let token = target
            .runtime_slot
            .start_document_navigation(target_id.to_owned(), loader_id);
        self.mark_target_initial_empty_document_pending_cross_document_navigation(target_id);
        Some(token)
    }

    pub(crate) fn accepts_pending_document_navigation_event(
        &self,
        token: &DocumentNavigationToken,
    ) -> bool {
        self.page_target(&token.target_id).is_some_and(|target| {
            target
                .runtime_slot()
                .accepts_pending_document_navigation_event(token)
        })
    }

    pub(crate) fn document_navigation_cancellation_handle(
        &self,
        token: &DocumentNavigationToken,
    ) -> Option<moli_fetch::FetchCancelHandle> {
        self.page_target(&token.target_id).and_then(|target| {
            target
                .runtime_slot()
                .document_navigation_cancellation_handle(token)
        })
    }

    pub(crate) fn settle_background_navigation_completion(
        &mut self,
        token: &DocumentNavigationToken,
    ) -> bool {
        self.page_target_mut(&token.target_id)
            .is_some_and(|target| {
                target
                    .runtime_slot
                    .settle_background_navigation_completion(token)
            })
    }

    pub(crate) fn has_inflight_background_navigation(&self) -> bool {
        self.page_targets
            .iter()
            .any(|target| target.runtime_slot().has_inflight_background_navigation())
    }

    pub(crate) fn has_inflight_background_navigation_for_target(&self, target_id: &str) -> bool {
        self.page_target(target_id)
            .is_some_and(|target| target.runtime_slot().has_inflight_background_navigation())
    }

    pub(crate) fn accepts_document_body_completion_event(
        &self,
        token: &DocumentNavigationToken,
    ) -> bool {
        self.page_target(&token.target_id).is_some_and(|target| {
            target
                .runtime_slot()
                .accepts_document_body_completion_event(token)
        })
    }

    pub(crate) fn has_pending_document_navigation_for_target(
        &self,
        target_id: Option<&str>,
    ) -> bool {
        let Some(target_id) = target_id else {
            return false;
        };
        self.page_target(target_id)
            .is_some_and(|target| target.runtime_slot().has_pending_document_navigation())
    }

    pub(crate) fn clear_pending_document_navigation_for_target_if_loader_matches(
        &mut self,
        target_id: Option<&str>,
        loader_id: &str,
    ) {
        let Some(target_id) = target_id else {
            return;
        };
        let cleared = self.page_target_mut(target_id).is_some_and(|target| {
            target
                .runtime_slot
                .clear_pending_document_navigation_if_loader_matches(loader_id)
        });
        if cleared {
            self.clear_target_initial_empty_document_pending_cross_document_navigation(target_id);
        }
    }

    pub(crate) fn commit_document_navigation_if_matches(
        &mut self,
        token: &DocumentNavigationToken,
    ) {
        let committed = self
            .page_target_mut(&token.target_id)
            .is_some_and(|target| {
                target
                    .runtime_slot
                    .commit_pending_document_navigation_if_matches(token)
            });
        if committed {
            self.mark_target_initial_empty_document_exited(&token.target_id);
        }
    }

    #[cfg(test)]
    pub(crate) fn clear_document_navigation_state_for_active_target(&mut self) {
        self.active_page_target_mut()
            .runtime_slot
            .clear_document_navigation_state();
    }

    pub(crate) fn has_active_target(&self) -> bool {
        self.page_targets.active().is_some()
    }

    pub(crate) fn is_active_target(&self, target_id: &str) -> bool {
        self.active_target_id() == Some(target_id)
    }

    pub(crate) fn set_active_target_id(&mut self, target_id: impl Into<String>) {
        let target_id = target_id.into();
        if self.page_targets.get(&target_id).is_none() {
            let inserted = self.insert_page_target_host(PageTargetHost::empty(target_id.clone()));
            debug_assert!(inserted, "new page target id must be unique");
        }
        let selected = self.page_targets.select(&target_id);
        debug_assert!(selected, "registered page target must be selectable");
    }

    pub(crate) fn active_session_id(&self) -> Option<&str> {
        self.page_targets.active()?.session_id()
    }

    pub(crate) fn active_session_id_owned(&self) -> Option<String> {
        self.active_session_id().map(str::to_owned)
    }

    pub(crate) fn has_active_session(&self) -> bool {
        self.active_session_id().is_some()
    }

    pub(crate) fn active_target_is_unclaimed_default_placeholder(
        &self,
        default_target_id: &str,
    ) -> bool {
        self.active_target_id() == Some(default_target_id)
            && !self.has_active_session()
            && !self.has_loaded_page()
            && self.background_target_count() == 0
            && self.shared_worker_targets.is_empty()
            && self.dedicated_worker_targets.is_empty()
            && self.service_worker_targets.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn attach_active_session(&mut self, session_id: impl Into<String>) {
        self.active_page_target_mut()
            .attach_session(session_id.into());
    }

    #[cfg(test)]
    pub(crate) fn detach_active_session(&mut self) -> Option<String> {
        self.page_targets.active_mut()?.detach_session()
    }

    pub(crate) fn target_url(&self) -> &str {
        self.active_page_target().target_identity.url()
    }

    pub(crate) fn set_target_url(&mut self, url: String) {
        self.active_page_target_mut().target_identity.set_url(url);
    }

    #[cfg(test)]
    pub(crate) fn set_target_security_origin(&mut self, security_origin: String) {
        self.active_page_target_mut()
            .target_identity
            .set_security_origin(security_origin);
    }

    #[cfg(test)]
    pub(crate) fn set_target_secure_context_type(&mut self, secure_context_type: String) {
        self.active_page_target_mut()
            .target_identity
            .set_secure_context_type(secure_context_type);
    }
}
