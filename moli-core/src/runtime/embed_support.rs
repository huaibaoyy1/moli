use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, ensure};
use moli_browser_profile::{BrowserIdentityProfile, HuaibaoFingerprintProfile, PageEnvironmentOptions, UserAgentOverride};
use moli_page_types::OptionalResourceFetchMask;
use serde_json::{Value, json};
use moli_cookie_jar::StoredCookieSameSite;

use super::{Browser, BrowserConfig, PageResourceOptions, PageVmInitStage};
pub use moli_renderer_v8::network::interception::NetworkController as EmbeddedNetworkController;
pub use moli_renderer_v8::FileChecksumController as EmbeddedFileChecksumController;
use crate::page::Page;
use crate::renderer::{RendererOwnerCommand, materialize_page_created_reply};

/// 嵌入宿主的独立 Page/context；仅在创建它的线程访问，先释放 Page 再释放 Browser，不向语言绑定暴露 renderer 对象。
pub struct EmbeddedPage {
    page: Page,
    browser: Browser,
    next_init_script: u64,
    paused: bool,
    pending_cookies: Vec<(String, String)>,
    file_checksum: EmbeddedFileChecksumController,
}

impl EmbeddedPage {
    /// 无参数；返回纯Rust共享请求控制器，不暴露Page/V8状态；可由宿主独立通道跨线程使用，关闭Page前须close。
    pub fn network_controller(&self) -> EmbeddedNetworkController { EmbeddedNetworkController(self.browser.page_network_policy.request_broker()) }
    /// 返回不借用Page的原生通知控制器；无参数，返回共享能力，无错误，宿主须在销毁Page前关闭。
    pub fn file_checksum_controller(&self) -> EmbeddedFileChecksumController { self.file_checksum.clone() }

    /// 将句柄指向已就绪的空白会话并等待旧资源释放。旧会话关闭失败时错误向外传递，调用方须关闭新会话和失效句柄。
    pub async fn replace_session(&mut self, replacement: Self) -> Result<()> {
        std::mem::replace(self, replacement).close().await
    }

    /// 参数为Page代理、资源、可选profile、独立环境及已校验基础视口；返回about:blank页面，校验/创建失败报错；须在Tokio LocalSet内调用，profile不决定UA或堆上限。
    pub async fn new(proxy: Option<String>, resources: PageResourceOptions, fingerprint: Option<Arc<HuaibaoFingerprintProfile>>, environment: PageEnvironmentOptions, viewport: Option<moli_page_types::ViewportSurface>) -> Result<Self> {
        let country_environment = environment.resolved_page_environment()?.map(Arc::new);
        if let Some(zone) = country_environment.as_ref().and_then(|settings| settings.time_zone()) {
            ensure!(moli_time::page_timezone::is_valid_time_zone_identifier(zone), "invalid Page timeZone: {zone}");
        }
        let mut config = BrowserConfig::default().with_layout_policy(moli_page_types::LayoutPolicy::OnDemand);
        config.fetch_mut().set_http_proxy(proxy.clone());
        config.set_optional_resource_fetch_mask(OptionalResourceFetchMask::ALL);
        let preferences = UserAgentOverride { user_agent: String::new(), accept_language: fingerprint.as_ref().and_then(|profile| profile.navigator_accept_language()), platform: fingerprint.as_ref().and_then(|profile| profile.navigator_platform()), user_agent_metadata: None };
        preferences.validate().map_err(anyhow::Error::msg)?;
        let base = BrowserIdentityProfile::from_devtools_override(&BrowserIdentityProfile::default(), preferences.user_agent, preferences.accept_language, preferences.platform, None);
        config.fetch_mut().set_browser_identity(environment.identity(&base)?.with_do_not_track(fingerprint.as_ref().is_some_and(|profile| profile.navigator_do_not_track())));
        let browser = Browser::new(config)?;
        browser.page_network_policy.set_http_proxy_override(proxy);
        resources.apply_to_policy(&browser.page_network_policy).await?;
        let url = url::Url::parse("about:blank")?;
        let loader = browser.resource_request_client();
        let owner = browser.js_runtime.renderer_owner_handle();
        let file_checksum = EmbeddedFileChecksumController::default();
        let mut request = owner.build_create_html_page_request(
            url.clone(), None, false, 0, 200, Vec::new(), &loader,
            moli_renderer_v8::RendererWebStorageHandles::new(browser.partition.web_storage_store(), browser.partition.session_storage_store()),
            url, String::new(), Vec::new(),
            #[cfg(any(test, feature = "devtools-protocol"))]
            Vec::new(),
            #[cfg(any(test, feature = "devtools-protocol"))]
            Vec::new(),
            Default::default(), false, loader.page_network_policy().blocked_url_patterns(), false, None, PageVmInitStage::DomContentLoaded,
        );
        if let Some(profile) = fingerprint.as_ref() {
            if let Some(points) = profile.section("navigator").and_then(|nav| nav.get("maxTouchPoints")).and_then(Value::as_u64).filter(|points| *points <= 16) { request.document_settings.navigator_overrides.max_touch_points = points as u32; }
            if let Some(cores) = profile.section("navigator").and_then(|nav| nav.get("hardwareConcurrency")).and_then(Value::as_u64).and_then(|cores| u32::try_from(cores).ok()).and_then(std::num::NonZeroU32::new) { request.document_settings.navigator_overrides.queries.hardware_concurrency = Some(cores); }
        }
        request.document_settings.huaibao_fingerprint_profile = fingerprint;
        request.document_settings.memory_heap_size_limit = environment.memory.as_ref().map(|memory| memory.js_heap_size_limit);
        request.document_settings.worker_global_count = environment.worker_global_count;
        request.document_settings.native_file_checksum = environment.worker_backends.file_checksum == moli_browser_profile::WorkerBackend::Native;
        request.document_settings.file_checksum_observer = Some(file_checksum.observer());
        request.document_settings.auto_advance_clock = environment.auto_advance_clock;
        request.document_settings.canvas_backend = environment.canvas_backend;
        request.document_settings.audio_rendering = Some(environment.audio_rendering);
        request.document_settings.rendering = environment.rendering;
        request.document_settings.country_environment = country_environment;
        request.document_settings.viewport_surface = viewport;
        request.indexed_db_manager = Some(browser.partition.weak_indexed_db_manager());
        request.storage_bucket_store = Some(browser.partition.storage_bucket_store());
        let mut page = materialize_page_created_reply(&owner, owner.dispatch_command(RendererOwnerCommand::CreateHtmlPage(request)).await?)?;
        page.attach_browser_context_runtime(browser.js_runtime.browser_context_runtime());
        Ok(Self { page, browser, next_init_script: 0, paused: false, pending_cookies: Vec::new(), file_checksum })
    }

