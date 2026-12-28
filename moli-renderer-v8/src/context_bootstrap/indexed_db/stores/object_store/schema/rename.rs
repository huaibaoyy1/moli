//! `IDBObjectStore.name`、`IDBIndex.name` 的写入：只能在版本升级事务内改名。
use super::*;

/// 改名前的检查，顺序与 Chrome 一致：事务类型、是否已删除、事务是否仍可用。
fn check_rename<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transaction: v8::Local<'s, v8::Object>,
    interface: &str,
    deleted: Option<&str>,
) -> bool {
    let (message, name) = if object_string_property(scope, transaction, "mode").as_deref()
        != Some("versionchange")
    {
        ("The database is not running a version change transaction.", "InvalidStateError")
    } else if let Some(message) = deleted {
        (message, "InvalidStateError")
    } else if object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_ACTIVE_SLOT)
        .unwrap_or(false)
    {
        return true;
    } else if object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_FINISHED_SLOT)
        .unwrap_or(false)
    {
        ("The transaction has finished.", "TransactionInactiveError")
    } else {
        ("The transaction is not active.", "TransactionInactiveError")
    };
    throw_rename_error(scope, interface, message, name);
    false
}

fn throw_rename_error(
    scope: &mut v8::PinScope<'_, '_>,
    interface: &str,
    message: &str,
    name: &str,
) {
    let message = format!("Failed to set the 'name' property on '{interface}': {message}");
    crate::context_bootstrap::throw_dom_exception_value(scope, &message, name);
}

pub(in crate::context_bootstrap::indexed_db) fn idb_object_store_name_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    const INTERFACE: &str = "IDBObjectStore";
    let store = args.this();
    if !crate::web_api_interfaces::IDBObjectStore::is_instance(scope, store) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(new_name) = args.get(0).to_string(scope) else {
        return;
    };
    let new_name = new_name.to_rust_string_lossy(scope);
    let (Some(transaction), Some(database), Some(name)) = (
        indexed_db_object_store_transaction(scope, store),
        indexed_db_object_store_database(scope, store),
        indexed_db_object_store_name(scope, store),
    ) else {
        return;
    };
    let metadata = indexed_db_database_store_metadata(scope, database, &name);
    let deleted = metadata.is_none().then_some("The object store has been deleted.");
    if !check_rename(scope, transaction, INTERFACE, deleted) || name == new_name {
        return;
    }
    let (Some(metadata), Some(handle)) =
        (metadata, transaction_handle_from_value(scope, transaction.into()))
    else {
        return;
    };
    match with_indexed_db_manager(scope, |manager| {
        manager.rename_object_store(handle, &name, &new_name)
    }) {
        Ok(()) => {
            let metadata = metadata.renamed(&new_name);
            let _ = remove_database_store_metadata(scope, database, &name);
            let _ = set_database_store_metadata(scope, database, metadata.info(), &metadata.indexes_in_name_order());
            sync_transaction_object_store_names_from_database(scope, transaction, database);
            let _ = sync_store_surface_from_metadata(scope, store, metadata);
            forget_idb_child(scope, transaction, &name);
            remember_idb_child(scope, transaction, &new_name, store);
        }
        Err(moli_indexeddb::IndexedDbError::Constraint(_)) => throw_rename_error(
            scope,
            INTERFACE,
            "An object store with the specified name already exists.",
            "ConstraintError",
        ),
        Err(error) => {
            let error = request_error_object(scope, &error);
            scope.throw_exception(error);
        }
    }
}

pub(in crate::context_bootstrap::indexed_db) fn idb_index_name_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    const INTERFACE: &str = "IDBIndex";
    let index = args.this();
    if !crate::web_api_interfaces::IDBIndex::is_instance(scope, index) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(new_name) = args.get(0).to_string(scope) else {
        return;
    };
    let new_name = new_name.to_rust_string_lossy(scope);
    let (Some(store), Some(info)) = (
        indexed_db_index_object_store(scope, index),
        indexed_db_index_info(scope, index),
    ) else {
        return;
    };
    let (Some(transaction), Some(database), Some(store_name)) = (
        indexed_db_object_store_transaction(scope, store),
        indexed_db_object_store_database(scope, store),
        indexed_db_object_store_name(scope, store),
    ) else {
        return;
    };
    let exists = indexed_db_database_store_metadata(scope, database, &store_name)
        .is_some_and(|metadata| metadata.index(&info.name).is_some());
    let deleted = (!exists).then_some("The index or its object store has been deleted.");
    if !check_rename(scope, transaction, INTERFACE, deleted) || info.name == new_name {
        return;
    }
    let Some(handle) = transaction_handle_from_value(scope, transaction.into()) else {
        return;
    };
    match with_indexed_db_manager(scope, |manager| {
        manager.rename_index(handle, &store_name, &info.name, &new_name)
    }) {
        Ok(()) => {
            let old_name = info.name.clone();
            let info = IndexInfo { name: new_name, ..info };
            let _ = remove_database_index_metadata(scope, database, &store_name, &old_name);
            let _ = set_database_index_metadata(scope, database, &store_name, &info);
            if let Some(metadata) = indexed_db_database_store_metadata(scope, database, &store_name) {
                let _ = sync_store_surface_from_metadata(scope, store, metadata);
            }
            if let Some(name_value) = v8_string(scope, &info.name) {
                set_indexed_db_slot_value(scope, index, INDEXED_DB_INDEX_NAME_SLOT, name_value.into());
            }
            forget_idb_child(scope, store, &old_name);
            remember_idb_child(scope, store, &info.name, index);
            let _ = set_indexed_db_index_info(scope, index, info);
        }
        Err(moli_indexeddb::IndexedDbError::Constraint(_)) => throw_rename_error(
            scope,
            INTERFACE,
            "An index with the specified name already exists.",
            "ConstraintError",
        ),
        Err(error) => {
            let error = request_error_object(scope, &error);
            scope.throw_exception(error);
        }
    }
}
