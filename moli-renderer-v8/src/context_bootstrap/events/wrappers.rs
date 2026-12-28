//! World-local Event wrappers over a private, V8-managed state object.
//!
//! The state is never passed to script. Keeping its JS values in the V8 heap
//! lets the collector trace cycles such as wrapper -> state -> detail -> wrapper.
//! Rust runs the dispatch algorithms; V8 owns the state and its lifetime.
//! The world cache contains weak wrappers, not persistent roots for that graph.

use super::*;
use crate::context_bootstrap::navigation_entry::wrappers as entry_wrappers;
use crate::context_bootstrap::{exposed_interfaces, world_wrappers};

// 仅含平台对象引用的访问器需要投射，标量直接读取 backing，避免鼠标坐标热路径转换字段名。
#[derive(Clone, Copy)]
enum AttributeProjection {
    Value,
    Target,
    PlatformObject,
    NavigationEntry,
    NavigationDestination,
}

impl AttributeProjection {
    fn for_property(property: &str) -> Self {
        match property {
            "target" | "srcElement" | "currentTarget" => Self::Target,
            "signal" | "formData" | "sourceElement" | "relatedTarget" | "submitter" | "source" | "dataTransfer" | "clipboardData" => {
                Self::PlatformObject
            }
            "from" => Self::NavigationEntry,
            "destination" => Self::NavigationDestination,
            // Arbitrary JS payloads (detail, data, reason, info, error, state)
            // retain their identity; they are not platform-object projections.
            _ => Self::Value,
        }
    }

    fn project<'s>(
        self,
        scope: &mut v8::PinScope<'s, '_>,
        wrapper: v8::Local<'s, v8::Object>,
        value: v8::Local<'s, v8::Value>,
    ) -> Option<v8::Local<'s, v8::Value>> {
        if matches!(self, Self::Value) {
            return Some(value);
        }
        let context = wrapper.get_creation_context(scope)?;
        match self {
            Self::Value => Some(value),
            Self::Target => Some(match v8::Local::<v8::Object>::try_from(value) {
                Ok(target) => crate::context_bootstrap::shared_event_targets::target_in_realm(
                    scope, target, context,
                )
                .into(),
                Err(_) => value,
            }),
            Self::PlatformObject => {
                crate::context_bootstrap::platform_object_worlds::in_realm(scope, value, context)
            }
            Self::NavigationEntry => Some(entry_wrappers::value_in_realm(scope, value, context)),
            Self::NavigationDestination => {
                let destination = v8::Local::<v8::Object>::try_from(value).ok()?;
                let scope = &mut v8::ContextScope::new(scope, context);
                crate::context_bootstrap::navigation_events::navigation_destination_for_realm(
                    scope,
                    destination,
                )
                .map(Into::into)
            }
        }
    }
}

pub(crate) fn new_event_state<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Object> {
    crate::util::new_null_prototype_object(scope)
}

/// 绑定事件状态但不把内部键投射为公开实例字段；scope/wrapper/state 为 Realm、实例和私有状态，返回初始化结果，品牌失败返回 None；仅规范的 isTrusted 为自有访问器。
pub(crate) fn initialize_event_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    wrapper: v8::Local<'s, v8::Object>,
    state: v8::Local<'s, v8::Object>,
) -> Option<()> {
    let interface = moli_webapi_declare::web_api_object_type(scope, state)?.name();
    crate::web_api_interfaces::initialize(scope, wrapper, interface).ok()?;
    set_private_value(
        scope,
        wrapper,
        super::base::EVENT_BACKING_SLOT,
        state.into(),
    );
    super::base::define_event_is_trusted_accessor(scope, wrapper);
    world_wrappers::insert(scope, state, wrapper);
    Some(())
}

pub(crate) fn new_event_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    state: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let state = event_backing(scope, state);
    let interface = moli_webapi_declare::web_api_object_type(scope, state)?.name();
    let prototype =
        exposed_interfaces::ensure_intrinsic_interface_prototype(scope, interface).ok()?;
    let wrapper = v8::Object::new(scope);
    if wrapper.set_prototype(scope, prototype.into()) != Some(true) {
        return None;
    }
    initialize_event_wrapper(scope, wrapper, state)?;
    Some(wrapper)
}

