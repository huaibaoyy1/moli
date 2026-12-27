//! `document.adoptedStyleSheets` 与影子根同名属性的可观察数组。
//!
//! 与 Chrome 一样用 V8 的 Proxy 包住内部数组：所有方法都继承自 `Array.prototype`，每次写入先校验再同步样式。
//! 内部数组只存在私有槽里，引擎其余部分直接读它。

use super::shared::ADOPTED_STYLE_SHEETS_SLOT;
use crate::{
    context_bootstrap::{
        adopted_style_sheet_installations_from_value, css_style_sheet_constructor_document_handle, css_style_sheet_is_constructed,
        sync_css_style_sheet_document_adopted_owner_tracking, sync_css_style_sheet_shadow_root_adopted_owner_tracking,
    },
    document_runtime::DomHandle,
    native_bridge::JsContextHost,
    util::{context_host_ptr_from_global_bridge, get_private_value, new_null_prototype_object, node_wrapper_from_handle, set_private_value, v8str},
    webidl,
};

const ADOPTED_STYLE_SHEETS_PROXY_SLOT: &str = "__moliAdoptedStyleSheetsProxy";
const ADOPTED_STYLE_SHEETS_ARRAY_OWNER_KIND_SLOT: &str = "__moliAdoptedStyleSheetsArrayOwnerKind";
const ADOPTED_STYLE_SHEETS_ARRAY_OWNER_HANDLE_SLOT: &str =
    "__moliAdoptedStyleSheetsArrayOwnerHandle";
const ADOPTED_STYLE_SHEETS_ARRAY_STYLE_DOCUMENT_HANDLE_SLOT: &str =
    "__moliAdoptedStyleSheetsArrayStyleDocumentHandle";
const ADOPTED_STYLE_SHEETS_ARRAY_OWNER_DOCUMENT: i32 = 1;
const ADOPTED_STYLE_SHEETS_ARRAY_OWNER_SHADOW_ROOT: i32 = 2;

#[derive(Clone, Copy)]
pub(in crate::native_bridge) enum AdoptedStyleSheetsArrayOwner {
    Document {
        validation_document: DomHandle,
        style_document: DomHandle,
    },
    ShadowRoot(DomHandle),
}

/// 取 `holder` 的内部数组，没有时建立空数组。
pub(in crate::native_bridge) fn adopted_style_sheets_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
    slot: &str,
    owner: AdoptedStyleSheetsArrayOwner,
) -> v8::Local<'s, v8::Array> {
    if let Some(array) = get_private_value(scope, holder, slot).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) {
        return array;
    }
    let array = v8::Array::new(scope, 0);
    set_adopted_style_sheets_array_owner(scope, array, owner);
    set_private_value(scope, holder, slot, array.into());
    array
}

/// 内部数组对应的、交给网页的 Proxy；同一数组始终返回同一个对象。
pub(in crate::native_bridge) fn adopted_style_sheets_proxy<'s>(scope: &mut v8::PinScope<'s, '_>, array: v8::Local<'s, v8::Array>) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(proxy) = get_private_value(scope, array.into(), ADOPTED_STYLE_SHEETS_PROXY_SLOT) {
        return Some(proxy);
    }
    let handler = new_null_prototype_object(scope);
    let traps = [
        ("set", v8::Function::new(scope, set_trap)?),
        ("defineProperty", v8::Function::new(scope, define_property_trap)?),
        ("deleteProperty", v8::Function::new(scope, delete_property_trap)?),
        ("preventExtensions", v8::Function::new(scope, prevent_extensions_trap)?),
    ];
    for (name, trap) in traps {
        handler.create_data_property(scope, v8str(scope, name).into(), trap.into())?;
    }
    let proxy: v8::Local<v8::Value> = v8::Proxy::new(scope, array.into(), handler)?.into();
    set_private_value(scope, array.into(), ADOPTED_STYLE_SHEETS_PROXY_SLOT, proxy);
    Some(proxy)
}

/// 把网页赋给 `adoptedStyleSheets` 的值转成样式表列表；任一项不合格就抛错并返回 None，原有内容不变。
pub(in crate::native_bridge) fn adopted_style_sheets_from_assignment<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    interface: &'static str,
    target_document: Option<DomHandle>,
) -> Option<Vec<v8::Local<'s, v8::Value>>> {
    let sheets = match webidl::convert::<webidl::Sequence<v8::Local<'s, v8::Value>>>(scope, value, webidl::Context::argument("", 0)) {
        Ok(sheets) => sheets.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return None;
        }
    };
    let api = format!("Failed to set the 'adoptedStyleSheets' property on '{interface}': ");
    sheets.iter().all(|sheet| validate_adopted_style_sheet(scope, *sheet, target_document, &api)).then_some(sheets)
}

