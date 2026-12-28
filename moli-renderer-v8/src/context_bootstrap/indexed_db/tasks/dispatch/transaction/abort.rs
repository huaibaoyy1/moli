use super::*;

pub(in crate::context_bootstrap::indexed_db) fn flush_transaction_abort_task<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    task: v8::Local<'s, v8::Object>,
) {
    let Some(transaction) = indexed_db_transaction_task_transaction(scope, task) else {
        return;
    };
    let _ = dispatch_idb_named_event(scope, transaction, "abort");
    // 先取库对象再释放引用，否则连接无从查找。
    crate::context_bootstrap::indexed_db::database::finish_database_transaction(scope, transaction);
    release_indexed_db_transaction_dispatch_refs(scope, transaction);
    if let Some(request) = upgrade_open_request(scope, transaction) {
        open::finish_aborted_upgrade_open(scope, request);
    }
}
