use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use anyhow::{Result, anyhow};
use moli_fetch::{Request, RequestCacheMode, url_pattern_matches};
use parking_lot::Mutex;

use crate::{protocol_types::OptionalResourceFetchMask, types::SubresourceResourceType};

const BLOCKED_BY_CLIENT_ERROR_TEXT: &str = "net::ERR_BLOCKED_BY_CLIENT";
static NEXT_MEMORY_CACHE_PARTITION_ID: AtomicU64 = AtomicU64::new(0);

fn next_memory_cache_partition_id() -> u64 {
    NEXT_MEMORY_CACHE_PARTITION_ID
        .fetch_add(1, Ordering::Relaxed)
        .checked_add(1)
        .expect("Page memory-cache partition id exhausted")
}

type SharedHeaderList = Arc<[(Box<str>, Box<[u8]>)]>;
type SharedPatternList = Arc<[Box<str>]>;

/// 参数 blocked 为已屏蔽类型、resource_type 为待查类型；返回是否放行，无 I/O 或错误。
fn resource_type_enabled(blocked: &[SubresourceResourceType], resource_type: SubresourceResourceType) -> bool {
    !blocked.contains(&resource_type) && !(matches!(resource_type, SubresourceResourceType::Audio | SubresourceResourceType::Video) && blocked.contains(&SubresourceResourceType::Media))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalResourceOverride {
    pub pattern: Box<str>,
    pub content_type: Box<str>,
    pub body: Arc<[u8]>,
}

impl LocalResourceOverride {
    /// 创建一条将 URL 模式映射到固定本地响应内容的规则。
    ///
    /// # 参数
    ///
    /// * `pattern` - 按 Moli URL 模式语法匹配的完整请求 URL。
    /// * `content_type` - 本地响应的 MIME 类型。
    /// * `body` - 已读取到内存的响应字节。
    ///
    /// # 返回
    ///
    /// 返回可安装到 Page 网络策略中的规则。
    ///
    /// # 错误
    ///
    /// 本函数不执行验证或 I/O，不返回错误。
    pub fn new(
        pattern: impl Into<Box<str>>,
        content_type: impl Into<Box<str>>,
        body: Vec<u8>,
    ) -> Self {
        Self {
            pattern: pattern.into(),
            content_type: content_type.into(),
            body: Arc::from(body),
        }
    }
}

#[derive(Debug, Clone)]
struct PageNetworkPolicyState {
    revision: u64,
    memory_cache_partition_id: u64,
    extra_http_headers: SharedHeaderList,
    browser_identity: Option<Arc<moli_browser_profile::BrowserIdentityProfile>>,
    blocked_url_patterns: SharedPatternList,
    optional_resource_fetch_mask: OptionalResourceFetchMask,
    subframe_loading_enabled: bool,
    author_styles_disabled: bool,
    bypass_service_worker: bool,
    cache_disabled: bool,
    blocked_resource_types: Arc<[SubresourceResourceType]>,
    allowed_resource_url_patterns: Option<SharedPatternList>,
    http_proxy_override: Option<Box<str>>,
    local_resource_overrides: Arc<[LocalResourceOverride]>,
    local_resource_directory: Option<super::PageLocalResourceDirectory>,
    resource_cache: Option<crate::network::PageResourceCache>,
    interception: moli_fetch::interception::RequestBroker,
}

impl PageNetworkPolicyState {
    fn advance_revision(&mut self) {
        self.revision = self
            .revision
            .checked_add(1)
            .expect("Page network policy revision exhausted");
    }
}

impl Default for PageNetworkPolicyState {
    fn default() -> Self {
        Self {
            revision: 0,
            memory_cache_partition_id: next_memory_cache_partition_id(),
            extra_http_headers: Arc::from([]),
            browser_identity: None,
            blocked_url_patterns: Arc::from([]),
            optional_resource_fetch_mask: OptionalResourceFetchMask::NONE,
            subframe_loading_enabled: true,
            author_styles_disabled: false,
            bypass_service_worker: false,
            cache_disabled: false,
            blocked_resource_types: Arc::from([]),
            allowed_resource_url_patterns: None,
            http_proxy_override: None,
            local_resource_overrides: Arc::from([]),
            local_resource_directory: None,
            resource_cache: None,
            interception: Default::default(),
        }
    }
}

#[derive(Debug, Default)]
struct PageNetworkConditionsState {
    revision: u64,
    offline: bool,
}

impl PageNetworkConditionsState {
    fn advance_revision(&mut self) {
        self.revision = self
            .revision
            .checked_add(1)
            .expect("Page network conditions revision exhausted");
    }
}

/// Mutable network policy owned by one Page/target.
///
/// Clones intentionally share state. A committed Document and its child
/// Documents observe the same target policy, while a new target must call
/// [`Self::isolated_copy`] before it begins issuing requests.
///
/// Request configuration and network emulation conditions have different
/// capture boundaries. Headers, blocked URLs and loading policy are frozen
/// when a request begins. Offline emulation remains a live target condition,
/// matching Chromium's throttling-profile token: a request paused by DevTools
/// observes conditions in effect when it is actually resumed.
#[derive(Debug, Clone)]
pub struct PageNetworkPolicy {
    state: Arc<Mutex<PageNetworkPolicyState>>,
    network_conditions: Arc<Mutex<PageNetworkConditionsState>>,
}

impl Default for PageNetworkPolicy {
    fn default() -> Self {
        Self {
            state: Arc::new(Mutex::new(PageNetworkPolicyState::default())),
            network_conditions: Arc::new(Mutex::new(PageNetworkConditionsState::default())),
        }
    }
}

impl PageNetworkPolicy {
    /// 无参数；返回同Page跨Document/专用Worker的纯Rust请求控制器；不执行IO，Page隔离副本使用新控制器。
    pub fn request_broker(&self) -> moli_fetch::interception::RequestBroker { self.state.lock().interception.clone() }

    pub fn new(
        optional_resource_fetch_mask: OptionalResourceFetchMask,
        subframe_loading_enabled: bool,
        author_styles_disabled: bool,
    ) -> Self {
        let state = PageNetworkPolicyState {
            optional_resource_fetch_mask,
            subframe_loading_enabled,
            author_styles_disabled,
            ..PageNetworkPolicyState::default()
        };
        Self {
            state: Arc::new(Mutex::new(state)),
            network_conditions: Arc::new(Mutex::new(PageNetworkConditionsState::default())),
        }
    }

    /// Returns a policy with the same current values and independent mutable
    /// state. This is the target-creation boundary; ordinary `clone()` keeps
    /// sharing the original target policy.
    pub fn isolated_copy(&self) -> Self {
        let copy = Self::from_snapshot(self.snapshot());
        copy.state.lock().interception = Default::default();
        copy
    }

    /// Returns a Document-owned mutable view within the same Page target.
    ///
    /// Renderer Documents need independent request-policy state, but resource
    /// reuse across top-level navigation remains owned by the stable Page.
    pub fn isolated_same_page_copy(&self) -> Self {
        Self::from_snapshot_with_memory_cache_partition(
            self.snapshot(),
            self.memory_cache_partition_id(),
        )
    }

    pub fn shares_memory_cache_partition_with(&self, other: &Self) -> bool {
        self.memory_cache_partition_id() == other.memory_cache_partition_id()
    }

    pub fn from_snapshot(snapshot: PageNetworkPolicySnapshot) -> Self {
        Self::from_snapshot_with_memory_cache_partition(snapshot, next_memory_cache_partition_id())
    }

    fn from_snapshot_with_memory_cache_partition(
        snapshot: PageNetworkPolicySnapshot,
        memory_cache_partition_id: u64,
    ) -> Self {
        Self {
            state: Arc::new(Mutex::new(PageNetworkPolicyState {
                revision: snapshot.configuration_revision,
                memory_cache_partition_id,
                extra_http_headers: snapshot.extra_http_headers,
                browser_identity: snapshot.browser_identity,
                blocked_url_patterns: snapshot.blocked_url_patterns,
                optional_resource_fetch_mask: snapshot.optional_resource_fetch_mask,
                subframe_loading_enabled: snapshot.subframe_loading_enabled,
                author_styles_disabled: snapshot.author_styles_disabled,
                bypass_service_worker: snapshot.bypass_service_worker,
                cache_disabled: snapshot.cache_disabled,
                blocked_resource_types: snapshot.blocked_resource_types,
                allowed_resource_url_patterns: snapshot.allowed_resource_url_patterns,
                http_proxy_override: snapshot.http_proxy_override,
                local_resource_overrides: snapshot.local_resource_overrides,
                local_resource_directory: snapshot.local_resource_directory,
                resource_cache: snapshot.resource_cache,
                interception: snapshot.interception,
            })),
            network_conditions: Arc::new(Mutex::new(PageNetworkConditionsState {
                revision: snapshot.network_conditions_revision,
                offline: snapshot.network_offline,
            })),
        }
    }

    /// Freezes request configuration while retaining the target's live
    /// network-emulation conditions.
    ///
    /// A resource lease uses this view to keep its original backend, headers
    /// and blocked-URL policy across re-entry. It deliberately continues to
    /// observe `Network.emulateNetworkConditions`, including while a DevTools
    /// request-stage interception is paused.
    pub(crate) fn frozen_request_view(&self) -> Self {
        let snapshot = self.snapshot();
        Self {
            state: Arc::new(Mutex::new(PageNetworkPolicyState {
                revision: snapshot.configuration_revision,
                memory_cache_partition_id: snapshot.memory_cache_partition_id,
                extra_http_headers: snapshot.extra_http_headers,
                browser_identity: snapshot.browser_identity,
                blocked_url_patterns: snapshot.blocked_url_patterns,
                optional_resource_fetch_mask: snapshot.optional_resource_fetch_mask,
                subframe_loading_enabled: snapshot.subframe_loading_enabled,
                author_styles_disabled: snapshot.author_styles_disabled,
                bypass_service_worker: snapshot.bypass_service_worker,
                cache_disabled: snapshot.cache_disabled,
                blocked_resource_types: snapshot.blocked_resource_types,
                allowed_resource_url_patterns: snapshot.allowed_resource_url_patterns,
                http_proxy_override: snapshot.http_proxy_override,
                local_resource_overrides: snapshot.local_resource_overrides,
                local_resource_directory: snapshot.local_resource_directory,
                resource_cache: snapshot.resource_cache,
                interception: snapshot.interception,
            })),
            network_conditions: Arc::clone(&self.network_conditions),
        }
    }

    pub(crate) fn memory_cache_partition_id(&self) -> u64 {
        self.state.lock().memory_cache_partition_id
    }

    pub fn shares_state_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.state, &other.state)
            && Arc::ptr_eq(&self.network_conditions, &other.network_conditions)
    }

    /// Captures the current request configuration and network conditions.
    ///
    /// A normal request preparation retains this complete snapshot. A
    /// long-lived resource lease instead uses [`Self::frozen_request_view`] so
    /// that DevTools network conditions remain live while request
    /// configuration cannot drift across JavaScript/CDP re-entry.
    pub fn snapshot(&self) -> PageNetworkPolicySnapshot {
        let state = self.state.lock();
        let network_conditions = self.network_conditions.lock();
        PageNetworkPolicySnapshot {
            memory_cache_partition_id: state.memory_cache_partition_id,
            configuration_revision: state.revision,
            network_conditions_revision: network_conditions.revision,
            extra_http_headers: state.extra_http_headers.clone(),
            browser_identity: state.browser_identity.clone(),
            network_offline: network_conditions.offline,
            blocked_url_patterns: state.blocked_url_patterns.clone(),
            optional_resource_fetch_mask: state.optional_resource_fetch_mask,
            subframe_loading_enabled: state.subframe_loading_enabled,
            author_styles_disabled: state.author_styles_disabled,
            bypass_service_worker: state.bypass_service_worker,
            cache_disabled: state.cache_disabled,
            blocked_resource_types: state.blocked_resource_types.clone(),
            allowed_resource_url_patterns: state.allowed_resource_url_patterns.clone(),
            http_proxy_override: state.http_proxy_override.clone(),
            local_resource_overrides: state.local_resource_overrides.clone(),
            local_resource_directory: state.local_resource_directory.clone(),
            resource_cache: state.resource_cache.clone(),
            interception: state.interception.clone(),
        }
    }

    pub fn revision(&self) -> u64 {
        self.snapshot().revision()
    }

    pub fn set_extra_http_headers(&self, headers: &moli_fetch::RequestHeaders) {
        let headers = headers
            .iter()
            .map(|(name, value)| {
                (
                    name.clone().into_boxed_str(),
                    value.clone().into_boxed_slice(),
                )
            })
            .collect::<Vec<_>>();
        let headers: SharedHeaderList = Arc::from(headers);
        let mut state = self.state.lock();
        if state.extra_http_headers == headers {
            return;
        }
        state.extra_http_headers = headers;
        state.advance_revision();
    }

    pub(crate) fn set_browser_identity_override(
        &self,
        identity: Option<Arc<moli_browser_profile::BrowserIdentityProfile>>,
    ) {
        let mut state = self.state.lock();
        if state.browser_identity == identity {
            return;
        }
        state.browser_identity = identity;
        // Worker imports must not reuse renderer-cache responses prepared for
        // a different identity. The shared transport/cache budget is unchanged.
        state.memory_cache_partition_id = next_memory_cache_partition_id();
        state.advance_revision();
    }

    pub(crate) fn browser_identity_override(
        &self,
    ) -> Option<Arc<moli_browser_profile::BrowserIdentityProfile>> {
        self.state.lock().browser_identity.clone()
    }

    pub fn set_network_offline(&self, offline: bool) {
        let mut conditions = self.network_conditions.lock();
        if conditions.offline == offline {
            return;
        }
        conditions.offline = offline;
        conditions.advance_revision();
    }

    /// 返回当前 Page 的 URL 屏蔽规则，无参数或错误；仅在文档创建边界复制一次，保留 Core 配置。
    pub fn blocked_url_patterns(&self) -> Vec<String> {
        self.state.lock().blocked_url_patterns.iter().map(ToString::to_string).collect()
    }

    pub fn set_blocked_url_patterns(&self, patterns: &[String]) {
        let patterns = patterns
            .iter()
            .map(|pattern| pattern.clone().into_boxed_str())
            .collect::<Vec<_>>();
        let patterns: SharedPatternList = Arc::from(patterns);
        let mut state = self.state.lock();
        if state.blocked_url_patterns == patterns {
            return;
        }
        state.blocked_url_patterns = patterns;
        state.advance_revision();
    }

    pub fn set_optional_resource_fetch_mask(&self, mask: OptionalResourceFetchMask) {
        let mut state = self.state.lock();
        if state.optional_resource_fetch_mask == mask {
            return;
        }
        state.optional_resource_fetch_mask = mask;
        state.advance_revision();
    }

    pub fn optional_resource_fetch_mask(&self) -> OptionalResourceFetchMask {
        self.state.lock().optional_resource_fetch_mask
    }

    pub fn set_optional_resource_fetch_enabled(
        &self,
        resource_type: SubresourceResourceType,
        enabled: bool,
    ) {
        let Some(resource) = OptionalResourceFetchMask::for_resource_type(resource_type) else {
            return;
        };
        let mut state = self.state.lock();
        let before = state.optional_resource_fetch_mask;
        state.optional_resource_fetch_mask.set(resource, enabled);
        if state.optional_resource_fetch_mask != before {
            state.advance_revision();
        }
    }

    pub fn optional_resource_fetch_enabled(&self, resource_type: SubresourceResourceType) -> bool {
        self.state
            .lock()
            .optional_resource_fetch_mask
            .allows(resource_type)
    }

    pub fn set_subframe_loading_enabled(&self, enabled: bool) {
        let mut state = self.state.lock();
        if state.subframe_loading_enabled == enabled {
            return;
        }
        state.subframe_loading_enabled = enabled;
        state.advance_revision();
    }

    pub fn subframe_loading_enabled(&self) -> bool {
        self.state.lock().subframe_loading_enabled
    }

    pub fn author_styles_disabled(&self) -> bool {
        self.state.lock().author_styles_disabled
    }

    pub fn set_bypass_service_worker(&self, bypass: bool) {
        let mut state = self.state.lock();
        if state.bypass_service_worker == bypass {
            return;
        }
        state.bypass_service_worker = bypass;
        state.advance_revision();
    }

    pub fn bypass_service_worker(&self) -> bool {
        self.state.lock().bypass_service_worker
    }

    pub fn set_cache_disabled(&self, disabled: bool) {
        let mut state = self.state.lock();
        if state.cache_disabled == disabled {
            return;
        }
        state.cache_disabled = disabled;
        state.advance_revision();
    }

    /// 添加或替换一条本地资源规则；相同 pattern 的后注册规则替换旧规则。
    ///
    /// # 参数
    ///
    /// * `resource` - URL 模式与固定响应内容。
    ///
    /// # 返回
    ///
    /// 无返回值。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn set_local_resource_override(&self, resource: LocalResourceOverride) {
        let mut state = self.state.lock();
        let mut resources = state.local_resource_overrides.to_vec();
        resources.retain(|item| item.pattern != resource.pattern);
        resources.push(resource);
        state.local_resource_overrides = Arc::from(resources);
        state.advance_revision();
    }

    /// 清除该 Page 当前所有本地资源规则。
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
    pub fn clear_local_resource_overrides(&self) {
        let mut state = self.state.lock();
        if state.local_resource_overrides.is_empty() {
            return;
        }
        state.local_resource_overrides = Arc::from([]);
        state.advance_revision();
    }

    pub fn cache_disabled(&self) -> bool {
        self.state.lock().cache_disabled
    }

    /// 参数 directory 为初始化后的只读目录或 None；返回空，不执行 I/O，替换后新请求使用新快照。
    pub fn set_local_resource_directory(&self, directory: Option<super::PageLocalResourceDirectory>) {
        let mut state = self.state.lock();
        state.local_resource_directory = directory;
        state.advance_revision();
    }

    /// 参数 cache 为已初始化的目录缓存或 None；返回空且不读盘。普通 clone 共享缓存。
    pub fn set_resource_cache(&self, cache: Option<crate::network::PageResourceCache>) {
        let mut state = self.state.lock();
        state.resource_cache = cache;
        state.advance_revision();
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
    pub fn set_resource_fetch_enabled(&self, resource_type: SubresourceResourceType, enabled: bool) {
        let mut state = self.state.lock();
        let mut blocked = state.blocked_resource_types.to_vec();
        if enabled {
            blocked.retain(|item| *item != resource_type);
        } else if !blocked.contains(&resource_type) {
            blocked.push(resource_type);
        }
        let blocked: Arc<[SubresourceResourceType]> = Arc::from(blocked);
        if state.blocked_resource_types != blocked {
            state.blocked_resource_types = blocked;
            state.advance_revision();
        }
    }

    /// 清除显式资源类型屏蔽，保留 optional resource mask。
    pub fn clear_resource_fetch_overrides(&self) {
        let mut state = self.state.lock();
        if state.blocked_resource_types.is_empty() {
            return;
        }
        state.blocked_resource_types = Arc::from([]);
        state.advance_revision();
    }

    /// 查询指定资源类型是否允许请求。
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
        resource_type_enabled(&self.state.lock().blocked_resource_types, resource_type)
    }

    /// 设置当前 Page 的子资源 URL 白名单。
    ///
    /// # 参数
    ///
    /// * `patterns` - `Some` 时仅允许匹配这些模式的子资源；`None` 表示不启用白名单。
    ///
    /// # 返回
    ///
    /// 无返回值。
    ///
    /// # 错误
    ///
    /// 本函数不执行 I/O，不返回错误。
    pub fn set_allowed_resource_url_patterns(&self, patterns: Option<&[String]>) {
        let patterns = patterns.map(|patterns| {
            Arc::from(
                patterns
                    .iter()
                    .map(|pattern| pattern.clone().into_boxed_str())
                    .collect::<Vec<_>>(),
            )
        });
        let mut state = self.state.lock();
        if state.allowed_resource_url_patterns == patterns {
            return;
        }
        state.allowed_resource_url_patterns = patterns;
        state.advance_revision();
    }

    /// 设置当前 Page 请求使用的代理覆盖。
    ///
    /// # 参数
    ///
    /// * `proxy` - HTTP、HTTPS 或 SOCKS 代理；`None` 表示继承 FetchConfig。
    ///
    /// # 返回
    ///
    /// 无返回值。
    ///
    /// # 错误
    ///
    /// 代理格式错误会在实际请求进入 wreq 时返回错误。
    pub fn set_http_proxy_override(&self, proxy: Option<String>) {
        let proxy = proxy.map(Into::into);
        let mut state = self.state.lock();
        if state.http_proxy_override == proxy {
            return;
        }
        state.http_proxy_override = proxy;
        state.advance_revision();
    }
}