    /// 登记初始化源码；`script` 为源码，`target` 选择文档、Worker 或两者。成功返回空，登记或执行失败时报错并撤销本次登记，已发生的 JS 副作用不能回滚。
    ///
    /// 文档范围：当前主页面和已加载的 iframe 立即执行一次，之后的导航、iframe 在页面脚本前执行同步部分；弹窗与打开者共用原型，不重复执行。
    /// Worker 范围：之后创建的 Dedicated（含嵌套）和首次启动的 Shared Worker 在原脚本前执行，登记时只检查语法；Service Worker 不执行。
    pub async fn add_init_script(&mut self, script: &str, target: moli_page_types::InitScriptTarget) -> Result<()> {
        ensure!(!self.paused, "Page is paused");
        let id = self.next_init_script;
        self.next_init_script = id.checked_add(1).ok_or_else(|| anyhow::anyhow!("init script handle space exhausted"))?;
        let key = format!("embed-init:{id}");
        let script = moli_page_types::DocumentStartScript {
            registry_key: Some(key.clone()), host_target: Some(target), source: script.to_owned(), world_name: None,
            #[cfg(feature = "devtools-protocol")]
            devtools_session: None,
            #[cfg(feature = "devtools-protocol")]
            has_bidi_channel_argument: false,
            #[cfg(feature = "devtools-protocol")]
            bidi_channel_handoffs: Vec::new(),
            ..Default::default()
        };
        if let Err(error) = self.page.add_document_start_script_runtime_activity_async(None, &script, true).await {
            self.page.remove_document_start_script_by_registry_key_async(&key).await?;
            return Err(error);
        }
        Ok(())
    }

    /// 参数 url 为 HTTP/HTTPS/about:blank URL；返回最终地址；导航/页面完成超时或脚本异常报错。通过现有原生导航 continuation 保留 Page/storage/settings，不创建替代 Browser。
    pub async fn goto(&mut self, raw_url: &str) -> Result<String> {
        self.goto_with_approval(raw_url, None).await
    }

