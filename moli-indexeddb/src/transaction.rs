use crate::{
    IndexedDbError, Key, TransactionMode,
    state::{ObjectStoreData, TransactionState},
};

/// 主键生成器能给出的最大值，即 2^53。
pub(crate) const MAX_AUTO_INCREMENT_KEY: u64 = 1 << 53;
const STORE_NOT_FOUND: &str = "The specified object store was not found.";

pub(crate) fn transaction_store<'a>(
    tx: &'a TransactionState,
    store_name: &str,
) -> Result<&'a ObjectStoreData, IndexedDbError> {
    if !tx.stores.contains(store_name) {
        return Err(IndexedDbError::InvalidState(STORE_NOT_FOUND.to_owned()));
    }
    tx.working_copy.stores.get(store_name).ok_or_else(|| IndexedDbError::NotFound(STORE_NOT_FOUND.to_owned()))
}

pub(crate) fn transaction_store_mut<'a>(
    tx: &'a mut TransactionState,
    store_name: &str,
) -> Result<&'a mut ObjectStoreData, IndexedDbError> {
    if !tx.stores.contains(store_name) {
        return Err(IndexedDbError::InvalidState(STORE_NOT_FOUND.to_owned()));
    }
    tx.working_copy.stores.get_mut(store_name).ok_or_else(|| IndexedDbError::NotFound(STORE_NOT_FOUND.to_owned()))
}

pub(crate) fn ensure_writeable(tx: &TransactionState) -> Result<(), IndexedDbError> {
    match tx.mode {
        TransactionMode::ReadOnly => Err(IndexedDbError::ReadOnly(
            "The transaction is read-only.".to_owned(),
        )),
        TransactionMode::ReadWrite | TransactionMode::VersionChange => Ok(()),
    }
}

pub(crate) fn resolve_key(
    store: &mut ObjectStoreData,
    key: Option<Key>,
) -> Result<Key, IndexedDbError> {
    if let Some(key) = key {
        if store.auto_increment
            && let Some(value) = key.as_number()
            && value >= 1.0
        {
            // 显式数字键只会把生成器往前推，取整后封顶；超出上限的键本身仍可写入。
            let value = value.min(MAX_AUTO_INCREMENT_KEY as f64) as u64;
            store.auto_increment_counter = store.auto_increment_counter.max(value);
        }
        return Ok(key);
    }
    if store.auto_increment {
        if store.auto_increment_counter >= MAX_AUTO_INCREMENT_KEY {
            return Err(IndexedDbError::Constraint(
                "Maximum key generator value reached.".to_owned(),
            ));
        }
        store.auto_increment_counter += 1;
        return Ok(Key::Integer(store.auto_increment_counter as i64));
    }
    Err(IndexedDbError::InvalidState(
        "The object store uses out-of-line keys and has no key generator and the key parameter was not provided.".to_owned(),
    ))
}
