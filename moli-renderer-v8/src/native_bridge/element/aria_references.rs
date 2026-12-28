//! 指向元素的 ARIA 属性（`ariaControlsElements`、`ariaActiveDescendantElement` 等），供 `Element` 与 `ElementInternals` 共用。
//!
//! 脚本设置的元素存在私有槽里，对应的内容属性变成空串；内容属性是非空文本时按 id 查找，槽里的旧值不再生效。

use super::*;

/// 不保存在内容属性里的 `ElementInternals` 成员也用同一套规则，只是没有 id 来源。
struct References<'s> {
    runtime_ptr: *mut JsContextHost,
    /// 声明引用的元素，决定哪些目标可见。
    source: DomHandle,
    /// 脚本设置的元素。
    explicit: Vec<v8::Local<'s, v8::Object>>,
    ids: String,
}

fn slot(attribute: &str) -> String {
    format!("__moliAriaElementReference:{attribute}")
}

fn is_singular(name: &str) -> bool {
    matches!(name, "aria-activedescendant" | "ariaActiveDescendantElement")
}

/// 目标与声明者同处一棵树，或位于包含声明者的外层树中才可见。
fn is_visible(runtime: &JsContextHost, source: DomHandle, target: DomHandle) -> bool {
    let dom = runtime.dom_host();
    let Some(target_root) = dom.root_node_handle(target) else { return false };
    let mut root = dom.root_node_handle(source);
    while let Some(current) = root {
        if current == target_root { return true; }
        root = dom.shadow_root_host(current).and_then(|host| dom.root_node_handle(host));
    }
    false
}

/// 可见目标：脚本设置的元素在前，没有时按 id 在声明者所在的树里查找。
fn targets<'s>(scope: &mut v8::PinScope<'s, '_>, references: &References<'s>) -> Vec<v8::Local<'s, v8::Value>> {
    let runtime = unsafe { &*references.runtime_ptr };
    let mut result = Vec::new();
    for element in &references.explicit {
        let visible = node_runtime_and_handle_from_object_or_detached(scope, *element).is_ok_and(|(runtime_ptr, handle)| std::ptr::eq(runtime_ptr, references.runtime_ptr) && is_visible(runtime, references.source, handle));
        if visible { result.push((*element).into()); }
    }
    let Some(root) = runtime.dom_host().root_node_handle(references.source) else { return result };
    for id in references.ids.split_ascii_whitespace() {
        let target = runtime.dom_host().element_handle_by_id_in_subtree(root, id);
        if let Some(target) = target && let Some(value) = crate::native_bridge::wrapped_handle_value(scope, references.runtime_ptr, target) { result.push(value); }
    }
    result
}

/// 单个引用返回元素或 null；多个引用返回冻结数组，内容没变时返回同一个数组。
fn value<'s>(scope: &mut v8::PinScope<'s, '_>, holder: v8::Local<'s, v8::Object>, name: &str, references: &References<'s>) -> v8::Local<'s, v8::Value> {
    let targets = targets(scope, references);
    if is_singular(name) { return targets.first().copied().unwrap_or_else(|| v8::null(scope).into()); }
    let cache = format!("{}:result", slot(name));
    if let Some(cached) = get_private_value(scope, holder, &cache).and_then(|cached| v8::Local::<v8::Array>::try_from(cached).ok())
        && cached.length() as usize == targets.len()
        && targets.iter().enumerate().all(|(index, target)| cached.get_index(scope, index as u32).is_some_and(|cached| cached.strict_equals(*target)))
    {
        return cached.into();
    }
    let array = v8::Array::new_with_elements(scope, &targets);
    let _ = array.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
    set_private_value(scope, holder, &cache, array.into());
    array.into()
}

/// 取出槽里保存的元素；从未设置或已清空时返回 `None`。
fn explicit_elements<'s>(scope: &mut v8::PinScope<'s, '_>, holder: v8::Local<'s, v8::Object>, name: &str) -> Option<Vec<v8::Local<'s, v8::Object>>> {
    let list = v8::Local::<v8::Array>::try_from(get_private_value(scope, holder, &slot(name))?).ok()?;
    Some((0..list.length()).filter_map(|index| v8::Local::<v8::Object>::try_from(list.get_index(scope, index)?).ok()).collect())
}

/// 转换并保存页面写入的值；返回 `None` 表示已抛错，否则返回是否设置了引用（null 与 undefined 表示清除）。
fn store<'s>(scope: &mut v8::PinScope<'s, '_>, holder: v8::Local<'s, v8::Object>, name: &str, input: v8::Local<'s, v8::Value>) -> Option<bool> {
    let list = if input.is_null_or_undefined() { None } else { Some(crate::context_bootstrap::element_references(scope, input, is_singular(name))?) };
    let stored = list.map_or_else(|| v8::null(scope).into(), Into::into);
    set_private_value(scope, holder, &slot(name), stored);
    Some(list.is_some())
}

pub(super) fn attribute_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    rv.set_null();
    let Some(name) = aria_attribute_name_from_data(scope, args.data()) else { return };
    let holder = args.this();
    let Ok((runtime_ptr, source)) = node_runtime_and_handle_from_object_or_detached(scope, holder) else { return };
    let Some(ids) = unsafe { &*runtime_ptr }.dom_host().get_attribute(source, &name) else { return };
    let explicit = if ids.is_empty() { explicit_elements(scope, holder, &name).unwrap_or_default() } else { Vec::new() };
    let result = value(scope, holder, &name, &References { runtime_ptr, source, explicit, ids });
    rv.set(result);
}

pub(super) fn attribute_setter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    rv.set_undefined();
    let Some(name) = aria_attribute_name_from_data(scope, args.data()) else { return };
    let holder = args.this();
    let Some(present) = store(scope, holder, &name, args.get(0)) else { return };
    let Ok((runtime_ptr, source)) = node_runtime_and_handle_from_object_or_detached(scope, holder) else { return };
    let runtime = unsafe { &mut *runtime_ptr };
    if present { let _ = runtime.set_attribute(scope, runtime_ptr, source, &name, ""); } else { let _ = runtime.remove_attribute(scope, runtime_ptr, source, &name); }
}

/// `ElementInternals` 的同名成员；`target` 为所属元素。
pub(super) fn internals_value<'s>(scope: &mut v8::PinScope<'s, '_>, internals: v8::Local<'s, v8::Object>, target: v8::Local<'s, v8::Object>, name: &str) -> Option<v8::Local<'s, v8::Value>> {
    let explicit = explicit_elements(scope, internals, name)?;
    let (runtime_ptr, source) = node_runtime_and_handle_from_object_or_detached(scope, target).ok()?;
    Some(value(scope, internals, name, &References { runtime_ptr, source, explicit, ids: String::new() }))
}

/// 写入 `ElementInternals` 的同名成员；类型不符时抛 TypeError 并保留原值。
pub(super) fn set_internals_value<'s>(scope: &mut v8::PinScope<'s, '_>, internals: v8::Local<'s, v8::Object>, name: &str, input: v8::Local<'s, v8::Value>) {
    let _ = store(scope, internals, name, input);
}
