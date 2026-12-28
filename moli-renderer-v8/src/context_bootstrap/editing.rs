//! 原生编辑（键入、拖放、`execCommand`）使用的选区与 Range 操作。
//!
//! 全部直接读写原生记录，不查找网页可改写的 `Selection`、`Range` 成员。
use super::range::{
    RangeBoundarySide, new_range_for_document, range_boundary_container_object, range_boundary_offset, set_range_boundary,
};
use super::range_algorithms::{create_contextual_fragment_internal, range_delete_contents, range_insert_node_at_boundary};
use super::selection::{
    selection_anchor_node, selection_anchor_offset, selection_clear, selection_dispatch_change, selection_focus_node,
    selection_focus_offset, selection_has_range, selection_is_collapsed_internal, selection_range,
};
use super::selection_callbacks::{
    selection_add_range_callback, selection_collapse_callback, selection_delete_from_document_callback,
    selection_select_all_children_callback,
};
use crate::util::call_native_callback;

/// 边界点：容器节点与偏移。
pub(crate) type EditingPoint<'s> = (v8::Local<'s, v8::Object>, u32);

/// 选区的锚点与焦点；没有选区时返回 `None`。
pub(crate) fn selection_ends<'s>(scope: &mut v8::PinScope<'s, '_>, selection: v8::Local<'s, v8::Object>) -> Option<(EditingPoint<'s>, EditingPoint<'s>)> {
    if !selection_has_range(scope, selection) {
        return None;
    }
    let anchor = selection_anchor_node(scope, selection)?;
    let focus = selection_focus_node(scope, selection)?;
    let anchor_offset = selection_anchor_offset(scope, selection);
    let focus_offset = selection_focus_offset(scope, selection);
    Some(((anchor, anchor_offset), (focus, focus_offset)))
}

/// 选区是否折叠；没有选区时为 `true`。
pub(crate) fn selection_is_collapsed<'s>(scope: &mut v8::PinScope<'s, '_>, selection: v8::Local<'s, v8::Object>) -> bool {
    selection_is_collapsed_internal(scope, selection)
}

/// 选区关联的 Range；没有选区时返回 `None`。
pub(crate) fn selection_first_range<'s>(scope: &mut v8::PinScope<'s, '_>, selection: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    selection_range(scope, selection)
}

/// 把选区折叠到指定边界点，与 `Selection.collapse()` 效果相同。
pub(crate) fn collapse_selection<'s>(scope: &mut v8::PinScope<'s, '_>, selection: v8::Local<'s, v8::Object>, node: v8::Local<'s, v8::Object>, offset: u32) {
    let offset = v8::Integer::new_from_unsigned(scope, offset);
    let _ = call_native_callback(scope, selection_collapse_callback, selection, &[node.into(), offset.into()]);
}

/// 选中 `node` 的全部子节点，与 `Selection.selectAllChildren()` 效果相同。
pub(crate) fn select_all_children<'s>(scope: &mut v8::PinScope<'s, '_>, selection: v8::Local<'s, v8::Object>, node: v8::Local<'s, v8::Object>) {
    let _ = call_native_callback(scope, selection_select_all_children_callback, selection, &[node.into()]);
}

/// 删除选区内容并折叠选区，与 `Selection.deleteFromDocument()` 效果相同。
pub(crate) fn delete_selection<'s>(scope: &mut v8::PinScope<'s, '_>, selection: v8::Local<'s, v8::Object>) {
    let _ = call_native_callback(scope, selection_delete_from_document_callback, selection, &[]);
}

/// 用 `range` 取代当前选区；添加时抛出异常则返回 `false`。
pub(crate) fn select_range<'s>(scope: &mut v8::PinScope<'s, '_>, selection: v8::Local<'s, v8::Object>, range: v8::Local<'s, v8::Object>) -> bool {
    if selection_has_range(scope, selection) {
        selection_clear(scope, selection);
        selection_dispatch_change(scope);
    }
    call_native_callback(scope, selection_add_range_callback, selection, &[range.into()]).is_some()
}

/// Range 的起点与终点。
pub(crate) fn range_ends<'s>(scope: &mut v8::PinScope<'s, '_>, range: v8::Local<'s, v8::Object>) -> Option<(EditingPoint<'s>, EditingPoint<'s>)> {
    let start = range_boundary_container_object(scope, range, RangeBoundarySide::Start)?;
    let end = range_boundary_container_object(scope, range, RangeBoundarySide::End)?;
    let start_offset = range_boundary_offset(scope, range, RangeBoundarySide::Start) as u32;
    let end_offset = range_boundary_offset(scope, range, RangeBoundarySide::End) as u32;
    Some(((start, start_offset), (end, end_offset)))
}

/// 在 `document` 上建覆盖两个边界点的 Range；调用方保证起点不晚于终点。
pub(crate) fn range_between<'s>(scope: &mut v8::PinScope<'s, '_>, document: v8::Local<'s, v8::Object>, start: EditingPoint<'s>, end: EditingPoint<'s>) -> Option<v8::Local<'s, v8::Object>> {
    let range = new_range_for_document(scope, document)?;
    set_range_boundary(scope, range, RangeBoundarySide::Start, start.0, start.1);
    set_range_boundary(scope, range, RangeBoundarySide::End, end.0, end.1);
    Some(range)
}

/// 删除 Range 覆盖的内容；算法抛出异常时返回 `false`。
pub(crate) fn delete_range_contents<'s>(scope: &mut v8::PinScope<'s, '_>, range: v8::Local<'s, v8::Object>) -> bool {
    range_delete_contents(scope, range).is_some()
}

/// 在 Range 起点插入节点；算法抛出异常时返回 `false`。
pub(crate) fn insert_node_at_range_start<'s>(scope: &mut v8::PinScope<'s, '_>, range: v8::Local<'s, v8::Object>, node: v8::Local<'s, v8::Object>) -> bool {
    let Some(((container, offset), _)) = range_ends(scope, range) else { return false };
    range_insert_node_at_boundary(scope, range, container, offset, node).is_some()
}

/// 以 Range 起点所在元素为上下文解析 HTML 片段。
pub(crate) fn fragment_for_range<'s>(scope: &mut v8::PinScope<'s, '_>, range: v8::Local<'s, v8::Object>, html: &str) -> Option<v8::Local<'s, v8::Object>> {
    let ((container, _), _) = range_ends(scope, range)?;
    let context = if crate::native_bridge::node_type_number(scope, container) == Some(3) {
        crate::native_bridge::related_node(scope, container, crate::native_bridge::NodeTreeRelation::ParentNode).unwrap_or(container)
    } else {
        container
    };
    create_contextual_fragment_internal(scope, range, context, html)
}
