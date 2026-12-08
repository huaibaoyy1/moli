use std::{
    collections::{HashMap, VecDeque},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, OnceLock, Weak, atomic::{AtomicU64, Ordering}},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use moli_fetch::{RawResponse, Request, RequestCacheMode, RequestMode, RequestResourceType, ResponseHead, url_pattern_matches};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use url::Url;

static CACHE_DIRS: OnceLock<Mutex<HashMap<PathBuf, Weak<CacheInner>>>> = OnceLock::new();
static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

#[path = "resource_cache/stream.rs"]
pub(super) mod stream;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CacheEntry {
    file: String,
    status: u16,
    headers: Vec<(String, Vec<u8>)>,
    body_bytes: usize,
    expires_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CacheConfig {
    version: u32,
    ttl_ms: u64,
    max_body_bytes: usize,
    max_memory_bytes: usize,
    urls: Vec<String>,
    entries: HashMap<String, CacheEntry>,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self { version: 1, ttl_ms: 600_000, max_body_bytes: 20 * 1024 * 1024, max_memory_bytes: 128 * 1024 * 1024, urls: Vec::new(), entries: HashMap::new() }
    }
}

#[derive(Debug)]
pub(super) struct CachedResource {
    pub(super) head: ResponseHead,
    pub(super) body: Arc<[u8]>,
}

#[derive(Debug, Default)]
struct MemoryCache {
    responses: HashMap<String, Arc<CachedResource>>,
    order: VecDeque<String>,
    bytes: usize,
}

#[derive(Debug)]
struct CacheInner {
    root: PathBuf,
    state: Mutex<CacheConfig>,
    memory: Mutex<MemoryCache>,
    io: Mutex<()>,
}

/// Rust Page 的目录资源缓存；clone 共享索引和响应体，初始化后按 URL 查找而不扫描目录。
#[derive(Debug, Clone)]
pub struct PageResourceCache {
    inner: Arc<CacheInner>,
    patterns: Arc<[String]>,
}