/// Immutable request-time view of one Page's network policy.
///
/// The `Arc`-backed lists make capture cheap while guaranteeing that a CDP
/// mutation cannot alter a request already being prepared.
#[derive(Debug, Clone)]
pub struct PageNetworkPolicySnapshot {
    memory_cache_partition_id: u64,
    configuration_revision: u64,
    network_conditions_revision: u64,
    extra_http_headers: SharedHeaderList,
    browser_identity: Option<Arc<moli_browser_profile::BrowserIdentityProfile>>,
    network_offline: bool,
    blocked_url_patterns: SharedPatternList,
    optional_resource_fetch_mask: OptionalResourceFetchMask,
    subframe_loading_enabled: bool,
    author_styles_disabled: bool,
    bypass_service_worker: bool,
    cache_disabled: bool,
    blocked_resource_types: Arc<[SubresourceResourceType]>,
    allowed_resource_url_patterns: Option<SharedPatternList>,
    http_proxy_override: Option<Box<str>>,
    local_resource_overrides: Arc<[LocalResourceOverride]>,
    local_resource_directory: Option<super::PageLocalResourceDirectory>,
    resource_cache: Option<crate::network::PageResourceCache>,
    interception: moli_fetch::interception::RequestBroker,
}

impl PageNetworkPolicySnapshot {
    pub fn revision(&self) -> u64 {
        self.configuration_revision
            .saturating_add(self.network_conditions_revision)
    }

