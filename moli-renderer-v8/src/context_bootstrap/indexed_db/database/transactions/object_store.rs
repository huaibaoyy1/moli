use super::*;
use crate::webidl;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDBTransaction.objectStore")]
struct IdbTransactionObjectStoreArgs {
    #[webidl(required)]
    name: String,
}

pub(in crate::context_bootstrap::indexed_db) fn idb_transaction_object_store_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(transaction) = idb_transaction_receiver(scope, &args) else {
        return;
    };
    let Some(parsed) = webidl::parse_args::<IdbTransactionObjectStoreArgs>(scope, &args) else {
        return;
    };
    if transaction_is_finished(scope, transaction) {
        crate::context_bootstrap::throw_dom_exception_value(scope, TRANSACTION_FINISHED, "InvalidStateError");
        return;
    }
    let name = parsed.name;
    let Some(database) = object_property_as_object(scope, transaction, "db") else {
        rv.set_undefined();
        return;
    };
    let in_scope = object_property_as_object(scope, transaction, "objectStoreNames")
        .is_some_and(|names| dom_string_list_values(scope, names).contains(&name));
    let Some(info) = object_store_info_from_database_metadata(scope, database, &name)
        .filter(|_| in_scope)
    else {
        crate::context_bootstrap::throw_dom_exception_value(scope, "The specified object store was not found.", "NotFoundError");
        return;
    };
    if let Some(store) = cached_idb_child(scope, transaction, &name) {
        rv.set(store.into());
    } else if let Some(store) = create_object_store_object(scope, database, transaction, &info) {
        remember_idb_child(scope, transaction, &name, store);
        crate::context_bootstrap::indexed_db::record_indexed_db_upgrade_object(scope, database, store, Some(&name));
        rv.set(store.into());
    } else {
        rv.set_undefined();
    }
}
