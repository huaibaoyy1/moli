use super::{
    array_contains_strict, array_push_value, context_host_ptr_from_global_bridge,
    define_non_enumerable_value_property as define_public_non_enumerable_value_property,
    global_constructor_prototype, object_bool_property as public_object_bool_property,
    object_number_property as public_object_number_property,
    object_property_as_object as public_object_property_as_object,
    object_string_property as public_object_string_property,
    throw_type_error, v8_string, v8str,
};
use crate::util::{new_null_prototype_object, private_key, set_private_value};

mod backend;
mod core;
mod cursor;
mod database;
mod event_target;
mod install;
mod operation_state;
mod runtime;
mod slots;
mod state;
mod storage_bucket;
mod stores;
mod tasks;
mod typed_state;
mod types;

use self::backend::*;
use self::core::*;
pub(in crate::context_bootstrap) use self::core::new_idb_dom_string_list;
use self::cursor::*;
use self::database::*;
use self::event_target::*;
use self::operation_state::*;
use self::runtime::*;
use self::slots::*;
use self::storage_bucket::{
    storage_bucket_quota_check_for_object_store, storage_bucket_quota_check_for_transaction,
    validate_storage_bucket_scope,
};
use self::stores::*;
use self::tasks::*;
use self::typed_state::*;
use self::types::*;

pub(in crate::context_bootstrap) use self::event_target::idb_version_change_event_constructor_callback;
pub(in crate::context_bootstrap) use self::event_target::{dispatch_script_idb_event, is_indexed_db_event_target};

pub(crate) use self::runtime::{
    bind_indexed_db_factory_to_window_execution_context, indexed_db_has_pending_tasks,
    materialized_indexed_db_factory_for_window, scoped_indexed_db_factory,
    set_worker_indexed_db_task_wake_for_context,
};
pub(crate) use self::tasks::{
    discard_indexed_db_task_by_id, flush_indexed_db_task_by_id, flush_next_indexed_db_task,
};
pub(crate) use self::typed_state::IndexedDbTaskId;
pub(crate) use self::typed_state::deactivate_indexed_db_transaction_after_microtask_checkpoint;
pub(crate) use self::typed_state::retain_indexed_db_state_in_retired_realm;
pub(in crate::context_bootstrap::indexed_db) use self::typed_state::schedule_indexed_db_transaction_deactivation_after_microtask_checkpoint;

pub(crate) fn flush_blocked_indexed_db_requests(scope: &mut v8::PinScope<'_, '_>) {
    flush_drain_blocked_open_requests_task(scope);
}

/// 从IDBCursorWithValue的私有槽读取当前游标值。
///
/// # 参数
/// - `scope`：当前Realm的V8作用域。
/// - `args`：包含IDBCursorWithValue receiver的getter参数。
/// - `rv`：V8返回值槽。
/// # 返回
/// 返回当前游标记录值；游标结束时返回`undefined`。
/// # 错误
/// 非IDBCursorWithValue receiver抛出`TypeError`。
/// # 调用注意事项
/// 游标移动时由`refresh_cursor_surface`更新同一私有槽。
pub(in crate::context_bootstrap) fn idb_cursor_with_value_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !crate::web_api_interfaces::IDBCursorWithValue::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(object_hidden_value(scope, args.this(), INDEXED_DB_CURSOR_VALUE_SLOT).unwrap_or_else(|| v8::undefined(scope).into()));
}

pub(in crate::context_bootstrap) use self::core::indexed_db_usage_bytes_for_storage_key;
pub(crate) use self::core::set_indexed_db_manager_for_context;
#[cfg(test)]
pub(crate) use self::core::{
    indexed_db_manager_context_slot_present_for_test,
    indexed_db_manager_isolate_slot_present_for_test,
};
pub(crate) use self::install::ensure_indexed_db_runtime_state;
pub(super) use self::install::{
    install_indexed_db_template_bindings, window_indexed_db_getter,
};
pub use self::state::{
    SharedIndexedDbManager, WeakIndexedDbManager, clear_indexed_db_origin,
    clear_indexed_db_origins_with_prefix, downgrade_indexed_db_manager,
    indexed_db_origin_usage_bytes, indexed_db_origins_with_prefix_usage_bytes,
    new_indexed_db_manager,
};
pub(in crate::context_bootstrap) use self::storage_bucket::scoped_storage_bucket_indexed_db_factory;
pub use moli_indexeddb::{
    IndexedDbQuotaCheck, Key, ObjectStoreOptions, OpenOptions, TransactionMode,
};

fn is_indexed_db_private_slot(slot: &str) -> bool {
    slot.starts_with("moli.IndexedDb.")
}

