use super::*;

#[derive(Debug)]
pub struct PageObservableOutputUpdate<'a> {
    observable_output_items: &'a [ScriptObservableOutputItem],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestingOutcome {
    pub(in crate::page) observations: usize,
    pub(in crate::page) harness_failures: Vec<String>,
    pub(in crate::page) pending_async: usize,
    pub(in crate::page) script_failures: Vec<String>,
    pub(in crate::page) lifecycle_errors: Vec<String>,
}

#[cfg(any(test, feature = "devtools-protocol"))]
pub enum DocumentNodeRuntimeObjectResolution {
    Found(RendererRuntimeRemoteObject),
    MissingContext,
    MissingNode,
}

pub enum DocumentNodeClientRectResolution {
    Found(super::super::ClientRect),
    FoundNonElement(super::super::ClientRect),
    NotElement,
}

// ---------------------------------------------------------------------------
// PageObservableOutputUpdate / TestingOutcome impls
// ---------------------------------------------------------------------------

impl<'a> PageObservableOutputUpdate<'a> {
    pub fn append(observable_output_items: &'a [ScriptObservableOutputItem]) -> Self {
        Self {
            observable_output_items,
        }
    }

    pub fn observable_output_items(&self) -> &'a [ScriptObservableOutputItem] {
        self.observable_output_items
    }
}

impl TestingOutcome {
    pub fn observations(&self) -> usize {
        self.observations
    }

    pub fn harness_failures(&self) -> &[String] {
        &self.harness_failures
    }

    pub fn pending_async(&self) -> usize {
        self.pending_async
    }

    pub fn script_failures(&self) -> &[String] {
        &self.script_failures
    }

    pub fn lifecycle_errors(&self) -> &[String] {
        &self.lifecycle_errors
    }

    pub fn passed(&self) -> bool {
        self.observations > 0
            && self.pending_async == 0
            && self.harness_failures.is_empty()
            && self.script_failures.is_empty()
            && self.lifecycle_errors.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Page state accessor methods
// ---------------------------------------------------------------------------

impl Page {
    pub fn requested_url(&self) -> &Url {
        self.page_state.requested_url()
    }

    pub fn page_id(&self) -> u64 {
        self.handle.page_id()
    }

    pub fn renderer_page_id(&self) -> moli_renderer_v8::PageId {
        self.handle.renderer_page_id()
    }

    pub fn renderer_owner_local_host_id(&self) -> moli_renderer_v8::RendererOwnerLocalHostId {
        self.handle.owner_local_host_id()
    }

    /// 无参数；返回文档真实isolate身份，无分配或错误；虽沿用diagnostics命名，仍是正常文档身份，不依赖frontend统计。
    pub fn document_isolate_identity_for_diagnostics(&self) -> usize {
        self.page_state.state().document_isolate_identity
    }

    pub fn service_worker_client_id(&self) -> u64 {
        self.page_state.state().service_worker_client_id
    }

    #[cfg(any(test, feature = "devtools-protocol"))]
    pub fn dedicated_worker_running_worker_isolate_count_for_diagnostics(&self) -> usize {
        self.page_state
            .state()
            .dedicated_worker_running_worker_isolate_count
    }

    pub fn navigation_initiator_url(&self) -> Option<&Url> {
        self.page_state.navigation_initiator_url()
    }

    pub fn navigation_redirected(&self) -> bool {
        self.page_state.navigation_redirected()
    }

    pub fn navigation_redirect_count(&self) -> usize {
        self.page_state.navigation_redirect_count()
    }

    pub fn navigation_redirect_chain(&self) -> &[super::super::NavigationRedirect] {
        self.page_state.navigation_redirect_chain()
    }

    pub fn final_url(&self) -> &Url {
        self.page_state.final_url()
    }

    pub fn idle_override(&self) -> Option<super::super::EmulatedIdleOverride> {
        self.idle_override
    }

    pub fn status(&self) -> u16 {
        self.page_state.status()
    }

    pub fn headers(&self) -> &[(String, Vec<u8>)] {
        self.page_state.headers()
    }

    pub fn script_execution(&self) -> &ScriptExecutionReport {
        self.page_state.script_execution()
    }

    /// Refreshes the complete script report on the renderer owner lane.
    ///
    /// Protocol command completion keeps observable/network state current but
    /// intentionally marks an enabled own-globals projection dirty. In a
    /// `test-support` build, call this before reading `fresh_globals()` when a
    /// current diagnostic snapshot is required. Normal builds do not capture
    /// a realm baseline, so this leaves globals `Uncaptured`.
    pub async fn refresh_script_execution_report_async(&mut self) -> Result<()> {
        self.dispatch_unit_page_command_async(
            RendererPageCommand::RefreshFullPageState,
            "refresh script execution report",
        )
        .await
    }

    pub fn subresource_network_records(&self) -> &[SubresourceNetworkRecord] {
        self.page_state
            .script_execution()
            .subresource_network_records()
    }

    pub fn websocket_network_events(&self) -> &[WebSocketNetworkEvent] {
        self.page_state
            .script_execution()
            .websocket_network_events()
    }

    pub fn websocket_lifecycle_events(&self) -> &[WebSocketLifecycleEvent] {
        self.page_state
            .script_execution()
            .websocket_lifecycle_events()
    }

    pub fn network_output_counts(&self) -> (usize, usize) {
        (
            self.subresource_network_records().len(),
            self.websocket_network_events().len(),
        )
    }

    pub fn take_observable_output_update(&mut self) -> PageObservableOutputUpdate<'_> {
        let observable_output_items = self.page_state.script_execution().observable_output_items();
        PageObservableOutputUpdate::append(observable_output_items)
    }

    pub(in crate::page) fn replace_page_state(&mut self, page_state: Arc<RendererPageState>) {
        self.page_state.replace(page_state);
    }

    pub fn document_title(&self) -> String {
        self.page_state.document_title().to_owned()
    }
}
