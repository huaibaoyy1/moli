use super::*;

mod abort;
mod commit;

/// 升级事务对应的 `open()` 请求；普通事务返回 `None`。
fn upgrade_open_request<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transaction: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    object_hidden_value(scope, transaction, INDEXED_DB_TRANSACTION_OPEN_REQUEST_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

pub(in crate::context_bootstrap::indexed_db) use self::abort::flush_transaction_abort_task;
pub(in crate::context_bootstrap::indexed_db) use self::commit::flush_transaction_commit_task;
