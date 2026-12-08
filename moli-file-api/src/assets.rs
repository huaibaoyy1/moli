//! 宿主不可变资产的进程内快照；只缓存Rust数据，不保存Page或V8句柄。

use std::{any::{Any, TypeId}, collections::HashMap, fs, io, path::{Path, PathBuf}, sync::{Arc, OnceLock}};
use parking_lot::{Mutex, RwLock};

type Asset = Arc<dyn Any + Send + Sync>;
type Slot = Arc<Mutex<Option<Asset>>>;

#[derive(Clone, Eq, Hash, PartialEq)]
struct Key { kind: TypeId, path: PathBuf, variant: String }

/// 当前资产代际；持有者共享不可变结果，同key加载互斥，不同key可并行。
#[derive(Default)]
pub struct AssetStore { entries: Mutex<HashMap<Key, Slot>> }

impl std::fmt::Debug for AssetStore {
    /// 无参数；返回不含资产内容的调试摘要；格式化失败向上传递，不触发文件读取。
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.debug_struct("AssetStore").field("entries", &self.entries.lock().len()).finish() }
}

impl AssetStore {
    /// 参数path/variant标识同类型资产，load只在未命中时执行；返回共享值或原加载错误。须在blocking线程调用；失败不缓存，不要在load中递归加载同一个key。
    pub fn get<T: Any + Send + Sync, E>(&self, path: PathBuf, variant: &str, load: impl FnOnce() -> Result<T, E>) -> Result<Arc<T>, E> {
        let key = Key { kind: TypeId::of::<T>(), path, variant: variant.to_owned() };
        let slot = {
            let mut entries = self.entries.lock();
            entries.get(&key).cloned().unwrap_or_else(|| { let slot = Slot::default(); entries.insert(key.clone(), slot.clone()); slot })
        };
        let mut value = slot.lock();
        if let Some(value) = value.as_ref() { return Ok(value.clone().downcast::<T>().expect("asset type matches its key")); }
        let loaded = match load() {
            Ok(value) => Arc::new(value),
            Err(error) => {
                let mut entries = self.entries.lock();
                // 有等待者时保留同一加载槽；最后一个失败者才删除，避免无效输入键累积。
                if Arc::strong_count(&slot) == 2 { entries.remove(&key); }
                return Err(error);
            }
        };
        *value = Some(loaded.clone());
        Ok(loaded)
    }

    /// 参数path为宿主文件路径；返回本代际共享原始字节，路径/读取错误向上传递。首次读取使用blocking线程，后续命中不检查文件修改时间。
    pub fn file(&self, path: impl AsRef<Path>) -> io::Result<Arc<[u8]>> {
        let path = std::path::absolute(path)?;
        let value = self.get(path.clone(), "", || fs::read(&path).map(|bytes| FileBytes(Arc::from(bytes))))?;
        Ok(value.0.clone())
    }

    /// 参数path为原始文件、failed为校验失败的那份字节；返回空或路径错误，不读取文件。只退休匹配旧值，使修复后可重试且不误删新缓存，已借出引用不变。
    pub fn forget_file(&self, path: impl AsRef<Path>, failed: &Arc<[u8]>) -> io::Result<()> {
        let key = Key { kind: TypeId::of::<FileBytes>(), path: std::path::absolute(path)?, variant: String::new() };
        let slot = self.entries.lock().get(&key).cloned();
        if let Some(slot) = slot {
            let value = slot.lock();
            if value.as_ref().and_then(|value| value.downcast_ref::<FileBytes>()).is_some_and(|value| Arc::ptr_eq(&value.0, failed)) {
                let mut entries = self.entries.lock();
                if entries.get(&key).is_some_and(|current| Arc::ptr_eq(current, &slot)) { entries.remove(&key); }
            }
        }
        Ok(())
    }
}

struct FileBytes(Arc<[u8]>);
static CURRENT: OnceLock<RwLock<Arc<AssetStore>>> = OnceLock::new();

/// 无参数；返回当前资产代际，首次只初始化空表，无I/O或错误；一次页面准备应固定使用同一引用。
pub fn current() -> Arc<AssetStore> { CURRENT.get_or_init(|| RwLock::new(Arc::new(AssetStore::default()))).read().clone() }

/// 无参数；切换当前库的资产代际，返回空、无I/O或错误；新页面按需重载，旧引用自然退休，不修改已运行页面。
pub fn refresh() { *CURRENT.get_or_init(|| RwLock::new(Arc::new(AssetStore::default()))).write() = Arc::new(AssetStore::default()); }

#[cfg(test)]
mod tests;
