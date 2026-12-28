pub(super) const INDEXED_DB_TRANSACTION_DURABILITY_SLOT: &str = "moli.IndexedDb.runtime.transactionDurability";
/// 升级事务对应的 `open()` 请求；升级里的请求全部完成后才能提交并派发 `success`。
pub(super) const INDEXED_DB_TRANSACTION_OPEN_REQUEST_SLOT: &str = "moli.IndexedDb.runtime.transactionOpenRequest";
/// 仓库或索引已在升级事务里删除。
pub(super) const INDEXED_DB_DELETED_SLOT: &str = "moli.IndexedDb.runtime.deleted";
/// 网页已调用 `commit()`，事务不再接受新请求。
pub(super) const INDEXED_DB_TRANSACTION_COMMITTING_SLOT: &str = "moli.IndexedDb.runtime.transactionCommitting";
pub(super) const INDEXED_DB_TYPED_STATE_ID_SLOT: &str = "moli.IndexedDb.typedStateId";
pub(super) const INDEXED_DB_TYPED_TASK_ID_SLOT: &str = "moli.IndexedDb.typedTaskId";
pub(super) const INDEXED_DB_EVENT_LISTENERS_SLOT: &str = "moli.IndexedDb.eventListeners";
pub(super) const INDEXED_DB_PENDING_RESULT_SLOT: &str = "moli.IndexedDb.pendingResult";
pub(super) const INDEXED_DB_PENDING_ERROR_SLOT: &str = "moli.IndexedDb.pendingError";
pub(super) const INDEXED_DB_PENDING_CURSOR_SLOT: &str = "moli.IndexedDb.pendingCursor";
pub(super) const INDEXED_DB_PENDING_CURSOR_POSITION_SLOT: &str =
    "moli.IndexedDb.pendingCursorPosition";
pub(super) const INDEXED_DB_REQUEST_BLOCKED_DISPATCHED_SLOT: &str =
    "moli.IndexedDb.requestBlockedDispatched";
pub(super) const INDEXED_DB_REQUEST_SOURCE_SLOT: &str = "moli.IndexedDb.requestSource";
pub(super) const INDEXED_DB_REQUEST_TRANSACTION_SLOT: &str = "moli.IndexedDb.requestTransaction";
pub(super) const INDEXED_DB_REQUEST_READY_STATE_SLOT: &str = "moli.IndexedDb.requestReadyState";
pub(super) const INDEXED_DB_REQUEST_RESULT_SLOT: &str = "moli.IndexedDb.requestResult";
pub(super) const INDEXED_DB_REQUEST_ERROR_SLOT: &str = "moli.IndexedDb.requestError";
pub(super) const INDEXED_DB_DATABASE_HANDLE_SLOT: &str = "moli.IndexedDb.databaseHandle";
pub(super) const INDEXED_DB_DATABASE_METADATA_SLOT: &str = "moli.IndexedDb.databaseMetadata";
pub(super) const INDEXED_DB_DATABASE_UPGRADE_TRANSACTION_SLOT: &str =
    "moli.IndexedDb.databaseUpgradeTransaction";
pub(super) const INDEXED_DB_DATABASE_KEY_SLOT: &str = "moli.IndexedDb.databaseKey";
pub(super) const INDEXED_DB_DATABASE_STORAGE_KEY_SLOT: &str = "moli.IndexedDb.databaseStorageKey";
pub(super) const INDEXED_DB_DATABASE_CLOSED_SLOT: &str = "moli.IndexedDb.databaseClosed";
pub(super) const INDEXED_DB_TRANSACTION_HANDLE_SLOT: &str = "moli.IndexedDb.transactionHandle";
pub(super) const INDEXED_DB_TRANSACTION_ACTIVE_SLOT: &str = "moli.IndexedDb.transactionActive";
pub(super) const INDEXED_DB_TRANSACTION_FINISHED_SLOT: &str = "moli.IndexedDb.transactionFinished";
pub(super) const INDEXED_DB_TRANSACTION_ABORTED_SLOT: &str = "moli.IndexedDb.transactionAborted";
pub(super) const INDEXED_DB_TRANSACTION_STARTED_SLOT: &str = "moli.IndexedDb.transactionStarted";
pub(super) const INDEXED_DB_TRANSACTION_START_SCHEDULED_SLOT: &str =
    "moli.IndexedDb.transactionStartScheduled";
