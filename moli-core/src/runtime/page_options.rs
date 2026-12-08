use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use moli_page_types::SubresourceResourceType;
use moli_renderer_v8::network::{LocalResourceOverride, PageNetworkPolicy};

/// 单个 Page 启动时使用的本地资源覆盖。
#[derive(Debug, Clone)]
pub struct PageResourceOverride {
    /// URL 匹配模式。
    pub pattern: String,
    /// 返回响应的 MIME 类型。
    pub content_type: String,
    /// 返回的响应字节。
    pub body: Arc<[u8]>,
}

impl PageResourceOverride {
    /// 从内存字节创建本地资源覆盖。
    ///
    /// # 参数
    ///
    /// * `pattern` - URL 匹配模式。
    /// * `content_type` - 响应 MIME 类型。
    /// * `body` - 响应字节。
    ///
    /// # 返回
    ///
    /// 返回一条本地资源覆盖。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn new(
        pattern: impl Into<String>,
        content_type: impl Into<String>,
        body: Vec<u8>,
    ) -> Self {
        Self {
            pattern: pattern.into(),
            content_type: content_type.into(),
            body: Arc::from(body),
        }
    }

    /// 从本地文件创建资源覆盖，文件只在构造时读取一次。
    ///
    /// # 参数
    ///
    /// * `pattern` - URL 匹配模式。
    /// * `path` - 本地资源文件路径。
    ///
    /// # 返回
    ///
    /// 读取成功时返回本地资源覆盖。
    ///
    /// # 错误
    ///
    /// 文件不存在、无权限或读取失败时返回错误。
    pub fn from_file(pattern: impl Into<String>, path: impl AsRef<Path>) -> Result<Self> {
        Self::from_file_in(&moli_file_api::assets::current(), pattern, path)
    }

    /// 参数assets为固定代际、pattern为URL规则、path为文件；返回共享正文或读取错误。须在blocking线程调用，安装规则只克隆Arc，不复制字节。
    pub(crate) fn from_file_in(assets: &moli_file_api::assets::AssetStore, pattern: impl Into<String>, path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let body = assets.file(path)
            .with_context(|| format!("failed to read local resource `{}`", path.display()))?;
        let content_type =
            moli_web_mime::resource_mime_essence_for_path(&path.to_string_lossy())
                .unwrap_or("application/octet-stream");
        Ok(Self { pattern: pattern.into(), content_type: content_type.to_owned(), body })
    }

    /// 参数 policy 为目标 Page；返回空、无 I/O 或错误，注册已载入的本地字节。
    fn install(&self, policy: &PageNetworkPolicy) {
        policy.set_local_resource_override(LocalResourceOverride { pattern: self.pattern.clone().into_boxed_str(), content_type: self.content_type.clone().into_boxed_str(), body: self.body.clone() });
    }
}

/// 一次 Page 启动使用的资源加载策略。
///
/// `allowed_url_patterns`、`blocked_url_patterns` 和
/// `local_resource_overrides` 是三组独立规则：白名单只收窄默认放行范围，
/// 屏蔽规则独立拒绝，本地覆盖只决定命中后不进入 wreq。显式 URL 屏蔽
/// 优先于本地覆盖；本地覆盖优先于白名单和资源类型默认屏蔽。
#[derive(Debug, Clone, Default)]
pub struct PageResourceOptions {
    /// 页面准备使用的资产代际；None时应用策略捕获当前代际，不包含页面可变状态。
    pub asset_store: Option<Arc<moli_file_api::assets::AssetStore>>,
    /// 非空时，仅允许匹配这些 URL 模式的子资源请求。
    pub allowed_url_patterns: Vec<String>,
    /// 显式拒绝这些 URL 模式。
    pub blocked_url_patterns: Vec<String>,
    /// 显式拒绝这些资源类型。
    pub blocked_resource_types: Vec<SubresourceResourceType>,
    /// 命中后直接返回本地响应，不发起 wreq 请求。
    pub local_resource_overrides: Vec<PageResourceOverride>,
    /// 按请求 URL 最后文件名查找的只读目录；命中直接响应，未命中按原策略联网。
    pub local_resource_dir: Option<PathBuf>,
    /// 目录级自动资源缓存；初始化时读取索引，命中后按 URL 复用。
    pub resource_cache_dir: Option<PathBuf>,
    /// 要自动保存/复用的 URL 模式；与目录 JSON 的 urls 合并，不改变 allow/block。
    pub reused_url_patterns: Vec<String>,
}

