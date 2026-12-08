//! 显式扩展的原生深层查询；仅复用DOM树和节点包装，不更改标准查询与同源访问器。
use std::collections::{HashSet, VecDeque};
use super::{JsContextHost, OwnerDispatchScope, node, wrapped_handle_value};
use crate::{document_runtime::DomHandle, util::{context_host_ptr_from_global_bridge, throw_type_error}};

/// 校验当前Window执行归属；scope为调用Realm，返回宿主及当前Document，owner退役或关闭时抛TypeError；不读取可被页面替换的document属性。
pub(crate) fn owner(scope: &mut v8::PinScope<'_, '_>) -> Option<(*mut JsContextHost, DomHandle)> {
    let host = context_host_ptr_from_global_bridge(scope)?;
    let runtime = unsafe { &*host };
    let identity = runtime.current_runtime_window_execution_context_identity(scope)?;
    let document = match identity.dispatch_scope() {
        OwnerDispatchScope::Top => Some(runtime.document_handle()),
        OwnerDispatchScope::Child(frame) => runtime.child_browsing_context_document_handle(frame),
        OwnerDispatchScope::LightweightPopup(popup) => runtime.lightweight_popup_document_handle(popup),
    }?;
    Some((host, document))
}

/// 在节点所属文档Realm复用规范包装；host/handle为已校验的原生节点，local为调用文档，返回真实JS对象，owner不可用返回None；同文档保留当前isolated world身份，不能跨V8线程调用。
fn wrap<'s>(scope: &mut v8::PinScope<'s, '_>, host: *mut JsContextHost, handle: DomHandle, local: DomHandle) -> Option<v8::Local<'s, v8::Value>> {
    let document = unsafe { &*host }.dom_host().owner_document_handle(handle)?;
    if document == local { return wrapped_handle_value(scope, host, handle); }
    let context = node::node_owner_document_relevant_context(scope, host, handle)?;
    let scope = &mut v8::ContextScope::new(scope, context);
    if !crate::util::page_context_is_detached_document(context) && owner(scope) != Some((host, document)) { return None; }
    wrapped_handle_value(scope, host, handle)
}

/// 获取Element实际的open/closed根；参数为同一宿主管理的真实Element，返回ShadowRoot或null，非法参数/失效owner抛TypeError；不改变标准shadowRoot访问器，允许当前宿主的离树Element。
pub(crate) fn get_shadow_root<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((host, document)) = owner(scope) else { throw_type_error(scope, "huaibao.dom.getShadowRoot requires a live Window owner"); return; };
    let Ok(object) = v8::Local::<v8::Object>::try_from(args.get(0)) else { throw_type_error(scope, "getShadowRoot requires an Element"); return; };
    if !crate::web_api_interfaces::Element::is_instance(scope, object) { throw_type_error(scope, "getShadowRoot requires an Element"); return; }
    let Ok((object_host, handle)) = node::node_runtime_and_handle_from_object_or_detached(scope, object) else { throw_type_error(scope, "getShadowRoot requires a native Element"); return; };
    if object_host != host || !unsafe { &*host }.dom_host().node(handle).is_some_and(|node| node.is_element()) { throw_type_error(scope, "getShadowRoot requires an Element from this Page"); return; }
    let Some(root) = unsafe { &*host }.dom_host().shadow_root_handle(handle) else { rv.set_null(); return; };
    match wrap(scope, host, root, document) {
        Some(value) => rv.set(value),
        None => throw_type_error(scope, "ShadowRoot owner is unavailable"),
    }
}

/// 收集独立树域及匹配结果；host/document/selector为已校验输入，返回去重句柄或原生选择器错误，不修改DOM；每个域只查询和扫描一次，哈希集合保持O(1)去重，slot不再次展开已分配节点。
pub(crate) fn collect(host: &JsContextHost, document: DomHandle, selector: &str) -> Result<Vec<DomHandle>, crate::selector::SelectorError> {
    let mut roots = VecDeque::from([document]);
    let mut visited = HashSet::new();
    let mut matched = HashSet::new();
    let mut result = Vec::new();
    // 当前域DOM顺序优先，再按宿主出现顺序广度优先处理shadow/frame；选择器关系始终留在各自的树内。
    while let Some(root) = roots.pop_front() {
        if !visited.insert(root) { continue; }
        for handle in host.query_selector_all(Some(root), selector)? {
            if matched.insert(handle) { result.push(handle); }
        }
        let mut nodes = vec![root];
        while let Some(handle) = nodes.pop() {
            if let Some(shadow) = host.dom_host().shadow_root_handle(handle) { roots.push_back(shadow); }
            if host.child_browsing_context_is_live(handle) && let Some(child) = host.child_browsing_context_document_handle(handle) { roots.push_back(child); }
            let children = host.dom_host().child_handles(handle).collect::<Vec<_>>();
            nodes.extend(children.into_iter().rev());
        }
    }
    Ok(result)
}

/// 深层查询当前Document的元素；参数为一个原始CSS字符串，返回调用Realm的静态Array，成员属于各自文档Realm；无匹配返回空数组，无效选择器抛SyntaxError，非字符串或失效owner抛TypeError；同步只读，不等待frame加载。
pub(crate) fn query_all<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((host, document)) = owner(scope) else { throw_type_error(scope, "huaibao.dom.queryAll requires a live Window owner"); return; };
    if !args.get(0).is_string() { throw_type_error(scope, "queryAll requires a CSS selector string"); return; }
    let Some(selector) = args.get(0).to_string(scope).map(|value| value.to_rust_string_lossy(scope)) else { return; };
    let handles = match collect(unsafe { &*host }, document, &selector) {
        Ok(handles) => handles,
        Err(error) => { node::throw_native_selector_error_for_selector(scope, &selector, &error); return; }
    };
    let mut values = Vec::with_capacity(handles.len());
    for handle in handles {
        let Some(value) = wrap(scope, host, handle, document) else { throw_type_error(scope, "queryAll node owner is unavailable"); return; };
        values.push(value);
    }
    rv.set(v8::Array::new_with_elements(scope, &values).into());
}
