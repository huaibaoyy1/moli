use super::*;

/// 建删索引的前置检查：必须在升级事务里、仓库未删除、事务可用；不满足时抛错并返回 `None`。
pub(in crate::context_bootstrap::indexed_db) fn object_store_versionchange_common<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    store: v8::Local<'s, v8::Object>,
) -> Option<(
    v8::Local<'s, v8::Object>,
    v8::Local<'s, v8::Object>,
    TransactionHandle,
    String,
)> {
    let transaction = indexed_db_object_store_transaction(scope, store)?;
    if object_string_property(scope, transaction, "mode").as_deref() != Some("versionchange") {
        crate::context_bootstrap::throw_dom_exception_value(scope, NOT_VERSION_CHANGE, "InvalidStateError");
        return None;
    }
    if !require_store(scope, store, false) {
        return None;
    }
    let database = indexed_db_object_store_database(scope, store)?;
    let handle = transaction_handle_from_value(scope, transaction.into())?;
    let store_name = indexed_db_object_store_name(scope, store)?;
    Some((transaction, database, handle, store_name))
}