impl PageResourceOptions {
    /// 创建空的资源选项。
    ///
    /// # 参数
    ///
    /// 无。
    ///
    /// # 返回
    ///
    /// 返回不启用白名单、屏蔽或本地覆盖的资源选项。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加一条资源白名单 URL 模式。
    ///
    /// # 参数
    ///
    /// * `pattern` - 要允许的 URL 匹配模式。
    ///
    /// # 返回
    ///
    /// 返回追加规则后的资源选项。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn allow_url(mut self, pattern: impl Into<String>) -> Self {
        self.allowed_url_patterns.push(pattern.into());
        self
    }

    /// 添加一条显式屏蔽 URL 模式。
    ///
    /// # 参数
    ///
    /// * `pattern` - 要拒绝的 URL 匹配模式。
    ///
    /// # 返回
    ///
    /// 返回追加规则后的资源选项。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn block_url(mut self, pattern: impl Into<String>) -> Self {
        self.blocked_url_patterns.push(pattern.into());
        self
    }

    /// 添加一种显式屏蔽的资源类型。
    ///
    /// # 参数
    ///
    /// * `resource_type` - 要拒绝的资源类型。
    ///
    /// # 返回
    ///
    /// 返回追加规则后的资源选项。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn block_resource_type(mut self, resource_type: SubresourceResourceType) -> Self {
        self.blocked_resource_types.push(resource_type);
        self
    }

    /// 添加一条本地资源覆盖。
    ///
    /// # 参数
    ///
    /// * `resource` - URL 模式与本地响应内容。
    ///
    /// # 返回
    ///
    /// 返回追加规则后的资源选项。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn local_override(mut self, resource: PageResourceOverride) -> Self {
        self.local_resource_overrides.push(resource);
        self
    }

    /// 参数 path 为本地目录；返回设置后的选项，错误在 Page 初始化时报告。
    /// 文件按需异步读取，可修改目录内容；固定 local_override 优先，不会自动保存网络响应。
    pub fn local_resource_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.local_resource_dir = Some(path.into());
        self
    }

    /// 设置目录级自动资源缓存。
    ///
    /// # 参数
    ///
    /// * `path` - 缓存目录；首次使用时自动创建并生成 `resource-cache.json`。
    ///
    /// # 返回
    ///
    /// 返回启用目录缓存的资源选项。
    ///
    /// # 错误
    ///
    /// 目录读取或创建失败在 Page 启动时返回。
    ///
    /// # 调用注意事项
    ///
    /// URL 索引在启动时载入内存，请求过程中不会扫描目录。
    pub fn resource_cache_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.resource_cache_dir = Some(path.into());
        self
    }

    /// 参数 pattern 是要自动复用的 URL 模式；返回追加后的选项，无错误或 I/O。
    /// 与 allow_url 独立：首次下载/过期刷新仍需通过白名单和资源类型策略。
    pub fn reuse_url(mut self, pattern: impl Into<String>) -> Self {
        self.reused_url_patterns.push(pattern.into());
        self
    }

    /// 参数 policy 为目标 Page 策略；返回安装结果或缓存初始化错误。
    /// 先在 blocking 线程加载目录，再改策略，避免初始化失败留下半套资源配置。
    pub(crate) async fn apply_to_policy(&self, policy: &PageNetworkPolicy) -> Result<()> {
        let local_dir = if let Some(path) = self.local_resource_dir.clone() {
            let assets = self.asset_store.clone().unwrap_or_else(moli_file_api::assets::current);
            Some(tokio::task::spawn_blocking(move || moli_renderer_v8::network::PageLocalResourceDirectory::open_in(&assets, path)).await??)
        } else { None };
        let cache = if let Some(path) = self.resource_cache_dir.clone() {
            let patterns = self.reused_url_patterns.clone();
            Some(tokio::task::spawn_blocking(move || moli_renderer_v8::network::PageResourceCache::open(path, &patterns)).await??)
        } else {
            anyhow::ensure!(self.reused_url_patterns.is_empty(), "reuse URLs require a resource cache directory");
            None
        };
        policy.clear_resource_fetch_overrides();
        policy.clear_local_resource_overrides();
        let allowed = (!self.allowed_url_patterns.is_empty())
            .then_some(self.allowed_url_patterns.as_slice());
        policy.set_allowed_resource_url_patterns(allowed);
        policy.set_blocked_url_patterns(&self.blocked_url_patterns);
        for resource_type in &self.blocked_resource_types {
            policy.set_resource_fetch_enabled(*resource_type, false);
        }
        for resource in &self.local_resource_overrides {
            resource.install(policy);
        }
        policy.set_resource_cache(cache);
        policy.set_local_resource_directory(local_dir);
        Ok(())
    }
}
