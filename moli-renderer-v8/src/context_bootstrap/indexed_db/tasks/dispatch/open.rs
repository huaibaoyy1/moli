use super::*;
use crate::context_bootstrap::indexed_db::schedule_indexed_db_transaction_deactivation_after_microtask_checkpoint;

mod abort;
mod commit;
mod success;

pub(in crate::context_bootstrap::indexed_db) use self::abort::finish_aborted_upgrade_open;

pub(in crate::context_bootstrap::indexed_db) fn flush_open_task<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    task: v8::Local<'s, v8::Object>,
) {
    let Some((request, database, transaction, old_version, new_version)) =
        indexed_db_open_task_payload(scope, task)
    else {
        return;
    };

    set_indexed_db_request_surface_value(
        scope,
        request,
        INDEXED_DB_REQUEST_RESULT_SLOT,
        "result",
        database.into(),
    );
    set_indexed_db_request_surface_value(
        scope,
        request,
        INDEXED_DB_REQUEST_TRANSACTION_SLOT,
        "transaction",
        transaction.into(),
    );

    set_indexed_db_slot_value(
        scope,
        transaction,
        INDEXED_DB_TRANSACTION_OPEN_REQUEST_SLOT,
        request.into(),
    );
    // 升级回调里请求已算完成，`result`、`error` 可读。
    let done = v8str(scope, "done").into();
    set_indexed_db_request_surface_value(scope, request, INDEXED_DB_REQUEST_READY_STATE_SLOT, "readyState", done);
    crate::context_bootstrap::indexed_db::begin_indexed_db_upgrade(scope, database, new_version);
    let outcome = dispatch_version_change_event(
        scope,
        request,
        "upgradeneeded",
        old_version,
        Some(new_version),
    );
    if outcome.threw {
        let error = dom_exception_value(scope, "Uncaught exception in event handler.", "AbortError");
        abort_idb_transaction(scope, transaction, error);
    }
    let settled = object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_ABORTED_SLOT)
        .unwrap_or(false)
        || object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_FINISHED_SLOT)
            .unwrap_or(false);
    if settled {
        // 中止任务派发 `abort` 之后会让 open 请求失败。
        return;
    }
    let pending = object_number_property(scope, transaction, INDEXED_DB_TRANSACTION_PENDING_SLOT)
        .unwrap_or(0.0);
    if pending > 0.0 {
        // 升级里发出的请求还没回来，它们的回调可以继续改结构；全部完成后由提交任务收尾。
        schedule_indexed_db_transaction_deactivation_after_microtask_checkpoint(scope, transaction);
        return;
    }
    finish_upgrade(scope, request, database, transaction);
}

/// 提交升级事务，并让对应的 open 请求成功或失败。
pub(in crate::context_bootstrap::indexed_db) fn finish_upgrade<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    request: v8::Local<'s, v8::Object>,
    database: v8::Local<'s, v8::Object>,
    transaction: v8::Local<'s, v8::Object>,
) {
    if commit::commit_upgrade_transaction(scope, request, database, transaction) {
        success::finish_open_success(scope, request);
    }
}
