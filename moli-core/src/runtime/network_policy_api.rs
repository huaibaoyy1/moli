use anyhow::{Context, Result};
use moli_page_types::SubresourceResourceType;

use super::{NavigationEngine, PageResourceOptions};

impl NavigationEngine {
    /// 将同一 Core 资源选项应用到当前 Page，保持代理等其他请求配置。
    /// 参数 options 为完整资源规则；返回安装结果；目录/缓存准备失败报错，调用方应异步等待后再导航。
    pub async fn set_page_resource_options(&mut self, options: &PageResourceOptions) -> Result<()> {
        options.apply_to_policy(self.page_network_policy()).await
    }

    /// 应用一次 Page 启动时的代理和资源选项。
    ///
    /// # 参数
    ///
    /// * `proxy` - 当前 Page 的 HTTP/HTTPS/SOCKS 代理；`None` 继承 FetchConfig。
    /// * `options` - 独立的 allow、block 和 local 资源规则。
    ///
    /// # 返回
    ///
    /// 初始化并安装资源策略成功时返回 Ok(())。
    ///
    /// # 错误
    ///
    /// 缓存目录初始化失败时返回错误；文件资源应先通过
    /// [`PageResourceOverride::from_file`](super::PageResourceOverride::from_file)
    /// 构造。
    pub async fn set_page_start_options(
        &mut self,
        proxy: Option<String>,
        options: &PageResourceOptions,
    ) -> Result<()> {
        self.set_page_resource_options(options).await?;
        self.page_network_policy().set_http_proxy_override(proxy);
        Ok(())
    }

    /// 设置当前 Page 是否允许请求指定资源类型。
    ///
    /// # 参数
    ///
    /// * `resource_type` - 资源类型，例如脚本或样式表。
    /// * `enabled` - 为 `false` 时在发送到 wreq 前直接阻止请求。
    ///
    /// # 返回
    ///
    /// 无返回值。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn set_resource_fetch_enabled(
        &mut self,
        resource_type: SubresourceResourceType,
        enabled: bool,
    ) {
        self.page_network_policy()
            .set_resource_fetch_enabled(resource_type, enabled);
    }

    /// 查询当前 Page 是否允许请求指定资源类型。
    ///
    /// # 参数
    ///
    /// * `resource_type` - 要查询的资源类型。
    ///
    /// # 返回
    ///
    /// 资源类型未被屏蔽时返回 `true`。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn resource_fetch_enabled(&self, resource_type: SubresourceResourceType) -> bool {
        self.page_network_policy()
            .resource_fetch_enabled(resource_type)
    }

    /// 将 URL 模式映射到固定的本地响应内容。
    ///
    /// # 参数
    ///
    /// * `pattern` - URL 匹配模式。
    /// * `content_type` - 返回响应的 MIME 类型。
    /// * `body` - 返回的响应字节。
    ///
    /// # 返回
    ///
    /// 无返回值。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn set_local_resource_override(
        &mut self,
        pattern: impl Into<Box<str>>,
        content_type: impl Into<Box<str>>,
        body: Vec<u8>,
    ) {
        self.page_network_policy()
            .set_local_resource_override(moli_renderer_v8::network::LocalResourceOverride::new(
                pattern,
                content_type,
                body,
            ));
    }

    /// 将 URL 模式映射到本地文件；文件只在注册时读取一次。
    ///
    /// # 参数
    ///
    /// * `pattern` - URL 匹配模式。
    /// * `path` - 本地资源文件路径。
    ///
    /// # 返回
    ///
    /// 读取并注册成功时返回 `Ok(())`。
    ///
    /// # 错误
    ///
    /// 文件不存在、无权限或读取失败时返回错误。
    pub fn set_local_resource_override_from_file(
        &mut self,
        pattern: impl Into<Box<str>>,
        path: impl AsRef<std::path::Path>,
    ) -> Result<()> {
        let path = path.as_ref();
        let body = std::fs::read(path)
            .with_context(|| format!("failed to read local resource `{}`", path.display()))?;
        let content_type =
            moli_web_mime::resource_mime_essence_for_path(&path.to_string_lossy())
                .unwrap_or("application/octet-stream");
        self.set_local_resource_override(pattern, content_type, body);
        Ok(())
    }

    /// 清除当前 Page 的全部本地资源覆盖规则。
    ///
    /// # 参数
    ///
    /// 无。
    ///
    /// # 返回
    ///
    /// 无返回值。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn clear_local_resource_overrides(&mut self) {
        self.page_network_policy().clear_local_resource_overrides();
    }
}
