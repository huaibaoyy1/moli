use super::common::version_change_transaction;
use super::*;
use crate::webidl;
use moli_indexeddb::validate_object_store_options;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDBDatabase.createObjectStore")]
struct IdbDatabaseCreateObjectStoreArgs {
    #[webidl(required)]
    name: String,
    #[webidl(index = 1, dictionary)]
    options: IdbObjectStoreParameters,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "IDBObjectStoreParameters")]
struct IdbObjectStoreParameters {
    #[webidl(with = parse_optional_idb_key_path_member)]
    key_path: Option<KeyPath>,
    #[webidl(default = false)]
    auto_increment: bool,
}

pub(in crate::context_bootstrap::indexed_db) fn idb_database_create_object_store_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<IdbDatabaseCreateObjectStoreArgs>(scope, &args) else {
        return;
    };
    let name = parsed.name;
    let key_path = parsed.options.key_path;
    let auto_increment = parsed.options.auto_increment;
    let database = args.this();
    let Some(transaction) = version_change_transaction(scope, database) else {
        return;
    };
    let problem = if key_path.as_ref().is_some_and(|path| !path.is_valid()) {
        Some(("The keyPath option is not a valid key path.", "SyntaxError"))
    } else if object_store_info_from_database_metadata(scope, database, &name).is_some() {
        Some(("An object store with the specified name already exists.", "ConstraintError"))
    } else if validate_object_store_options(key_path.as_ref(), auto_increment).is_err() {
        Some((
            "The autoIncrement option was set but the keyPath option was empty or an array.",
            "InvalidAccessError",
        ))
    } else {
        None
    };
    if let Some((message, error_name)) = problem {
        crate::context_bootstrap::throw_dom_exception_value(scope, message, error_name);
        return;
    }
    let Some(handle) = transaction_handle_from_value(scope, transaction.into()) else {
        rv.set_undefined();
        return;
    };
    let info = ObjectStoreInfo {
        name: name.clone(),
        key_path: key_path.clone(),
        auto_increment,
        index_names: Vec::new(),
    };
    match with_indexed_db_manager(scope, |manager| {
        manager.create_object_store(
            handle,
            &name,
            ObjectStoreOptions {
                key_path,
                auto_increment,
            },
        )
    }) {
        Ok(()) => {
            let _ = set_database_store_metadata(scope, database, &info, &[]);
            sync_transaction_object_store_names_from_database(scope, transaction, database);
            if let Some(store) = create_object_store_object(scope, database, transaction, &info) {
                remember_idb_child(scope, transaction, &name, store);
                crate::context_bootstrap::indexed_db::record_indexed_db_upgrade_object(scope, database, store, None);
                rv.set(store.into());
            } else {
                rv.set_undefined();
            }
        }
        Err(error) => throw_backend_error(scope, &error),
    }
}
