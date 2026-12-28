use super::*;
use crate::context_bootstrap::indexed_db::schedule_indexed_db_transaction_deactivation_after_microtask_checkpoint;
use crate::webidl;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDBDatabase.transaction")]
struct IdbDatabaseTransactionArgs<'s> {
    #[webidl(required, name = "storeNames")]
    store_names: v8::Local<'s, v8::Value>,
    #[webidl(index = 1, converter = "enum", default = IdbTransactionModeWebIdl::Readonly)]
    mode: IdbTransactionModeWebIdl,
    #[webidl(index = 2, dictionary)]
    options: IdbTransactionOptions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, webidl::WebIdlEnum)]
#[webidl(name = "IDBTransactionMode")]
enum IdbTransactionModeWebIdl {
    Readonly,
    Readwrite,
    Versionchange,
}

/// 持久性提示，由 `IDBTransaction.durability` 原样读回；不影响实际提交方式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, webidl::WebIdlEnum)]
#[webidl(name = "IDBTransactionDurability")]
enum IdbTransactionDurability {
    #[default]
    Default,
    Strict,
    Relaxed,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "IDBTransactionOptions")]
struct IdbTransactionOptions {
    #[webidl(converter = "enum", default = IdbTransactionDurability::Default)]
    durability: IdbTransactionDurability,
}

pub(in crate::context_bootstrap::indexed_db) fn idb_database_transaction_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<IdbDatabaseTransactionArgs>(scope, &args) else {
        return;
    };
    let database = args.this();
    let Some(handle) = database_handle_from_value(scope, database.into()) else {
        rv.set_undefined();
        return;
    };
    let store_names = match names::parse_transaction_store_names(scope, parsed.store_names) {
        Ok(store_names) => store_names,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let upgrading = object_property_as_object(
        scope,
        database,
        INDEXED_DB_DATABASE_UPGRADE_TRANSACTION_SLOT,
    )
    .is_some();
    let closing =
        object_bool_property(scope, database, INDEXED_DB_DATABASE_CLOSED_SLOT).unwrap_or(false);
    let problem = if upgrading {
        Some(("A version change transaction is running.", "InvalidStateError"))
    } else if closing {
        Some(("The database connection is closing.", "InvalidStateError"))
    } else if store_names.is_empty() {
        Some(("The storeNames parameter was empty.", "InvalidAccessError"))
    } else if store_names
        .iter()
        .any(|name| object_store_info_from_database_metadata(scope, database, name).is_none())
    {
        Some(("One of the specified object stores was not found.", "NotFoundError"))
    } else {
        None
    };
    if let Some((message, error_name)) = problem {
        crate::context_bootstrap::throw_dom_exception_value(scope, message, error_name);
        return;
    }
    let mode = match parsed.mode {
        IdbTransactionModeWebIdl::Readonly => TransactionMode::ReadOnly,
        IdbTransactionModeWebIdl::Readwrite => TransactionMode::ReadWrite,
        IdbTransactionModeWebIdl::Versionchange => {
            throw_type_error(
                scope,
                "The mode provided ('versionchange') is not one of 'readonly' or 'readwrite'.",
            );
            return;
        }
    };
    let durability = match parsed.options.durability {
        IdbTransactionDurability::Default => None,
        IdbTransactionDurability::Strict => Some("strict"),
        IdbTransactionDurability::Relaxed => Some("relaxed"),
    };
    if mode == TransactionMode::ReadWrite {
        let db_key = object_string_property(scope, database, INDEXED_DB_DATABASE_KEY_SLOT)
            .unwrap_or_default();
        if !has_unfinished_readwrite_transaction_for_db(scope, &db_key) {
            match with_indexed_db_manager(scope, |manager| {
                manager.begin_transaction(handle, &store_names, mode)
            }) {
                Ok(transaction_handle) => {
                    let Some(transaction) = create_transaction_object(
                        scope,
                        database,
                        Some(transaction_handle),
                        mode,
                        &store_names,
                    ) else {
                        rv.set_undefined();
                        return;
                    };
                    register_readwrite_transaction(scope, transaction);
                    schedule_indexed_db_transaction_deactivation_after_microtask_checkpoint(
                        scope,
                        transaction,
                    );
                    remember_durability(scope, transaction, durability);
            rv.set(transaction.into());
                }
                Err(error) => throw_backend_error(scope, &error),
            }
            return;
        }
        let Some(transaction) =
            create_transaction_object(scope, database, None, mode, &store_names)
        else {
            rv.set_undefined();
            return;
        };
        register_readwrite_transaction(scope, transaction);
        schedule_indexed_db_transaction_deactivation_after_microtask_checkpoint(scope, transaction);
        remember_durability(scope, transaction, durability);
            rv.set(transaction.into());
        return;
    }
    match with_indexed_db_manager(scope, |manager| {
        manager.begin_transaction(handle, &store_names, mode)
    }) {
        Ok(transaction_handle) => {
            let Some(transaction) = create_transaction_object(
                scope,
                database,
                Some(transaction_handle),
                mode,
                &store_names,
            ) else {
                rv.set_undefined();
                return;
            };
            schedule_indexed_db_transaction_deactivation_after_microtask_checkpoint(
                scope,
                transaction,
            );
            remember_durability(scope, transaction, durability);
            rv.set(transaction.into());
        }
        Err(error) => throw_backend_error(scope, &error),
    }
}

