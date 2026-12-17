//! `HTMLDocument` 命名属性（`document.<name>`，Web IDL `[LegacyOverrideBuiltIns]`）。
//! 行为按服务器无头 Chromium 130 实测（2026-12-17，`probe379`/`named-edge`）：
//! - 命名属性遮住原型上的内置成员和实例上的普通 expando（拦截器不设 NON_MASKING）；
//! - `[LegacyUnforgeable]` 的 `location` 例外；
//! - 只有带浏览上下文的文档（主文档、iframe 文档）才暴露；`createHTMLDocument()`、`new Document()` 的文档没有；
//! - 单个 iframe 命中返回其 WindowProxy，单个其他元素返回元素，多个返回实时 HTMLCollection；
//! - 描述符 writable/enumerable/configurable 均为 true；无 setter/deleter（赋值写入被遮住的自有属性）。

use super::DOCUMENT_ASSOCIATED_WINDOW_SLOT;
use crate::document_runtime::DomHandle;
use crate::native_bridge::JsContextHost;
use crate::native_bridge::named_access::{
    build_document_named_items_collection, document_named_item_handles,
    document_named_property_names,
};
use crate::native_bridge::node::node_runtime_and_handle_from_object;
use crate::util::get_private_value;

/// 给 HTMLDocument 包装模板装命名属性拦截器；只应对 `HTMLDocument` 描述符调用。
pub(in crate::native_bridge) fn install_document_named_property_handler(
    template: v8::Local<'_, v8::ObjectTemplate>,
) {
    template.set_named_property_handler(
        v8::NamedPropertyHandlerConfiguration::new()
            .getter(document_named_property_getter)
            .query(document_named_property_query)
            .enumerator(document_named_property_enumerator)
            // 不设 NON_MASKING：[LegacyOverrideBuiltIns] 要求命名属性先于原型与 expando。
            .flags(v8::PropertyHandlerFlags::ONLY_INTERCEPT_STRINGS),
    );
}

/// 解析 holder 对应的文档；文档没有浏览上下文时返回 None（Chromium 中这类文档没有命名属性）。
fn browsing_context_document<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
) -> Option<(*mut JsContextHost, DomHandle)> {
    let (runtime_ptr, document) = node_runtime_and_handle_from_object(scope, holder).ok()?;
    let is_main = unsafe { &*runtime_ptr }.dom_host().document_handle() == document;
    (is_main || get_private_value(scope, holder, DOCUMENT_ASSOCIATED_WINDOW_SLOT).is_some())
        .then_some((runtime_ptr, document))
}

/// 查 `key` 命中的元素；未命中、空名或 `location` 时返回 None。每次读取 document 属性都会走到这里，未命中路径只做索引查找。
fn document_named_lookup<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Name>,
    holder: v8::Local<'s, v8::Object>,
) -> Option<(*mut JsContextHost, DomHandle, String, Vec<DomHandle>)> {
    let key = v8::Local::<v8::String>::try_from(key).ok()?;
    if key.length() == 0 {
        return None;
    }
    let name = key.to_rust_string_lossy(scope);
    if name == "location" {
        return None;
    }
    let (runtime_ptr, document) = browsing_context_document(scope, holder)?;
    let handles = document_named_item_handles(unsafe { &*runtime_ptr }.dom_host(), document, &name);
    (!handles.is_empty()).then_some((runtime_ptr, document, name, handles))
}

fn document_named_property_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Name>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) -> v8::Intercepted {
    let holder = args.holder();
    let Some((runtime_ptr, document, name, handles)) = document_named_lookup(scope, key, holder)
    else {
        return v8::Intercepted::kNo;
    };
    let Some(context) = holder.get_creation_context(scope) else {
        return v8::Intercepted::kNo;
    };
    let scope = &mut v8::ContextScope::new(scope, context);
    let value: Option<v8::Local<'_, v8::Value>> = match handles.as_slice() {
        [handle] => single_named_item_value(scope, runtime_ptr, document, *handle),
        _ => build_document_named_items_collection(scope, runtime_ptr, document, &name)
            .map(Into::into),
    };
    let Some(value) = value else {
        return v8::Intercepted::kNo;
    };
    rv.set(value);
    v8::Intercepted::kYes
}

/// 单个命中：iframe 返回其 WindowProxy（拿不到时退回元素本身），其他元素返回包装对象。
fn single_named_item_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    document: DomHandle,
    handle: DomHandle,
) -> Option<v8::Local<'s, v8::Value>> {
    let host = unsafe { &mut *runtime_ptr };
    if host.dom_host().is_html_element_named(handle, "iframe") {
        // 与 window[index] 一致：顶层文档里的 iframe 走 top 视角的 WindowProxy，子文档里的走子窗口包装。
        let window = if host.dom_host().document_handle() == document {
            host.child_browsing_context_window_proxy_for_top(scope, handle)
        } else {
            host.child_browsing_context_window_wrapper(scope, handle)
        };
        if let Some(window) = window {
            return Some(window.into());
        }
    }
    unsafe { &mut *runtime_ptr }
        .native_bridge_mut()
        .wrap_handle(scope, runtime_ptr, handle)
        .map(Into::into)
}

fn document_named_property_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Name>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Integer>,
) -> v8::Intercepted {
    if document_named_lookup(scope, key, args.holder()).is_none() {
        return v8::Intercepted::kNo;
    }
    // Chromium 实测描述符为 writable/enumerable/configurable 全 true。
    rv.set_int32(v8::PropertyAttribute::NONE.as_u32() as i32);
    v8::Intercepted::kYes
}

fn document_named_property_enumerator<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Array>,
) {
    let Some((runtime_ptr, document)) = browsing_context_document(scope, args.holder()) else {
        rv.set(v8::Array::new(scope, 0));
        return;
    };
    let names = document_named_property_names(unsafe { &*runtime_ptr }.dom_host(), document);
    let values = names
        .iter()
        .filter(|name| name.as_str() != "location")
        .filter_map(|name| v8::String::new(scope, name).map(Into::into))
        .collect::<Vec<v8::Local<'_, v8::Value>>>();
    rv.set(v8::Array::new_with_elements(scope, &values));
}
