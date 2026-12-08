#[derive(Debug, Clone)]
pub struct RendererPageView {
    pub page_id: PageId,
    pub vm_creation_id: u64,
    pub view_generation: u64,
    pub page_state: Arc<RendererPageState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererPendingDownloadResponse {
    pub final_url: String,
    pub status: u16,
    pub headers: Vec<(String, Vec<u8>)>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererSyntheticResponseBody {
    text: String,
    bytes: Vec<u8>,
}

impl RendererSyntheticResponseBody {
    pub fn empty() -> Self {
        Self {
            text: String::new(),
            bytes: Vec::new(),
        }
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let text = String::from_utf8_lossy(&bytes).into_owned();
        Self { text, bytes }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Clones the exact synthetic payload for protocol/body-capture boundaries.
    pub fn clone_body_bytes(&self) -> Vec<u8> {
        self.bytes.clone()
    }

    /// Consumes the synthetic payload when the caller owns the body and needs
    /// exact bytes for a protocol or replay boundary.
    pub fn into_body_bytes(self) -> Vec<u8> {
        self.bytes
    }

    fn into_response_body(self) -> moli_fetch::ResponseBody {
        moli_fetch::ResponseBody::materialized_text(self.text, self.bytes)
    }

    fn clone_response_body(&self) -> moli_fetch::ResponseBody {
        moli_fetch::ResponseBody::materialized_text(self.text.clone(), self.bytes.clone())
    }

    /// Converts a synthetic fulfill body into the renderer-neutral subresource
    /// record body without reopening a loose text/byte pair at each call site.
    pub fn into_subresource_response_body(self) -> crate::protocol_types::SubresourceResponseBody {
        crate::protocol_types::SubresourceResponseBody::from_bytes(self.into_body_bytes())
    }

    /// Builds a materialized fetch response for worker/Web compatibility paths
    /// that still expose a complete `Response` value.
    pub fn into_fetch_response(self, head: moli_fetch::ResponseHead) -> moli_fetch::Response {
        moli_fetch::Response::from_head_and_materialized_body(head, self.into_response_body())
            .expect("synthetic fetch response body should remain materialized")
    }

    /// Builds a materialized navigation response for compatibility paths that
    /// still need complete text and bytes before the next renderer step.
    pub fn into_navigation_response(
        self,
        head: moli_fetch::ResponseHead,
    ) -> crate::protocol_types::NavigationResponse {
        crate::protocol_types::NavigationResponse::from_head_and_materialized_body(
            head,
            self.into_response_body(),
        )
    }

    /// Clones a materialized navigation response while retaining the synthetic
    /// body for another owner, such as a worker fulfill path.
    pub fn clone_as_navigation_response(
        &self,
        head: moli_fetch::ResponseHead,
    ) -> crate::protocol_types::NavigationResponse {
        crate::protocol_types::NavigationResponse::from_head_and_materialized_body(
            head,
            self.clone_response_body(),
        )
    }

    /// Compatibility alias for callers that still use the older materializing
    /// name. Prefer `clone_as_navigation_response` when the synthetic body is
    /// intentionally retained for a second owner.
    pub fn to_navigation_response(
        &self,
        head: moli_fetch::ResponseHead,
    ) -> crate::protocol_types::NavigationResponse {
        self.clone_as_navigation_response(head)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererPendingDownloadActivation {
    pub url: String,
    pub suggested_filename: Option<String>,
    pub response: Option<RendererPendingDownloadResponse>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererPendingFileChooserActivation {
    source_document: RendererDocumentLifecycleIdentity,
    pub frame_id: Option<String>,
    pub backend_node_id: u32,
    pub node_id: Option<moli_dom::NodeId>,
    pub allow_multiple: bool,
    source_node: Option<RendererPendingFileChooserNodeSource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RendererPendingFileChooserNodeSource {
    handle: crate::document_runtime::DomHandle,
    document_id: crate::frame_owner_model::DocumentId,
}

impl RendererPendingFileChooserActivation {
    /// Creates a file-chooser handoff at the element activation boundary.
    ///
    /// `source_document` is the exact root Document residence that initiated
    /// activation. It remains causal metadata when a listener synchronously
    /// calls `document.open()`. `frame_id` is `None` for the root frame and a
    /// concrete renderer frame id for a child activation.
    pub fn new(
        source_document: RendererDocumentLifecycleIdentity,
        frame_id: Option<String>,
        backend_node_id: u32,
        allow_multiple: bool,
    ) -> Self {
        Self {
            source_document,
            frame_id,
            backend_node_id,
            node_id: None,
            allow_multiple,
            source_node: None,
        }
    }

    pub(crate) fn from_live_node(
        source_document: RendererDocumentLifecycleIdentity,
        frame_id: Option<String>,
        allow_multiple: bool,
        handle: crate::document_runtime::DomHandle,
        document_id: crate::frame_owner_model::DocumentId,
    ) -> Self {
        Self {
            source_document,
            frame_id,
            backend_node_id: 0,
            node_id: Some(handle),
            allow_multiple,
            source_node: Some(RendererPendingFileChooserNodeSource {
                handle,
                document_id,
            }),
        }
    }

    pub(crate) fn live_node_source(
        &self,
    ) -> Option<(
        crate::document_runtime::DomHandle,
        crate::frame_owner_model::DocumentId,
    )> {
        self.source_node
            .map(|source| (source.handle, source.document_id))
    }

    pub fn source_document(&self) -> RendererDocumentLifecycleIdentity {
        self.source_document
    }

    pub fn source_frame_id(&self) -> Option<&str> {
        self.frame_id.as_deref()
    }

    pub fn backend_node_id(&self) -> u32 {
        self.backend_node_id
    }

    pub fn allow_multiple(&self) -> bool {
        self.allow_multiple
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererPendingSameDocumentNavigation {
    pub url: String,
    pub navigation_type: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RendererPendingTopLevelHistoryTraversal {
    pub delta: i64,
}

/// A same-Document navigation captured together with the exact Document that
/// produced it.
///
/// `RendererPendingSameDocumentNavigation` is the DocumentRuntime-local body
/// record. The source identity is attached at mutation time and remains causal
/// metadata if `document.open()` replaces the Document before protocol capture.
/// Protocol application must bind the payload to the target's Page residence;
/// source-Document currentness is not an authorization rule because
/// same-Document history mutation survives `document.open()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererDocumentSourcedSameDocumentNavigation {
    source_document: RendererDocumentLifecycleIdentity,
    navigation: RendererPendingSameDocumentNavigation,
}

impl RendererDocumentSourcedSameDocumentNavigation {
    pub fn new(
        source_document: RendererDocumentLifecycleIdentity,
        navigation: RendererPendingSameDocumentNavigation,
    ) -> Self {
        Self {
            source_document,
            navigation,
        }
    }

    pub fn source_document(&self) -> RendererDocumentLifecycleIdentity {
        self.source_document
    }

    pub fn navigation(&self) -> &RendererPendingSameDocumentNavigation {
        &self.navigation
    }

    pub fn into_navigation(self) -> RendererPendingSameDocumentNavigation {
        self.navigation
    }
}

/// A non-JavaScript top-level location navigation captured with its exact
/// source Document.
///
/// The URL, method, raw body bytes, and explicit headers describe the requested
/// navigation, while `source_document` records which Document requested it.
/// Keeping the request whole is required for top-level form POSTs; reducing the
/// handoff to a URL would silently turn them into GETs. The request survives a
/// `document.open()` in the same Page, so protocol application authorizes it
/// against the target-local Page residence rather than requiring this Document
/// to remain current.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererDocumentSourcedTopLevelLocationNavigation {
    source_document: RendererDocumentLifecycleIdentity,
    request: Box<RendererTopLevelNavigationRequest>,
    runtime_command_cause: Option<RendererRuntimeCommandCausalIdentity>,
    navigation_initiator: Option<RendererNavigationInitiator>,
    initial_document_environment: Option<RendererCapturedDocumentEnvironment>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RendererTopLevelNavigationRequest {
    web_mcp_invocation: Option<moli_page_types::RendererWebMcpNavigation>,
    url: String,
    request_method: String,
    request_body: Option<Vec<u8>>,
    request_headers: Vec<(String, String)>,
    browser_navigation_kind: moli_fetch::BrowserNavigationRequestKind,
    history_mutation: moli_page_types::NavigationHistoryMutation,
}

impl RendererDocumentSourcedTopLevelLocationNavigation {
    pub fn new(source_document: RendererDocumentLifecycleIdentity, url: String) -> Self {
        Self::new_with_runtime_command_cause(source_document, url, None)
    }

    pub fn new_with_runtime_command_cause(
        source_document: RendererDocumentLifecycleIdentity,
        url: String,
        runtime_command_cause: Option<RendererRuntimeCommandCausalIdentity>,
    ) -> Self {
        Self::new_with_request_and_runtime_command_cause(
            source_document,
            url,
            "GET".to_owned(),
            None,
            Vec::new(),
            moli_fetch::BrowserNavigationRequestKind::Navigate,
            runtime_command_cause,
        )
    }

    pub fn new_with_request_and_runtime_command_cause(
        source_document: RendererDocumentLifecycleIdentity,
        url: String,
        request_method: String,
        request_body: Option<Vec<u8>>,
        request_headers: Vec<(String, String)>,
        browser_navigation_kind: moli_fetch::BrowserNavigationRequestKind,
        runtime_command_cause: Option<RendererRuntimeCommandCausalIdentity>,
    ) -> Self {
        Self {
            source_document,
            request: Box::new(RendererTopLevelNavigationRequest {
                web_mcp_invocation: None,
                url,
                request_method,
                request_body,
                request_headers,
                browser_navigation_kind,
                history_mutation: moli_page_types::NavigationHistoryMutation::Push,
            }),
            runtime_command_cause,
            navigation_initiator: None,
            initial_document_environment: None,
        }
    }

    pub(crate) fn with_navigation_source(
        mut self,
        initiator: Option<RendererNavigationInitiator>,
        environment: Option<RendererCapturedDocumentEnvironment>,
    ) -> Self {
        self.navigation_initiator = initiator;
        self.initial_document_environment = environment;
        self
    }

    pub fn navigation_initiator(&self) -> Option<&RendererNavigationInitiator> {
        self.navigation_initiator.as_ref()
    }

    pub fn initial_document_environment(&self) -> Option<&RendererCapturedDocumentEnvironment> {
        self.initial_document_environment.as_ref()
    }

    pub fn source_document(&self) -> RendererDocumentLifecycleIdentity {
        self.source_document
    }

    pub fn with_web_mcp_invocation(
        mut self,
        id: Option<moli_page_types::RendererWebMcpNavigation>,
    ) -> Self {
        self.request.web_mcp_invocation = id;
        self
    }

    pub fn web_mcp_invocation(&self) -> Option<moli_page_types::RendererWebMcpNavigation> {
        self.request.web_mcp_invocation.clone()
    }

    pub fn with_history_mutation(
        mut self,
        mutation: moli_page_types::NavigationHistoryMutation,
    ) -> Self {
        self.request.history_mutation = mutation;
        self
    }

    pub fn history_mutation(&self) -> moli_page_types::NavigationHistoryMutation {
        self.request.history_mutation
    }

    pub fn url(&self) -> &str {
        &self.request.url
    }

    pub fn request_method(&self) -> &str {
        &self.request.request_method
    }

    pub fn request_body(&self) -> Option<&[u8]> {
        self.request.request_body.as_deref()
    }

    pub fn request_headers(&self) -> &[(String, String)] {
        &self.request.request_headers
    }

    pub fn browser_navigation_kind(&self) -> moli_fetch::BrowserNavigationRequestKind {
        self.request.browser_navigation_kind
    }

    pub fn runtime_command_cause(&self) -> Option<&RendererRuntimeCommandCausalIdentity> {
        self.runtime_command_cause.as_ref()
    }
}

