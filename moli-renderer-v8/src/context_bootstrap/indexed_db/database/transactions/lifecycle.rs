use super::*;
use crate::context_bootstrap::indexed_db::schedule_indexed_db_transaction_deactivation_after_microtask_checkpoint;

/// 事务中止后，尚未完成的请求得到的错误文字。
pub(in crate::context_bootstrap::indexed_db) const REQUEST_ABORTED: &str =
    "The transaction was aborted, so the request cannot be fulfilled.";

/// 中止事务并撤销其中的写入。`error` 成为 `transaction.error`：网页自己调用 `abort()` 时为 `null`，
/// 请求出错或回调抛异常时为对应的错误。
pub(in crate::context_bootstrap::indexed_db) fn abort_idb_transaction<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transaction: v8::Local<'s, v8::Object>,
    error: v8::Local<'s, v8::Value>,
) {
    if object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_FINISHED_SLOT)
        .unwrap_or(false)
    {
        return;
    }
    if let Some(handle) = transaction_handle_from_value(scope, transaction.into()) {
        let _ = with_indexed_db_manager(scope, |manager| manager.abort_transaction(handle));
    }
    finish_transaction_abort(scope, transaction, error);
}

fn finish_transaction_abort<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transaction: v8::Local<'s, v8::Object>,
    error: v8::Local<'s, v8::Value>,
) {
    set_indexed_db_slot_value(scope, transaction, INDEXED_DB_TRANSACTION_ERROR_SLOT, error);
    set_indexed_db_slot_value(
        scope,
        transaction,
        INDEXED_DB_TRANSACTION_ACTIVE_SLOT,
        v8::Boolean::new(scope, false).into(),
    );
    set_indexed_db_slot_value(
        scope,
        transaction,
        INDEXED_DB_TRANSACTION_FINISHED_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    set_indexed_db_slot_value(
        scope,
        transaction,
        INDEXED_DB_TRANSACTION_ABORTED_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    crate::context_bootstrap::indexed_db::roll_back_indexed_db_upgrade(scope, transaction);
    let request_error = dom_exception_value(scope, REQUEST_ABORTED, "AbortError");
    abort_queued_transaction_requests(scope, transaction, request_error);
    forget_idb_children(scope, transaction);
    let db_key = transaction_db_key(scope, transaction);
    unregister_readwrite_transaction(scope, transaction);
    if let Some(db_key) = db_key {
        enqueue_next_readwrite_transaction_start(scope, &db_key);
    }
    enqueue_transaction_abort_task(scope, transaction);
}

pub(in crate::context_bootstrap::indexed_db) fn idb_transaction_abort_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(transaction) = idb_transaction_receiver(scope, &args) else {
        return;
    };
    if transaction_is_finished(scope, transaction) {
        crate::context_bootstrap::throw_dom_exception_value(scope, TRANSACTION_FINISHED, "InvalidStateError");
        return;
    }
    let error = v8::null(scope);
    abort_idb_transaction(scope, transaction, error.into());
    rv.set_undefined();
}

pub(in crate::context_bootstrap::indexed_db) fn idb_transaction_commit_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(transaction) = idb_transaction_receiver(scope, &args) else {
        return;
    };
    if !require_active_transaction(scope, transaction, "InvalidStateError") {
        return;
    }
    let committing = v8::Boolean::new(scope, true);
    set_indexed_db_slot_value(
        scope,
        transaction,
        INDEXED_DB_TRANSACTION_COMMITTING_SLOT,
        committing.into(),
    );
    schedule_indexed_db_transaction_deactivation_after_microtask_checkpoint(scope, transaction);
    enqueue_transaction_commit_task(scope, transaction);
    rv.set_undefined();
}