    pub fn network_offline(&self) -> bool {
        self.network_offline
    }

    pub fn optional_resource_fetch_mask(&self) -> OptionalResourceFetchMask {
        self.optional_resource_fetch_mask
    }

    pub fn subframe_loading_enabled(&self) -> bool {
        self.subframe_loading_enabled
    }

    pub fn author_styles_disabled(&self) -> bool {
        self.author_styles_disabled
    }

    pub fn bypass_service_worker(&self) -> bool {
        self.bypass_service_worker
    }

    pub fn cache_disabled(&self) -> bool {
        self.cache_disabled
    }

    /// 查询此策略快照是否允许指定资源类型的请求。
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
        resource_type_enabled(&self.blocked_resource_types, resource_type)
    }

    /// 返回只读目录快照；无参数、I/O 或错误，clone 共享轻量文件名索引。
    pub(crate) fn local_resource_directory(&self) -> Option<super::PageLocalResourceDirectory> {
        self.local_resource_directory.clone()
    }

    pub(crate) fn local_resource_override(
        &self,
        url: &url::Url,
    ) -> Option<LocalResourceOverride> {
        self.local_resource_overrides
            .iter()
            .rev()
            .find(|resource| url_pattern_matches(&resource.pattern, url.as_str()))
            .cloned()
    }

    pub(crate) fn resource_cache(&self) -> Option<crate::network::PageResourceCache> {
        self.resource_cache.clone()
    }

    fn has_fresh_cached_resource(&self, request: &Request) -> bool {
        self.resource_cache
            .as_ref()
            .is_some_and(|cache| !self.cache_disabled && request.cache_mode().allows_memory_cache_lookup() && cache.has_fresh(request))
    }

    pub(crate) fn blocks_url(&self, url: &url::Url) -> bool {
        self.blocked_url_patterns
            .iter()
            .any(|pattern| url_pattern_matches(pattern, url.as_str()))
    }

    pub(crate) fn apply_to_request(&self, request: Request) -> Result<Request> {
        let has_cached_resource = self.has_fresh_cached_resource(&request);
        self.apply_to_request_with_cached_resource(request, has_cached_resource)
    }

    /// 参数 request 为请求、has_cached_resource 为实际命中结果；返回校验后的请求或策略错误。
    /// 目录文件缺失时传 false 重新检查屏蔽，避免索引预检意外授予网络访问权限。
    pub(super) fn apply_to_request_with_cached_resource(&self, mut request: Request, has_cached_resource: bool) -> Result<Request> {
        // Worker fetch/XHR enforce their loading policy at the API boundary,
        // but still inherit the identity captured by their resource lease.
        if let Some(identity) = &self.browser_identity {
            request = request.with_browser_identity(identity.clone());
        }

        if !request.uses_page_network_policy() {
            return Ok(request);
        }
        request = request.with_redirect_url_blocklist(self.blocked_url_patterns.clone());

        if request.http_proxy_override().is_none()
            && let Some(proxy) = &self.http_proxy_override
        {
            request = request.with_http_proxy_override(Some(proxy.to_string()));
        }

        if self.blocks_url(&request.url) {
            return Err(anyhow!(BLOCKED_BY_CLIENT_ERROR_TEXT));
        }
        let has_local_override = self.local_resource_override(&request.url).is_some();
        if self.network_offline && !has_local_override && !has_cached_resource {
            return Err(anyhow!("Network emulation offline"));
        }
        if !has_local_override && !has_cached_resource
            && self.author_styles_disabled
            && matches!(
                request.resource_type,
                moli_fetch::RequestResourceType::CssStyleSheet
                    | moli_fetch::RequestResourceType::LatePreloadCssStyleSheet
            )
        {
            return Err(anyhow!(BLOCKED_BY_CLIENT_ERROR_TEXT));
        }
        if !has_local_override && !has_cached_resource && self.blocks_request(&request) {
            return Err(anyhow!(BLOCKED_BY_CLIENT_ERROR_TEXT));
        }
        if !has_local_override && !has_cached_resource && self.blocks_allowlisted_resource(&request) {
            return Err(anyhow!(BLOCKED_BY_CLIENT_ERROR_TEXT));
        }

        if self.cache_disabled {
            request = request.with_cache_mode(RequestCacheMode::Bypass);
        }

        if !self.extra_http_headers.is_empty() {
            request.request_headers = merge_page_network_policy_headers(
                &self.extra_http_headers,
                &request.request_headers,
            );
        }
        if let Some(patterns) = &self.allowed_resource_url_patterns
            && is_subresource_request(&request)
        {
            let patterns = patterns.iter().map(ToString::to_string).collect::<Vec<_>>();
            request = request.with_redirect_url_allowlist(&patterns);
        }
        Ok(request)
    }

    fn blocks_request(&self, request: &Request) -> bool {
        let resource_type = request
            .browser_request_metadata
            .and_then(subresource_type_for_browser_request_metadata)
            .or_else(|| subresource_type_for_request_resource_type(request.resource_type));
        let Some(resource_type) = resource_type else {
            return false;
        };
        !self.resource_fetch_enabled(resource_type)
    }

    fn blocks_allowlisted_resource(&self, request: &Request) -> bool {
        let Some(patterns) = &self.allowed_resource_url_patterns else {
            return false;
        };
        is_subresource_request(request)
            && !patterns
                .iter()
                .any(|pattern| url_pattern_matches(pattern, request.url.as_str()))
    }
}