pub(super) const INDEXED_DB_TRANSACTION_DB_KEY_SLOT: &str = "moli.IndexedDb.transactionDbKey";
pub(super) const INDEXED_DB_TRANSACTION_PENDING_SLOT: &str = "moli.IndexedDb.transactionPending";
pub(super) const INDEXED_DB_TRANSACTION_COMMIT_SCHEDULED_SLOT: &str =
    "moli.IndexedDb.transactionCommitScheduled";
pub(super) const INDEXED_DB_TRANSACTION_ABORT_DISPATCHED_SLOT: &str =
    "moli.IndexedDb.transactionAbortDispatched";
pub(super) const INDEXED_DB_OBJECT_STORE_NAME_SLOT: &str = "moli.IndexedDb.objectStoreName";
pub(super) const INDEXED_DB_OBJECT_STORE_METADATA_SLOT: &str = "moli.IndexedDb.objectStoreMetadata";
pub(super) const INDEXED_DB_INDEX_MARKER_SLOT: &str = "moli.IndexedDb.indexMarker";
pub(super) const INDEXED_DB_KEY_RANGE_MARKER_SLOT: &str = "moli.IndexedDb.keyRangeMarker";
pub(super) const INDEXED_DB_CURSOR_REQUEST_SLOT: &str = "moli.IndexedDb.cursorRequest";
pub(super) const INDEXED_DB_CURSOR_ENTRIES_SLOT: &str = "moli.IndexedDb.cursorEntries";
pub(super) const INDEXED_DB_CURSOR_POSITION_SLOT: &str = "moli.IndexedDb.cursorPosition";
pub(super) const INDEXED_DB_CURSOR_KEY_ONLY_SLOT: &str = "moli.IndexedDb.cursorKeyOnly";
pub(super) const INDEXED_DB_DATABASE_NAME_SLOT: &str = "moli.IndexedDb.databaseName";
pub(super) const INDEXED_DB_DATABASE_VERSION_SLOT: &str = "moli.IndexedDb.databaseVersion";
pub(super) const INDEXED_DB_DATABASE_OBJECT_STORE_NAMES_SLOT: &str = "moli.IndexedDb.databaseObjectStoreNames";
pub(super) const INDEXED_DB_DATABASE_ON_ABORT_SLOT: &str = "moli.IndexedDb.databaseOnabort";
pub(super) const INDEXED_DB_DATABASE_ON_CLOSE_SLOT: &str = "moli.IndexedDb.databaseOnclose";
pub(super) const INDEXED_DB_DATABASE_ON_ERROR_SLOT: &str = "moli.IndexedDb.databaseOnerror";
pub(super) const INDEXED_DB_DATABASE_ON_VERSION_CHANGE_SLOT: &str = "moli.IndexedDb.databaseOnversionchange";
pub(super) const INDEXED_DB_TRANSACTION_DATABASE_SLOT: &str = "moli.IndexedDb.transactionDatabase";
pub(super) const INDEXED_DB_TRANSACTION_MODE_SLOT: &str = "moli.IndexedDb.transactionMode";
pub(super) const INDEXED_DB_TRANSACTION_ERROR_SLOT: &str = "moli.IndexedDb.transactionError";
pub(super) const INDEXED_DB_TRANSACTION_OBJECT_STORE_NAMES_SLOT: &str = "moli.IndexedDb.transactionObjectStoreNames";
pub(super) const INDEXED_DB_TRANSACTION_ON_ABORT_SLOT: &str = "moli.IndexedDb.transactionOnabort";
pub(super) const INDEXED_DB_TRANSACTION_ON_COMPLETE_SLOT: &str = "moli.IndexedDb.transactionOncomplete";
pub(super) const INDEXED_DB_TRANSACTION_ON_ERROR_SLOT: &str = "moli.IndexedDb.transactionOnerror";
pub(super) const INDEXED_DB_REQUEST_ON_SUCCESS_SLOT: &str = "moli.IndexedDb.requestOnsuccess";
pub(super) const INDEXED_DB_REQUEST_ON_ERROR_SLOT: &str = "moli.IndexedDb.requestOnerror";
pub(super) const INDEXED_DB_REQUEST_ON_BLOCKED_SLOT: &str = "moli.IndexedDb.requestOnblocked";
pub(super) const INDEXED_DB_REQUEST_ON_UPGRADE_NEEDED_SLOT: &str = "moli.IndexedDb.requestOnupgradeneeded";
pub(super) const INDEXED_DB_OBJECT_STORE_TRANSACTION_SLOT: &str = "moli.IndexedDb.objectStoreTransaction";
pub(super) const INDEXED_DB_OBJECT_STORE_DATABASE_SLOT: &str = "moli.IndexedDb.objectStoreDatabase";
pub(super) const INDEXED_DB_OBJECT_STORE_KEY_PATH_SLOT: &str = "moli.IndexedDb.objectStoreKeyPath";
pub(super) const INDEXED_DB_OBJECT_STORE_AUTO_INCREMENT_SLOT: &str = "moli.IndexedDb.objectStoreAutoIncrement";
pub(super) const INDEXED_DB_OBJECT_STORE_INDEX_NAMES_SLOT: &str = "moli.IndexedDb.objectStoreIndexNames";
/// 事务上按名字存对象仓库、对象仓库上按名字存索引。
pub(super) const INDEXED_DB_CHILD_OBJECTS_SLOT: &str = "moli.IndexedDb.runtime.childObjects";
pub(super) const INDEXED_DB_INDEX_NAME_SLOT: &str = "moli.IndexedDb.indexName";
pub(super) const INDEXED_DB_INDEX_OBJECT_STORE_SLOT: &str = "moli.IndexedDb.indexObjectStore";
pub(super) const INDEXED_DB_INDEX_KEY_PATH_SLOT: &str = "moli.IndexedDb.indexKeyPath";
pub(super) const INDEXED_DB_INDEX_MULTI_ENTRY_SLOT: &str = "moli.IndexedDb.indexMultiEntry";
pub(super) const INDEXED_DB_INDEX_UNIQUE_SLOT: &str = "moli.IndexedDb.indexUnique";
pub(super) const INDEXED_DB_CURSOR_SOURCE_SLOT: &str = "moli.IndexedDb.cursorSource";
pub(super) const INDEXED_DB_CURSOR_DIRECTION_SLOT: &str = "moli.IndexedDb.cursorDirection";
pub(super) const INDEXED_DB_CURSOR_KEY_SLOT: &str = "moli.IndexedDb.cursorKey";
pub(super) const INDEXED_DB_CURSOR_PRIMARY_KEY_SLOT: &str = "moli.IndexedDb.cursorPrimaryKey";
pub(super) const INDEXED_DB_CURSOR_VALUE_SLOT: &str = "moli.IndexedDb.cursorValue";
pub(super) const INDEXED_DB_KEY_RANGE_LOWER_SLOT: &str = "moli.IndexedDb.keyRangeLower";
pub(super) const INDEXED_DB_KEY_RANGE_UPPER_SLOT: &str = "moli.IndexedDb.keyRangeUpper";
pub(super) const INDEXED_DB_KEY_RANGE_LOWER_OPEN_SLOT: &str = "moli.IndexedDb.keyRangeLowerOpen";
pub(super) const INDEXED_DB_KEY_RANGE_UPPER_OPEN_SLOT: &str = "moli.IndexedDb.keyRangeUpperOpen";
