//! 同一事务里按名字取到的 `IDBObjectStore`、同一仓库里按名字取到的 `IDBIndex` 始终是同一个对象。
use super::*;
use crate::context_bootstrap::indexed_db::slots::{INDEXED_DB_CHILD_OBJECTS_SLOT, INDEXED_DB_DELETED_SLOT};

/// 取 `parent`（事务或对象仓库）上已建过的同名子对象。
pub(in crate::context_bootstrap::indexed_db) fn cached_idb_child<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    parent: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let children = object_hidden_value(scope, parent, INDEXED_DB_CHILD_OBJECTS_SLOT)?;
    let children = v8::Local::<v8::Object>::try_from(children).ok()?;
    let key = v8_string(scope, name)?;
    v8::Local::<v8::Object>::try_from(children.get(scope, key.into())?).ok()
}

pub(in crate::context_bootstrap::indexed_db) fn remember_idb_child<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    parent: v8::Local<'s, v8::Object>,
    name: &str,
    child: v8::Local<'s, v8::Object>,
) {
    let children = object_hidden_value(scope, parent, INDEXED_DB_CHILD_OBJECTS_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .unwrap_or_else(|| {
            let children = new_null_prototype_object(scope);
            set_indexed_db_slot_value(scope, parent, INDEXED_DB_CHILD_OBJECTS_SLOT, children.into());
            children
        });
    if let Some(key) = v8_string(scope, name) {
        let _ = children.set(scope, key.into(), child.into());
    }
}

/// 改名或删除后丢掉旧名字，之后同名新建的不会取到旧对象。
pub(in crate::context_bootstrap::indexed_db) fn forget_idb_child<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    parent: v8::Local<'s, v8::Object>,
    name: &str,
) {
    let Some(children) = object_hidden_value(scope, parent, INDEXED_DB_CHILD_OBJECTS_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return;
    };
    if let Some(key) = v8_string(scope, name) {
        let _ = children.delete(scope, key.into());
    }
}

/// 事务结束后不能再按名字取子对象，放掉引用。
pub(in crate::context_bootstrap::indexed_db) fn forget_idb_children(
    scope: &mut v8::PinScope<'_, '_>,
    parent: v8::Local<'_, v8::Object>,
) {
    let undefined = v8::undefined(scope);
    set_indexed_db_slot_value(scope, parent, INDEXED_DB_CHILD_OBJECTS_SLOT, undefined.into());
}

/// 删除仓库或索引时标记网页手里的旧对象；之后同名重建的是另一个对象。
pub(in crate::context_bootstrap::indexed_db) fn delete_idb_child<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    parent: v8::Local<'s, v8::Object>,
    name: &str,
) {
    if let Some(child) = cached_idb_child(scope, parent, name) {
        let deleted = v8::Boolean::new(scope, true);
        set_indexed_db_slot_value(scope, child, INDEXED_DB_DELETED_SLOT, deleted.into());
    }
    forget_idb_child(scope, parent, name);
}

pub(in crate::context_bootstrap::indexed_db) fn idb_object_is_deleted(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
) -> bool {
    object_hidden_value(scope, object, INDEXED_DB_DELETED_SLOT).is_some_and(|value| value.is_true())
}
