use super::*;

/// `put` 与 `add` 的共同实现。
///
/// 值的克隆和主键检查都在建立请求前同步完成；事务还没轮到开始时，排队的是调用当时的快照，
/// 网页之后再改对象不影响写入内容。
pub(super) fn object_store_write_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    value: v8::Local<'s, v8::Value>,
    key: v8::Local<'s, v8::Value>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    add_only: bool,
) {
    let store = args.this();
    if !require_store(scope, store, true) {
        return;
    }
    let started = indexed_db_object_store_transaction(scope, store).is_some_and(|transaction| {
        object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_STARTED_SLOT)
            .unwrap_or(false)
    });
    let (value, serialized) = if started {
        let Some(serialized) = serialize_js_value(scope, value) else {
            return;
        };
        (value, Some(serialized))
    } else {
        let Some(snapshot) = clone_js_value(scope, value) else {
            return;
        };
        (snapshot, None)
    };
    if !require_write_key(scope, store, value, key) {
        return;
    }
    let Some((request, transaction, store_name)) = object_store_operation_common(scope, store) else {
        return;
    };
    let handle = transaction_handle_from_value(scope, transaction.into());
    if started && let Some(handle) = handle {
        execute_object_store_write_request(
            scope, store, request, handle, &store_name, value, key, serialized, add_only,
        );
    } else {
        let operation = IndexedDbTransactionOperation::ObjectStoreWrite {
            value: v8::Global::new(scope, value),
            key: v8::Global::new(scope, key),
            add_only,
        };
        enqueue_transaction_operation(scope, transaction, store, request, &store_name, operation);
    }
    rv.set(request.into());
}
