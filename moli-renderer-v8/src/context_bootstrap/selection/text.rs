use super::*;
use crate::native_bridge::{NodeTreeRelation, character_data_text, node_type_number, related_node};

/// 文本节点的字符数。
pub(in crate::context_bootstrap) fn text_length<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> u32 {
    character_data_text(scope, node).map_or(0, |text| text.chars().count() as u32)
}

pub(in crate::context_bootstrap) fn first_text_descendant<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    text_descendant(scope, node, NodeTreeRelation::FirstChild, NodeTreeRelation::NextSibling)
}

pub(in crate::context_bootstrap) fn last_text_descendant<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    text_descendant(scope, node, NodeTreeRelation::LastChild, NodeTreeRelation::PreviousSibling)
}

/// 从 `node` 起按 `start`/`step` 的方向找第一个文本节点，包括 `node` 自身。
fn text_descendant<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
    start: NodeTreeRelation,
    step: NodeTreeRelation,
) -> Option<v8::Local<'s, v8::Object>> {
    if node_type_number(scope, node) == Some(3) {
        return Some(node);
    }
    let mut child = related_node(scope, node, start);
    while let Some(current) = child {
        if let Some(found) = text_descendant(scope, current, start, step) {
            return Some(found);
        }
        child = related_node(scope, current, step);
    }
    None
}
