use super::*;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDBObjectStore.delete")]
struct IdbObjectStoreDeleteArgs<'s> {
    #[webidl(required, converter = "raw")]
    key: v8::Local<'s, v8::Value>,
}

pub(in crate::context_bootstrap::indexed_db) fn idb_object_store_delete_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<IdbObjectStoreDeleteArgs<'s>>(scope, &args) else {
        return;
    };
    let store = args.this();
    if !require_store(scope, store, true) {
        return;
    }
    let Some(query) = require_key_or_range(scope, parsed.key) else {
        return;
    };
    let Some((request, transaction, store_name)) = object_store_operation_common(scope, store) else {
        return;
    };
    if !object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_STARTED_SLOT)
        .unwrap_or(false)
    {
        enqueue_transaction_operation(
            scope,
            transaction,
            store,
            request,
            &store_name,
            IndexedDbTransactionOperation::ObjectStoreDelete { query },
        );
        rv.set(request.into());
        return;
    }
    let Some(handle) = transaction_handle_from_value(scope, transaction.into()) else {
        debug_assert!(false, "started transactions carry a backend handle");
        return;
    };
    execute_object_store_delete_request(scope, request, handle, &store_name, &query);
    rv.set(request.into());
}

pub(in crate::context_bootstrap::indexed_db) fn idb_object_store_clear_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let store = args.this();
    if !require_store(scope, store, true) {
        return;
    }
    let Some((request, transaction, store_name)) = object_store_operation_common(scope, store) else {
        return;
    };
    if !object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_STARTED_SLOT)
        .unwrap_or(false)
    {
        enqueue_transaction_operation(
            scope,
            transaction,
            store,
            request,
            &store_name,
            IndexedDbTransactionOperation::ObjectStoreClear,
        );
        rv.set(request.into());
        return;
    }
    let Some(handle) = transaction_handle_from_value(scope, transaction.into()) else {
        debug_assert!(false, "started transactions carry a backend handle");
        return;
    };
    execute_object_store_clear_request(scope, request, handle, &store_name);
    rv.set(request.into());
}