fn is_subresource_request(request: &Request) -> bool {
    request.browser_request_metadata.is_some()
        || request.resource_type != moli_fetch::RequestResourceType::Raw
        || request.request_mode != moli_fetch::RequestMode::Navigate
}

fn subresource_type_for_browser_request_metadata(
    metadata: moli_fetch::BrowserRequestMetadata,
) -> Option<SubresourceResourceType> {
    Some(match metadata {
        moli_fetch::BrowserRequestMetadata::Audio => SubresourceResourceType::Audio,
        moli_fetch::BrowserRequestMetadata::AudioWorklet => SubresourceResourceType::Audio,
        moli_fetch::BrowserRequestMetadata::Beacon => SubresourceResourceType::Ping,
        moli_fetch::BrowserRequestMetadata::EventSource => SubresourceResourceType::EventSource,
        moli_fetch::BrowserRequestMetadata::Fetch => SubresourceResourceType::Fetch,
        moli_fetch::BrowserRequestMetadata::Font => SubresourceResourceType::Font,
        moli_fetch::BrowserRequestMetadata::Image => SubresourceResourceType::Image,
        moli_fetch::BrowserRequestMetadata::JsonModule => SubresourceResourceType::Script,
        moli_fetch::BrowserRequestMetadata::Manifest => SubresourceResourceType::Manifest,
        moli_fetch::BrowserRequestMetadata::Ping => SubresourceResourceType::Ping,
        moli_fetch::BrowserRequestMetadata::Prefetch => SubresourceResourceType::Fetch,
        moli_fetch::BrowserRequestMetadata::Script
        | moli_fetch::BrowserRequestMetadata::ServiceWorker
        | moli_fetch::BrowserRequestMetadata::SharedWorker
        | moli_fetch::BrowserRequestMetadata::Worker => SubresourceResourceType::Script,
        moli_fetch::BrowserRequestMetadata::Style
        | moli_fetch::BrowserRequestMetadata::StyleModule => {
            SubresourceResourceType::Stylesheet
        }
        moli_fetch::BrowserRequestMetadata::TextTrack => SubresourceResourceType::TextTrack,
        moli_fetch::BrowserRequestMetadata::Video => SubresourceResourceType::Video,
        moli_fetch::BrowserRequestMetadata::Xhr => SubresourceResourceType::Xhr,
    })
}