/// 用 `sheets` 替换内部数组的内容；调用方负责同步样式。
pub(in crate::native_bridge) fn replace_adopted_style_sheets<'s>(scope: &mut v8::PinScope<'s, '_>, array: v8::Local<'s, v8::Array>, sheets: &[v8::Local<'s, v8::Value>]) {
    set_array_length(scope, array, 0);
    for (index, sheet) in sheets.iter().enumerate() {
        set_array_item(scope, array, index as u32, *sheet);
    }
}

/// 写入一项。用数据属性定义，不触发网页装在 `Array.prototype` 上的访问器。
fn set_array_item<'s>(scope: &mut v8::PinScope<'s, '_>, array: v8::Local<'s, v8::Array>, index: u32, value: v8::Local<'s, v8::Value>) {
    let key = v8::Integer::new_from_unsigned(scope, index).to_string(scope).expect("array index name");
    let _ = array.create_data_property(scope, key.into(), value);
}

fn set_array_length(scope: &mut v8::PinScope<'_, '_>, array: v8::Local<'_, v8::Array>, length: u32) {
    let value = v8::Integer::new_from_unsigned(scope, length);
    let _ = array.set(scope, v8str(scope, "length").into(), value.into());
}

/// 检查单个样式表；`api` 是 DOMException 的报错前缀，TypeError 的前缀由异常传播回调补全。
fn validate_adopted_style_sheet<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, target_document: Option<DomHandle>, api: &str) -> bool {
    let sheet = v8::Local::<v8::Object>::try_from(value).ok().filter(|sheet| crate::web_api_interfaces::CSSStyleSheet::is_instance(scope, *sheet));
    let Some(sheet) = sheet else {
        webidl::throw_type_error(scope, "Failed to convert value to 'CSSStyleSheet'.");
        return false;
    };
    if !css_style_sheet_is_constructed(scope, sheet) {
        webidl::throw_dom_exception(scope, "NotAllowedError", &format!("{api}Can't adopt non-constructed stylesheets."));
        return false;
    }
    if let (Some(sheet_document), Some(target_document)) = (css_style_sheet_constructor_document_handle(scope, sheet), target_document)
        && sheet_document != target_document
    {
        webidl::throw_dom_exception(scope, "NotAllowedError", &format!("{api}Sharing constructed stylesheets in multiple documents is not allowed"));
        return false;
    }
    true
}

enum ArrayKey {
    Index(u32),
    Length,
    Other,
}

/// 区分数组下标、`length` 与普通属性名；`01` 之类的写法不算下标。
fn array_key<'s>(scope: &mut v8::PinScope<'s, '_>, key: v8::Local<'s, v8::Value>) -> ArrayKey {
    let Ok(name) = v8::Local::<v8::String>::try_from(key) else {
        return ArrayKey::Other;
    };
    let name = name.to_rust_string_lossy(scope);
    if name == "length" {
        return ArrayKey::Length;
    }
    match name.parse::<u32>() {
        Ok(index) if index != u32::MAX && index.to_string() == name => ArrayKey::Index(index),
        _ => ArrayKey::Other,
    }
}

/// 写入一项并同步；下标越过末尾一位以上时返回 false，内容不合格时已抛出异常。
fn write_item<'s>(scope: &mut v8::PinScope<'s, '_>, array: v8::Local<'s, v8::Array>, index: u32, value: v8::Local<'s, v8::Value>) -> bool {
    if index > array.length() {
        return false;
    }
    let document = adopted_style_sheets_array_owner(scope, array.into()).and_then(|owner| {
        context_host_ptr_from_global_bridge(scope).and_then(|host| adopted_style_sheets_owner_document(unsafe { &*host }, owner))
    });
    if !validate_adopted_style_sheet(scope, value, document, "") {
        return false;
    }
    set_array_item(scope, array, index, value);
    sync_adopted_style_sheets_array_owner(scope, array.into());
    true
}

/// 改长度并同步；只能缩短。非法长度已抛出 RangeError。
fn write_length<'s>(scope: &mut v8::PinScope<'s, '_>, array: v8::Local<'s, v8::Array>, value: v8::Local<'s, v8::Value>) -> bool {
    let Some(number) = value.number_value(scope) else {
        return false;
    };
    let length = number as u32;
    if f64::from(length) != number {
        crate::util::throw_range_error(scope, "The provided length is invalid.");
        return false;
    }
    if length > array.length() {
        return false;
    }
    if length < array.length() {
        set_array_length(scope, array, length);
        sync_adopted_style_sheets_array_owner(scope, array.into());
    }
    true
}

