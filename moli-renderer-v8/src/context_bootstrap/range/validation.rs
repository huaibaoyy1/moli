use super::*;
use crate::native_bridge::{NodeTreeRelation, character_data_text, node_runtime_and_handle_from_object_or_detached, node_type_number, related_node};

pub(in crate::context_bootstrap) fn range_validate_boundary_point<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
    offset: u32,
) -> bool {
    range_node_length(scope, container).is_some_and(|length| offset <= length)
}

/// 节点长度：字符数据为 UTF-16 码元数，其余为子节点个数；`node` 不是节点时返回 `None`。
pub(in crate::context_bootstrap) fn range_node_length<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
) -> Option<u32> {
    if let Some(text) = character_data_text(scope, node) {
        return Some(text.encode_utf16().count() as u32);
    }
    if let Ok((host, handle)) = node_runtime_and_handle_from_object_or_detached(scope, node) {
        return Some(unsafe { &*host }.dom_host().dom().child_ids(handle).count() as u32);
    }
    node_type_number(scope, node)?;
    let mut count = 0;
    let mut child = related_node(scope, node, NodeTreeRelation::FirstChild);
    while let Some(current) = child {
        count += 1;
        child = related_node(scope, current, NodeTreeRelation::NextSibling);
    }
    Some(count)
}

/// `child` 在 `parent` 中的位置；不是其子节点时返回 `None`。
pub(in crate::context_bootstrap) fn child_index<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    parent: v8::Local<'s, v8::Object>,
    child: v8::Local<'s, v8::Object>,
) -> Option<u32> {
    if !related_node(scope, child, NodeTreeRelation::ParentNode)?.strict_equals(parent.into()) {
        return None;
    }
    let mut index = 0;
    let mut current = child;
    while let Some(previous) = related_node(scope, current, NodeTreeRelation::PreviousSibling) {
        index += 1;
        current = previous;
    }
    Some(index)
}
