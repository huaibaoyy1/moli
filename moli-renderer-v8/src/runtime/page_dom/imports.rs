use super::*;
#[cfg(feature = "devtools-protocol")]
use crate::runtime::page_surface::{
    RendererRuntimeCommandOutput, RendererRuntimeInspectorMessage, RendererRuntimeRemoteObject,
    RendererRuntimeRemoteObjectResolution,
};
#[cfg(feature = "devtools-protocol")]
use moli_page_types::{
    RendererDomDebuggerDomBreakpointType, RendererDomDebuggerEventListenerBreakpoint,
    renderer_inspector_protocol_configuration_command_from_message,
};
use std::collections::HashMap;

use crate::document_runtime::DomHandle;
use crate::dom::native::{DomHost, Node, NodeData, NodeType};
use crate::runtime::page_generated_dom::{
    user_agent_shadow_node_snapshot, user_agent_shadow_root_snapshot,
};
use crate::runtime::page_surface::{
    RendererAccessibilityPayloadsForObjectId, RendererDocumentBoxModel,
    RendererDocumentChildNodeSnapshotEvent, RendererDocumentChildNodeSnapshotEvents,
    RendererDocumentFrontendNodeIdsResolution, RendererDocumentHitTestResult,
    RendererDocumentNodeAttributesResolution, RendererDocumentNodeClientRect,
    RendererDocumentNodeGeometry, RendererDocumentNodePropertyResolution,
    RendererDocumentNodeReference, RendererDocumentNodeTextResolution,
    RendererDocumentQuerySelectorNode, RendererDocumentQuerySelectorResolution,
    RendererDocumentQuerySelectorWithChildNodeSnapshotEvents, RendererDomEdit,
    RendererDomEditOutcome, RendererGeometryQuad, RendererRuntimeEvaluationResult,
};
#[cfg(feature = "devtools-protocol")]
use crate::runtime::page_vm::{
    PageVmRuntimeCommandLifecycleTarget, PageVmRuntimeCommandOutputScope,
    PageVmRuntimeCommandOutputScopeId,
};
use crate::script_vm::{
    DomInspectorEdit, DomInspectorEditOutcome, PendingRuntimeEvaluateCall,
    RuntimeEvaluateCodeGenerationPolicy, RuntimeEvaluateOutcome, RuntimeEvaluateResultMode,
};
use moli_page_types::{
    DocumentNodeAssociatedSnapshot, DocumentNodeAttributeSnapshot, DocumentNodeInspectorIdentity,
    DocumentNodeObjectSnapshot, DocumentNodeSnapshot, MAX_DOM_OUTPUT_TREE_DEPTH,
};
use moli_selector::QueryEngine;

mod child_frame_nodes;
use child_frame_nodes::{
    child_frame_document_contains_live_handle, collect_shadow_including_document_handles,
};
