use super::super::{Document, DocumentReadyState};
use super::*;

pub(super) type ShadowTreeSlotSnapshot = (DomHandle, DomHandle, String, Vec<DomHandle>);

#[derive(Default)]
pub(super) struct SubtreeRemovalContext {
    pub(super) shadow_slots: Vec<ShadowTreeSlotSnapshot>,
    pub(super) shadow_hosts: Vec<DomHandle>,
    pub(super) open_popovers: Vec<DomHandle>,
}
use percent_encoding::percent_decode_str;

include!("document/document_state.rs");
include!("document/document_nodes.rs");
include!("document/shadow_tree.rs");

#[cfg(test)]
mod tests;
