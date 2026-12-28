//! 仓库、索引、游标与事务方法共用的可用性检查；文字与先后次序照 Chrome。
//!
//! 必须在建立请求之前调用：请求一旦排进事务就要有结果，中途抛错会让事务永远等不到完成。
use super::*;
use crate::context_bootstrap::indexed_db::{
    INDEXED_DB_TRANSACTION_ACTIVE_SLOT, idb_object_is_deleted, indexed_db_index_object_store,
    indexed_db_object_store_transaction, slots::INDEXED_DB_TRANSACTION_COMMITTING_SLOT,
};
use crate::context_bootstrap::throw_dom_exception_value;

pub(in crate::context_bootstrap::indexed_db) const TRANSACTION_FINISHED: &str =
    "The transaction has finished.";
pub(in crate::context_bootstrap::indexed_db) const TRANSACTION_NOT_ACTIVE: &str =
    "The transaction is not active.";
pub(in crate::context_bootstrap::indexed_db) const NOT_VERSION_CHANGE: &str =
    "The database is not running a version change transaction.";
pub(in crate::context_bootstrap::indexed_db) const STORE_DELETED: &str =
    "The object store has been deleted.";
pub(in crate::context_bootstrap::indexed_db) const INDEX_DELETED: &str =
    "The index or its object store has been deleted.";
const INVALID_KEY: &str = "The parameter is not a valid key.";

/// 事务已结束，或网页已调用 `commit()`。
pub(in crate::context_bootstrap::indexed_db) fn transaction_is_finished(
    scope: &mut v8::PinScope<'_, '_>,
    transaction: v8::Local<'_, v8::Object>,
) -> bool {
    object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_FINISHED_SLOT).unwrap_or(false)
        || object_hidden_value(scope, transaction, INDEXED_DB_TRANSACTION_COMMITTING_SLOT)
            .is_some_and(|value| value.is_true())
}

/// 事务当前能否接受新请求；不能时按 `error_name` 抛出并返回 `false`。
pub(in crate::context_bootstrap::indexed_db) fn require_active_transaction(
    scope: &mut v8::PinScope<'_, '_>,
    transaction: v8::Local<'_, v8::Object>,
    error_name: &str,
) -> bool {
    let message = if transaction_is_finished(scope, transaction) {
        TRANSACTION_FINISHED
    } else if object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_ACTIVE_SLOT)
        .unwrap_or(false)
    {
        return true;
    } else {
        TRANSACTION_NOT_ACTIVE
    };
    throw_dom_exception_value(scope, message, error_name);
    false
}

/// 对象仓库方法的前置检查；`write` 为真时还要求事务可写。
pub(in crate::context_bootstrap::indexed_db) fn require_store<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    store: v8::Local<'s, v8::Object>,
    write: bool,
) -> bool {
    let Some(transaction) = indexed_db_object_store_transaction(scope, store) else {
        crate::webidl::throw_type_error(scope, "Illegal invocation");
        return false;
    };
    if idb_object_is_deleted(scope, store) {
        throw_dom_exception_value(scope, STORE_DELETED, "InvalidStateError");
        return false;
    }
    if !require_active_transaction(scope, transaction, "TransactionInactiveError") {
        return false;
    }
    if write && object_string_property(scope, transaction, "mode").as_deref() == Some("readonly") {
        throw_dom_exception_value(scope, "The transaction is read-only.", "ReadOnlyError");
        return false;
    }
    true
}

/// 索引方法的前置检查。
pub(in crate::context_bootstrap::indexed_db) fn require_index<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: v8::Local<'s, v8::Object>,
) -> bool {
    let Some(store) = indexed_db_index_object_store(scope, index) else {
        crate::webidl::throw_type_error(scope, "Illegal invocation");
        return false;
    };
    if idb_object_is_deleted(scope, index) || idb_object_is_deleted(scope, store) {
        throw_dom_exception_value(scope, INDEX_DELETED, "InvalidStateError");
        return false;
    }
    let Some(transaction) = indexed_db_object_store_transaction(scope, store) else {
        return false;
    };
    require_active_transaction(scope, transaction, "TransactionInactiveError")
}

/// 必填的键或键范围；`null`、`undefined` 与不合法的键分别报错。
pub(in crate::context_bootstrap::indexed_db) fn require_key_or_range<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<IdbKeyRangeQuery> {
    let message = match parse_key_or_range(scope, value) {
        Ok(Some(query)) => return Some(query),
        Ok(None) => "No key or key range specified.",
        Err(_) => INVALID_KEY,
    };
    throw_dom_exception_value(scope, message, "DataError");
    None
}