fn indexed_db_private_slot_fallback_allowed(slot: &str) -> bool {
    if slot.starts_with("moli.IndexedDb.runtime.") {
        return true;
    }
    matches!(
        slot,
        INDEXED_DB_TYPED_STATE_ID_SLOT
            | INDEXED_DB_TYPED_TASK_ID_SLOT
            | INDEXED_DB_DATABASE_NAME_SLOT
            | INDEXED_DB_DATABASE_VERSION_SLOT
            | INDEXED_DB_DATABASE_OBJECT_STORE_NAMES_SLOT
            | INDEXED_DB_DATABASE_ON_ABORT_SLOT
            | INDEXED_DB_DATABASE_ON_CLOSE_SLOT
            | INDEXED_DB_DATABASE_ON_ERROR_SLOT
            | INDEXED_DB_DATABASE_ON_VERSION_CHANGE_SLOT
            | INDEXED_DB_TRANSACTION_DATABASE_SLOT
            | INDEXED_DB_TRANSACTION_MODE_SLOT
            | INDEXED_DB_TRANSACTION_ERROR_SLOT
            | INDEXED_DB_TRANSACTION_OBJECT_STORE_NAMES_SLOT
            | INDEXED_DB_TRANSACTION_ON_ABORT_SLOT
            | INDEXED_DB_TRANSACTION_ON_COMPLETE_SLOT
            | INDEXED_DB_TRANSACTION_ON_ERROR_SLOT
            | INDEXED_DB_REQUEST_ON_SUCCESS_SLOT
            | INDEXED_DB_REQUEST_ON_ERROR_SLOT
            | INDEXED_DB_REQUEST_ON_BLOCKED_SLOT
            | INDEXED_DB_REQUEST_ON_UPGRADE_NEEDED_SLOT
            | INDEXED_DB_OBJECT_STORE_TRANSACTION_SLOT
            | INDEXED_DB_OBJECT_STORE_DATABASE_SLOT
            | INDEXED_DB_OBJECT_STORE_KEY_PATH_SLOT
            | INDEXED_DB_OBJECT_STORE_AUTO_INCREMENT_SLOT
            | INDEXED_DB_OBJECT_STORE_INDEX_NAMES_SLOT
            | INDEXED_DB_INDEX_NAME_SLOT
            | INDEXED_DB_INDEX_OBJECT_STORE_SLOT
            | INDEXED_DB_INDEX_KEY_PATH_SLOT
            | INDEXED_DB_INDEX_MULTI_ENTRY_SLOT
            | INDEXED_DB_INDEX_UNIQUE_SLOT
            | INDEXED_DB_CURSOR_SOURCE_SLOT
            | INDEXED_DB_CURSOR_DIRECTION_SLOT
            | INDEXED_DB_CURSOR_KEY_SLOT
            | INDEXED_DB_CURSOR_PRIMARY_KEY_SLOT
            | INDEXED_DB_CURSOR_VALUE_SLOT
            | INDEXED_DB_KEY_RANGE_LOWER_SLOT
            | INDEXED_DB_KEY_RANGE_UPPER_SLOT
            | INDEXED_DB_KEY_RANGE_LOWER_OPEN_SLOT
            | INDEXED_DB_KEY_RANGE_UPPER_OPEN_SLOT
    )
}

fn define_non_enumerable_value_property(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &'static str,
    value: v8::Local<'_, v8::Value>,
) {
    debug_assert!(is_indexed_db_private_slot(key));
    if set_indexed_db_typed_slot_value(scope, object, key, value) {
        return;
    }
    if !indexed_db_private_slot_fallback_allowed(key) {
        return;
    }
    set_private_value(scope, object, key, value);
}

fn define_non_enumerable_bool_property(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &'static str,
    value: bool,
) {
    debug_assert!(is_indexed_db_private_slot(key));
    let value = v8::Boolean::new(scope, value);
    if set_indexed_db_typed_slot_value(scope, object, key, value.into()) {
        return;
    }
    if !indexed_db_private_slot_fallback_allowed(key) {
        return;
    }
    set_private_value(scope, object, key, value.into());
}

fn set_indexed_db_slot_value(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &'static str,
    value: v8::Local<'_, v8::Value>,
) {
    debug_assert!(is_indexed_db_private_slot(key));
    if set_indexed_db_typed_slot_value(scope, object, key, value) {
        return;
    }
    if !indexed_db_private_slot_fallback_allowed(key) {
        return;
    }
    set_private_value(scope, object, key, value);
}

fn set_indexed_db_internal_object_property(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
    value: v8::Local<'_, v8::Value>,
) {
    let Some(key) = v8_string(scope, key) else {
        return;
    };
    let _ = object.define_own_property(scope, key.into(), value, v8::PropertyAttribute::NONE);
}

fn indexed_db_private_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let key = private_key(scope, key)?;
    let value = object.get_private(scope, key)?;
    if value.is_undefined() {
        None
    } else {
        Some(value)
    }
}

fn object_hidden_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    debug_assert!(is_indexed_db_private_slot(key));
    if let Some(value) = indexed_db_typed_slot_value(scope, object, key) {
        return Some(value);
    }
    if !indexed_db_private_slot_fallback_allowed(key) {
        return None;
    }
    indexed_db_private_value(scope, object, key)
}