fn subresource_type_for_request_resource_type(
    resource_type: moli_fetch::RequestResourceType,
) -> Option<SubresourceResourceType> {
    match resource_type {
        moli_fetch::RequestResourceType::Script
        | moli_fetch::RequestResourceType::ParserBlockingScript
        | moli_fetch::RequestResourceType::ClassicAsyncOrDeferScript
        | moli_fetch::RequestResourceType::LatePreloadScript => {
            Some(SubresourceResourceType::Script)
        }
        moli_fetch::RequestResourceType::CssStyleSheet
        | moli_fetch::RequestResourceType::LatePreloadCssStyleSheet => {
            Some(SubresourceResourceType::Stylesheet)
        }
        moli_fetch::RequestResourceType::Image => Some(SubresourceResourceType::Image),
        moli_fetch::RequestResourceType::Font => Some(SubresourceResourceType::Font),
        moli_fetch::RequestResourceType::Media => Some(SubresourceResourceType::Media),
        moli_fetch::RequestResourceType::TextTrack => Some(SubresourceResourceType::TextTrack),
        moli_fetch::RequestResourceType::Manifest => Some(SubresourceResourceType::Manifest),
        moli_fetch::RequestResourceType::Ping => Some(SubresourceResourceType::Ping),
        moli_fetch::RequestResourceType::CspReport => Some(SubresourceResourceType::CspReport),
        moli_fetch::RequestResourceType::Dictionary => Some(SubresourceResourceType::Dictionary),
        moli_fetch::RequestResourceType::Beacon
        | moli_fetch::RequestResourceType::LinkPrefetch
        | moli_fetch::RequestResourceType::Raw
        | moli_fetch::RequestResourceType::SpeculationRules
        | moli_fetch::RequestResourceType::SvgDocument => None,
    }
}

