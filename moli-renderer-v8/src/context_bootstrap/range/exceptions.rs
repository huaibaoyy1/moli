pub(in crate::context_bootstrap) fn throw_named_dom_exception(
    scope: &mut v8::PinScope<'_, '_>,
    name: &'static str,
    message: &str,
) {
    crate::context_bootstrap::throw_dom_exception_value(scope, message, name);
}

/// 抛出边界偏移越界的 `IndexSizeError`；字符数据节点报长度，其余报“没有该子节点”，与 Chrome 一致。
///
/// 参数：`node` 为边界容器，`offset` 为越界的偏移。前缀由异常传播回调补全，无返回值。
pub(in crate::context_bootstrap) fn throw_boundary_offset_error<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, offset: u32) {
    let node_type = crate::util::object_number_property(scope, node, "nodeType").unwrap_or(0.0) as u32;
    let length = matches!(node_type, 3 | 4 | 7 | 8).then(|| super::range_node_length(scope, node)).flatten();
    let message = match length {
        Some(length) => format!("The offset {offset} is larger than the node's length ({length})."),
        None => format!("There is no child at offset {offset}."),
    };
    throw_named_dom_exception(scope, "IndexSizeError", &message);
}

/// 抛出“文档类型节点不能作边界”的 `InvalidNodeTypeError`；`node` 为页面传入的节点。
pub(in crate::context_bootstrap) fn throw_boundary_node_type_error<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) {
    let name = node.get(scope, crate::util::v8str(scope, "nodeName").into()).map(|name| name.to_rust_string_lossy(scope)).unwrap_or_default();
    throw_named_dom_exception(scope, "InvalidNodeTypeError", &format!("The node provided is of type '{name}'."));
}
