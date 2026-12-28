use super::*;
use crate::context_bootstrap::{
    ensure_simple_event_target_slot,
    event_target_dispatch::finish_dispatch,
    events::{self, EVENT_STOP_PROPAGATION_SLOT, event_internal_bool_flag, set_event_composed_path, set_event_dispatch_fields},
    media_queries::{event_propagation_stopped, invoke_target_listeners},
};
use crate::web_api_interfaces::{IDBDatabase, IDBOpenDBRequest, IDBRequest, IDBTransaction};

/// 事件派发结果。
pub(in crate::context_bootstrap::indexed_db) struct IdbEventOutcome {
    /// 有监听器调用了 `preventDefault()`。
    pub(in crate::context_bootstrap::indexed_db) canceled: bool,
    /// 有监听器抛出异常；对请求事件来说，这会中止所在事务。
    pub(in crate::context_bootstrap::indexed_db) threw: bool,
}

/// 是否为按“请求 → 事务 → 数据库”传播事件的对象。
pub(in crate::context_bootstrap) fn is_indexed_db_event_target<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>) -> bool {
    IDBRequest::is_instance(scope, target) || IDBTransaction::is_instance(scope, target) || IDBDatabase::is_instance(scope, target)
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
    dispatch_idb_event_object(scope, target, event_type, event)
}

/// `dispatchEvent()` 派发的事件；调用方已完成参数检查。返回值为 `false` 表示被取消。
pub(in crate::context_bootstrap) fn dispatch_script_idb_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
) -> bool {
    !dispatch_idb_event_object(scope, target, event_type, event).canceled
}

/// 沿“请求 → 事务 → 数据库”派发：祖先捕获、目标、祖先冒泡（事件可冒泡时）。
pub(in crate::context_bootstrap::indexed_db) fn dispatch_idb_event_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
) -> IdbEventOutcome {
    let mut ancestors = Vec::with_capacity(2);
    while let Some(parent) = idb_event_parent(scope, ancestors.last().copied().unwrap_or(target)) {
        ancestors.push(parent);
    }
    set_event_dispatch_fields(scope, target, event);
    // Chrome 的 `composedPath()` 在这里只含当前目标。
    let path = v8::Array::new_with_elements(scope, &[target.into()]);
    set_event_composed_path(scope, event, path);
    let owner_scope = idb_event_target_owner_scope(scope, target);
    let previous_owner = owner_scope.enter(scope);
    let bubbles = crate::context_bootstrap::event_bool_attribute(scope, event, "bubbles");
    let steps = ancestors
        .iter()
        .rev()
        .map(|ancestor| (*ancestor, 1, true))
        .chain([(target, 2, true), (target, 2, false)])
        .chain(ancestors.iter().filter(|_| bubbles).map(|ancestor| (*ancestor, 3, false)))
        .collect::<Vec<_>>();
    let mut threw = false;
    if !event_internal_bool_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT) {
        for (receiver, phase, capture) in steps {
            let Some(listeners) = ensure_simple_event_target_slot(scope, receiver) else { continue };
            events::set_event_current_target(scope, event, receiver, phase);
            threw |= invoke_target_listeners(scope, receiver, &listeners, event_type, event, capture, None, None).threw;
            if event_propagation_stopped(scope, event) {
                break;
            }
        }
    }
    finish_dispatch(scope, event);
    owner_scope.defer_restore(scope, previous_owner);
    let canceled = crate::context_bootstrap::event_bool_attribute(scope, event, "defaultPrevented");
    IdbEventOutcome { canceled, threw }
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

fn idb_event_target_owner_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) -> crate::native_bridge::OwnerDispatchScope {
    indexed_db_typed_owner_scope(scope, target)
        .expect("IDB event target should have typed owner state")
}
