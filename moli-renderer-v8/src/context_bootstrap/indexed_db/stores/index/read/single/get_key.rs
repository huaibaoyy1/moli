use super::*;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDBIndex.getKey")]
struct IdbIndexGetKeyArgs<'s> {
    #[webidl(required, converter = "raw")]
    query: v8::Local<'s, v8::Value>,
}

pub(in crate::context_bootstrap::indexed_db) fn idb_index_get_key_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<IdbIndexGetKeyArgs<'s>>(scope, &args) else {
        return;
    };
    let index = args.this();
    if !require_index(scope, index) {
        return;
    }
    let Some(query) = require_key_or_range(scope, parsed.query) else {
        return;
    };
    let Some((request, transaction, store_name, index_info)) = create_index_request(scope, index) else {
        return;
    };
    if !object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_STARTED_SLOT)
        .unwrap_or(false)
    {
        enqueue_transaction_operation(
            scope,
            transaction,
            index,
            request,
            &store_name,
            IndexedDbTransactionOperation::IndexGetKey { query },
        );
        rv.set(request.into());
        return;
    }
    let Some(handle) = transaction_handle_from_value(scope, transaction.into()) else {
        debug_assert!(false, "started transactions carry a backend handle");
        return;
    };
    match scan_index_entries(scope, handle, &store_name, &index_info, Some(&query)) {
        Ok(entries) => {
            let result = entries
                .first()
                .map(|entry| key_to_js_value(scope, &entry.primary_key))
                .unwrap_or_else(|| v8::undefined(scope).into());
            store_request_success(scope, request, result);
        }
        Err(error) => {
            let error = request_error_object(scope, &error);
            store_request_error(scope, request, error);
        }
    }
    rv.set(request.into());
}