/// IndexedDB 对象公开属性对应的私有槽。
///
/// 引擎内部按这些名字取值时直接读槽，不经过网页可改写的访问器；不是这些接口的实例或没有对应槽时返回 `None`。
fn idb_attribute_slot(scope: &mut v8::PinScope<'_, '_>, object: v8::Local<'_, v8::Object>, key: &str) -> Option<&'static str> {
    use crate::web_api_interfaces::{IDBCursor, IDBDatabase, IDBIndex, IDBKeyRange, IDBObjectStore, IDBRequest, IDBTransaction};
    let object = v8::Local::new(scope, object);
    const SLOTS: &[(&str, moli_webapi_declare::WebApiInterfaceDescriptor, &str)] = &[
        ("db", IDBTransaction::DESCRIPTOR, INDEXED_DB_TRANSACTION_DATABASE_SLOT),
        ("db", IDBObjectStore::DESCRIPTOR, INDEXED_DB_OBJECT_STORE_DATABASE_SLOT),
        ("mode", IDBTransaction::DESCRIPTOR, INDEXED_DB_TRANSACTION_MODE_SLOT),
        ("objectStoreNames", IDBTransaction::DESCRIPTOR, INDEXED_DB_TRANSACTION_OBJECT_STORE_NAMES_SLOT),
        ("objectStoreNames", IDBDatabase::DESCRIPTOR, INDEXED_DB_DATABASE_OBJECT_STORE_NAMES_SLOT),
        ("version", IDBDatabase::DESCRIPTOR, INDEXED_DB_DATABASE_VERSION_SLOT),
        ("transaction", IDBRequest::DESCRIPTOR, INDEXED_DB_REQUEST_TRANSACTION_SLOT),
        ("result", IDBRequest::DESCRIPTOR, INDEXED_DB_REQUEST_RESULT_SLOT),
        ("keyPath", IDBObjectStore::DESCRIPTOR, INDEXED_DB_OBJECT_STORE_KEY_PATH_SLOT),
        ("autoIncrement", IDBObjectStore::DESCRIPTOR, INDEXED_DB_OBJECT_STORE_AUTO_INCREMENT_SLOT),
        ("objectStore", IDBIndex::DESCRIPTOR, INDEXED_DB_INDEX_OBJECT_STORE_SLOT),
        ("source", IDBCursor::DESCRIPTOR, INDEXED_DB_CURSOR_SOURCE_SLOT),
        ("direction", IDBCursor::DESCRIPTOR, INDEXED_DB_CURSOR_DIRECTION_SLOT),
        ("lower", IDBKeyRange::DESCRIPTOR, INDEXED_DB_KEY_RANGE_LOWER_SLOT),
        ("upper", IDBKeyRange::DESCRIPTOR, INDEXED_DB_KEY_RANGE_UPPER_SLOT),
        ("lowerOpen", IDBKeyRange::DESCRIPTOR, INDEXED_DB_KEY_RANGE_LOWER_OPEN_SLOT),
        ("upperOpen", IDBKeyRange::DESCRIPTOR, INDEXED_DB_KEY_RANGE_UPPER_OPEN_SLOT),
    ];
    SLOTS.iter().find(|(name, interface, _)| *name == key && interface.is_instance(scope, object)).map(|(_, _, slot)| *slot)
}

/// 读取 IndexedDB 对象的公开属性值；取自私有槽，见 [`idb_attribute_slot`]。
fn idb_attribute_value<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'_, v8::Object>, key: &str) -> Option<v8::Local<'s, v8::Value>> {
    let slot = idb_attribute_slot(scope, object, key)?;
    object_hidden_value(scope, object, slot)
}

fn object_property_as_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let key = idb_attribute_slot(scope, object, key).unwrap_or(key);
    if is_indexed_db_private_slot(key) {
        object_hidden_value(scope, object, key)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    } else {
        public_object_property_as_object(scope, object, key)
    }
}

fn indexed_db_request_transaction_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    request: v8::Local<'_, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    object_hidden_value(scope, request, INDEXED_DB_REQUEST_TRANSACTION_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn set_indexed_db_request_surface_value(
    scope: &mut v8::PinScope<'_, '_>,
    request: v8::Local<'_, v8::Object>,
    slot: &'static str,
    _property: &'static str,
    value: v8::Local<'_, v8::Value>,
) {
    set_indexed_db_slot_value(scope, request, slot, value);
}

fn object_bool_property(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> Option<bool> {
    let key = idb_attribute_slot(scope, object, key).unwrap_or(key);
    if is_indexed_db_private_slot(key) {
        object_hidden_value(scope, object, key).map(|value| value.boolean_value(scope))
    } else {
        public_object_bool_property(scope, object, key)
    }
}

fn object_number_property(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> Option<f64> {
    let key = idb_attribute_slot(scope, object, key).unwrap_or(key);
    if is_indexed_db_private_slot(key) {
        object_hidden_value(scope, object, key)?.number_value(scope)
    } else {
        public_object_number_property(scope, object, key)
    }
}

fn object_string_property(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> Option<String> {
    let key = idb_attribute_slot(scope, object, key).unwrap_or(key);
    if is_indexed_db_private_slot(key) {
        object_hidden_value(scope, object, key)
            .and_then(|value| value.to_string(scope))
            .map(|value| value.to_rust_string_lossy(scope))
    } else {
        public_object_string_property(scope, object, key)
    }
}
