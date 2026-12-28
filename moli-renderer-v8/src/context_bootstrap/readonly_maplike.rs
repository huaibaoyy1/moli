//! WebIDL 只读映射（`readonly maplike`）的公共实现：`RTCStatsReport` 与 `AudioParamMap`。

use super::*;
use crate::context_bootstrap::bulk_surface::set_bulk_value;
use crate::context_bootstrap::constructors::data_objects::new_interface_object;
use crate::util::{get_private_object, get_private_value, materialize_hidden_function_template_prototype, set_private_value};
use crate::web_api_interfaces;
use crate::webidl_iterator::{NativeCollectionIteratorStep, SetlikeWebIdlIteratorMethod, advance_native_collection_iterator, invoke_webidl_collection_for_each_callback, new_native_set_iterator, prepare_webidl_collection_for_each_callback};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

/// 键集合与“键 → 值”映射；值为字符串时是 JSON 文本，读取时才解析。
const NAMES: &str = "__moliMaplikeNames";
const ENTRIES: &str = "__moliMaplikeEntries";
const ITERATOR_SOURCE: &str = "__moliMaplikeIteratorSource";
const ITERATOR_NEXT: &str = "__moliMaplikeIteratorNext";
const ITERATOR_KIND: &str = "__moliMaplikeIteratorKind";

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::RTCStatsReportIterator,
    intrinsic_prototype_parent = v8::Intrinsic::MapIteratorPrototype,
    prototype_to_string_tag = "RTCStatsReport Iterator",
    readonly_prototype,
    enumerable
)]
struct StatsIteratorPrototypeDeclaration {
    #[webapi(method, length = 0, callback = iterator_next_callback)]
    next: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::AudioParamMapIterator,
    intrinsic_prototype_parent = v8::Intrinsic::MapIteratorPrototype,
    prototype_to_string_tag = "AudioParamMap Iterator",
    readonly_prototype,
    enumerable
)]
struct AudioParamMapIteratorPrototypeDeclaration {
    #[webapi(method, length = 0, callback = iterator_next_callback)]
    next: (),
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct IteratorResultDeclaration<'s> {
    value: v8::Local<'s, v8::Value>,
    done: bool,
}

struct Collections<'s> { names: v8::Local<'s, v8::Set>, entries: v8::Local<'s, v8::Map> }

/// 按给定顺序建只读映射对象；`interface` 为 `RTCStatsReport` 或 `AudioParamMap`。
pub(in crate::context_bootstrap) fn new_maplike<'s>(scope: &mut v8::PinScope<'s, '_>, interface: &'static str, items: &[(v8::Local<'s, v8::String>, v8::Local<'s, v8::Value>)]) -> Option<v8::Local<'s, v8::Object>> {
    let object = new_interface_object(scope, interface)?;
    let (names, entries) = (v8::Set::new(scope), v8::Map::new(scope));
    for (name, value) in items {
        names.add(scope, (*name).into());
        entries.set(scope, (*name).into(), *value);
    }
    set_private_value(scope, object, NAMES, names.into());
    set_private_value(scope, object, ENTRIES, entries.into());
    let size = v8::Integer::new_from_unsigned(scope, items.len() as u32).into();
    set_bulk_value(scope, object, &format!("{interface}::size"), size);
    Some(object)
}

fn collections<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> Option<Collections<'s>> {
    let names = get_private_value(scope, object, NAMES).and_then(|value| v8::Local::<v8::Set>::try_from(value).ok())?;
    let entries = get_private_value(scope, object, ENTRIES).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok())?;
    Some(Collections { names, entries })
}

/// 取一个条目；JSON 文本每次解析出新对象，与 Chrome 的统计条目相同。
fn entry<'s>(scope: &mut v8::PinScope<'s, '_>, entries: v8::Local<'s, v8::Map>, name: v8::Local<'s, v8::Value>) -> v8::Local<'s, v8::Value> {
    let value = entries.get(scope, name).unwrap_or_else(|| v8::undefined(scope).into());
    match v8::Local::<v8::String>::try_from(value) {
        Ok(text) => v8::json::parse(scope, text).unwrap_or_else(|| v8::undefined(scope).into()),
        Err(_) => value,
    }
}

