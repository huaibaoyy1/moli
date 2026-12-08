#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentNodeAttributeSnapshot {
    pub local_name: String,
    pub value: String,
}

/// Snapshot-local DOM storage id used inside one captured document payload.
pub type DocumentSnapshotNodeId = NodeId;

/// Stable renderer identity for a node that exists only in the inspector
/// projection and therefore has no independent DOM storage handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DocumentNodeInspectorIdentity {
    MarkerPseudoElement,
    UserAgentShadowTreeNode {
        tree_kind: u16,
        ordinal: u16,
        state: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentNodeAssociatedSnapshot {
    TemplateContent(DocumentNodeSnapshot),
    ContentDocument(DocumentNodeSnapshot),
}

impl DocumentNodeAssociatedSnapshot {
    pub fn node(&self) -> &DocumentNodeSnapshot {
        match self {
            Self::TemplateContent(node) | Self::ContentDocument(node) => node,
        }
    }

    pub fn node_mut(&mut self) -> &mut DocumentNodeSnapshot {
        match self {
            Self::TemplateContent(node) | Self::ContentDocument(node) => node,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentNodeSnapshot {
    pub node_id: DocumentSnapshotNodeId,
    pub parent_id: Option<DocumentSnapshotNodeId>,
    pub inspector_identity: Option<DocumentNodeInspectorIdentity>,
    pub inspector_parent_identity: Option<DocumentNodeInspectorIdentity>,
    pub frontend_node_id: Option<u32>,
    pub parent_frontend_node_id: Option<u32>,
    pub backend_node_id: Option<u32>,
    pub frame_id: Option<String>,
    pub node_type: u8,
    pub node_name: String,
    pub local_name: String,
    pub node_value: String,
    pub child_count: usize,
    pub document_url: String,
    pub base_url: String,
    pub namespace_uri: Option<String>,
    pub attributes: Vec<DocumentNodeAttributeSnapshot>,
    pub document_type_name: Option<String>,
    pub public_id: Option<String>,
    pub system_id: Option<String>,
    pub is_element: bool,
    pub has_geometry: bool,
    pub shadow_root_type: Option<String>,
    pub shadow_roots: Vec<DocumentNodeSnapshot>,
    /// CDP pseudo-element type for an inspector-only node such as `marker`.
    /// The originating element remains the snapshot identity owner.
    pub pseudo_type: Option<String>,
    pub pseudo_elements: Vec<DocumentNodeSnapshot>,
    /// A non-child node associated with this DOM node. An HTML template owns a
    /// shallow template-content fragment; an iframe/frame owner can expose its
    /// current content document. Those host categories are mutually exclusive.
    pub associated: Option<Box<DocumentNodeAssociatedSnapshot>>,
    pub children: Vec<DocumentNodeSnapshot>,
}

impl DocumentNodeSnapshot {
    pub fn associated_node(&self) -> Option<&Self> {
        self.associated
            .as_deref()
            .map(|associated| associated.node())
    }

    pub fn associated_node_mut(&mut self) -> Option<&mut Self> {
        self.associated
            .as_deref_mut()
            .map(|associated| associated.node_mut())
    }

    pub fn template_content(&self) -> Option<&Self> {
        match self.associated.as_deref() {
            Some(DocumentNodeAssociatedSnapshot::TemplateContent(content)) => Some(content),
            _ => None,
        }
    }

    pub fn content_document(&self) -> Option<&Self> {
        match self.associated.as_deref() {
            Some(DocumentNodeAssociatedSnapshot::ContentDocument(document)) => Some(document),
            _ => None,
        }
    }
}

pub const RENDERER_BACKEND_NODE_ID_START: u32 = 2_000_000_000;
// Chromium's V8 inspector caps protocol value construction at
// kMaxProtocolDepth = 1000. Blink's DOM deep serialization keeps DOM node
// expansion as a separate maxNodeDepth concern. Keep the same split here:
// protocol/BiDi depth parameters retain their protocol meaning, while these
// implementation caps stop Rust output builders from recursing without bound.
pub const MAX_INSPECTOR_PROTOCOL_VALUE_DEPTH: usize = 1000;
pub const MAX_DOM_OUTPUT_TREE_DEPTH: usize = MAX_INSPECTOR_PROTOCOL_VALUE_DEPTH;
pub const MAX_JSON_OUTPUT_TREE_DEPTH: usize = MAX_INSPECTOR_PROTOCOL_VALUE_DEPTH;

pub const fn is_renderer_backend_node_id(id: u32) -> bool {
    id >= RENDERER_BACKEND_NODE_ID_START
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentNodeObjectSnapshot {
    pub frame_id: Option<String>,
    pub owner_node_id: Option<DocumentSnapshotNodeId>,
    pub node_path: Option<Vec<usize>>,
    pub snapshot: DocumentNodeSnapshot,
}

#[cfg(any(test, feature = "devtools-protocol"))]
pub use inspector_state::{
    RendererDomDebuggerDomBreakpointType, RendererDomDebuggerEventListenerBreakpoint,
    RendererDomDebuggerXhrBreakpoint, RendererInspectorProtocolConfiguration,
    RendererInspectorProtocolConfigurationCommand, RendererInspectorSessionRestoreSnapshot,
    V8InspectorSessionAttach, V8InspectorSessionState,
    renderer_inspector_protocol_configuration_command_from_message,
    renderer_inspector_protocol_configuration_command_from_method,
};
pub use navigation_history::{
    NavigationActivationSeed, NavigationHistoryEntryId, NavigationHistoryEntrySeed,
    NavigationHistoryMutation, NavigationHistorySerializedEntry, NavigationTraversalSeedCandidate,
    SessionHistoryUpdateKind, apply_child_browsing_context_javascript_url_navigation_to_entry_seed,
    apply_child_browsing_context_navigation_to_entry_seed,
    child_browsing_context_single_entry_seed, cross_document_navigation_seed,
    initial_navigation_history_seed, reload_navigation_seed,
    replace_child_browsing_context_navigation_in_entry_seed, traversal_navigation_seed_candidate,
};

/// A rectangle relative to a DOM node that should be exposed by a
/// scroll-into-view operation.
///
/// CDP's `DOM.scrollIntoViewIfNeeded` accepts this optional payload. Keeping
/// it in the shared page types lets the protocol pass the request to the
/// renderer without erasing it into JSON or reinterpreting it in the browser
/// process.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DomScrollIntoViewRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl DomScrollIntoViewRect {
    /// Creates a relative scroll rectangle when every component is a finite
    /// protocol number.
    ///
    /// Keeping the fields private makes this invariant shared by every command
    /// frontend and prevents non-finite coordinates from reaching renderer
    /// geometry.
    pub fn try_new(x: f64, y: f64, width: f64, height: f64) -> Option<Self> {
        [x, y, width, height]
            .into_iter()
            .all(f64::is_finite)
            .then_some(Self {
                x,
                y,
                width,
                height,
            })
    }

    pub fn x(self) -> f64 {
        self.x
    }

    pub fn y(self) -> f64 {
        self.y
    }

    pub fn width(self) -> f64 {
        self.width
    }

    pub fn height(self) -> f64 {
        self.height
    }
}

