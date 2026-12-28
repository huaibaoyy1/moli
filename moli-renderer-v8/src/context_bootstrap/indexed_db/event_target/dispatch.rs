use super::*;
use crate::context_bootstrap::events::{
    self, EVENT_STOP_IMMEDIATE_PROPAGATION_SLOT, EVENT_STOP_PROPAGATION_SLOT,
    clear_event_dispatch_fields, event_internal_bool_flag, set_event_current_target,
    set_event_dispatch_fields,
};
use crate::web_api_interfaces::{IDBOpenDBRequest, IDBRequest, IDBTransaction};
use crate::exception_reporting::invoke_event_handler;

/// 事件派发结果。
pub(in crate::context_bootstrap::indexed_db) struct IdbEventOutcome {
    /// 有监听器调用了 `preventDefault()`。
    pub(in crate::context_bootstrap::indexed_db) canceled: bool,
    /// 有监听器抛出异常；对请求事件来说，这会中止所在事务。
    pub(in crate::context_bootstrap::indexed_db) threw: bool,
}

/// 派发浏览器产生的 `success`、`error`、`abort`、`complete` 等事件。
///
/// `error` 与 `abort` 由请求经事务冒泡到数据库，其中只有 `error` 可取消。
pub(in crate::context_bootstrap::indexed_db) fn dispatch_idb_named_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    event_type: &str,
) -> IdbEventOutcome {
    let state = events::new_event_state(scope);
    let bubbles = matches!(event_type, "error" | "abort");
    events::initialize_event_object(scope, state, event_type, bubbles, event_type == "error");
    crate::web_api_interfaces::initialize(scope, state, "Event").expect("Event brand");
    let Some(event) = events::new_event_wrapper(scope, state) else {
        return IdbEventOutcome { canceled: false, threw: false };
    };
    events::mark_event_trusted(scope, event);
    dispatch_idb_event_object(scope, target, event)
}

pub(in crate::context_bootstrap::indexed_db) fn dispatch_idb_event_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    event: v8::Local<'s, v8::Object>,
) -> IdbEventOutcome {
    let mut outcome = IdbEventOutcome { canceled: false, threw: false };
    let Some(event_type) = object_string_property_defined(scope, event, "type") else {
        return outcome;
    };
    set_event_dispatch_fields(scope, target, event);
    let owner_scope = idb_event_target_owner_scope(scope, target);
    let previous_owner = owner_scope.enter(scope);
    let bubbles = crate::context_bootstrap::event_bool_attribute(scope, event, "bubbles");
    let mut current = Some(target);
    while let Some(receiver) = current {
        if !receiver.strict_equals(target.into()) {
            set_event_current_target(scope, event, receiver);
        }
        outcome.threw |= invoke_idb_listeners(scope, receiver, event, &event_type);
        let stopped = event_internal_bool_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT);
        current = if bubbles && !stopped { idb_event_parent(scope, receiver) } else { None };
    }
    clear_event_dispatch_fields(scope, event);
    owner_scope.defer_restore(scope, previous_owner);
    outcome.canceled =
        crate::context_bootstrap::event_bool_attribute(scope, event, "defaultPrevented");
    outcome
}

/// 事件的上一级目标：请求 → 事务 → 数据库。`open()` 与 `deleteDatabase()` 的请求没有上一级。
fn idb_event_parent<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    if IDBTransaction::is_instance(scope, target) {
        return object_property_as_object(scope, target, "db");
    }
    if IDBRequest::is_instance(scope, target) && !IDBOpenDBRequest::is_instance(scope, target) {
        return object_property_as_object(scope, target, "transaction");
    }
    None
}

/// 调用一个目标上的事件处理属性与监听器，返回其中是否有异常。
///
/// 异常照常上报给页面，但不影响后面的监听器。
fn invoke_idb_listeners<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    event: v8::Local<'s, v8::Object>,
    event_type: &str,
) -> bool {
    let mut threw = false;
    let listeners = event_listener_snapshot(scope, receiver, event_type);
    let handler_name = format!("on{event_type}");
    if let Some(handler_key) = v8_string(scope, &handler_name)
        && let Some(handler_value) = receiver.get(scope, handler_key.into())
        && let Ok(handler) = v8::Local::<v8::Function>::try_from(handler_value)
    {
        let result =
            invoke_event_handler(scope, &handler_name, handler, receiver.into(), &[event.into()]);
        threw |= result.is_err();
    }
    let listener_name = format!("{event_type} listener");
    for listener in listeners {
        if event_internal_bool_flag(scope, event, EVENT_STOP_IMMEDIATE_PROPAGATION_SLOT) {
            break;
        }
        let result =
            invoke_event_handler(scope, &listener_name, listener, receiver.into(), &[event.into()]);
        threw |= result.is_err();
    }
    threw
}

fn idb_event_target_owner_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) -> crate::native_bridge::OwnerDispatchScope {
    indexed_db_typed_owner_scope(scope, target)
        .expect("IDB event target should have typed owner state")
}
