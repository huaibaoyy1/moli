//! 升级事务取消时恢复网页可见的结构：库版本、仓库名单，以及升级期间取到或新建的仓库与索引对象。
//!
//! 快照存在 Rust 状态表里，连接在升级回调中提前关闭也能恢复；提交时直接丢弃。
use super::*;
use crate::context_bootstrap::indexed_db::{
    core::{new_idb_dom_string_list, sync_store_surface_from_metadata, sync_transaction_object_store_names_from_database},
    slots::INDEXED_DB_DELETED_SLOT,
};

/// 升级开始时的结构，以及升级期间交给网页的对象。
pub(super) struct IndexedDbUpgradeRollback {
    version: f64,
    metadata: BTreeMap<String, IndexedDbObjectStoreMetadata>,
    /// 仓库或索引对象及其升级前的名字；`None` 表示本次升级新建。
    touched: Vec<(v8::Global<v8::Object>, Option<String>)>,
}

/// 派发 `upgradeneeded` 之前调用：保存当前结构，并让 `db.version` 读到新版本。
pub(in crate::context_bootstrap::indexed_db) fn begin_indexed_db_upgrade<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    database: v8::Local<'s, v8::Object>,
    new_version: u64,
) {
    let version = object_number_property(scope, database, "version").unwrap_or(0.0);
    let Some(id) = indexed_db_typed_state_id(scope, database) else { return };
    let table = indexed_db_runtime_state_table_for_object(scope, database);
    if let Some(state) = table.borrow_mut().databases.get_mut(&id) {
        state.upgrade_rollback = Some(IndexedDbUpgradeRollback { version, metadata: state.metadata.clone(), touched: Vec::new() });
    }
    let new_version = v8::Number::new(scope, new_version as f64);
    set_indexed_db_slot_value(scope, database, INDEXED_DB_DATABASE_VERSION_SLOT, new_version.into());
}

/// 登记升级期间首次交给网页的仓库或索引；不在升级中时不做任何事。
pub(in crate::context_bootstrap::indexed_db) fn record_indexed_db_upgrade_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    database: v8::Local<'s, v8::Object>,
    object: v8::Local<'s, v8::Object>,
    original_name: Option<&str>,
) {
    let Some(id) = indexed_db_typed_state_id(scope, database) else { return };
    let table = indexed_db_runtime_state_table_for_object(scope, database);
    let mut table = table.borrow_mut();
    let Some(rollback) = table.databases.get_mut(&id).and_then(|state| state.upgrade_rollback.as_mut()) else { return };
    rollback.touched.push((v8::Global::new(scope, object), original_name.map(str::to_owned)));
}

/// 升级提交后丢弃快照。
pub(in crate::context_bootstrap::indexed_db) fn finish_indexed_db_upgrade<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    database: v8::Local<'s, v8::Object>,
) {
    let _ = take_rollback(scope, database);
}

fn take_rollback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    database: v8::Local<'s, v8::Object>,
) -> Option<IndexedDbUpgradeRollback> {
    let id = indexed_db_typed_state_id(scope, database)?;
    let table = indexed_db_runtime_state_table_for_object(scope, database);
    table.borrow_mut().databases.get_mut(&id)?.upgrade_rollback.take()
}

/// 升级事务取消时恢复结构；普通事务没有快照，直接返回。
///
/// 升级中新建的对象保留当时的名字并算作已删除；升级中删除的对象恢复可用状态。
pub(in crate::context_bootstrap::indexed_db) fn roll_back_indexed_db_upgrade<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transaction: v8::Local<'s, v8::Object>,
) {
    let Some(database) = object_property_as_object(scope, transaction, "db") else { return };
    let Some(rollback) = take_rollback(scope, database) else { return };
    let names: Vec<String> = rollback.metadata.keys().cloned().collect();
    let _ = replace_indexed_db_database_metadata(scope, database, rollback.metadata.into_values());
    let names = new_idb_dom_string_list(scope, &names);
    set_indexed_db_slot_value(scope, database, INDEXED_DB_DATABASE_OBJECT_STORE_NAMES_SLOT, names.into());
    let version = v8::Number::new(scope, rollback.version);
    set_indexed_db_slot_value(scope, database, INDEXED_DB_DATABASE_VERSION_SLOT, version.into());
    sync_transaction_object_store_names_from_database(scope, transaction, database);

    let touched: Vec<_> = rollback.touched.into_iter().map(|(object, name)| (v8::Local::new(scope, object), name)).collect();
    // 索引要按所属仓库的原名查元数据，所以先恢复全部仓库。
    for (object, name) in &touched {
        let deleted = v8::Boolean::new(scope, name.is_none());
        set_indexed_db_slot_value(scope, *object, INDEXED_DB_DELETED_SLOT, deleted.into());
        if crate::web_api_interfaces::IDBObjectStore::is_instance(scope, *object) {
            restore_store(scope, database, *object, name.as_deref());
        }
    }
    for (object, name) in &touched {
        if let (Some(name), Some(store)) = (name, indexed_db_index_object_store(scope, *object)) {
            restore_index(scope, store, *object, name);
        }
    }
}

fn restore_store<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    database: v8::Local<'s, v8::Object>,
    store: v8::Local<'s, v8::Object>,
    name: Option<&str>,
) {
    let metadata = match name {
        Some(name) => indexed_db_database_store_metadata(scope, database, name),
        // 新建的仓库保留名字，索引名单清空。
        None => indexed_db_object_store_metadata(scope, store).map(|metadata| {
            let mut info = metadata.info().clone();
            info.index_names.clear();
            IndexedDbObjectStoreMetadata::new(info, [])
        }),
    };
    if let Some(metadata) = metadata {
        let _ = sync_store_surface_from_metadata(scope, store, metadata);
    }
}

fn restore_index<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    store: v8::Local<'s, v8::Object>,
    index: v8::Local<'s, v8::Object>,
    name: &str,
) {
    let Some(info) = indexed_db_object_store_metadata(scope, store).and_then(|metadata| metadata.index(name).cloned()) else { return };
    let _ = set_indexed_db_index_info(scope, index, info);
    if let Some(name) = v8_string(scope, name) {
        set_indexed_db_slot_value(scope, index, INDEXED_DB_INDEX_NAME_SLOT, name.into());
    }
}
