use crate::util::{get_private_value, set_private_value, throw_type_error};
use moli_webapi_declare::{bulk_receiver_ok, v8};

mod shell_declarations;

/// 按声明安装占位成员，`scope` 与 `template` 属于当前 Isolate，不改写现有对象。
pub(super) fn install_bulk_surface_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface: &str,
) {
    shell_declarations::install(scope, template, interface);
}

fn callback_key(scope: &mut v8::PinScope<'_, '_>, args: &v8::FunctionCallbackArguments<'_>) -> String {
    args.data().to_rust_string_lossy(scope)
}

fn bulk_value_slot(key: &str) -> String {
    format!("__moliBulkValue:{key}")
}

/// 读取批量接口属性保存的值；`key` 为“接口::属性”，没有写入过时返回 `None`。
pub(crate) fn bulk_value<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, key: &str) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, object, &bulk_value_slot(key))
}

/// 写入批量接口属性的值，由 [`bulk_getter_callback`] 读出；`key` 为“接口::属性”。
pub(crate) fn set_bulk_value<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, key: &str, value: v8::Local<'s, v8::Value>) {
    set_private_value(scope, object, &bulk_value_slot(key), value);
}

fn bulk_default<'s>(scope: &mut v8::PinScope<'s, '_>, key: &str) -> v8::Local<'s, v8::Value> {
    // 支持配置覆盖。
    if key == "Navigator::cpuPerformance" {
        return crate::fingerprint_profile::field(scope, "navigator", "cpuPerformance").unwrap_or_else(|| v8::Integer::new(scope, 2).into());
    }
    if matches!(key, "Screen::isExtended" | "Navigator::deprecatedRunAdAuctionEnforcesKAnonymity" | "ContentVisibilityAutoStateChangeEvent::skipped" | "MIDIAccess::sysexEnabled" | "HTMLGeolocationElement::isValid" | "HTMLGeolocationElement::autolocate" | "HTMLGeolocationElement::watch") { return v8::Boolean::new(scope, false).into(); }
    if matches!(key, "MIDIInputMap::size" | "MIDIOutputMap::size") { return v8::Integer::new(scope, 0).into(); }
    if let Some(text) = match key {
        "Animation::rangeStart" | "Animation::rangeEnd" => Some("normal"),
        "Animation::replaceState" => Some("active"),
        "MediaSession::playbackState" => Some("none"),
        "File::webkitRelativePath" => Some(""),
        _ => None,
    } { return crate::util::v8str(scope, text).into(); }
    if key.ends_with("::label") || key == "PerformanceServerTiming::description" {
        v8::String::empty(scope).into()
    } else {
        v8::null(scope).into()
    }
}

/// 合法占位调用返回 undefined，有实际行为的 SVG 成员除外；无效 receiver 抛 TypeError。
pub(crate) fn bulk_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    if !bulk_receiver_ok(scope, &args) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let key = callback_key(scope, &args);
    if super::svg_runtime::call_reflected(scope, &args, &mut rv, &key) { return; }
    if super::constructors::data_objects::call_method(scope, &args, &mut rv, &key) { return; }
    rv.set(v8::undefined(scope).into());
}

/// 占位静态方法：静态方法没有接收者检查，已有行为的成员按键执行，其余返回 undefined。
pub(crate) fn bulk_static_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    let key = callback_key(scope, &args);
    if !super::constructors::data_objects::call_method(scope, &args, &mut rv, &key) { rv.set_undefined(); }
}

/// 恒定的 `FrozenArray<DOMString>` 静态属性：`data` 为逗号分隔的内容，同一 Realm 始终返回同一数组。
pub(crate) fn frozen_strings_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    let text = args.data().to_rust_string_lossy(scope);
    let global = scope.get_current_context().global(scope);
    let slot = format!("__moliFrozenStrings::{text}");
    let list = get_private_value(scope, global, &slot).unwrap_or_else(|| {
        let list = crate::util::serialize_v8_array(scope, text.split(',').map(str::to_owned).collect::<Vec<_>>()).unwrap_or_else(|| v8::Array::new(scope, 0));
        let _ = list.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
        set_private_value(scope, global, &slot, list.into());
        list.into()
    });
    rv.set(list);
}

/// `navigator.scheduling.isInputPending()`：没有真实输入队列，恒为 `false`；参数不是字典时抛 TypeError。
pub(crate) fn is_input_pending_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    if !bulk_receiver_ok(scope, &args) { throw_type_error(scope, "Illegal invocation"); return; }
    let options = args.get(0);
    if !options.is_null_or_undefined() && !options.is_object() { throw_type_error(scope, "The provided value is not of type 'IsInputPendingOptions'."); return; }
    rv.set(v8::Boolean::new(scope, false).into());
}

/// 读取挂在合法 receiver 的占位值或默认值，无效 receiver 抛 TypeError。
pub(crate) fn bulk_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    if !bulk_receiver_ok(scope, &args) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let key = callback_key(scope, &args);
    let value = get_private_value(scope, args.this(), &bulk_value_slot(&key)).or_else(|| super::svg_runtime::get_reflected(scope, args.this(), &key)).or_else(|| super::constructors::data_objects::initial_media_value(scope, args.this(), &key)).unwrap_or_else(|| bulk_default(scope, &key));
    rv.set(value);
}

/// 把首个参数保存在合法 receiver 的占位槽，无返回值，无效 receiver 抛 TypeError；`onxxx` 同时登记为事件处理函数。
pub(crate) fn bulk_setter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s>) {
    if !bulk_receiver_ok(scope, &args) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let key = callback_key(scope, &args);
    if let Some(event_type) = key.split_once("::").and_then(|(_, member)| member.strip_prefix("on")) {
        super::set_event_handler_attribute(scope, args.this(), &bulk_value_slot(&key), event_type, args.get(0));
        return;
    }
    if super::svg_runtime::set_reflected(scope, args.this(), &key, args.get(0)) { return; }
    let value = match super::constructors::data_objects::convert_attribute(scope, args.this(), &key, args.get(0)) {
        None => args.get(0),
        Some(Some(value)) => value,
        Some(None) => return,
    };
    set_private_value(scope, args.this(), &bulk_value_slot(&key), value);
}
