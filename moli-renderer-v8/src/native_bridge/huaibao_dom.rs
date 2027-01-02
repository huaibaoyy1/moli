//! 显式扩展的原生深层查询；仅复用DOM树和节点包装，不更改标准查询与同源访问器。
use std::collections::{HashMap, HashSet, VecDeque};
use super::{JsContextHost, OwnerDispatchScope, bridge::push_wrapped_document_handles, node};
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

/// 在各节点所属文档Realm复用规范包装，按原顺序追加到values；host/handles为已校验的原生节点，local为调用文档，owner不可用返回None；同文档保留当前isolated world身份，不能跨V8线程调用。
/// 相邻且同文档的节点合成一批，每批只进入一次所属Context并校验一次归属。
fn wrap_all<'s>(scope: &mut v8::PinScope<'s, '_>, host: *mut JsContextHost, handles: &[DomHandle], local: DomHandle, values: &mut Vec<v8::Local<'s, v8::Value>>) -> Option<()> {
    let document_of = |handle: DomHandle| unsafe { &*host }.dom_host().owner_document_handle(handle);
    let mut rest = handles;
    while let Some(&first) = rest.first() {
        let document = document_of(first)?;
        let count = rest.iter().take_while(|handle| document_of(**handle) == Some(document)).count();
        let (batch, tail) = rest.split_at(count);
        rest = tail;
        if document == local { push_wrapped_document_handles(scope, host, document, batch, values)?; continue; }
        let context = node::node_owner_document_relevant_context(scope, host, first)?;
        let scope = &mut v8::ContextScope::new(scope, context);
        if !crate::util::page_context_is_detached_document(context) && owner(scope) != Some((host, document)) { return None; }
        push_wrapped_document_handles(scope, host, document, batch, values)?;
    }
    Some(())
}

/// 获取Element实际的open/closed根；参数为同一宿主管理的真实Element，返回ShadowRoot或null，非法参数/失效owner抛TypeError；不改变标准shadowRoot访问器，允许当前宿主的离树Element。
pub(crate) fn get_shadow_root<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((host, document)) = owner(scope) else { throw_type_error(scope, "huaibao.dom.getShadowRoot requires a live Window owner"); return; };
    let Ok(object) = v8::Local::<v8::Object>::try_from(args.get(0)) else { throw_type_error(scope, "getShadowRoot requires an Element"); return; };
    if !crate::web_api_interfaces::Element::is_instance(scope, object) { throw_type_error(scope, "getShadowRoot requires an Element"); return; }
    let Ok((object_host, handle)) = node::node_runtime_and_handle_from_object_or_detached(scope, object) else { throw_type_error(scope, "getShadowRoot requires a native Element"); return; };
    if object_host != host || !unsafe { &*host }.dom_host().node(handle).is_some_and(|node| node.is_element()) { throw_type_error(scope, "getShadowRoot requires an Element from this Page"); return; }
    let Some(root) = unsafe { &*host }.dom_host().shadow_root_handle(handle) else { rv.set_null(); return; };
    let mut values = Vec::with_capacity(1);
    match wrap_all(scope, host, &[root], document, &mut values) {
        Some(()) => rv.set(values[0]),
        None => throw_type_error(scope, "ShadowRoot owner is unavailable"),
    }
}

/// 按合同顺序逐棵给出可达的树（Document或ShadowRoot），不去展开slot；先调用文档，再按宿主出现顺序广度优先，每棵只出现一次，不修改DOM。
/// 下级树从现成的shadow/frame登记表反查，不逐节点扫描；只有取到第二棵树时才建立，第一棵就命中的查询没有这笔开销。
fn trees(host: &JsContextHost, document: DomHandle) -> impl Iterator<Item = DomHandle> + '_ {
    let mut pending = VecDeque::from([document]);
    let mut visited = HashSet::new();
    let mut expand = None;
    let mut hosts: Option<HashMap<DomHandle, Vec<DomHandle>>> = None;
    std::iter::from_fn(move || {
        let dom = host.dom_host();
        if let Some(tree) = expand.take() && let Some(mut children) = hosts.get_or_insert_with(|| hosts_by_tree(host)).remove(&tree) {
            dom.sort_handles_in_tree_order(tree, &mut children);
            for element in children {
                pending.extend(dom.shadow_root_handle(element));
                if host.child_browsing_context_is_live(element) { pending.extend(host.child_browsing_context_document_handle(element)); }
            }
        }
        while let Some(tree) = pending.pop_front() {
            if visited.insert(tree) { expand = Some(tree); return Some(tree); }
        }
        None
    })
}

/// 把全部shadow宿主与存活frame元素按所在的树分组；离树宿主也会分到自己的根下，但不会被trees访问到。
fn hosts_by_tree(host: &JsContextHost) -> HashMap<DomHandle, Vec<DomHandle>> {
    let dom = host.dom_host();
    let mut result: HashMap<DomHandle, Vec<DomHandle>> = HashMap::new();
    let frames = host.live_child_documents().map(|(element, _)| element).filter(|element| dom.shadow_root_handle(*element).is_none());
    for element in dom.shadow_host_handles().into_iter().chain(frames) {
        let mut root = element;
        while let Some(parent) = dom.parent_node(root) { root = parent; }
        result.entry(root).or_default().push(element);
    }
    result
}

/// 收集全部树的匹配结果；host/document/selector为已校验输入，返回句柄或原生选择器错误，不修改DOM；选择器只解析一次，关系始终留在各自的树内，树互不重叠故无需去重。
pub(crate) fn collect(host: &JsContextHost, document: DomHandle, selector: &str) -> Result<Vec<DomHandle>, crate::selector::SelectorError> {
    let selector = host.parse_selector(selector)?;
    Ok(trees(host, document).flat_map(|tree| host.query_all_parsed(tree, &selector)).collect())
}

/// 取collect结果的第一个，找到即停；参数与错误同collect，无匹配返回None。
pub(crate) fn first(host: &JsContextHost, document: DomHandle, selector: &str) -> Result<Option<DomHandle>, crate::selector::SelectorError> {
    let selector = host.parse_selector(selector)?;
    Ok(trees(host, document).find_map(|tree| host.query_first_parsed(tree, &selector)))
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
    if wrap_all(scope, host, &handles, document, &mut values).is_none() { throw_type_error(scope, "queryAll node owner is unavailable"); return; }
    rv.set(v8::Array::new_with_elements(scope, &values).into());
}
