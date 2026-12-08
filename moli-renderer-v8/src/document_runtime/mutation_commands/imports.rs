use std::time::Instant;

use dom::ElementState as StyloElementState;
use tracing::debug;

use crate::{
    style_engine::{self, StyleAttributeImpact},
    util::{utf16_split_units_lossy, utf16_units},
};
use moli_dom::native::{Element, Node, NodeType};

use super::*;

mod details;
mod tree;

#[cfg(test)]
pub(crate) use tree::ParserPostStepRuntimeWorkForTest;
pub(super) use tree::{ParserPostStepRuntimeWork, TreeAdoptionPlan};

// Imperative DOM command façade for already-materialized nodes. Text, attribute, and element-state
// commands remain here; structural append/insert/remove/replace plus their parser/runtime followups
// live under `tree/`, split by the owner of each preflight/apply invariant. HTML-string insertion
// remains in `document_write.rs` because it has separate parser and script-start semantics.
fn retained_old_state_for_handle(
    states: &[(DomHandle, StyloElementState)],
    handle: DomHandle,
) -> Option<StyloElementState> {
    states
        .iter()
        .find_map(|(candidate, state)| (*candidate == handle).then_some(*state))
}

#[derive(Clone, Copy)]
enum AttributeChangedReactionPolicy {
    DispatchNow,
    EnqueueInCurrentQueue,
}

#[derive(Clone, Copy)]
enum TextContentReactionPolicy {
    DispatchNow,
    AppendToCurrentQueue,
}
