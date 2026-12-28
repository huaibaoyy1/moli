use super::*;

pub(in crate::context_bootstrap::indexed_db) fn cursor_request_and_transaction<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
) -> Option<(v8::Local<'s, v8::Object>, v8::Local<'s, v8::Object>)> {
    let request = object_hidden_value(scope, cursor, INDEXED_DB_CURSOR_REQUEST_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    let transaction = indexed_db_request_transaction_object(scope, request)?;
    Some((request, transaction))
}

pub(in crate::context_bootstrap::indexed_db) fn cursor_position(
    scope: &mut v8::PinScope<'_, '_>,
    cursor: v8::Local<'_, v8::Object>,
) -> i32 {
    object_number_property(scope, cursor, INDEXED_DB_CURSOR_POSITION_SLOT).unwrap_or(-1.0) as i32
}

pub(in crate::context_bootstrap::indexed_db) fn cursor_entries_len<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
) -> usize {
    object_hidden_value(scope, cursor, INDEXED_DB_CURSOR_ENTRIES_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
        .map(|entries| entries.length() as usize)
        .unwrap_or(0)
}

pub(in crate::context_bootstrap::indexed_db) fn cursor_key_at<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
    position: usize,
) -> Option<Key> {
    let entry = cursor_entry_object(scope, cursor, position)?;
    parse_idb_key(scope, entry.get(scope, v8str(scope, "key").into())?).ok()?
}

pub(in crate::context_bootstrap::indexed_db) fn cursor_primary_key_at<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
    position: usize,
) -> Option<Key> {
    let entry = cursor_entry_object(scope, cursor, position)?;
    parse_idb_key(scope, entry.get(scope, v8str(scope, "primaryKey").into())?).ok()?
}

pub(in crate::context_bootstrap::indexed_db) fn cursor_store_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let source = object_property_as_object(scope, cursor, "source")?;
    if cursor_source_is_index(scope, cursor) {
        return object_property_as_object(scope, source, "objectStore");
    }
    Some(source)
}

pub(in crate::context_bootstrap::indexed_db) fn cursor_store_name<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
) -> Option<String> {
    let store = cursor_store_object(scope, cursor)?;
    object_string_property(scope, store, INDEXED_DB_OBJECT_STORE_NAME_SLOT)
}

/// 游标方法的前置检查：事务可用；`write_error` 是只读事务里改写记录时的报错文字，读操作传 `None`。
pub(in crate::context_bootstrap::indexed_db) fn require_cursor_transaction<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
    write_error: Option<&str>,
) -> bool {
    let Some((_, transaction)) = cursor_request_and_transaction(scope, cursor) else {
        crate::webidl::throw_type_error(scope, "Illegal invocation");
        return false;
    };
    if !require_active_transaction(scope, transaction, "TransactionInactiveError") {
        return false;
    }
    if let Some(message) = write_error
        && object_string_property(scope, transaction, "mode").as_deref() == Some("readonly")
    {
        crate::context_bootstrap::throw_dom_exception_value(scope, message, "ReadOnlyError");
        return false;
    }
    true
}

/// 游标当前指向的位置；来源已删除、正在移动或已越过末尾时抛错并返回 `None`。
pub(in crate::context_bootstrap::indexed_db) fn require_cursor_position<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
) -> Option<usize> {
    let source = object_property_as_object(scope, cursor, "source");
    let store = cursor_store_object(scope, cursor);
    let deleted = [source, store]
        .into_iter()
        .flatten()
        .any(|object| idb_object_is_deleted(scope, object));
    let moving = cursor_request_and_transaction(scope, cursor).is_some_and(|(request, _)| {
        object_string_property(scope, request, INDEXED_DB_REQUEST_READY_STATE_SLOT).as_deref()
            == Some("pending")
    });
    let position = cursor_position(scope, cursor);
    let message = if deleted {
        "The cursor's source or effective object store has been deleted."
    } else if moving || position < 0 {
        "The cursor is being iterated or has iterated past its end."
    } else {
        return Some(position as usize);
    };
    crate::context_bootstrap::throw_dom_exception_value(scope, message, "InvalidStateError");
    None
}

/// 目标键没有越过当前位置时的报错；文字随游标方向变化。
pub(in crate::context_bootstrap::indexed_db) fn throw_cursor_key_not_after(
    scope: &mut v8::PinScope<'_, '_>,
    direction: CursorDirection,
) {
    let message = match direction {
        CursorDirection::Next | CursorDirection::NextUnique => {
            "The parameter is less than or equal to this cursor's position."
        }
        CursorDirection::Prev | CursorDirection::PrevUnique => {
            "The parameter is greater than or equal to this cursor's position."
        }
    };
    crate::context_bootstrap::throw_dom_exception_value(scope, message, "DataError");
}

pub(in crate::context_bootstrap::indexed_db) fn create_cursor_request<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
) -> Option<(v8::Local<'s, v8::Object>, TransactionHandle, String)> {
    let (_, transaction) = cursor_request_and_transaction(scope, cursor)?;
    if !object_bool_property(scope, transaction, INDEXED_DB_TRANSACTION_ACTIVE_SLOT)
        .unwrap_or(false)
    {
        return None;
    }
    let request = create_request_object(scope, cursor.into(), transaction)?;
    queue_transaction_request(scope, transaction, request);
    let handle = transaction_handle_from_value(scope, transaction.into())?;
    let store_name = cursor_store_name(scope, cursor)?;
    Some((request, handle, store_name))
}

pub(in crate::context_bootstrap::indexed_db) fn cursor_source_is_index<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cursor: v8::Local<'s, v8::Object>,
) -> bool {
    object_property_as_object(scope, cursor, "source")
        .and_then(|source| object_bool_property(scope, source, INDEXED_DB_INDEX_MARKER_SLOT))
        .unwrap_or(false)
}
