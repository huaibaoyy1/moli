use moli_webapi_declare::v8;
use v8::MapFnTo;

use super::window_events::{window_event_handler_getter_function, window_event_handler_setter_function};
use crate::definitions::define_function_accessor_property;

mod global_surface_data_00;
mod global_surface_data_01;

#[derive(Clone, Copy)]
enum GlobalKind {
    Accessor,
    Method,
    Data,
}

#[derive(Clone, Copy)]
struct GlobalSpec {
    name: &'static str,
    enumerable: bool,
    configurable: bool,
    kind: GlobalKind,
    setter: bool,
    length: i32,
}

/// Chrome 只在安全上下文提供的可枚举 Window 成员。
const SECURE_CONTEXT_MEMBERS: &[&str] = &["cookieStore", "ondevicemotion", "ondeviceorientation", "ondeviceorientationabsolute", "onpointerrawupdate", "caches", "documentPictureInPicture", "fetchLater", "getScreenDetails", "queryLocalFonts", "showDirectoryPicker", "showOpenFilePicker", "showSaveFilePicker", "GPUBufferUsage", "GPUColorWrite", "GPUMapMode", "GPUShaderStage", "GPUTextureUsage"];

const SPECS: &[&[GlobalSpec]] = &[
    global_surface_data_00::SPECS,
    global_surface_data_01::SPECS,
];

/// 在已经创建的 Window global object 上补齐浏览器共有的 globalThis 成员。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `global`：已经创建的 Window global object。
/// - `secure_context`：文档是否处于安全上下文；否则删去仅安全上下文可见的成员。
/// # 返回
/// 无返回值；单项 descriptor 安装失败时跳过该成员。
/// # 错误
/// 不主动抛出；V8 单项定义失败不会阻断其他成员安装。
/// # 调用注意事项
/// 必须在 realm bootstrap 期间调用，且不能覆盖已经存在的专用实现。
pub(super) fn install_on_global<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    secure_context: bool,
) {
    if !secure_context {
        for name in SECURE_CONTEXT_MEMBERS { let _ = global.delete(scope, crate::util::v8str(scope, name).into()); }
    }
    for specs in SPECS {
        for spec in *specs {
            let Some(key) = v8::String::new(scope, spec.name) else {
                continue;
            };
            if global.has_own_property(scope, key.into()).unwrap_or(false) || !secure_context && SECURE_CONTEXT_MEMBERS.contains(&spec.name) {
                continue;
            }
            let attributes = global_attributes(*spec);
            match spec.kind {
                GlobalKind::Accessor if spec.name.starts_with("on") => {
                    let data = Some(key.into());
                    let _ = define_function_accessor_property(scope, global, spec.name, window_event_handler_getter_function, data, window_event_handler_setter_function, data, attributes);
                }
                GlobalKind::Accessor => {
                    let data: v8::Local<'s, v8::Value> = key.into();
                    let Some(getter) = v8::Function::builder(super::window_members::member_getter).data(data).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope) else { continue; };
                    let getter_name = crate::util::v8_string(scope, &format!("get {}", spec.name)).unwrap_or(key);
                    getter.set_name(getter_name);
                    let setter: v8::Local<'s, v8::Value> = if spec.setter {
                        let Some(setter) = v8::Function::builder(super::window_members::member_setter).data(data).length(1).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope) else { continue; };
                        let setter_name = crate::util::v8_string(scope, &format!("set {}", spec.name)).unwrap_or(key);
                        setter.set_name(setter_name);
                        setter.into()
                    } else { v8::undefined(scope).into() };
                    let mut descriptor = v8::PropertyDescriptor::new_from_get_set(getter.into(), setter);
                    descriptor.set_enumerable(spec.enumerable);
                    descriptor.set_configurable(spec.configurable);
                    let _ = global.define_property(scope, key.into(), &descriptor);
                }
                GlobalKind::Method => {
                    let callback: v8::FunctionCallback = match spec.name {
                        "webkitRequestAnimationFrame" => crate::window_host::window_request_animation_frame_callback.map_fn_to(),
                        "webkitCancelAnimationFrame" => crate::window_host::window_cancel_animation_frame_callback.map_fn_to(),
                        "queryLocalFonts" | "getScreenDetails" | "showOpenFilePicker" | "showSaveFilePicker" | "showDirectoryPicker" => gesture_gated_method.map_fn_to(),
                        _ => global_method.map_fn_to(),
                    };
                    let required: v8::Local<'_, v8::Value> = if spec.length == 0 { key.into() } else { v8::Integer::new(scope, spec.length).into() };
                    // 2 = V8 ExceptionContext::kOperation：缺参时补“Failed to execute 'x' on 'Window': ”。
                    let Some(function) = moli_webapi_declare::__private::build_contextual_function(scope, callback, spec.length, Some(required), "Window", spec.name, 2) else { continue };
                    let mut descriptor =
                        v8::PropertyDescriptor::new_from_value_writable(function.into(), true);
                    descriptor.set_enumerable(spec.enumerable);
                    descriptor.set_configurable(spec.configurable);
                    let _ = global.define_property(scope, key.into(), &descriptor);
                }
                GlobalKind::Data => {
                    let _ = global.set_lazy_data_property_with_configuration(scope, key.into(), v8::LazyDataPropertyConfiguration::new(super::window_members::gpu_constants_getter).property_attribute(attributes));
                }
            }
        }
    }
}

fn global_attributes(spec: GlobalSpec) -> v8::PropertyAttribute {
    let mut attributes = v8::PropertyAttribute::NONE;
    if !spec.enumerable {
        attributes = attributes | v8::PropertyAttribute::DONT_ENUM;
    }
    if !spec.configurable {
        attributes = attributes | v8::PropertyAttribute::DONT_DELETE;
    }
    attributes
}

/// 需要用户手势的 Window 方法：脚本调用没有手势，返回以 Chrome 原文拒绝的 Promise；回调数据是方法名。
fn gesture_gated_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let method = args.data().to_rust_string_lossy(scope);
    if !super::is_window_receiver(scope, args.this()) {
        let message = crate::util::v8_string(scope, &format!("Failed to execute '{method}' on 'Window': Illegal invocation")).unwrap_or_else(|| v8::String::empty(scope));
        let error = moli_v8_util::type_error(scope, message);
        if let Some(promise) = super::stream_adapter::rejected_promise_value(scope, error) { rv.set(promise); }
        return;
    }
    let (name, message) = match method.as_str() {
        "queryLocalFonts" => ("SecurityError", "User activation is required.".to_owned()),
        "getScreenDetails" => ("NotAllowedError", "Transient activation is required to request permission.".to_owned()),
        _ => ("SecurityError", format!("Failed to execute '{method}' on 'Window': Must be handling a user gesture to show a file picker.")),
    };
    let error = super::new_dom_exception_value(scope, &message, name);
    if let Some(promise) = super::stream_adapter::rejected_promise_value(scope, error) { rv.set(promise); }
}

/// 占位的 Window 方法：回调数据是必填参数个数（没有必填参数时是方法名），参数不足时抛 TypeError，否则返回 undefined。
fn global_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !super::window_receiver::require_window_receiver(scope, args.this()) { return; }
    let required = v8::Local::<v8::Int32>::try_from(args.data()).map_or(0, |count| count.value());
    if args.length() < required {
        moli_webapi_declare::__private::throw_missing_arguments(scope, required, args.length());
        return;
    }
    rv.set(v8::undefined(scope).into());
}
