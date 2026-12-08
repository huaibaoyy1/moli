#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererRuntimeRealmInfo {
    pub context_id: i64,
    pub realm_id: Option<String>,
    pub frame_id: Option<String>,
    pub origin: String,
    pub name: String,
    pub is_default: bool,
    pub context_type: String,
    pub grant_universal_access: Option<bool>,
}

/// A native DOM-agent reference, resolved against the current Page document.
/// Frontend IDs belong to one Inspector session; backend IDs use the Page's
/// live node registry. Inspector objects and WebDriver/BiDi handles require
/// their own resolution and cannot enter this native-only query boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDomNodeReference {
    FrontendNodeId {
        inspector_session_id: Option<String>,
        frontend_node_id: u32,
    },
    BackendNodeId(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDocumentNodeAttributesResolution {
    Found(Vec<(String, String)>),
    NotElement,
    MissingNode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDocumentNodeTextResolution {
    Found(String),
    MissingNode,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RendererDocumentNodePropertyResolution {
    Found(Value),
    NotElement,
    MissingNode,
}

pub struct RendererAccessibilityPayloadsForObjectId {
    pub frame_id: Option<String>,
    pub payloads: Option<Vec<Value>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDocumentQuerySelectorResolution {
    Found(Vec<RendererDocumentQuerySelectorNode>),
    MissingRoot,
    InvalidSelector(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RendererDocumentQuerySelectorNode {
    pub live_node_id: crate::dom::NodeId,
    pub frontend_node_id: u32,
    pub backend_node_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RendererDocumentNodeReference {
    pub node_id: u32,
    pub backend_node_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RendererDomSearchResultNode {
    pub frontend_node_id: u32,
    pub backend_node_id: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererDomSearchRegistration {
    pub search_id: String,
    pub result_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererDomNodeCreationStackTrace {
    pub call_frames: Vec<RendererDomNodeCreationStackFrame>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererDomNodeCreationStackFrame {
    pub function_name: String,
    pub script_id: String,
    pub url: String,
    pub line_number: u64,
    pub column_number: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDomNodeStackTraceResolution {
    Found(Option<RendererDomNodeCreationStackTrace>),
    MissingNode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDomSearchResultsResolution {
    Found(Vec<RendererDomSearchResultNode>),
    SearchResultNotFound,
    BadIndices,
    BadFromIndex,
    BadToIndex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererDomFrontendNodeBindingResolution {
    BackendNodeId(u32),
    NotFound,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDocumentFrontendNodeIdsResolution {
    Found(Vec<Option<u32>>),
    DocumentNotBound,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDomBidiNodeBindingResolution {
    BackendNodeId(u32),
    NotFound,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDomBidiNodeSharedIdResolution {
    SharedId(String),
    NotFound,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererDocumentQuerySelectorWithChildNodeSnapshotEvents {
    pub child_node_snapshot_events: Option<RendererDocumentChildNodeSnapshotEvents>,
    pub query_selector_resolution: RendererDocumentQuerySelectorResolution,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererStyleSheetPayload {
    pub text: String,
    pub title: String,
    pub disabled: bool,
    pub source_url: String,
    pub is_inline: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererStyleSheetHeader {
    pub style_sheet_id: String,
    pub title: String,
    pub disabled: bool,
    pub source_url: String,
    pub is_inline: bool,
    pub length: usize,
    pub end_line: u32,
    pub end_column: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererStyleSheetInventoryUpdate {
    pub added: Vec<RendererStyleSheetHeader>,
    pub removed: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RendererDomAttributeMutation {
    Set { name: String, value: String },
    Remove { name: String },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RendererDomAttributeMutationOutcome {
    Applied {
        name: String,
        old_value: Option<String>,
        new_value: Option<String>,
    },
    NodeNotFound,
    NodeNotElement,
    InvalidName {
        name: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RendererDomEdit {
    MoveTo {
        node_id: u32,
        target_node_id: u32,
        insert_before_node_id: Option<u32>,
    },
    SetAttributesAsText {
        node_id: u32,
        text: String,
        name: Option<String>,
    },
    SetNodeName {
        node_id: u32,
        name: String,
    },
    SetNodeValue {
        node_id: u32,
        value: String,
    },
    SetOuterHtml {
        node_id: u32,
        outer_html: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RendererDomEditOutcome {
    Applied {
        result_frontend_node_id: Option<u32>,
    },
    NodeNotFound,
    NodeNotElement,
    NodeValueUnsupported,
    MoveIntoSelfOrDescendant,
    AnchorNotChildOfTarget,
    DetachedNode,
    InvalidName {
        name: String,
    },
    CouldNotParseAttributes,
    MutationFailed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RendererAutofillCreditCard {
    pub number: String,
    pub name: String,
    pub expiry_month: String,
    pub expiry_year: String,
    pub cvc: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RendererAutofillAddressField {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RendererAutofillTriggerRequest {
    pub frame_id: Option<String>,
    pub field_id: u32,
    pub card: Option<RendererAutofillCreditCard>,
    pub address: Option<Vec<RendererAutofillAddressField>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RendererAutofillTriggerOutcome {
    Applied { filled_field_count: usize },
    FieldNotFound,
    FrameNotFound,
    CardAndAddressProvided,
    MissingCardOrAddress,
    AddressNotSupported,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RendererDomFocusOutcome {
    Focused,
    NodeNotFound,
    NodeNotElement,
    ElementNotFocusable,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RendererDomDebuggerEventListener {
    pub event_type: String,
    pub use_capture: bool,
    pub passive: bool,
    pub once: bool,
    pub script_id: String,
    pub line_number: i32,
    pub column_number: i32,
    pub handler: Option<Value>,
    pub original_handler: Option<Value>,
    pub backend_node_id: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RendererDomDebuggerEventListenersResolution {
    Found(Vec<RendererDomDebuggerEventListener>),
    InvalidRemoteObjectId(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererDomDebuggerDomBreakpointResolution {
    Configured,
    NodeNotFound,
    UnknownType(String),
}

#[cfg(feature = "devtools-protocol")]
pub(crate) enum RendererInspectorPageCommand {
    DispatchRuntimeProtocolMessage {
        raw_json: String,
    },
    DispatchRuntimeProtocolMessageWithDeferredResponse {
        raw_json: String,
        deferred_response: RendererRuntimeInspectorResponseSender,
    },
    DispatchRuntimeProtocolMessageWithContextResolution {
        action: String,
        raw_json: String,
    },
    DispatchRuntimeProtocolMessageWithContextResolutionAndDeferredResponse {
        action: String,
        raw_json: String,
        deferred_response: RendererRuntimeInspectorResponseSender,
    },
    RuntimeEnableEvents,
    ApplyRuntimeProtocolState {
        session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        isolated_worlds: Vec<crate::protocol_types::RuntimeIsolatedWorldDefinition>,
        stored_runtime_bindings: Vec<crate::protocol_types::RuntimeBindingRegistration>,
        session_runtime_bindings: Vec<crate::protocol_types::RuntimeBindingRegistration>,
    },
    DetachRuntimeInspectorSession {
        pause_guard: RendererRuntimeInspectorSessionDetachGuard,
    },
    AddRuntimeBinding {
        name: String,
        execution_context_name: Option<String>,
        execution_context_id: Option<i64>,
    },
    DomDebuggerGetEventListeners {
        object_id: String,
        depth: i32,
        pierce: bool,
    },
    ComputedStylePropertiesForObjectId {
        object_id: String,
    },
    PrepareElementClick {
        object_id: String,
    },
    ScrollObjectNodeIntoViewIfNeeded {
        object_id: String,
        rect: Option<moli_page_types::DomScrollIntoViewRect>,
    },
    ClientRectForObjectId {
        object_id: String,
    },
    DocumentGeometryForObjectId {
        object_id: String,
    },
    NodeHasGeometryForObjectId {
        object_id: String,
    },
    FocusDocumentNodeForObjectId {
        object_id: String,
    },
    SetFileInputFilesForObjectId {
        object_id: String,
        files: Vec<crate::dom::native::SelectedFile>,
        append: bool,
    },
    DocumentNodeSnapshotForObjectId {
        include_whitespace: bool,
        object_id: String,
        depth: i32,
        pierce: bool,
    },
    AccessibilityTreePayloadsForObjectId {
        object_id: String,
    },
    AccessibilityNodeAndAncestorPayloadsForObjectId {
        object_id: String,
    },
    AccessibilityPartialTreePayloadsForObjectId {
        object_id: String,
        fetch_relatives: bool,
    },
    OuterHtmlForObjectId {
        object_id: String,
        include_shadow_dom: bool,
    },
    ResolveRuntimeObjectForBackendNodeId {
        backend_node_id: u32,
        execution_context_id: Option<i64>,
        object_group: Option<String>,
    },
    ResolveBlobObject {
        object_id: String,
    },
    ResolveBidiWindow {
        object_id: String,
        target_context: String,
    },
}