/// 映射方法；抛错时返回 `None`。
pub(in crate::context_bootstrap) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let Some(collections) = collections(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return None };
    if matches!(method, "get" | "has" | "forEach") && args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return None; }
    match method {
        "get" => { let name = args.get(0).to_string(scope)?; Some(entry(scope, collections.entries, name.into())) }
        "has" => { let name = args.get(0).to_string(scope)?; let known = collections.names.has(scope, name.into())?; Some(v8::Boolean::new(scope, known).into()) }
        "forEach" => {
            if !v8::Local::<v8::Object>::try_from(args.get(0)).is_ok_and(|callback| callback.is_callable()) { throw_type_error(scope, "parameter 1 is not of type 'Function'."); return None; }
            let operation = if interface == "AudioParamMap" { "AudioParamMap.forEach" } else { "RTCStatsReport.forEach" };
            let callback = prepare_webidl_collection_for_each_callback(scope, args.get(0), operation)?;
            let (source, next) = new_native_set_iterator(scope, collections.names, SetlikeWebIdlIteratorMethod::Values)?;
            while let Some(NativeCollectionIteratorStep::Value(name)) = advance_native_collection_iterator(scope, source, next) {
                let value = entry(scope, collections.entries, name);
                invoke_webidl_collection_for_each_callback(scope, &callback, args.get(1), value, name, args.this())?;
            }
            Some(v8::undefined(scope).into())
        }
        _ => iterator(scope, &collections, interface, method),
    }
}

fn iterator<'s>(scope: &mut v8::PinScope<'s, '_>, collections: &Collections<'s>, interface: &str, kind: &str) -> Option<v8::Local<'s, v8::Value>> {
    let (source, next) = new_native_set_iterator(scope, collections.names, SetlikeWebIdlIteratorMethod::Values)?;
    let global = scope.get_current_context().global(scope);
    let audio = interface == "AudioParamMap";
    let (name, slot) = if audio { ("AudioParamMap Iterator", "__moliAudioParamMapIteratorPrototype") } else { ("RTCStatsReport Iterator", "__moliRtcStatsIteratorPrototype") };
    let prototype = match get_private_object(scope, global, slot) {
        Some(prototype) => prototype,
        None => {
            let template = if audio { AudioParamMapIteratorPrototypeDeclaration::build(scope) } else { StatsIteratorPrototypeDeclaration::build(scope) };
            let prototype = materialize_hidden_function_template_prototype(scope, template)?;
            set_private_value(scope, global, slot, prototype.into());
            prototype
        }
    };
    let iterator = v8::Object::new(scope);
    iterator.set_prototype(scope, prototype.into());
    let kind = v8_string(scope, kind)?;
    for (slot, value) in [(ITERATOR_SOURCE, source.into()), (ITERATOR_NEXT, next.into()), (ENTRIES, collections.entries.into()), (ITERATOR_KIND, kind.into())] { set_private_value(scope, iterator, slot, value); }
    web_api_interfaces::initialize(scope, iterator, name).ok()?;
    Some(iterator.into())
}

/// 前进一步；非法 receiver 抛 TypeError。
fn iterator_next_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let this = args.this();
    let source = get_private_object(scope, this, ITERATOR_SOURCE);
    let next = get_private_value(scope, this, ITERATOR_NEXT).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok());
    let entries = get_private_value(scope, this, ENTRIES).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok());
    let (Some(source), Some(next), Some(entries)) = (source, next, entries) else { throw_type_error(scope, "Illegal invocation"); return };
    let kind = get_private_value(scope, this, ITERATOR_KIND).map(|kind| kind.to_rust_string_lossy(scope)).unwrap_or_default();
    let (value, done): (v8::Local<'s, v8::Value>, bool) = match advance_native_collection_iterator(scope, source, next) {
        None => return,
        Some(NativeCollectionIteratorStep::Done) => (v8::undefined(scope).into(), true),
        Some(NativeCollectionIteratorStep::Value(name)) => {
            if kind == "keys" { (name, false) } else {
                let value = entry(scope, entries, name);
                (if kind == "values" { value } else { v8::Array::new_with_elements(scope, &[name, value]).into() }, false)
            }
        }
    };
    if let Ok(result) = IteratorResultDeclaration::new(value, done).bind(scope) { rv.set(result.into()); }
}
