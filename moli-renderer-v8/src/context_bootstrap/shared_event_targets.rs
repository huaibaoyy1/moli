//! A single listener list behind world-local Navigation and entry wrappers.
//! The list retains callback realms using the ordinary EventTarget machinery;
//! dispatch still runs once, with one cancellation/propagation state.

use super::{history_runtime::native, media_queries};
use crate::context_bootstrap::navigation_entry::wrappers as entry_wrappers;
use crate::util::{get_private_object, get_private_value, set_private_value};

const OWNER: &str = "__moliSharedEventTargetOwner";
const WRAPPERS: &str = "__moliSharedEventTargetWrappers";
const HANDLERS: [(&str, &str); 5] = [
    ("onnavigate", "navigate"),
    ("onnavigatesuccess", "navigatesuccess"),
    ("onnavigateerror", "navigateerror"),
    ("oncurrententrychange", "currententrychange"),
    ("ondispose", "dispose"),
];

pub(super) fn is_shared_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) -> bool {
    get_private_object(scope, target, OWNER).is_some()
}

pub(super) fn shared_target_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    get_private_object(scope, target, OWNER).unwrap_or(target)
}

pub(super) fn bind_shared_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    wrapper: v8::Local<'s, v8::Object>,
    owner: v8::Local<'s, v8::Object>,
) {
    let owner = shared_target_owner(scope, owner);
    set_private_value(scope, wrapper, OWNER, owner.into());
    if native::entry(scope, wrapper).is_none()
        && !crate::web_api_interfaces::AbortSignal::is_instance(scope, wrapper)
    {
        let context = wrapper
            .get_creation_context(scope)
            .expect("Navigation realm");
        let global = context.global(scope);
        let wrappers = get_private_value(scope, global, WRAPPERS)
            .and_then(|value| v8::Local::<v8::Map>::try_from(value).ok())
            .unwrap_or_else(|| {
                let map = v8::Map::new(scope);
                set_private_value(scope, global, WRAPPERS, map.into());
                map
            });
        let _ = wrappers.set(scope, owner.into(), wrapper.into());
    }
}

pub(super) fn target_in_realm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    context: v8::Local<'s, v8::Context>,
) -> v8::Local<'s, v8::Object> {
    let Some(owner) = get_private_object(scope, target, OWNER) else {
        return target;
    };
    if crate::web_api_interfaces::AbortSignal::is_instance(scope, owner) {
        return super::platform_object_worlds::in_realm(scope, owner.into(), context)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
            .unwrap_or(target);
    }
    if native::entry(scope, target).is_some() {
        let window = super::navigation_window::runtime_window_owner(scope, owner);
        let navigation = super::navigation_window::window_navigation_for_holder(scope, window);
        let context = navigation
            .map(|navigation| target_in_realm(scope, navigation, context))
            .and_then(|navigation| navigation.get_creation_context(scope))
            .unwrap_or(context);
        return entry_wrappers::in_realm(scope, owner, context);
    }
    let global = context.global(scope);
    get_private_value(scope, global, WRAPPERS)
        .and_then(|value| v8::Local::<v8::Map>::try_from(value).ok())
        .and_then(|map| map.get(scope, owner.into()))
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .unwrap_or(target)
}

/// 初始化共享事件目标的监听状态；scope/target 为 Realm 与品牌化实例，无返回值或新增错误；公开处理器访问器仅由接口原型声明安装。
pub(super) fn install_handlers<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>) {
    media_queries::install_simple_event_target_ordered_handlers(scope, target);
    bind_shared_target(scope, target, target);
}

/// 读取共享事件目标上的 WebIDL 事件处理器属性。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `args`：包含目标 receiver 和 handler 索引的回调参数。
/// - `rv`：接收 handler 值的返回槽。
/// # 返回
/// 将对应 handler 值或 `null` 写入返回槽。
/// # 错误
/// 无 Rust 错误；无效索引时保留默认的 `undefined`。
/// # 调用注意事项
/// `data` 索引必须与 `HANDLERS` 顺序一致，且 receiver 必须已有共享事件目标状态。
pub(super) fn handler_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let index = args.data().int32_value(scope).unwrap_or(-1) as usize;
    if let Some((slot, _)) = HANDLERS.get(index) {
        rv.set(
            get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::null(scope).into()),
        );
    }
}

/// 更新共享事件目标上的 WebIDL 事件处理器属性。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `args`：包含目标 receiver、handler 索引及待设置值的回调参数。
/// - `_rv`：V8 返回值句柄；setter 不写入该句柄。
/// # 返回
/// 无返回值；有效 handler 更新私有槽及对应的有序事件监听器。
/// # 错误
/// 无 Rust 错误；无效索引或缺少 listener 槽时不修改监听列表。
/// # 调用注意事项
/// `data` 索引必须与 `HANDLERS` 顺序一致，receiver 初始化时必须先标记 listener 槽。
pub(super) fn handler_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let index = args.data().int32_value(scope).unwrap_or(-1) as usize;
    let Some((slot, event_type)) = HANDLERS.get(index) else {
        return;
    };
    let target = args.this();
    let active = args.get(0).is_object();
    let value = if active {
        args.get(0)
    } else {
        v8::null(scope).into()
    };
    set_private_value(scope, target, slot, value);
    let Some(listeners) = media_queries::simple_event_target_slot_name(scope, target) else {
        return;
    };
    media_queries::simple_object_event_set_ordered_handler(
        scope, target, &listeners, event_type, slot, active,
    );
}