fn trap_target<'s>(args: &v8::FunctionCallbackArguments<'s>) -> Option<v8::Local<'s, v8::Array>> {
    v8::Local::<v8::Array>::try_from(args.get(0)).ok()
}

fn set_trap<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(array) = trap_target(&args) else { return; };
    let (key, value) = (args.get(1), args.get(2));
    let written = match array_key(scope, key) {
        ArrayKey::Index(index) => write_item(scope, array, index, value),
        ArrayKey::Length => write_length(scope, array, value),
        ArrayKey::Other => array.set(scope, key, value).unwrap_or(false),
    };
    rv.set_bool(written);
}

fn define_property_trap<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(array) = trap_target(&args) else { return; };
    let Ok(source) = v8::Local::<v8::Object>::try_from(args.get(2)) else { return; };
    // V8 传入的描述对象只含网页给出的字段；只看自有属性，避免读到 `Object.prototype` 上的同名属性。
    let mut field = |name: &'static str| {
        let key = v8str(scope, name);
        if source.has_own_property(scope, key.into()) != Some(true) { return None; }
        source.get(scope, key.into())
    };
    let (value, getter, setter) = (field("value"), field("get"), field("set"));
    let (writable, enumerable, configurable) = (field("writable"), field("enumerable"), field("configurable"));
    let is = |flag: Option<v8::Local<'s, v8::Value>>, expected: bool| flag.is_some_and(|flag| flag.is_true() == expected);
    let accessor = getter.is_some() || setter.is_some();
    let defined = match array_key(scope, args.get(1)) {
        ArrayKey::Index(_) if accessor || is(writable, false) || is(enumerable, false) || is(configurable, false) => false,
        ArrayKey::Index(index) => value.is_none_or(|value| write_item(scope, array, index, value)),
        ArrayKey::Length if accessor || is(writable, false) || is(enumerable, true) || is(configurable, true) => false,
        ArrayKey::Length => value.is_none_or(|value| write_length(scope, array, value)),
        ArrayKey::Other => {
            let undefined: v8::Local<v8::Value> = v8::undefined(scope).into();
            let mut descriptor = if accessor {
                v8::PropertyDescriptor::new_from_get_set(getter.unwrap_or(undefined), setter.unwrap_or(undefined))
            } else {
                v8::PropertyDescriptor::new_from_value_writable(value.unwrap_or(undefined), is(writable, true))
            };
            descriptor.set_enumerable(is(enumerable, true));
            descriptor.set_configurable(is(configurable, true));
            v8::Local::<v8::Name>::try_from(args.get(1)).ok().and_then(|name| array.define_property(scope, name, &descriptor)).unwrap_or(false)
        }
    };
    rv.set_bool(defined);
}

fn delete_property_trap<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(array) = trap_target(&args) else { return; };
    let deleted = match array_key(scope, args.get(1)) {
        // 只允许删除最后一项，删除后长度减一。
        ArrayKey::Index(index) if index.checked_add(1) == Some(array.length()) => {
            set_array_length(scope, array, index);
            sync_adopted_style_sheets_array_owner(scope, array.into());
            true
        }
        ArrayKey::Index(_) | ArrayKey::Length => false,
        ArrayKey::Other => array.delete(scope, args.get(1)).unwrap_or(false),
    };
    rv.set_bool(deleted);
}

fn prevent_extensions_trap<'s>(_scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    rv.set_bool(false);
}

fn set_adopted_style_sheets_array_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    array: v8::Local<'s, v8::Array>,
    owner: AdoptedStyleSheetsArrayOwner,
) {
    let (kind, handle, style_document) = match owner {
        AdoptedStyleSheetsArrayOwner::Document {
            validation_document,
            style_document,
        } => (
            ADOPTED_STYLE_SHEETS_ARRAY_OWNER_DOCUMENT,
            validation_document.index_u32(),
            style_document.index_u32(),
        ),
        AdoptedStyleSheetsArrayOwner::ShadowRoot(handle) => (
            ADOPTED_STYLE_SHEETS_ARRAY_OWNER_SHADOW_ROOT,
            handle.index_u32(),
            handle.index_u32(),
        ),
    };
    set_private_value(
        scope,
        array.into(),
        ADOPTED_STYLE_SHEETS_ARRAY_OWNER_KIND_SLOT,
        v8::Integer::new(scope, kind).into(),
    );
    set_private_value(
        scope,
        array.into(),
        ADOPTED_STYLE_SHEETS_ARRAY_OWNER_HANDLE_SLOT,
        v8::Integer::new_from_unsigned(scope, handle).into(),
    );
    set_private_value(
        scope,
        array.into(),
        ADOPTED_STYLE_SHEETS_ARRAY_STYLE_DOCUMENT_HANDLE_SLOT,
        v8::Integer::new_from_unsigned(scope, style_document).into(),
    );
}

