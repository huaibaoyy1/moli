use std::{collections::{HashMap, HashSet}, fs, io, path::{Component, Path, PathBuf}, sync::Arc};

use anyhow::{Context, Result, anyhow, ensure};
use moli_fetch::{Request, Response};
use percent_encoding::percent_decode_str;
use parking_lot::Mutex;

use super::{LocalResourceOverride, ResourceRequestClient};

/// Page 的只读本地目录；仅按请求最后文件名查找，不写入网络响应或遍历加载目录。
#[derive(Debug, Clone)]
pub struct PageLocalResourceDirectory {
    inner: Arc<Directory>,
}

#[derive(Debug)]
struct Directory {
    root: PathBuf,
    names: HashSet<String>,
    cache: Mutex<(HashMap<String, Arc<Mutex<Option<LocalResourceOverride>>>>, usize)>,
}

impl PageLocalResourceDirectory {
    /// 参数 root 为已存在目录；返回规范化目录或路径/I/O 错误，应在 blocking 线程调用。
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        Self::open_in(&moli_file_api::assets::current(), root)
    }

    /// 参数assets为固定代际、root为已有目录；返回共享目录或路径/I/O错误。须在blocking线程调用，同代际仅扫描一次，不预读正文。
    pub fn open_in(assets: &moli_file_api::assets::AssetStore, root: impl AsRef<Path>) -> Result<Self> {
        let path = std::path::absolute(root).context("failed to resolve local directory path")?;
        let inner = assets.get(path.clone(), "", || {
            let root = fs::canonicalize(path).context("failed to resolve local resource directory")?;
            ensure!(root.is_dir(), "local resource directory is not a directory");
            let mut names = HashSet::new();
            for entry in fs::read_dir(&root)? {
                let entry = entry?;
                let kind = entry.file_type()?;
                if (kind.is_file() || kind.is_symlink()) && let Some(name) = entry.file_name().to_str() { names.insert(name.to_owned()); }
            }
            Ok::<_, anyhow::Error>(Directory { root, names, cache: Mutex::default() })
        })?;
        Ok(Self { inner })
    }

    /// 参数 request 为浏览器请求；返回候选文件名或 None，不执行 I/O，不接受 URL 中的路径穿越。
    fn filename(request: &Request) -> Option<String> {
        if !request.uses_page_network_policy() || !matches!(request.url.scheme(), "http" | "https") || !matches!(request.method.as_str(), "GET" | "HEAD") {
            return None;
        }
        let name = percent_decode_str(request.url.path_segments()?.next_back()?).decode_utf8().ok()?.into_owned();
        let mut components = Path::new(&name).components();
        if name.is_empty() || name.contains(['/', '\\', ':', '\0']) || !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
            return None;
        }
        Some(name)
    }

    /// 参数 request 为待请求资源；返回实际文件响应、未命中 None 或读取错误。
    /// 首次按需读一个文件，所有磁盘操作移入 blocking 池，文件名索引避免未命中的 I/O。
    /// 同代际跨Page共享并合并首载，刷新仅影响新Page；shortcut: 单文件超过8MiB或目录累计超过32MiB不缓存正文，需要更大常驻资产时使用local.file。
    pub(super) async fn get(&self, request: &Request) -> Result<Option<LocalResourceOverride>> {
        let Some(name) = Self::filename(request) else { return Ok(None); };
        if !self.inner.names.contains(&name) { return Ok(None); }
        let slot = self.inner.cache.lock().0.entry(name.clone()).or_default().clone();
        if let Some(cached) = slot.try_lock() && let Some(resource) = cached.as_ref() { return Ok(Some(resource.clone())); }
        let inner = self.inner.clone();
        tokio::task::spawn_blocking(move || {
            // 只锁当前文件的首次加载，其他文件仍可并行，owner线程不等待磁盘锁。
            let mut cached = slot.lock();
            if let Some(resource) = cached.as_ref() { return Ok(Some(resource.clone())); }
            let path = match fs::canonicalize(inner.root.join(&name)) {
                Ok(path) => path,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(error).context("failed to resolve local resource file"),
            };
            ensure!(path.starts_with(&inner.root), "local resource file escapes configured directory");
            let metadata = match fs::metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(error).context("failed to inspect local resource file"),
            };
            if !metadata.is_file() { return Ok(None); }
            let body = match fs::read(&path) {
                Ok(body) => body,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(error).context("failed to read local resource file"),
            };
            let mime = moli_web_mime::resource_mime_essence_for_path(&name).unwrap_or("application/octet-stream");
            let resource = LocalResourceOverride::new("", mime, body);
            let mut cache = inner.cache.lock();
            if resource.body.len() <= 8 * 1024 * 1024 && cache.1 + resource.body.len() <= 32 * 1024 * 1024 {
                cache.1 += resource.body.len();
                *cached = Some(resource.clone());
            }
            Ok(Some(resource))
        }).await.context("local resource read task failed")?
    }
}

