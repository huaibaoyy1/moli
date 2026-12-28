use crate::selector::SelectorError;

use super::*;

pub(super) fn throw_named_error(
    scope: &mut v8::PinScope<'_, '_>,
    name: &str,
    message: &str,
    code: Option<u16>,
) {
    let Some(message_value) = v8_string(scope, message) else {
        return;
    };
    let exception = v8::Exception::error(scope, message_value);
    if let Some(object) = exception.to_object(scope) {
        if let Some(name_value) = v8_string(scope, name) {
            let _ = object.set(scope, v8str(scope, "name").into(), name_value.into());
        }
        if let Some(code) = code {
            let _ = object.set(
                scope,
                v8str(scope, "code").into(),
                v8::Number::new(scope, f64::from(code)).into(),
            );
        }
    }
    scope.throw_exception(exception);
}

pub(in crate::native_bridge) fn throw_native_selector_error_for_selector(
    scope: &mut v8::PinScope<'_, '_>,
    selector: &str,
    _error: &SelectorError,
) {
    // 页面只应看到 Chrome 的两种文本，解析器内部原因不外露。
    let message = if selector.trim().is_empty() { "The provided selector is empty.".to_owned() } else { format!("'{selector}' is not a valid selector.") };
    throw_dom_exception(scope, "SyntaxError", 12, message);
}

/// 抛出插入类操作的 `HierarchyRequestError`，正文按真实原因给出，与 Chrome 一致。
///
/// 参数：`runtime` 为所属文档运行时；`parent` 为目标父节点；`child` 为要插入的节点，未知时传 None。
/// 前缀由异常传播回调补全。无返回值。
pub(crate) fn throw_hierarchy_error(scope: &mut v8::PinScope<'_, '_>, runtime: &JsContextHost, parent: DomHandle, child: Option<DomHandle>) {
    let message = hierarchy_error_message(runtime, parent, child);
    throw_dom_exception(scope, "HierarchyRequestError", 3, message);
}

/// 同 [`throw_hierarchy_error`]，但已知插入位置：元素要放到文档类型之前时，这一原因优先于“只能有一个元素”。
///
/// `skipped` 为即将移走的节点，不参与位置判断。
pub(in crate::native_bridge) fn throw_hierarchy_error_before(scope: &mut v8::PinScope<'_, '_>, runtime: &JsContextHost, parent: DomHandle, child: Option<DomHandle>, reference: Option<DomHandle>, skipped: &[DomHandle]) {
    const ONLY_ONE: &str = "Only one element on document allowed.";
    let message = hierarchy_error_message(runtime, parent, child);
    let dom = runtime.dom_host();
    let before_doctype = message == ONLY_ONE && reference.is_some_and(|reference| {
        dom.child_handles(parent).skip_while(|handle| *handle != reference).filter(|handle| !skipped.contains(handle)).any(|handle| dom.node(handle).is_some_and(|node| node.node_type() == NodeType::DocumentType))
    });
    throw_dom_exception(scope, "HierarchyRequestError", 3, if before_doctype { "Can't insert an element before a doctype.".to_owned() } else { message });
}

/// 判断插入失败的原因并返回 Chrome 文本；检查顺序与 Blink `ContainerNode::EnsurePreInsertionValidity` 相同。
fn hierarchy_error_message(runtime: &JsContextHost, parent: DomHandle, child: Option<DomHandle>) -> String {
    const CONTAINS_PARENT: &str = "The new child element contains the parent.";
    let dom = runtime.dom_host();
    let Some(parent_node) = dom.node(parent) else { return CONTAINS_PARENT.to_owned(); };
    let is_document = parent_node.node_type() == NodeType::Document;
    if !is_document && !matches!(parent_node.node_type(), NodeType::DocumentFragment | NodeType::Element) {
        return "This node type does not support this method.".to_owned();
    }
    let Some(child_node) = child.and_then(|child| dom.node(child)) else { return CONTAINS_PARENT.to_owned(); };
    let candidates = if child_node.is_document_fragment() { child.into_iter().flat_map(|child| dom.child_handles(child)).collect::<Vec<_>>() } else { child.into_iter().collect() };
    let types = |handles: &[DomHandle]| handles.iter().filter_map(|handle| dom.node(*handle)).map(|node| node.node_type()).collect::<Vec<_>>();
    // 文档不能放进自己的后代；放进自己时 Chrome 报的是类型不符。
    let contains_parent = || std::iter::successors(Some(parent), |handle| dom.node(*handle).and_then(Node::parent_node)).any(|handle| Some(handle) == child);
    if !is_document && child_node.node_type() == NodeType::Document && contains_parent() { return CONTAINS_PARENT.to_owned(); }
    for node in candidates.iter().filter_map(|handle| dom.node(*handle)) {
        let misplaced = match node.node_type() {
            NodeType::Document => true,
            NodeType::Text | NodeType::CDataSection => is_document,
            NodeType::DocumentType => !is_document,
            _ => false,
        };
        if misplaced {
            return format!("Nodes of type '{}' may not be inserted inside nodes of type '{}'.", node.node_name(), parent_node.node_name());
        }
    }
    if !is_document { return CONTAINS_PARENT.to_owned(); }
    let existing = types(&dom.child_handles(parent).filter(|handle| !candidates.contains(handle)).collect::<Vec<_>>());
    let inserted = types(&candidates);
    let count = |list: &[NodeType], kind: NodeType| list.iter().filter(|item| **item == kind).count();
    if inserted.contains(&NodeType::DocumentType) {
        return if existing.contains(&NodeType::Element) { "Can't insert a doctype after the root element." } else { "Only one doctype on document allowed." }.to_owned();
    }
    if count(&existing, NodeType::Element) + count(&inserted, NodeType::Element) > 1 {
        return "Only one element on document allowed.".to_owned();
    }
    if inserted.contains(&NodeType::Element) { "Can't insert an element before a doctype.".to_owned() } else { CONTAINS_PARENT.to_owned() }
}