    /// 以宿主（浏览器）身份导航一次，等同地址栏输入：不发 `Referer`，`Sec-Fetch-Site: none`、
    /// `Sec-Fetch-User: ?1`，新文档 `document.referrer` 为空；目标与当前文档 URL 相同时替换当前历史条目。
    ///
    /// 参数 `raw_url` 只接受 HTTP/HTTPS 或 `about:blank`；`approval` 为正文批准代号，在解析前只使用一次。
    /// `load_timeout` 为等待 `readyState === 'complete'` 的上限。
    /// 返回最终地址。暂停中、URL 非法、批准用于非 HTTP(S)、导航失败或 `load_timeout` 内未 complete 时返回错误；
    /// 拒绝批准时保持旧文档。
    pub async fn goto_with_approval_timeout(&mut self, raw_url: &str, approval: Option<u64>, load_timeout: Duration) -> Result<String> {
        ensure!(!self.paused, "Page is paused");
        let url = url::Url::parse(raw_url)?;
        ensure!(matches!(url.scheme(), "http" | "https") || url.as_str() == "about:blank", "unsupported navigation URL scheme");
        if matches!(url.scheme(), "http" | "https") && !self.pending_cookies.is_empty() {
            self.store_cookie_pairs(&url, &self.pending_cookies)?;
            self.pending_cookies.clear();
        }
        ensure!(approval.is_none() || matches!(url.scheme(), "http" | "https"), "main-document approval requires an HTTP(S) URL");
        let command = moli_renderer_v8::RendererPageCommand::HostNavigate { url, approval };
        let completion = self.page.start_page_command(command)?.wait().await?;
        ensure!(matches!(self.page.finish_page_command(completion), moli_renderer_v8::RendererPageReply::Unit), "unexpected host navigation result");
        self.browser.wait_for_script_truthy(&mut self.page, "document.readyState === 'complete'", load_timeout).await?;
        ensure!(self.page.status() != 0, "navigation has no committed response: {}", self.page.script_execution().lifecycle_errors().join("; "));
        Ok(self.page.final_url().as_str().to_owned())
    }

    /// 同 [`Self::goto_with_approval_timeout`]，加载等待上限固定 30 秒。
    pub async fn goto_with_approval(&mut self, raw_url: &str, approval: Option<u64>) -> Result<String> { self.goto_with_approval_timeout(raw_url, approval, Duration::from_secs(30)).await }

    /// 同 [`Self::evaluate_with_timeout`]，Promise 等待上限为 renderer 默认 30 秒。
    pub async fn evaluate(&mut self, script: &str) -> Result<Value> { self.evaluate_with_timeout(script, Duration::from_secs(30)).await }

    /// 参数 script 为原始 JavaScript，`await_timeout` 为等待最终 Promise 的上限；返回原生按值 remote 结果。
    /// 脚本/序列化错误由宿主解码；Promise 超时只拒绝本次调用、Page 仍可用；不能中止无限同步 JS，由调用方的硬截止处理。
    pub async fn evaluate_with_timeout(&mut self, script: &str, await_timeout: Duration) -> Result<Value> { ensure!(!self.paused, "Page is paused"); self.page.evaluate_runtime_expression_by_value_with_options_async(script, Some(await_timeout), false).await }

    /// 执行宿主控制调用（`huaibao.clock/timers/input`），`huaibao` 绑定到安装时保存的原始方法表，页面替换全局对象不影响。
    ///
    /// # 参数
    /// - `expression`：宿主生成的 `huaibao.<组>.<方法>(<JSON 参数>)`，组名、方法名须已由调用方校验为纯标识符；
    /// - `await_timeout`：等待返回 Promise 的上限，超时只拒绝本次调用。
    ///
    /// # 返回 / 错误
    /// 返回与 [`Self::evaluate`] 相同的结果封套；暂停中或 Page 失效返回错误；当前 Realm 无 `huaibao` 时以 exception 封套返回。
    pub async fn huaibao_control(&mut self, expression: &str, await_timeout: Duration) -> Result<Value> { ensure!(!self.paused, "Page is paused"); self.page.evaluate_runtime_expression_by_value_with_options_async(expression, Some(await_timeout), true).await }

    /// 在当前主 Window 运行宿主 WebIDL 配置。参数为同步函数体，完成返回空，暂停或脚本错误返回失败。
    pub async fn configure_webidl(&mut self, source: String) -> Result<()> {
        ensure!(!self.paused, "Page is paused");
        let command = moli_renderer_v8::RendererPageCommand::HostWebIdl { source };
        let completion = self.page.start_page_command(command)?.wait().await?;
        ensure!(matches!(self.page.finish_page_command(completion), moli_renderer_v8::RendererPageReply::Unit), "invalid WebIDL host reply");
        Ok(())
    }