/// 读取事件标量状态；参数为作用域/含属性名的回调/返回槽，返回原始值，非法事件抛 TypeError；所属接口品牌由声明验证。
pub(in crate::context_bootstrap) fn event_value_attribute_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if event_initialized(scope, args.this()).is_none() {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let state = event_backing(scope, args.this());
    let Some(value) = state.get(scope, args.data()) else {
        return;
    };
    if value.is_undefined() && args.data().strict_equals(v8str(scope, "sourceCapabilities").into()) { rv.set_null(); return; }
    if value.is_undefined() && args.data().strict_equals(v8str(scope, "which").into()) { rv.set_uint32(0); return; }
    if value.is_undefined() {
        // 构造时没有写入的成员按接口缺省值返回。
        match args.data().to_rust_string_lossy(scope).as_str() {
            "persistentDeviceId" | "wheelDeltaX" | "wheelDeltaY" | "wheelDelta" => return rv.set_uint32(0),
            "momentum" => return rv.set_bool(false),
            "dataTransfer" | "userActivation" => return rv.set_null(),
            _ => {}
        }
    }
    rv.set(value);
}

/// 投影MouseEvent公开坐标；参数为原生receiver及静态坐标键，返回floor或真实Pointer原值，非法品牌抛TypeError；只读取私有状态，x/y严格复用raw client，不修改内部几何精度。
pub(in crate::context_bootstrap) fn mouse_event_coordinate_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !super::event_is_mouse_event(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let key = if args.data().strict_equals(v8str(scope, "x").into()) { v8str(scope, "clientX").into() } else if args.data().strict_equals(v8str(scope, "y").into()) { v8str(scope, "clientY").into() } else { args.data() };
    let state = event_backing(scope, args.this());
    let Some(value) = state.get(scope, key).and_then(|value| value.number_value(scope)) else { return; };
    let value = if super::event_mouse_coordinates_are_integer(scope, args.this()) { value.floor() } else { value };
    rv.set(v8::Number::new(scope, value).into());
}

/// 投影鼠标族movement的WebIDL long；参数为原生receiver及静态轴键，返回ToInt32结果，非法品牌抛TypeError；Pointer继承同规则，不对raw screen差取floor或改写私有状态。
pub(in crate::context_bootstrap) fn mouse_event_movement_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !super::event_is_mouse_event(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let state = event_backing(scope, args.this());
    if let Some(value) = state.get(scope, args.data()).and_then(|value| value.int32_value(scope)) { rv.set_int32(value); }
}

/// 投射MouseEvent旧引用属性；参数为合法事件与from/to键名，返回当前wrapper Realm中的节点或null，非法receiver抛TypeError；不增加标量坐标getter的分支/字符串工作。
pub(in crate::context_bootstrap) fn mouse_event_legacy_target_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if event_initialized(scope, args.this()).is_none() { throw_type_error(scope, "Illegal invocation"); return; }
    let state = event_backing(scope, args.this());
    if moli_webapi_declare::web_api_object_type(scope, state).is_some_and(|interface| interface.name() == "PointerEvent") { rv.set_null(); return; }
    let from_element = args.data().strict_equals(v8str(scope, "fromElement").into());
    let leaving = event_attribute(scope, args.this(), "type").and_then(|value| value.to_string(scope)).is_some_and(|value| matches!(value.to_rust_string_lossy(scope).as_str(), "mouseout" | "mouseleave"));
    let name = if from_element == leaving { "target" } else { "relatedTarget" };
    rv.set(event_attribute_in_wrapper(scope, args.this(), name).unwrap_or_else(|| v8::null(scope).into()));
}

/// 将事件引用投射到访问实例的 Realm；参数为作用域/带属性名的回调/返回槽，返回公开引用，非法事件抛 TypeError；基础标量 getter 不走字符串转换。
pub(in crate::context_bootstrap) fn event_projected_attribute_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if event_initialized(scope, args.this()).is_none() {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let property = args.data().to_rust_string_lossy(scope);
    if let Some(value) = event_attribute_in_wrapper(scope, args.this(), &property) {
        rv.set(value);
    }
}

pub(super) fn event_attribute_in_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    wrapper: v8::Local<'s, v8::Object>,
    property: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let value = event_attribute(scope, wrapper, property)?;
    AttributeProjection::for_property(property).project(scope, wrapper, value)
}

/// Engine reads must bypass the public wrapper, including own shadows and
/// getters. Constructors initialize these fields on the private state directly.
pub(crate) fn event_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'_, v8::Object>,
    property: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let state = event_backing(scope, event);
    state.get(scope, v8_string(scope, property)?.into())
}

pub(crate) fn event_bool_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'_, v8::Object>,
    property: &str,
) -> bool {
    event_attribute(scope, event, property).is_some_and(|value| value.boolean_value(scope))
}

pub(crate) fn event_private_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'_, v8::Object>,
    slot: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let state = event_backing(scope, event);
    get_private_value(scope, state, slot)
}

pub(crate) fn set_event_private_value(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
    slot: &str,
    value: v8::Local<'_, v8::Value>,
) {
    let state = event_backing(scope, event);
    set_private_value(scope, state, slot, value);
}