fn remember_durability(
    scope: &mut v8::PinScope<'_, '_>,
    transaction: v8::Local<'_, v8::Object>,
    durability: Option<&'static str>,
) {
    if let Some(value) = durability.and_then(|value| v8_string(scope, value)) {
        set_indexed_db_slot_value(scope, transaction, INDEXED_DB_TRANSACTION_DURABILITY_SLOT, value.into());
    }
}

pub(in crate::context_bootstrap::indexed_db) fn idb_database_close_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let database = args.this();
    close_indexed_db_database_connection(scope, database);
    rv.set_undefined();
}

/// 关闭连接：立即拒绝新事务，已有事务全部结束后才释放连接，等待中的升级与删除随后开始。
pub(in crate::context_bootstrap::indexed_db) fn close_indexed_db_database_connection(
    scope: &mut v8::PinScope<'_, '_>,
    database: v8::Local<'_, v8::Object>,
) {
    if object_bool_property(scope, database, INDEXED_DB_DATABASE_CLOSED_SLOT).unwrap_or(false) {
        return;
    }
    set_indexed_db_slot_value(
        scope,
        database,
        INDEXED_DB_DATABASE_CLOSED_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    if crate::context_bootstrap::indexed_db::unfinished_indexed_db_database_transactions(scope, database) == 0 {
        release_database_connection(scope, database);
    }
}

/// 普通事务派发完 `complete` 或 `abort` 后调用；已请求关闭的连接在最后一个事务结束时释放。
pub(in crate::context_bootstrap::indexed_db) fn finish_database_transaction<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transaction: v8::Local<'s, v8::Object>,
) {
    let Some(database) = object_property_as_object(scope, transaction, "db") else { return };
    if object_string_property(scope, transaction, "mode").as_deref() == Some("versionchange") { return; }
    let remaining = crate::context_bootstrap::indexed_db::finish_indexed_db_database_transaction(scope, database);
    if remaining == 0 && object_bool_property(scope, database, INDEXED_DB_DATABASE_CLOSED_SLOT).unwrap_or(false) {
        release_database_connection(scope, database);
    }
}

fn release_database_connection(scope: &mut v8::PinScope<'_, '_>, database: v8::Local<'_, v8::Object>) {
    let coordinated = database_handle_from_value(scope, database.into())
        .is_some_and(|handle| unregister_open_database_connection(scope, handle, database));
    if let Some(handle) = database_handle_from_value(scope, database.into()) {
        let _ = with_indexed_db_manager(scope, |manager| manager.close_database(handle));
    }
    if !coordinated {
        enqueue_drain_blocked_open_requests_task(scope);
    }
}
