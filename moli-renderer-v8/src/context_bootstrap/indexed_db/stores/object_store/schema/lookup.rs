use super::*;
use crate::webidl;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDBObjectStore.index")]
struct IdbObjectStoreIndexArgs {
    #[webidl(required)]
    index_name: String,
}

pub(in crate::context_bootstrap::indexed_db) fn idb_object_store_index_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<IdbObjectStoreIndexArgs>(scope, &args) else {
        return;
    };
    let index_name = parsed.index_name;
    let store = args.this();
    let finished = indexed_db_object_store_transaction(scope, store)
        .is_none_or(|transaction| transaction_is_finished(scope, transaction));
    let problem = if idb_object_is_deleted(scope, store) {
        Some(STORE_DELETED)
    } else if finished {
        Some(TRANSACTION_FINISHED)
    } else {
        None
    };
    if let Some(message) = problem {
        crate::context_bootstrap::throw_dom_exception_value(scope, message, "InvalidStateError");
        return;
    }
    let Some(info) = index_info_from_store_metadata(scope, store, &index_name) else {
        crate::context_bootstrap::throw_dom_exception_value(scope, "The specified index was not found.", "NotFoundError");
        return;
    };
    if let Some(index) = cached_idb_child(scope, store, &index_name) {
        rv.set(index.into());
    } else if let Some(index) = create_index_object(scope, store, &info) {
        remember_idb_child(scope, store, &index_name, index);
        if let Some(database) = indexed_db_object_store_database(scope, store) {
            crate::context_bootstrap::indexed_db::record_indexed_db_upgrade_object(scope, database, index, Some(&index_name));
        }
        rv.set(index.into());
    } else {
        rv.set_undefined();
    }
}