impl ResourceRequestClient {
    /// 参数 request 为原始浏览器请求；返回真实目录响应、None 或请求/磁盘校验错误。
    /// 只有实际读取成功才豁免资源类型与 allow 限制，未命中不改变后续网络校验。
    pub(super) async fn directory_response(&self, request: &Request) -> Result<Option<Response>> {
        if !request.uses_page_network_policy() { return Ok(None); }
        let policy = self.page_network_policy.snapshot();
        let Some(directory) = policy.local_resource_directory() else { return Ok(None); };
        request.browser_origin()?;
        request.validate_request_mode_for_url(&request.url)?;
        if policy.blocks_url(&request.url) { return Err(anyhow!("net::ERR_BLOCKED_BY_CLIENT")); }
        if policy.local_resource_override(&request.url).is_some() { return Ok(None); }
        let timing = self.page_network_policy.request_broker().timing_capture();
        let Some(resource) = directory.get(request).await? else { return Ok(None); };
        policy.apply_to_request_with_cached_resource(request.clone(), true)?;
        let response = super::request_client::local_resource_override_response(request, resource);
        if let Some(timing) = timing { timing.record_local(request, &request.url, "local", response.status); }
        Ok(Some(response))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture(PathBuf);

    impl Fixture {
        /// 创建独占临时目录，返回 fixture 或 I/O 错误；只写本测试文件，由 Drop 清理。
        fn new() -> Result<Self> {
            let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
            let root = std::env::temp_dir().join(format!("moli-local-dir-{}-{stamp}", std::process::id()));
            fs::create_dir(&root)?;
            fs::write(root.join("main.js"), b"directory")?;
            fs::write(root.join("removed.js"), b"removed")?;
            Ok(Self(root))
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_file(self.0.join("main.js"));
            let _ = fs::remove_file(self.0.join("removed.js"));
            let _ = fs::remove_dir(&self.0);
        }
    }

    #[test]
    /// 无参数；验证路径解码边界并返回Result，URL解析失败向外传播；仅使用合成URL，不发送请求。
    fn filename_ignores_query_and_rejects_encoded_path_components() -> Result<()> {
        let request = |url: &str| Request::get(url).map(Request::with_page_network_policy);
        assert_eq!(PageLocalResourceDirectory::filename(&request("https://test.invalid/assets/main.js?hash=1")?), Some("main.js".to_owned()));
        assert_eq!(PageLocalResourceDirectory::filename(&request("https://test.invalid/assets/%E4%B8%AD.js")?), Some("中.js".to_owned()));
        for path in ["", "%2Foutside.js", "%5Coutside.js", "main.js%3Asecret", "%00.js", "%2E%2E"] {
            assert!(PageLocalResourceDirectory::filename(&request(&format!("https://test.invalid/assets/{path}"))?).is_none());
        }
        Ok(())
    }

    /// 无参数；验证独立open共享正文、并发首载复用、文件变化需新代际；I/O错误向上传递，断言失败使测试失败。
    #[tokio::test]
    async fn shared_directory_keeps_old_snapshot_until_refresh() -> Result<()> {
        let fixture = Fixture::new()?;
        let assets = moli_file_api::assets::AssetStore::default();
        let first = PageLocalResourceDirectory::open_in(&assets, &fixture.0)?;
        let second = PageLocalResourceDirectory::open_in(&assets, &fixture.0)?;
        assert!(Arc::ptr_eq(&first.inner, &second.inner));
        let request = Request::get("https://test.invalid/main.js")?.with_page_network_policy();
        let (a, b) = tokio::join!(first.get(&request), second.get(&request));
        let (a, b) = (a?.unwrap(), b?.unwrap());
        assert!(Arc::ptr_eq(&a.body, &b.body));
        fs::write(fixture.0.join("main.js"), b"new")?;
        assert_eq!(second.get(&request).await?.unwrap().body.as_ref(), b"directory");
        let refreshed = PageLocalResourceDirectory::open_in(&moli_file_api::assets::AssetStore::default(), &fixture.0)?;
        assert_eq!(refreshed.get(&request).await?.unwrap().body.as_ref(), b"new");
        Ok(())
    }

    #[tokio::test]
    async fn directory_response_keeps_block_and_fixed_override_precedence() -> Result<()> {
        let fixture = Fixture::new()?;
        let directory = PageLocalResourceDirectory::open(&fixture.0)?;
        let owner = ResourceRequestClient::new(&moli_fetch::FetchConfig::default())?;
        let client = owner.handle();
        let policy = client.page_network_policy();
        policy.set_local_resource_directory(Some(directory.clone()));
        policy.set_resource_fetch_enabled(crate::types::SubresourceResourceType::Script, false);
        policy.set_allowed_resource_url_patterns(Some(&["https://test.invalid/allowed.js".to_owned()]));
        let request = |path: &str| -> Result<Request> {
            Ok(Request::get(&format!("https://test.invalid/assets/{path}"))?.with_page_network_policy().with_request_origin(moli_url::WebOrigin::Opaque).with_resource_type(moli_fetch::RequestResourceType::Script))
        };
        let hit = request("main.js?hash=1")?;
        let response = client.fetch_raw(hit.clone()).await?;
        assert_eq!(response.clone_body_bytes(), b"directory");
        assert!(response.head().headers.iter().any(|(name, value)| name.eq_ignore_ascii_case("content-type") && value == b"text/javascript"));
        policy.set_local_resource_override(LocalResourceOverride::new("*main.js*", "text/javascript", b"fixed".to_vec()));
        assert_eq!(client.fetch_raw(hit.clone()).await?.clone_body_bytes(), b"fixed");
        policy.set_blocked_url_patterns(&["*main.js*".to_owned()]);
        assert!(client.fetch_raw(hit).await.unwrap_err().to_string().contains("ERR_BLOCKED_BY_CLIENT"));
        fs::remove_file(fixture.0.join("removed.js"))?;
        assert!(directory.get(&request("removed.js")?).await?.is_none());
        assert!(client.fetch_raw(request("removed.js")?).await.unwrap_err().to_string().contains("ERR_BLOCKED_BY_CLIENT"));
        assert!(client.fetch_raw(request("missing.js")?).await.unwrap_err().to_string().contains("ERR_BLOCKED_BY_CLIENT"));
        Ok(())
    }

    #[test]
    fn media_block_includes_audio_and_video() {
        let policy = super::super::PageNetworkPolicy::default();
        policy.set_resource_fetch_enabled(crate::types::SubresourceResourceType::Media, false);
        for resource_type in [crate::types::SubresourceResourceType::Media, crate::types::SubresourceResourceType::Audio, crate::types::SubresourceResourceType::Video] {
            assert!(!policy.resource_fetch_enabled(resource_type));
            assert!(!policy.snapshot().resource_fetch_enabled(resource_type));
        }
        assert!(policy.resource_fetch_enabled(crate::types::SubresourceResourceType::Script));
    }
}
