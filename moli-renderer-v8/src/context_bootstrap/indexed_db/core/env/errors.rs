use super::*;

/// 存储桶已被删除或替换；对网页表现为 `UnknownError`。
pub(in crate::context_bootstrap::indexed_db) const STORAGE_BUCKET_GONE: &str = "Internal error.";

fn backend_error_name(error: &IndexedDbError) -> &'static str {
    match error {
        IndexedDbError::Constraint(_) => "ConstraintError",
        IndexedDbError::InvalidState(message)
            if message == STORAGE_BUCKET_GONE =>
        {
            "UnknownError"
        }
        IndexedDbError::InvalidState(_) => "InvalidStateError",
        IndexedDbError::NotFound(_) => "NotFoundError",
        IndexedDbError::QuotaExceeded { .. } => "QuotaExceededError",
        IndexedDbError::ReadOnly(_) => "ReadOnlyError",
        IndexedDbError::TransactionInactive(_) => "TransactionInactiveError",
        IndexedDbError::Version(_) => "VersionError",
        IndexedDbError::Io(_)
        | IndexedDbError::Corruption(_)
        | IndexedDbError::Serialization(_) => "UnknownError",
    }
}

pub(in crate::context_bootstrap::indexed_db) fn dom_exception_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
    name: &str,
) -> v8::Local<'s, v8::Value> {
    crate::context_bootstrap::new_dom_exception_value(scope, message, name)
}

pub(in crate::context_bootstrap::indexed_db) fn request_error_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    error: &IndexedDbError,
) -> v8::Local<'s, v8::Value> {
    if let IndexedDbError::QuotaExceeded { quota, requested } = error {
        return crate::context_bootstrap::new_quota_exceeded_error_value(
            scope,
            "The current transaction exceeded its quota limitations.",
            Some(*quota as f64),
            Some(*requested as f64),
        );
    }
    dom_exception_value(scope, &page_error_message(error), backend_error_name(error))
}

/// 给网页看的报错文字。读写磁盘的错误带有本机路径和存储键，只能给笼统说明。
fn page_error_message(error: &IndexedDbError) -> String {
    match error {
        IndexedDbError::Io(_)
        | IndexedDbError::Corruption(_)
        | IndexedDbError::Serialization(_) => "Internal error.".to_owned(),
        _ => error.to_string(),
    }
}

/// 在绑定方法里同步抛出后端错误；与 `scope.throw_exception` 不同，会补上“Failed to execute …”前缀。
pub(in crate::context_bootstrap::indexed_db) fn throw_backend_error(
    scope: &mut v8::PinScope<'_, '_>,
    error: &IndexedDbError,
) {
    if matches!(error, IndexedDbError::QuotaExceeded { .. }) {
        let error = request_error_object(scope, error);
        scope.throw_exception(error);
        return;
    }
    crate::context_bootstrap::throw_dom_exception_value(
        scope,
        &page_error_message(error),
        backend_error_name(error),
    );
}