fn merge_page_network_policy_headers(
    context_headers: &[(Box<str>, Box<[u8]>)],
    request_headers: &moli_fetch::RequestHeaders,
) -> moli_fetch::RequestHeaders {
    let mut headers = moli_fetch::RequestHeaders::from_bytes(
        context_headers
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_vec()))
            .collect(),
    );
    headers.overlay(request_headers.clone());
    headers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolated_policy_copy_preserves_values_without_sharing_mutations() {
        let policy = PageNetworkPolicy::new(OptionalResourceFetchMask::IMAGE, false, true);
        policy.set_extra_http_headers(&vec![("x-owner".to_owned(), "first".to_owned())].into());
        let isolated = policy.isolated_copy();

        assert!(!policy.shares_state_with(&isolated));
        assert_eq!(
            isolated.optional_resource_fetch_mask(),
            OptionalResourceFetchMask::IMAGE
        );
        assert!(!isolated.subframe_loading_enabled());
        assert!(isolated.author_styles_disabled());

        isolated.set_network_offline(true);
        isolated.set_extra_http_headers(&vec![("x-owner".to_owned(), "second".to_owned())].into());

        assert!(!policy.snapshot().network_offline());
        let original = policy
            .snapshot()
            .apply_to_request(
                Request::get("https://example.test/unwrap")
                    .unwrap()
                    .with_page_network_policy(),
            )
            .unwrap();
        assert_eq!(
            original.request_headers.to_byte_strings(),
            vec![("x-owner".to_owned(), "first".to_owned())]
        );
    }

    #[test]
    fn author_style_policy_blocks_only_stylesheet_requests() {
        let policy = PageNetworkPolicy::new(OptionalResourceFetchMask::NONE, true, true);

        for resource_type in [
            moli_fetch::RequestResourceType::CssStyleSheet,
            moli_fetch::RequestResourceType::LatePreloadCssStyleSheet,
        ] {
            let error = policy
                .snapshot()
                .apply_to_request(
                    Request::get("https://example.test/page.css")
                        .unwrap()
                        .with_resource_type(resource_type)
                        .with_page_network_policy(),
                )
                .expect_err("disabled author styles must block CSS requests");
            assert_eq!(error.to_string(), BLOCKED_BY_CLIENT_ERROR_TEXT);
        }

        let script = policy
            .snapshot()
            .apply_to_request(
                Request::get("https://example.test/page.js")
                    .unwrap()
                    .with_resource_type(moli_fetch::RequestResourceType::Script)
                    .with_page_network_policy(),
            )
            .expect("disabling styles must not block scripts");
        assert_eq!(
            script.resource_type,
            moli_fetch::RequestResourceType::Script
        );
    }

    #[test]
    fn resource_type_policy_blocks_scripts_and_stylesheets_before_transport() {
        let policy = PageNetworkPolicy::default();
        policy.set_resource_fetch_enabled(SubresourceResourceType::Script, false);
        policy.set_resource_fetch_enabled(SubresourceResourceType::Stylesheet, false);

        for (resource_type, url) in [
            (moli_fetch::RequestResourceType::Script, "https://example.test/app.js"),
            (
                moli_fetch::RequestResourceType::CssStyleSheet,
                "https://example.test/app.css",
            ),
        ] {
            let error = policy
                .snapshot()
                .apply_to_request(
                    Request::get(url)
                        .unwrap()
                        .with_resource_type(resource_type)
                        .with_page_network_policy(),
                )
                .expect_err("disabled resource type must not reach transport");
            assert_eq!(error.to_string(), BLOCKED_BY_CLIENT_ERROR_TEXT);
        }

        assert!(!policy.resource_fetch_enabled(SubresourceResourceType::Script));
        assert!(!policy.resource_fetch_enabled(SubresourceResourceType::Stylesheet));
        assert!(policy.resource_fetch_enabled(SubresourceResourceType::Image));
    }

    #[test]
    fn resource_allowlist_only_limits_subresources_and_keeps_block_rules_independent() {
        let policy = PageNetworkPolicy::default();
        let allowed_url = "https://example.test/app/main.js";
        let blocked_url = "https://example.test/app/blocked.js";
        policy.set_allowed_resource_url_patterns(Some(&[
            allowed_url.to_owned(),
            blocked_url.to_owned(),
        ]));
        policy.set_blocked_url_patterns(&[blocked_url.to_owned()]);

        let allowed = policy
            .snapshot()
            .apply_to_request(
                Request::get(allowed_url)
                    .unwrap()
                    .with_resource_type(moli_fetch::RequestResourceType::Script)
                    .with_page_network_policy(),
            )
            .expect("an allowlisted script must pass");
        assert_eq!(allowed.resource_type, moli_fetch::RequestResourceType::Script);

        let explicitly_blocked = policy
            .snapshot()
            .apply_to_request(
                Request::get(blocked_url)
                    .unwrap()
                    .with_resource_type(moli_fetch::RequestResourceType::Script)
                    .with_page_network_policy(),
            )
            .expect_err("an explicit block must remain independent of the allowlist");
        assert_eq!(
            explicitly_blocked.to_string(),
            BLOCKED_BY_CLIENT_ERROR_TEXT
        );

        let error = policy
            .snapshot()
            .apply_to_request(
                Request::get("https://example.test/app/other.js")
                    .unwrap()
                    .with_resource_type(moli_fetch::RequestResourceType::Script)
                    .with_page_network_policy(),
            )
            .expect_err("a non-allowlisted subresource must be blocked");
        assert_eq!(error.to_string(), BLOCKED_BY_CLIENT_ERROR_TEXT);

        let navigation = policy
            .snapshot()
            .apply_to_request(
                Request::get("https://example.test/")
                    .unwrap()
                    .with_page_network_policy(),
            )
            .expect("the main navigation must not be filtered by the subresource allowlist");
        assert_eq!(
            navigation.resource_type,
            moli_fetch::RequestResourceType::Raw
        );

        policy.set_blocked_url_patterns(&[allowed_url.to_owned()]);
        let error = policy
            .snapshot()
            .apply_to_request(
                Request::get(allowed_url)
                    .unwrap()
                    .with_resource_type(moli_fetch::RequestResourceType::Script)
                    .with_page_network_policy(),
            )
            .expect_err("an explicit URL block must reject an allowlisted URL");
        assert_eq!(error.to_string(), BLOCKED_BY_CLIENT_ERROR_TEXT);
    }

    #[test]
    fn local_override_satisfies_allowlist_without_network_request() {
        let policy = PageNetworkPolicy::default();
        let url = "https://example.test/app/local.js";
        policy.set_allowed_resource_url_patterns(Some(&[
            "https://example.test/app/main.js".to_owned(),
        ]));
        policy.set_local_resource_override(LocalResourceOverride::new(
            url,
            "text/javascript",
            b"local".to_vec(),
        ));

        let request = policy
            .snapshot()
            .apply_to_request(
                Request::get(url)
                    .unwrap()
                    .with_resource_type(moli_fetch::RequestResourceType::Script)
                    .with_page_network_policy(),
            )
            .expect("local reuse is independent of the network allowlist");
        assert_eq!(request.resource_type, moli_fetch::RequestResourceType::Script);
    }

    #[test]
    fn explicit_block_wins_over_local_override() {
        let policy = PageNetworkPolicy::default();
        let url = url::Url::parse("https://example.test/app.js").unwrap();
        policy.set_blocked_url_patterns(&[url.to_string()]);
        policy.set_resource_fetch_enabled(SubresourceResourceType::Script, false);
        policy.set_local_resource_override(LocalResourceOverride::new(
            url.to_string(),
            "text/javascript",
            b"local".to_vec(),
        ));

        let error = policy
            .snapshot()
            .apply_to_request(
                Request::get(url.as_str())
                    .unwrap()
                    .with_resource_type(moli_fetch::RequestResourceType::Script)
                    .with_page_network_policy(),
            )
            .expect_err("an explicit block must remain authoritative");
        assert_eq!(error.to_string(), BLOCKED_BY_CLIENT_ERROR_TEXT);
    }

    #[test]
    fn local_override_bypasses_only_the_allowlist() {
        let policy = PageNetworkPolicy::default();
        let url = url::Url::parse("https://example.test/app.js").unwrap();
        policy.set_allowed_resource_url_patterns(Some(&[
            "https://example.test/other.js".to_owned(),
        ]));
        policy.set_local_resource_override(LocalResourceOverride::new(
            url.to_string(),
            "text/javascript",
            b"local".to_vec(),
        ));

        let request = policy
            .snapshot()
            .apply_to_request(
                Request::get(url.as_str())
                    .unwrap()
                    .with_resource_type(moli_fetch::RequestResourceType::Script)
                    .with_page_network_policy(),
            )
            .expect("a local override does not need a network allowlist entry");
        assert_eq!(request.resource_type, moli_fetch::RequestResourceType::Script);
    }

    #[test]
    fn request_snapshot_does_not_observe_later_policy_mutation() {
        let policy = PageNetworkPolicy::default();
        policy.set_extra_http_headers(
            &vec![("x-policy-revision".to_owned(), "one".to_owned())].into(),
        );
        let snapshot = policy.snapshot();

        policy.set_extra_http_headers(
            &vec![("x-policy-revision".to_owned(), "two".to_owned())].into(),
        );
        policy.set_network_offline(true);

        let request = snapshot
            .apply_to_request(
                Request::get("https://example.test/snapshot")
                    .unwrap()
                    .with_page_network_policy(),
            )
            .unwrap();
        assert_eq!(
            request.request_headers.to_byte_strings(),
            vec![("x-policy-revision".to_owned(), "one".to_owned())]
        );
        assert!(policy.snapshot().network_offline());
        assert!(policy.revision() > snapshot.revision());
    }

    #[test]
    fn cache_disabled_forces_page_requests_to_bypass_cache() {
        let policy = PageNetworkPolicy::default();
        let before = policy.revision();
        policy.set_cache_disabled(true);

        let request = policy
            .snapshot()
            .apply_to_request(
                Request::get("https://example.test/cache")
                    .unwrap()
                    .with_page_network_policy(),
            )
            .unwrap();

        assert_eq!(request.cache_mode(), RequestCacheMode::Bypass);
        assert!(policy.cache_disabled());
        assert!(policy.revision() > before);
    }

    #[test]
    fn frozen_request_view_keeps_configuration_but_observes_live_network_conditions() {
        let policy = PageNetworkPolicy::default();
        policy.set_extra_http_headers(
            &vec![("x-policy-revision".to_owned(), "one".to_owned())].into(),
        );
        let request_view = policy.frozen_request_view();

        policy.set_extra_http_headers(
            &vec![("x-policy-revision".to_owned(), "two".to_owned())].into(),
        );
        let request = request_view
            .snapshot()
            .apply_to_request(
                Request::get("https://example.test/frozen")
                    .unwrap()
                    .with_page_network_policy(),
            )
            .unwrap();
        assert_eq!(
            request.request_headers.to_byte_strings(),
            vec![("x-policy-revision".to_owned(), "one".to_owned())],
            "request configuration must remain the one captured at registration"
        );

        policy.set_network_offline(true);
        assert!(
            request_view.snapshot().network_offline(),
            "a paused request must observe live DevTools network conditions"
        );
        policy.set_network_offline(false);
        assert!(
            !request_view.snapshot().network_offline(),
            "resuming online must update the same network-condition handle"
        );
    }

    #[test]
    fn request_identity_is_frozen_before_later_worker_overrides() {
        let policy = PageNetworkPolicy::default();
        let config = moli_fetch::FetchConfig::default();
        let identity = |ua: &str, language: &str| {
            Arc::new(moli_browser_profile::BrowserIdentityProfile::new(
                ua, language,
            ))
        };
        policy.set_browser_identity_override(Some(identity("Worker/A", "fr-FR")));
        let request_view = policy.frozen_request_view();
        let partition = request_view.memory_cache_partition_id();
        policy.set_browser_identity_override(Some(identity("Worker/B", "de-DE")));
        assert_ne!(partition, policy.memory_cache_partition_id());
        let request = || {
            Request::get("https://example.test/worker-fetch")
                .unwrap()
                .with_browser_request_metadata(moli_fetch::BrowserRequestMetadata::Fetch)
        };
        let frozen = request_view.snapshot().apply_to_request(request()).unwrap();
        let current = policy.snapshot().apply_to_request(request()).unwrap();
        policy.set_browser_identity_override(None);
        for (request, ua, language) in [
            (frozen, "Worker/A", "fr-FR"),
            (current, "Worker/B", "de-DE"),
        ] {
            let headers = moli_fetch::outgoing_request_headers(&config, &request, None);
            assert!(
                headers
                    .iter()
                    .any(|(name, value)| name.eq_ignore_ascii_case("user-agent") && value == ua)
            );
            assert!(
                headers
                    .iter()
                    .any(|(name, value)| name.eq_ignore_ascii_case("accept-language")
                        && value == language)
            );
        }
        assert!(policy.browser_identity_override().is_none());
    }
}