fn adopted_style_sheets_array_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    array: v8::Local<'s, v8::Object>,
) -> Option<AdoptedStyleSheetsArrayOwner> {
    let kind = get_private_value(scope, array, ADOPTED_STYLE_SHEETS_ARRAY_OWNER_KIND_SLOT)
        .and_then(|value| value.int32_value(scope))?;
    let handle = get_private_value(scope, array, ADOPTED_STYLE_SHEETS_ARRAY_OWNER_HANDLE_SLOT)
        .and_then(|value| value.uint32_value(scope))
        .map(|value| DomHandle::new(value as usize))?;
    match kind {
        ADOPTED_STYLE_SHEETS_ARRAY_OWNER_DOCUMENT => {
            let style_document = get_private_value(
                scope,
                array,
                ADOPTED_STYLE_SHEETS_ARRAY_STYLE_DOCUMENT_HANDLE_SLOT,
            )
            .and_then(|value| value.uint32_value(scope))
            .map(|value| DomHandle::new(value as usize))
            .unwrap_or(handle);
            Some(AdoptedStyleSheetsArrayOwner::Document {
                validation_document: handle,
                style_document,
            })
        }
        ADOPTED_STYLE_SHEETS_ARRAY_OWNER_SHADOW_ROOT => {
            Some(AdoptedStyleSheetsArrayOwner::ShadowRoot(handle))
        }
        _ => None,
    }
}

fn adopted_style_sheets_owner_document(
    runtime: &JsContextHost,
    owner: AdoptedStyleSheetsArrayOwner,
) -> Option<DomHandle> {
    match owner {
        AdoptedStyleSheetsArrayOwner::Document {
            validation_document,
            ..
        } => Some(validation_document),
        AdoptedStyleSheetsArrayOwner::ShadowRoot(handle) => runtime
            .dom_host()
            .node(handle)
            .and_then(crate::dom::native::Node::owner_document),
    }
}

fn sync_adopted_style_sheets_array_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    array: v8::Local<'s, v8::Object>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let host = unsafe { &mut *host_ptr };
    match adopted_style_sheets_array_owner(scope, array) {
        Some(AdoptedStyleSheetsArrayOwner::ShadowRoot(handle)) => {
            if !adopted_style_sheets_array_is_current_owner(
                scope,
                array,
                AdoptedStyleSheetsArrayOwner::ShadowRoot(handle),
            ) {
                return;
            }
            let installations = adopted_style_sheet_installations_from_value(scope, array.into());
            host.set_shadow_root_adopted_style_sheet_installations(handle, installations);
            sync_css_style_sheet_shadow_root_adopted_owner_tracking(scope, array, handle);
        }
        Some(AdoptedStyleSheetsArrayOwner::Document { style_document, .. }) => {
            if !adopted_style_sheets_array_is_current_owner(
                scope,
                array,
                AdoptedStyleSheetsArrayOwner::Document {
                    validation_document: style_document,
                    style_document,
                },
            ) {
                return;
            }
            let installations = adopted_style_sheet_installations_from_value(scope, array.into());
            host.set_document_adopted_style_sheet_installations(style_document, installations);
            sync_css_style_sheet_document_adopted_owner_tracking(scope, array, style_document);
            super::sync_document_fonts_for_handle(scope, host, style_document);
        }
        None => {}
    }
}

fn adopted_style_sheets_array_is_current_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    array: v8::Local<'s, v8::Object>,
    owner: AdoptedStyleSheetsArrayOwner,
) -> bool {
    let owner_handle = match owner {
        AdoptedStyleSheetsArrayOwner::Document { style_document, .. } => style_document,
        AdoptedStyleSheetsArrayOwner::ShadowRoot(handle) => handle,
    };
    node_wrapper_from_handle(scope, owner_handle)
        .and_then(|holder| {
            get_private_value(scope, holder, ADOPTED_STYLE_SHEETS_SLOT)
                .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        })
        .is_some_and(|current| current.strict_equals(array.into()))
}