    /// 读取本 Page 隔离的全部 Cookie。可选域名按规范化后的存储域精确匹配，非法域名返回错误。
    pub fn cookies(&self, domain: Option<&str>) -> Result<Value> {
        let domain = domain.map(|domain| url::Host::parse(domain.trim_start_matches('.')).map(|host| host.to_string())).transpose()?;
        let rows: Vec<_> = self.browser.cookies()?.into_iter().filter(|cookie| domain.as_deref().is_none_or(|domain| cookie.domain.trim_start_matches('.').eq_ignore_ascii_case(domain))).map(|cookie| {
            let same_site = match cookie.same_site { StoredCookieSameSite::Unspecified => None, StoredCookieSameSite::None => Some("None"), StoredCookieSameSite::Lax => Some("Lax"), StoredCookieSameSite::Strict => Some("Strict") };
            json!({"name":cookie.name,"value":cookie.value,"domain":cookie.domain,"path":cookie.path,"expires":cookie.expires.map(|date| date.unix_timestamp()),"httpOnly":cookie.http_only,"secure":cookie.secure,"sameSite":same_site})
        }).collect();
        Ok(Value::Array(rows))
    }

    /// 按 Cookie 请求头语法批量写入。空白页暂存到首个 HTTP(S) 导航，格式错误不修改旧 Cookie。
    pub fn set_cookies(&mut self, input: &str) -> Result<usize> {
        ensure!(!input.contains(['\r', '\n', '\0']), "invalid Cookie string");
        let pairs = input.split(';').map(|part| {
            let (name, value) = part.trim().split_once('=').ok_or_else(|| anyhow::anyhow!("Cookie entry must contain name=value"))?;
            let name = name.trim();
            let value = value.trim();
            ensure!(!name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)), "invalid Cookie name");
            let octets = value.strip_prefix('"').and_then(|value| value.strip_suffix('"')).unwrap_or(value);
            ensure!(octets.bytes().all(|byte| matches!(byte, 0x21 | 0x23..=0x2b | 0x2d..=0x3a | 0x3c..=0x5b | 0x5d..=0x7e)), "invalid Cookie value");
            Ok((name.to_owned(), value.to_owned()))
        }).collect::<Result<Vec<_>>>()?;
        let count = pairs.len();
        let url = self.page.final_url();
        if matches!(url.scheme(), "http" | "https") {
            self.store_cookie_pairs(url, &pairs)?;
        } else {
            self.pending_cookies.extend(pairs);
        }
        Ok(count)
    }

    /// 同锁预演全部写入，以原生 document Cookie 策略提交，失败时保留完整旧 jar。
    fn store_cookie_pairs(&self, url: &url::Url, pairs: &[(String, String)]) -> Result<()> {
        let store = self.browser.partition.cookie_store();
        let mut live = store.lock();
        let mut staged = live.clone();
        let context = moli_cookie_jar::BrowserCookieFacadeContext::default();
        for (name, value) in pairs {
            let report = staged.set_document_cookie_with_context_report(url, &format!("{name}={value}; Path=/"), &context);
            ensure!(report.is_accepted(), "Cookie rejected for target host: {:?}", report.status);
        }
        *live = staged;
        Ok(())
    }

    /// 直接从原生 DOM 序列化主文档。暂停期间可读，节点查找失败或 owner 关闭时返回错误。
    pub async fn dom(&mut self) -> Result<String> {
        let completion = self.page.start_outer_html_for_document(false)?.wait().await?;
        self.page.finish_outer_html_for_document(completion)
    }

    /// 在 renderer owner 边界暂停或恢复 Page；完成返回暂停状态，活动时钟事务或关闭拒绝。
    pub async fn set_paused(&mut self, paused: bool) -> Result<bool> {
        if self.paused == paused { return Ok(paused); }
        let completion = self.page.start_page_command(moli_renderer_v8::RendererPageCommand::SetHostPaused { paused })?.wait().await?;
        let reply = self.page.finish_page_command(completion);
        ensure!(matches!(reply, moli_renderer_v8::RendererPageReply::Unit), "invalid Page pause reply");
        self.paused = paused;
        Ok(paused)
    }

    /// 无参数；等待原生 Page 关闭后释放 Browser/context；返回关闭结果，owner 通道错误向外传递，不允许跨线程调用。
    pub async fn close(self) -> Result<()> { self.file_checksum.close(); self.network_controller().close(); self.page.close_async().await }
}
