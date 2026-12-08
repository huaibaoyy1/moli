impl<'a> TargetSessionOwnerRef<'a> {
    pub(super) fn navigation_browsing_context_group(
        &self,
        browser_initiated: bool,
    ) -> crate::conn::state::NavigationBrowsingContextGroup {
        let group = self
            .browser_context
            .renderer_runtime()
            .browsing_context_name(&self.target_id)
            .group();
        let target = self.target();
        target
            .owner_state
            .navigation_history_state
            .browsing_context_group_for_navigation(
                group,
                target.loaded_page().map(Page::final_url),
                browser_initiated,
            )
    }

    fn target(&self) -> &'a crate::conn::PageTargetHost {
        self.browser_context
            .page_target(&self.target_id)
            .expect("resolved Page target owner must remain live")
    }

    fn navigation_initiator_url(&self) -> Option<Url> {
        let target = self.target();
        target_navigation_initiator_url(target.target_url(), target.loaded_page())
    }

    pub(super) fn devtools_session_state(&self) -> Option<&'a DevToolsSessionState> {
        self.target().devtools_sessions.session(&self.session_key)
    }

    pub(super) fn page_session_state(&self) -> Option<&'a TargetPageSessionState> {
        self.devtools_session_state()
            .map(|state| &state.page_session_state)
    }

    pub(super) fn effective_page_bypass_csp_enabled(&self) -> bool {
        self.target().devtools_sessions.page_bypass_csp_enabled()
    }

    pub(super) fn runtime_session_state(&self) -> Option<&'a TargetRuntimeSessionState> {
        self.devtools_session_state()
            .map(|state| &state.runtime_session_state)
    }

    pub(super) fn renderer_runtime_inspector_session_id(&self) -> Option<String> {
        renderer_runtime_inspector_session_id(&self.session_key)
    }

    pub(super) fn runtime_bindings_for_renderer(&self) -> Vec<RuntimeBindingDefinition> {
        self.target()
            .devtools_sessions
            .runtime_bindings_for_renderer()
    }

    pub(super) fn target_owner_state(&self) -> &'a TargetOwnerState {
        &self.target().owner_state
    }

    pub(super) fn initial_empty_document_url_if_current(&self) -> Option<String> {
        self.target_owner_state()
            .initial_empty_document_url_if_current()
            .map(str::to_owned)
    }

    pub(super) fn initial_empty_document_storage_key_if_current(
        &self,
    ) -> Option<moli_storage_key::MoliStorageKey> {
        self.target_owner_state()
            .initial_empty_document_storage_key_if_current()
            .cloned()
    }

    pub(super) fn is_on_initial_empty_document(&self) -> Option<bool> {
        self.target_owner_state().is_on_initial_empty_document()
    }

    pub(super) fn initial_empty_document_has_pending_cross_document_navigation(&self) -> bool {
        self.target_owner_state()
            .initial_empty_document_pending_cross_document_navigation()
    }

    pub(super) fn aggregate_fetch_config(&self) -> TargetFetchConfig {
        self.target().fetch_owner.config_snapshot()
    }

    pub(super) fn runtime_slot(&self) -> &'a TargetRuntimeSlot {
        self.target().runtime_slot()
    }

    pub(super) fn owner_identity(&self) -> (String, Option<String>) {
        (
            self.browser_context.id.clone(),
            Some(self.target_id.clone()),
        )
    }

    pub(super) fn primary_session_id(&self) -> Option<String> {
        self.target().session_id().map(str::to_owned)
    }

    pub(super) fn target_url(&self) -> String {
        self.target().target_url().to_owned()
    }

    pub(super) fn frame_tree_identity(&self) -> (String, String, String, String) {
        let target = self.target();
        let document_url = target
            .loaded_page()
            // Only a browser-owned network error Document diverges from the
            // user-visible Target/history URL.
            .filter(|page| page.final_url().as_str() == NETWORK_ERROR_PAGE_URL)
            .map(|page| page.final_url().to_string())
            .unwrap_or_else(|| target.target_identity().url().to_owned());
        (
            target.target_id().to_owned(),
            document_url,
            target.target_identity().security_origin().to_owned(),
            target.target_identity().secure_context_type().to_owned(),
        )
    }

    pub(super) fn frame_tree_loader_id(&self) -> Option<String> {
        self.runtime_slot()
            .committed_document_loader_id()
            .map(str::to_owned)
            .or_else(|| {
                self.target_owner_state()
                    .initial_empty_document_loader_id_if_current()
                    .map(str::to_owned)
            })
    }

    pub(super) fn emulated_device_metrics(&self) -> Option<EmulatedDeviceMetrics> {
        self.target()
            .effective_emulation_state
            .emulated_device_metrics
            .clone()
            .or_else(|| self.browser_context.default_emulated_device_metrics.clone())
    }

    pub(super) fn navigation_load_inputs(&self) -> TargetNavigationLoadInputs {
        TargetNavigationLoadInputs::from_browser_context_target(
            self.browser_context,
            &self.target_id,
        )
    }
}