impl PageResourceCache {
    /// 初始化目录并读取 JSON 索引。参数 root 为宿主路径，patterns 为附加复用 URL；
    /// 返回共享缓存，目录/配置错误返回 Err。应在 blocking 线程调用，同进程同目录共享写入锁。
    pub fn open(root: impl AsRef<Path>, patterns: &[String]) -> Result<Self> {
        fs::create_dir_all(root.as_ref()).context("failed to create resource cache directory")?;
        let root = fs::canonicalize(root.as_ref()).context("failed to resolve resource cache directory")?;
        let mut dirs = CACHE_DIRS.get_or_init(Mutex::default).lock();
        dirs.retain(|_, cache| cache.strong_count() != 0);
        let inner = if let Some(inner) = dirs.get(&root).and_then(Weak::upgrade) {
            inner
        } else {
            fs::create_dir_all(root.join("entries")).context("failed to create cache entries directory")?;
            let path = root.join("resource-cache.json");
            let config: CacheConfig = match fs::read(&path) {
                Ok(bytes) => serde_json::from_slice(&bytes).context("invalid resource-cache.json")?,
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    let config = CacheConfig::default();
                    atomic_write(&path, &serde_json::to_vec_pretty(&config)?)?;
                    config
                }
                Err(error) => return Err(error).context("failed to read resource-cache.json"),
            };
            ensure!(config.version == 1, "unsupported resource cache version");
            ensure!(config.max_body_bytes > 0 && config.max_memory_bytes >= config.max_body_bytes, "invalid resource cache size limits");
            let inner = Arc::new(CacheInner { root: root.clone(), state: Mutex::new(config), memory: Mutex::default(), io: Mutex::default() });
            dirs.insert(root, Arc::downgrade(&inner));
            inner
        };
        let mut urls = inner.state.lock().urls.clone();
        urls.extend_from_slice(patterns);
        Ok(Self { inner, patterns: Arc::from(urls) })
    }

    /// 判断请求是否由自动复用接管。参数 request 是原始请求；返回 bool，无 I/O 或错误。
    /// 仅选中的 HTTP GET 子资源参与；POST、导航、Range、认证和 no-store 保持原语义。
    pub(super) fn matches(&self, request: &Request) -> bool {
        request.uses_page_network_policy()
            && request.method.eq_ignore_ascii_case("GET")
            && request.body.is_none()
            && matches!(request.url.scheme(), "http" | "https")
            && (request.browser_request_metadata.is_some() || request.resource_type != RequestResourceType::Raw || request.request_mode != RequestMode::Navigate)
            && request.cache_mode() != RequestCacheMode::NoStore
            && request.auth().is_none()
            && !request.request_headers.iter().any(|(name, _)| name.eq_ignore_ascii_case("range") || name.eq_ignore_ascii_case("authorization"))
            && self.patterns.iter().any(|pattern| url_pattern_matches(pattern, request.url.as_str()))
    }

    /// 查询索引新鲜度供早期策略预检使用。参数 request 为待请求资源；返回 bool，不读盘。
    /// 该结果不能代表实际命中；请求入口须在读取后重新验证策略。
    pub(super) fn has_fresh(&self, request: &Request) -> bool {
        self.matches(request) && self.inner.state.lock().entries.get(request.url.as_str()).is_some_and(|entry| entry.expires_at > unix_ms())
    }

    /// 返回单体缓存上限；无参数、无 I/O 或错误，用于收集流时及时停止缓存大响应。
    pub(super) fn max_body_bytes(&self) -> usize {
        self.inner.state.lock().max_body_bytes
    }

    /// 获取新鲜响应。参数 url 为完整 URL；返回命中或 None，blocking 任务错误返回 Err。
    /// 首次命中懒读磁盘，后续使用 Arc 响应体；缺失/损坏条目退回网络，达到内存限额后可淘汰。
    pub(super) async fn get(&self, url: &Url) -> Result<Option<Arc<CachedResource>>> {
        let key = url.as_str().to_owned();
        if !self.inner.state.lock().entries.get(&key).is_some_and(|entry| entry.expires_at > unix_ms()) {
            self.inner.remove_memory(&key);
            return Ok(None);
        }
        if let Some(response) = self.inner.memory.lock().responses.get(&key).cloned() {
            return Ok(Some(response));
        }
        let inner = self.inner.clone();
        tokio::task::spawn_blocking(move || inner.read(&key)).await.context("resource cache read task failed")
    }

    /// 保存完整响应。参数 url 为原请求 URL，response 为最终响应；返回 Ok 或写盘错误。
    /// 仅完整 200 且无重定向的响应保存；先更新内存，磁盘失败不会丢失已成功的网络响应。
    pub(super) async fn put(&self, url: Url, response: RawResponse) -> Result<()> {
        let inner = self.inner.clone();
        tokio::task::spawn_blocking(move || inner.write(&url, response)).await.context("resource cache write task failed")?
    }
}

