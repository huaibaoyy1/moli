use super::{ACTIVE_CHILD_WINDOW_HANDLE_SLOT, JsContextHost};
use crate::{
    document_runtime::DomHandle,
    util::{context_host_ptr_from_global_bridge, get_private_value, set_private_value},
};

/// 当前代码代表的子框架：宿主代子框架执行时看临时标记，子框架自己的代码看所在 Realm 的登记身份。
pub(crate) fn active_child_window_handle(scope: &mut v8::PinScope<'_, '_>) -> Option<DomHandle> {
    child_window_handle_from_slot(scope, ACTIVE_CHILD_WINDOW_HANDLE_SLOT).or_else(|| {
        let context = scope.get_current_context();
        child_window_handle_from_realm(context)
    })
}

/// `context` 所属的子框架；不是当前有效的子框架 Realm 时返回 `None`。
fn child_window_handle_from_realm(context: v8::Local<'_, v8::Context>) -> Option<DomHandle> {
    let host = crate::util::context_host_ptr_from_context_slot(context)?;
    // SAFETY: 宿主指针由该 Realm 持有，在本次调用内有效且只读。
    let host = unsafe { &*host };
    host.window_execution_context_identity_for_access_check(context)
        .filter(|identity| host.window_execution_context_identity_is_current(*identity))
        .and_then(|identity| identity.dispatch_scope().child_window())
}

/// 发起当前脚本或微任务的子框架（HTML 的 entry settings object），与被调用接口所在的 Realm 无关。
pub(crate) fn entered_child_window_handle(scope: &mut v8::PinScope<'_, '_>) -> Option<DomHandle> {
    let context = scope.get_entered_or_microtask_context();
    child_window_handle_from_realm(context)
}

pub(crate) fn enter_active_child_window_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: Option<DomHandle>,
) -> v8::Local<'s, v8::Value> {
    let global = scope.get_current_context().global(scope);
    let previous = get_private_value(scope, global, ACTIVE_CHILD_WINDOW_HANDLE_SLOT)
        .unwrap_or_else(|| v8::undefined(scope).into());
    let next = handle
        .map(|handle| v8::BigInt::new_from_u64(scope, handle.index() as u64).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(scope, global, ACTIVE_CHILD_WINDOW_HANDLE_SLOT, next);
    previous
}

pub(crate) fn restore_active_child_window_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    previous: v8::Local<'s, v8::Value>,
) {
    let global = scope.get_current_context().global(scope);
    set_private_value(scope, global, ACTIVE_CHILD_WINDOW_HANDLE_SLOT, previous);
}

pub(crate) fn defer_active_child_window_restore<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    previous: v8::Local<'s, v8::Value>,
) {
    let previous_handle = child_window_handle_from_marker_data(scope, previous);
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        restore_active_child_window_scope(scope, previous);
        return;
    };
    unsafe { &mut *host_ptr }.defer_active_child_window_restore_until_checkpoint(previous_handle);
}

pub(crate) fn restore_deferred_active_child_window_scope_if_present(
    scope: &mut v8::PinScope<'_, '_>,
    host: &mut JsContextHost,
) -> bool {
    let Some(previous) = host.take_deferred_active_child_window_restore() else {
        return false;
    };
    restore_active_child_window_scope_to_handle(scope, previous);
    true
}

fn restore_active_child_window_scope_to_handle(
    scope: &mut v8::PinScope<'_, '_>,
    handle: Option<DomHandle>,
) {
    let value = handle
        .map(|handle| v8::BigInt::new_from_u64(scope, handle.index() as u64).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    let global = scope.get_current_context().global(scope);
    set_private_value(scope, global, ACTIVE_CHILD_WINDOW_HANDLE_SLOT, value);
}

pub(crate) fn child_window_handle_from_marker_data(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<DomHandle> {
    if let Ok(big) = v8::Local::<v8::BigInt>::try_from(value) {
        let (index, lossless) = big.u64_value();
        return lossless.then(|| DomHandle::new(index as usize));
    }
    value
        .number_value(scope)
        .filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0)
        .map(|value| DomHandle::new(value as usize))
}

fn child_window_handle_from_slot(
    scope: &mut v8::PinScope<'_, '_>,
    slot: &str,
) -> Option<DomHandle> {
    let global = scope.get_current_context().global(scope);
    let value = get_private_value(scope, global, slot)?;
    child_window_handle_from_marker_data(scope, value)
}
