use std::collections::HashSet;

use super::{
    JsContextHost,
    layout::LayoutInputChange,
    permissions::{permission_names_match, permission_override_name},
};
use crate::{
    document_runtime::{DocumentRuntime, DomHandle},
    dom::native::{
        DocumentReadyState, DomStylesheetOwnerChange, DomStylesheetOwnerChangeKind, Node,
    },
    native_bridge::element::label_control_handle,
    network::context::DocumentResourceLoader,
    style_engine::{
        AdoptedStyleSheetInstallation, CssCustomPropertyRegistration,
        CssCustomPropertyRegistrationError, FullStyleWorldSnapshot,
        OwnedStyleSourceDocumentContext, PreparedStyleWorldUpdate, StyleAttributeImpact,
        StyleMutationEffect, StyleObservationSnapshot, StyleViewport, StylesheetResourceSnapshot,
        StyloStyleEnvironment, StyloStylesheetSource,
    },
    {
        RendererWebStorageHandles,
        context_bootstrap::{
            SharedStorageBucketStore, SharedWebStorageStore, WeakIndexedDbManager,
        },
        types::SubresourceResourceType,
    },
};
use dom::ElementState as StyloElementState;
use moli_browser_profile::DEFAULT_WINDOW_SURFACE_PROFILE;

fn push_unique_handle(handles: &mut Vec<DomHandle>, handle: DomHandle) {
    if !handles.contains(&handle) {
        handles.push(handle);
    }
}

fn hover_chain_for_input_hit(runtime: &JsContextHost, hit: Option<DomHandle>) -> Vec<DomHandle> {
    let mut hovered = Vec::new();
    let mut visited = HashSet::new();
    let mut current = hit;
    while let Some(handle) = current {
        if !visited.insert(handle) {
            break;
        }
        let Some(node) = runtime.dom_host().node(handle) else {
            break;
        };
        if node.is_element() {
            push_unique_handle(&mut hovered, handle);
            if let Some(control) = label_control_handle(runtime, handle) {
                push_unique_handle(&mut hovered, control);
            }
        }
        if let Some(slot) = runtime.dom_host().assigned_slot_for_node(handle) {
            current = Some(slot);
            continue;
        }
        if let Some(parent) = runtime.dom_host().parent_node(handle) {
            current = if runtime.dom_host().is_shadow_root(parent) {
                runtime.dom_host().shadow_root_host(parent)
            } else {
                Some(parent)
            };
            continue;
        }
        current = node
            .is_document()
            .then(|| runtime.child_browsing_context_host_for_document_handle(handle))
            .flatten();
    }
    hovered
}