impl CacheInner {
    /// 参数 key 为 URL，返回懒读后的共享响应；缺失或校验失败返回 None。
    /// I/O 锁串行化首次读取与写入；状态锁仅用于短查询，磁盘操作不会占住请求线程的状态锁。
    fn read(&self, key: &str) -> Option<Arc<CachedResource>> {
        let _io = self.io.lock();
        let entry = self.state.lock().entries.get(key).cloned()?;
        if entry.expires_at <= unix_ms() {
            self.remove_memory(key);
            return None;
        }
        if let Some(response) = self.memory.lock().responses.get(key).cloned() {
            return Some(response);
        }
        // 文件名只接受内容 SHA256，避免 JSON 中的绝对路径或 ../ 越过目录边界。
        let valid_name = entry.file.strip_suffix(".bin").is_some_and(|hash| hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let max_body = self.state.lock().max_body_bytes;
        let load = || -> Result<Arc<CachedResource>> {
            ensure!(valid_name && entry.body_bytes <= max_body && entry.status == 200, "invalid resource cache entry");
            let mut body = Vec::new();
            File::open(self.root.join("entries").join(&entry.file))?.take(max_body as u64 + 1).read_to_end(&mut body)?;
            ensure!(body.len() == entry.body_bytes && format!("{}.bin", moli_crypto::sha256_hex(&body)) == entry.file, "invalid cached body");
            ensure!(entry.expires_at > unix_ms(), "cached resource expired while reading");
            Ok(Arc::new(CachedResource { head: cached_head(Url::parse(key)?, entry.status, entry.headers.clone()), body: Arc::from(body) }))
        };
        match load() {
            Ok(response) => {
                self.insert_memory(key.to_owned(), response.clone());
                Some(response)
            }
            Err(error) => {
                self.state.lock().entries.remove(key);
                self.remove_memory(key);
                tracing::warn!(url = key, %error, "resource cache entry discarded");
                None
            }
        }
    }

    /// 参数 url/response 为完整网络结果，返回持久化结果。写盘错误传播给调用方记录；
    /// 用内容寻址文件和最后发布的 JSON 避免中断后旧索引指向新 body。
    fn write(&self, url: &Url, response: RawResponse) -> Result<()> {
        let _io = self.io.lock();
        let config = self.state.lock();
        if response.status != 200 || response.redirected || response.final_url != *url || response.body_bytes().len() > config.max_body_bytes || config.ttl_ms == 0 {
            return Ok(());
        }
        let expires_at = unix_ms().saturating_add(config.ttl_ms);
        drop(config);
        let (head, body) = response.into_body();
        let body = body.try_into_materialized_bytes().map_err(|_| anyhow::anyhow!("cache requires materialized response"))?;
        let mut headers = head.headers;
        headers.retain(|(name, _)| !["set-cookie", "content-length", "content-encoding", "transfer-encoding"].iter().any(|removed| name.eq_ignore_ascii_case(removed)));
        headers.push(("Content-Length".to_owned(), body.len().to_string().into_bytes()));
        let file = format!("{}.bin", moli_crypto::sha256_hex(&body));
        let entry = CacheEntry { file: file.clone(), status: head.status, headers: headers.clone(), body_bytes: body.len(), expires_at };
        let cached = Arc::new(CachedResource { head: cached_head(url.clone(), head.status, headers), body: Arc::from(body) });
        self.state.lock().entries.insert(url.as_str().to_owned(), entry);
        self.insert_memory(url.as_str().to_owned(), cached.clone());
        atomic_write(&self.root.join("entries").join(file), &cached.body)?;
        let config = self.state.lock().clone();
        atomic_write(&self.root.join("resource-cache.json"), &serde_json::to_vec_pretty(&config)?)
    }

    /// 参数 key/response 为内存条目，返回空且不读盘。按总字节预算 FIFO 淘汰，避免目录无限占用内存。
    fn insert_memory(&self, key: String, response: Arc<CachedResource>) {
        let limit = self.state.lock().max_memory_bytes;
        let mut memory = self.memory.lock();
        if let Some(old) = memory.responses.remove(&key) {
            memory.bytes -= old.body.len();
            memory.order.retain(|url| url != &key);
        }
        while memory.bytes.saturating_add(response.body.len()) > limit {
            let Some(old_key) = memory.order.pop_front() else { break };
            if let Some(old) = memory.responses.remove(&old_key) {
                memory.bytes -= old.body.len();
            }
        }
        memory.bytes += response.body.len();
        memory.order.push_back(key.clone());
        memory.responses.insert(key, response);
    }

    /// 参数 key 为过期 URL；返回空、无 I/O 或错误，及时释放驻留 body。
    fn remove_memory(&self, key: &str) {
        let mut memory = self.memory.lock();
        if let Some(old) = memory.responses.remove(key) {
            memory.bytes -= old.body.len();
            memory.order.retain(|url| url != key);
        }
    }
}

/// 参数 url/status/headers 为缓存元数据，返回不携带旧 Cookie 写入报告的缓存响应头；无错误。
fn cached_head(final_url: Url, status: u16, headers: Vec<(String, Vec<u8>)>) -> ResponseHead {
    ResponseHead { final_url, status, headers, request_cookie_report: None, cookie_set_reports: Vec::new(), redirected: false, redirect_chain: Vec::new(), from_cache: true, negotiated_http_version: None }
}

/// 参数 path 为目标文件、bytes 为内容；返回写入结果。唯一临时名与 rename 发布，失败清理临时文件。
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = path.with_extension(format!("{}.{}.tmp", std::process::id(), NEXT_FILE.fetch_add(1, Ordering::Relaxed)));
    let result = (|| -> Result<()> {
        let mut file = OpenOptions::new().create_new(true).write(true).open(&temp)?;
        file.write_all(bytes)?;
        file.flush()?;
        drop(file);
        fs::rename(&temp, path)?;
        Ok(())
    })().with_context(|| format!("failed to publish cache file {}", path.display()));
    if result.is_err() { let _ = fs::remove_file(temp); }
    result
}

/// 无参数；返回 UNIX 毫秒，无异常，系统时间早于纪元时返回 0。
fn unix_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis().min(u64::MAX as u128) as u64
}

#[cfg(test)]
#[path = "resource_cache/tests.rs"]
mod tests;
