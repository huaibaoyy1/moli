use std::{
    collections::{HashMap, HashSet, VecDeque},
    ffi::OsStr,
    fs,
    net::{IpAddr, SocketAddr},
    path::Path,
    sync::Arc,
    time::Duration,
};

use anyhow::{Context, Result, bail};
use http::{HeaderMap, HeaderValue};
use moli_browser_profile::TransportEmulation;
use moli_curl::{
    HostResolveOverrides, NetworkAddressPolicy, ProxyRoute, select_proxy_route,
};
use moli_dns_resolver::{DnsCachePartition, DnsResolverService, DnsTarget};
use parking_lot::Mutex;
use tokio::sync::oneshot;
use url::Url;

use crate::{
    FetchConfig, Request, RequestAuthScheme, RequestAuthTarget,
    blocking::{
        enforce_request_target_address_policy, outgoing_request_header_bytes_for_url_with_auth,
        proxy_header_authorization, RequestHttpVersion,
    },
};

mod emulation;

/// Response metadata and a still-streaming body returned by wreq.
#[derive(Debug)]
pub(crate) struct WreqResponse {
    pub(crate) url: Url,
    pub(crate) status: u16,
    pub(crate) version: wreq::Version,
    pub(crate) headers: HeaderMap,
    pub(crate) body: WreqBody,
}

/// 已验证响应的真实网络流或宿主完整字节；共享后续限制/取消/响应管线。
#[derive(Debug)]
pub(crate) enum WreqBody { Network(wreq::Response), Bytes(Vec<u8>) }
impl WreqBody {
    /// 无参数；返回物化原始字节或流错误，仅供buffered调用/回归，不能跨V8线程使用。
    #[cfg(test)]
    async fn bytes(self) -> Result<Vec<u8>> { use futures_util::StreamExt; let mut stream = self.bytes_stream(); let mut result = Vec::new(); while let Some(chunk) = stream.next().await { result.extend_from_slice(&chunk?); } Ok(result) }
    pub(crate) fn bytes_stream(self) -> std::pin::Pin<Box<dyn futures_util::Stream<Item = Result<Vec<u8>>> + Send>> {
        use futures_util::StreamExt;
        match self {
            Self::Network(response) => Box::pin(response.bytes_stream().map(|chunk| chunk.map(|bytes| bytes.to_vec()).map_err(Into::into))),
            Self::Bytes(body) => Box::pin(futures_util::stream::once(async move { Ok(body) })),
        }
    }
}

pub(crate) struct WreqResponseHead {
    pub(crate) status: u16,
    pub(crate) version: wreq::Version,
    pub(crate) headers: HeaderMap,
}

/// Moli's DNS policy exposed through wreq's async resolver boundary.
#[derive(Clone)]
struct MoliDnsResolver {
    partition: DnsCachePartition,
    address_policy: Option<NetworkAddressPolicy>,
}

impl MoliDnsResolver {
    fn new(address_policy: Option<NetworkAddressPolicy>) -> Self {
        Self {
            partition: DnsCachePartition::fresh(),
            address_policy,
        }
    }
}

impl wreq::dns::Resolve for MoliDnsResolver {
    fn resolve(&self, name: wreq::dns::Name) -> wreq::dns::Resolving {
        let host = name.as_str().to_owned();
        let partition = self.partition;
        let address_policy = self.address_policy.clone();
        let (completion_tx, completion_rx) = oneshot::channel();

        let Ok(resolver) = DnsResolverService::shared() else {
            return Box::pin(async {
                Err(std::io::Error::other("Moli DNS resolver is unavailable").into())
            });
        };
        resolver.resolve(
            partition,
            DnsTarget::new(host.clone(), 0),
            move |result| {
                let _ = completion_tx.send(result);
            },
        );

        Box::pin(async move {
            let addresses = completion_rx
                .await
                .map_err(|_| std::io::Error::other("Moli DNS resolver completion was dropped"))?
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let addresses = addresses.as_ref();
            if let Some(policy) = address_policy {
                policy.check_addresses(addresses, &host).map_err(|error| {
                    std::io::Error::new(std::io::ErrorKind::PermissionDenied, error.to_string())
                })?;
            }
            let addrs: wreq::dns::Addrs = Box::new(
                addresses
                    .iter()
                    .copied()
                    .map(|address| SocketAddr::new(address, 0))
                    .collect::<Vec<_>>()
                    .into_iter(),
            );
            Ok(addrs)
        })
    }
}

#[derive(Clone)]
struct WreqClients {
    direct: wreq::Client,
    proxy: wreq::Client,
    direct_with_identity: Option<wreq::Client>,
    proxy_with_identity: Option<wreq::Client>,
}

impl WreqClients {
    /// 为一个套件建立现有路由/身份变体；参数为runtime配置、可选客户证书及套件，返回隔离客户端组或TLS/证书错误；不安装CookieStore。
    fn new(config: &FetchConfig, identity: Option<&wreq::tls::trust::Identity>, emulation: &TransportEmulation, managed_retries: bool) -> Result<Self> {
        Ok(Self {
            direct: build_client(config, Some(config.network_address_policy()), None, None, RequestHttpVersion::PreferHttp2, emulation, managed_retries)?,
            // 代理负责目标DNS，不把origin私网策略套到企业代理端点。
            proxy: build_client(config, None, None, None, RequestHttpVersion::PreferHttp2, emulation, managed_retries)?,
            direct_with_identity: identity.map(|identity| build_client(config, Some(config.network_address_policy()), Some(identity), None, RequestHttpVersion::PreferHttp2, emulation, managed_retries)).transpose()?,
            proxy_with_identity: identity.map(|identity| build_client(config, None, Some(identity), None, RequestHttpVersion::PreferHttp2, emulation, managed_retries)).transpose()?,
        })
    }
}

const MAX_EMULATION_POOLS: usize = 64;
#[derive(Default)]
struct WreqClientPools {
    entries: HashMap<(TransportEmulation, bool), WreqClients>,
    order: VecDeque<(TransportEmulation, bool)>,
}
impl WreqClientPools {
    /// 登记缺失套件；参数为完整配置和已建客户端组，无返回或预期错误；FIFO只移除缓存引用，正在使用的Client clone继续有效。
    fn insert(&mut self, key: (TransportEmulation, bool), clients: WreqClients) {
        debug_assert!(!self.entries.contains_key(&key));
        if self.entries.len() == MAX_EMULATION_POOLS && let Some(oldest) = self.order.pop_front() { self.entries.remove(&oldest); }
        self.order.push_back(key.clone()); self.entries.insert(key, clients);
    }
}

/// Minimal wreq transport used as the migration boundary from curl.
///
/// The client owns no CookieStore. Moli's cookie jar remains authoritative and
/// callers must inject/consume cookie headers around this transport.
#[derive(Clone)]
pub(crate) struct WreqTransport {
    clients: Arc<Mutex<WreqClientPools>>,
    config: FetchConfig,
    host_resolve: HostResolveOverrides,
    identity: Option<wreq::tls::trust::Identity>,
}

impl WreqTransport {
    pub(crate) fn config(&self) -> &FetchConfig {
        &self.config
    }

    /// 参数为Page网络配置；返回独立空客户端池或身份/主机覆盖解析错误；TLS/CA客户端按首次请求懒建，使配置错误沿请求Result返回而不触发owner构造panic。
    pub(crate) fn new(config: &FetchConfig) -> Result<Self> {
        let host_resolve = HostResolveOverrides::parse(config.http_host_resolve())?;
        let identity = load_client_identity(config)?;
        Ok(Self {
            clients: Arc::new(Mutex::new(WreqClientPools::default())),
            config: config.clone(),
            host_resolve,
            identity,
        })
    }

    /// Sends one request for an explicit redirect hop without following it.
    ///
    /// `Request::url` remains the original Fetch URL while `request_url` is the
    /// current hop. This keeps redirect-origin, cookie, and header semantics in
    /// the existing Moli request model instead of rebuilding a second request.
    ///
    /// # Errors
    ///
    /// Returns an error when the route, headers, TLS, DNS, timeout, or body
    /// transport cannot be prepared or completed.
    pub(crate) async fn send_with_cookie_header_at_url(
        &self,
        request: &Request,
        request_url: &Url,
        cookie_header: Option<&str>,
        http_version: RequestHttpVersion,
        timing: Option<&crate::request_timing::TimingAttempt>,
        budget: &mut Option<crate::page_http::HopBudget>,
    ) -> Result<WreqResponse> {
        moli_url_policy::ensure_http_network_transport_url(request_url)?;
        if crate::should_request_be_blocked_due_to_bad_port(request_url) {
            bail!("blocked bad port for `{request_url}`");
        }
        let route = select_request_route(&self.config, request_url, request.http_proxy_override())?;
        if !route.is_proxy() {
            enforce_request_target_address_policy(&self.config, request_url)?;
        }
        validate_route_dns_policy(&route, request_url, &self.host_resolve)?;
        let client = self.client_for(request, request_url, &route, http_version)?;
        let method = request
            .method
            .parse::<wreq::Method>()
            .with_context(|| format!("invalid HTTP method `{}`", request.method))?;
        let mut builder = client.request(method, request_url.as_str());
        let mut outgoing_headers = outgoing_request_header_bytes_for_url_with_auth(
            &self.config,
            request,
            request_url,
            cookie_header,
        )?;
        if route.is_proxy() && !route.proxy().is_some_and(|proxy| proxy.scheme().uses_http_headers()) {
            if self.config.proxy_bearer_token().is_some()
                || request
                    .auth()
                    .is_some_and(|auth| auth.target == RequestAuthTarget::ProxyHeader)
            {
                bail!("Proxy-Authorization headers require an HTTP(S) proxy");
            }
        }
        if !route.is_proxy()
            && let Some(authorization) = proxy_header_authorization(request)
            && !outgoing_headers
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case("proxy-authorization"))
        {
            outgoing_headers.push(("Proxy-Authorization".to_owned(), authorization.into_bytes()));
        }
        let outgoing_headers =
            finalize_wreq_request_headers(&self.config, request, outgoing_headers);
        let interception = request.interception.as_ref().filter(|broker| broker.matches(request_url.as_str()));
        if interception.is_some() {
            crate::interception::RequestBroker::snapshot_size(request_url.as_str(), &request.method, &outgoing_headers, request.body.as_ref().map_or(0, Vec::len))?;
        }
        let mut headers = HeaderMap::new();
        for (name, value) in outgoing_headers.iter() {
            let name = name
                .parse::<http::header::HeaderName>()
                .with_context(|| format!("invalid request header name `{name}`"))?;
            let value = HeaderValue::from_bytes(value)
                .with_context(|| format!("invalid request header value for `{name}`"))?;
            headers.append(name, value);
        }
        let original_headers = original_header_order(request, &outgoing_headers);
        if let Some(broker) = interception {
            let fields = outgoing_headers.iter().map(|(name, value)| (name.to_owned(), value.to_vec())).collect();
            match broker.intercept(request_url.as_str(), &request.method, fields, request.body.clone().unwrap_or_default()).await? {
                crate::interception::RequestDecision::Continue => {}
                crate::interception::RequestDecision::Abort => {
                    if let Some(timing) = timing { timing.intercepted_abort(); }
                    bail!("net::ERR_ABORTED: intercepted request terminated");
                }
                crate::interception::RequestDecision::Fulfill(response) => {
                    let mut headers = HeaderMap::new();
                    for (name, value) in response.headers { headers.append(name.parse::<http::header::HeaderName>()?, HeaderValue::from_bytes(&value)?); }
                    if let Some(timing) = timing { timing.response(response.status, "intercepted"); }
                    return Ok(WreqResponse { url: request_url.clone(), status: response.status, version: wreq::Version::HTTP_11, headers, body: WreqBody::Bytes(response.body) });
                }
            }
        }
        builder = builder.headers(headers).orig_headers(original_headers);
        if let Some(body) = request.body.as_deref() {
            builder = builder.body(body.to_vec());
        } else if matches!(request.method.as_str(), "POST" | "PUT") {
            builder = builder.body(Vec::new());
        }
        builder = configure_request_proxy(builder, &route, &self.config, request)?;
        if let Some(broker) = &request.interception { broker.wait_for_transport_admission().await?; }
        if let Some(attempt) = &request.page_http_attempt { *budget = attempt.begin_hop()?; }
        let timeout = budget.as_ref().map_or_else(|| request.effective_request_timeout(&self.config), |budget| budget.deadline.saturating_duration_since(std::time::Instant::now()));
        if budget.is_some() && timeout.is_zero() { return Err(crate::page_http::AttemptTimeout.into()); }
        if !timeout.is_zero() { builder = builder.timeout(timeout); }
        if let Some(timing) = timing { timing.sent(); }
        let response = builder
            .send()
            .await
            .with_context(|| format!("wreq request failed for {request_url}"))?;
        if let Some(timing) = timing { timing.response(response.status().as_u16(), "network"); }
        let url = Url::parse(response.uri().to_string().as_str())
            .with_context(|| format!("invalid wreq response URL `{}`", response.uri()))?;
        Ok(WreqResponse {
            url,
            status: response.status().as_u16(),
            version: response.version(),
            headers: response.headers().clone(),
            body: WreqBody::Network(response),
        })
    }

    /// 参数为请求、当前hop、代理路由和HTTP版本；返回套件隔离客户端或构建错误；缓存锁不跨await，特殊DNS/HTTP1路径沿原临时构建。
    fn client_for(
        &self,
        request: &Request,
        request_url: &Url,
        route: &ProxyRoute,
        http_version: RequestHttpVersion,
    ) -> Result<wreq::Client> {
        let with_identity =
            self.identity.is_some() && request.allows_credentials_for_url(request_url);
        let managed_retries = request.page_http_attempt.is_some();
        if self.config.http_host_resolve().is_empty()
            && http_version == RequestHttpVersion::PreferHttp2
        {
            let emulation = request.emulation(&self.config);
            let key = (emulation.clone(), managed_retries);
            // 锁只覆盖懒初始化和Arc客户端clone，不跨await；同套件只建一组，随runtime释放，无全局TLS会话引用。
            let mut pools = self.clients.lock();
            if !pools.entries.contains_key(&key) {
                let clients = WreqClients::new(&self.config, self.identity.as_ref(), emulation, managed_retries).with_context(|| format!("failed to initialize {} transport", emulation.base().as_str()))?;
                pools.insert(key.clone(), clients);
            }
            let clients = pools.entries.get(&key).expect("selected transport exists after initialization");
            return Ok(match (route.is_proxy(), with_identity) {
                (false, false) => clients.direct.clone(),
                (true, false) => clients.proxy.clone(),
                (false, true) => clients
                    .direct_with_identity
                    .as_ref()
                    .expect("identity client exists when identity is selected")
                    .clone(),
                (true, true) => clients
                    .proxy_with_identity
                    .as_ref()
                    .expect("identity client exists when identity is selected")
                    .clone(),
            });
        }

        let endpoint = route_endpoint(route, request_url)?;
        let addresses = self.host_resolve.addresses_for(endpoint.0, endpoint.1);
        let identity = with_identity.then(|| {
            self.identity
                .as_ref()
                .expect("identity exists when identity is selected")
        });
        build_client(
            &self.config,
            (!route.is_proxy()).then(|| self.config.network_address_policy()),
            identity,
            addresses.map(|addresses| (endpoint.0, endpoint.1, addresses)),
            http_version,
            request.emulation(&self.config),
            managed_retries,
        )
    }
}

/// 按浏览器请求上下文返回普通HTTP头的首选wire顺序；参数为已分类Request，返回静态字段名顺序，不生成或删除请求头，也不返回错误。
fn browser_header_order(request: &Request) -> &'static [&'static str] {
    const NAVIGATION: &[&str] = &[
        "pragma", "cache-control", "sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-platform",
        "dnt", "upgrade-insecure-requests", "user-agent", "accept", "sec-fetch-site",
        "sec-fetch-mode", "sec-fetch-user", "sec-fetch-dest", "accept-encoding",
        "accept-language", "priority", "referer",
    ];
    const FETCH: &[&str] = &[
        "pragma", "cache-control", "sec-ch-ua-platform", "user-agent", "sec-ch-ua", "dnt",
        "sec-ch-ua-mobile", "accept", "sec-fetch-site", "sec-fetch-mode", "sec-fetch-dest",
        "referer", "accept-encoding", "accept-language", "priority",
    ];

    if request.is_navigation_request() {
        NAVIGATION
    } else if request.browser_request_metadata().is_some() {
        FETCH
    } else {
        &[]
    }
}

/// 按请求上下文构建wreq普通头顺序；参数为已分类Request和完整wire字段，返回顺序名称表，header解析/非法值仍由传输映射阶段报错。
fn original_header_order(
    request: &Request,
    headers: &crate::RequestHeaders,
) -> wreq::header::OrigHeaderMap {
    let preferred = browser_header_order(request);
    let mut ordered_names = HashSet::with_capacity(preferred.len() + headers.len());
    let mut ordered = wreq::header::OrigHeaderMap::with_capacity(preferred.len() + headers.len());

    for name in preferred {
        if ordered_names.insert((*name).to_owned()) {
            ordered.insert(*name);
        }
    }
    for (name, _) in headers {
        if ordered_names.insert(name.to_ascii_lowercase()) {
            ordered.insert(name.clone());
        }
    }
    ordered
}

/// 补齐 wreq 请求必须的身份和 body framing 标头。
///
/// # 参数
///
/// * `config` - 当前 Fetch runtime 的浏览器身份配置。
/// * `request` - 当前请求及其可选 body。
/// * `headers` - 已由 Fetch 语义层生成的请求头。
///
/// # 返回
///
/// 返回可同时用于 wreq wire 请求和 network observation 的最终请求头。
///
/// # 错误
///
/// 本函数不执行解析或网络操作，不返回错误；非法 header 会在 transport
/// 转换为 `http::HeaderMap` 时报告。
pub(crate) fn finalize_wreq_request_headers(
    config: &FetchConfig,
    request: &Request,
    mut headers: crate::RequestHeaders,
) -> crate::RequestHeaders {
    if !headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("user-agent"))
    {
        headers.push((
            "User-Agent".to_owned(),
            request
                .browser_identity(config)
                .user_agent()
                .as_bytes()
                .to_vec(),
        ));
    }
    if !headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        && !headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("transfer-encoding"))
        && let Some(body_length) = request.body.as_deref().map(|body| body.len()).or_else(|| {
            matches!(request.method.as_str(), "POST" | "PUT").then_some(0)
        })
    {
        headers.push((
            "Content-Length".to_owned(),
            body_length.to_string().into_bytes(),
        ));
    }
    headers
}

/// 参数为runtime配置、地址策略、客户证书、DNS覆盖、HTTP版本与套件；返回原生Client或配置错误；保留证书验证且不自动重定向。
fn build_client(
    config: &FetchConfig,
    address_policy: Option<NetworkAddressPolicy>,
    identity: Option<&wreq::tls::trust::Identity>,
    host_resolve: Option<(&str, u16, &[IpAddr])>,
    http_version: RequestHttpVersion,
    emulation: &TransportEmulation,
    managed_retries: bool,
) -> Result<wreq::Client> {
    // 请求头由Page身份统一生成，避免TLS套件的默认UA/Client Hints补写成另一个版本。
    let emulation = emulation::build(emulation, config.http2_max_concurrent_streams().filter(|value| *value > 0).map(u32::from))?;
    let mut builder = wreq::Client::builder()
        .no_proxy()
        .emulation(emulation)
        .http1_options(
            wreq::http1::Http1Options::builder()
                .allow_obsolete_multiline_headers_in_responses(true)
                .build(),
        )
        .redirect(wreq::redirect::Policy::none())
        .dns_resolver(MoliDnsResolver::new(address_policy));
    // 只有配置匹配的请求使用专门的客户端，确保协议 NACK 不绕过 Page 的尝试次数。
    if managed_retries { builder = builder.retry(wreq::retry::Policy::never()); }
    if let Some(max_idle_per_host) = config.effective_http_max_host_connections() {
        builder = builder.pool_max_idle_per_host(usize::from(max_idle_per_host));
    }
    if let Some(max_pool_size) = config.http_max_total_connections().filter(|value| *value > 0) {
        builder = builder.pool_max_size(usize::from(max_pool_size));
    }
    if http_version == RequestHttpVersion::Http1Only {
        builder = builder.http1_only();
    }
    if let Some(connect_timeout_ms) = config.http_connect_timeout_ms().filter(|value| *value > 0) {
        builder = builder.connect_timeout(Duration::from_millis(connect_timeout_ms));
    }
    if let Some((domain, _port, addresses)) = host_resolve {
        builder = builder.resolve_to_addrs(
            domain.to_owned(),
            addresses
                .iter()
                .copied()
                .map(|address| SocketAddr::new(address, 0)),
        );
    }
    if let Some(ca_cert) = config.ca_cert() {
        builder = builder.tls_cert_store(load_cert_store(ca_cert)?);
    } else if custom_cert_store_requested(
        std::env::var_os("SSL_CERT_FILE").as_deref(),
        std::env::var_os("SSL_CERT_DIR").as_deref(),
    )
    {
        // 与 Obscura 保持一致：仅在显式配置 CA 路径时加载系统/OpenSSL 默认证书路径，
        // 避免无条件替换与Chrome154广告Trust IDs匹配的Chromium根证书集合。
        let store = wreq::tls::trust::CertStore::builder()
            .set_default_paths()
            .build()
            .context("failed to load SSL_CERT_FILE/SSL_CERT_DIR certificate store")?;
        builder = builder.tls_cert_store(store);
    }
    builder = builder
        .tls_cert_verification(config.tls_verify_host())
        .tls_verify_hostname(config.tls_verify_host());
    if let Some(identity) = identity {
        builder = builder.tls_identity(identity.clone());
    }
    builder.build().context("failed to build wreq client")
}

fn custom_cert_store_requested(cert_file: Option<&OsStr>, cert_dir: Option<&OsStr>) -> bool {
    cert_file.is_some_and(|value| !value.is_empty()) || cert_dir.is_some_and(|value| !value.is_empty())
}

fn load_cert_store(path: &Path) -> Result<wreq::tls::trust::CertStore> {
    let bytes = fs::read(path)
        .with_context(|| format!("failed to read wreq CA certificate `{}`", path.display()))?;
    wreq::tls::trust::CertStore::from_pem_stack(&bytes)
        .or_else(|_| wreq::tls::trust::CertStore::from_der_certs([bytes.as_slice()]))
        .with_context(|| format!("failed to parse wreq CA certificate `{}`", path.display()))
}

fn load_client_identity(config: &FetchConfig) -> Result<Option<wreq::tls::trust::Identity>> {
    let Some(cert_path) = config.client_cert() else {
        if config.client_key().is_some() || config.client_cert_password().is_some() {
            bail!("wreq client key/password requires a client certificate");
        }
        return Ok(None);
    };
    let cert = fs::read(cert_path).with_context(|| {
        format!(
            "failed to read wreq client certificate `{}`",
            cert_path.display()
        )
    })?;
    let is_pkcs12 = cert_path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| matches!(extension.to_ascii_lowercase().as_str(), "p12" | "pfx"));
    if is_pkcs12 {
        if config.client_key().is_some() {
            bail!("wreq PKCS#12 client identity must not include a separate key");
        }
        return Ok(Some(
            wreq::tls::trust::Identity::from_pkcs12_der(
                &cert,
                config.client_cert_password().unwrap_or_default(),
            )
            .context("failed to parse wreq PKCS#12 client identity")?,
        ));
    }
    let key_path = config
        .client_key()
        .context("wreq PEM client certificate requires a private key")?;
    let key = fs::read(key_path)
        .with_context(|| format!("failed to read wreq client key `{}`", key_path.display()))?;
    Ok(Some(
        wreq::tls::trust::Identity::from_pkcs8_pem(&cert, &key)
            .context("failed to parse wreq PKCS#8 PEM client identity")?,
    ))
}

fn select_request_route(
    config: &FetchConfig,
    url: &Url,
    proxy_override: Option<&str>,
) -> Result<ProxyRoute> {
    match proxy_override {
        Some("") => Ok(ProxyRoute::Direct),
        Some(proxy) => ProxyRoute::from_proxy_url(proxy),
        None => select_proxy_route(url, config.http_proxy(), config.http_no_proxy()),
    }
}

fn validate_route_dns_policy(
    route: &ProxyRoute,
    request_url: &Url,
    host_resolve: &HostResolveOverrides,
) -> Result<()> {
    route.connection_dns_endpoint(request_url, host_resolve)?;
    Ok(())
}

fn route_endpoint<'a>(route: &'a ProxyRoute, request_url: &'a Url) -> Result<(&'a str, u16)> {
    match route {
        ProxyRoute::Direct => Ok((
            request_url
                .host_str()
                .context("request URL is missing a host")?,
            request_url
                .port_or_known_default()
                .context("request URL has no known port")?,
        )),
        ProxyRoute::Proxy(proxy) => Ok((proxy.endpoint_host(), proxy.endpoint_port())),
    }
}

fn configure_request_proxy(
    mut builder: wreq::RequestBuilder,
    route: &ProxyRoute,
    config: &FetchConfig,
    request: &Request,
) -> Result<wreq::RequestBuilder> {
    let ProxyRoute::Proxy(proxy) = route else {
        return Ok(builder);
    };
    let uses_http_headers = proxy.scheme().uses_http_headers();
    if !uses_http_headers
        && (config.proxy_bearer_token().is_some()
            || request
                .auth()
                .is_some_and(|auth| auth.target == RequestAuthTarget::ProxyHeader))
    {
        bail!("Proxy-Authorization headers require an HTTP(S) proxy");
    }
    let mut wreq_proxy = wreq::Proxy::all(proxy.curl_url())
        .with_context(|| format!("invalid request proxy `{}`", proxy.curl_url()))?;
    if let Some(token) = config.proxy_bearer_token() {
        wreq_proxy = wreq_proxy.custom_http_auth(
            HeaderValue::from_str(&format!("Bearer {token}"))
                .context("invalid proxy bearer token")?,
        );
    } else if let Some(auth) = request.auth().filter(|auth| {
        matches!(auth.target, RequestAuthTarget::Proxy | RequestAuthTarget::ProxyHeader)
    })
    {
        if auth.scheme != RequestAuthScheme::Basic {
            bail!("wreq proxy header transport supports only Basic authentication");
        }
        wreq_proxy = wreq_proxy.basic_auth(&auth.username, &auth.password);
    }
    builder = builder.proxy(wreq_proxy);
    Ok(builder)
}

#[cfg(test)]
mod tests {
    use super::{
        RequestHttpVersion, WreqTransport, custom_cert_store_requested,
        finalize_wreq_request_headers,
        original_header_order,
    };
    use crate::{BrowserRequestMetadata, FetchConfig, Request, RequestMode};
    use std::ffi::OsStr;
    use std::time::Duration;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[test]
    fn wire_header_order_uses_navigation_or_fetch_context_then_preserves_extra_fields() {
        let navigation = Request::get("https://example.test/").unwrap();
        let fetch = Request::get("https://example.test/")
            .unwrap()
            .with_request_mode(RequestMode::Cors)
            .with_browser_request_metadata(BrowserRequestMetadata::Fetch);
        let headers = crate::RequestHeaders::from_utf8(vec![
            ("User-Agent".into(), "ua".into()),
            ("Accept".into(), "*/*".into()),
            ("Sec-CH-UA".into(), "brands".into()),
            ("Sec-Fetch-Mode".into(), "cors".into()),
            ("Sec-CH-UA-Platform".into(), "Windows".into()),
            ("X-Custom".into(), "1".into()),
        ]);
        let names = |request: &Request| {
            original_header_order(request, &headers)
                .iter()
                .map(|(_, name)| String::from_utf8_lossy(name.as_ref()).into_owned())
                .collect::<Vec<_>>()
        };

        assert_eq!(names(&navigation), ["pragma", "cache-control", "sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-platform", "dnt", "upgrade-insecure-requests", "user-agent", "accept", "sec-fetch-site", "sec-fetch-mode", "sec-fetch-user", "sec-fetch-dest", "accept-encoding", "accept-language", "priority", "referer", "X-Custom"]);
        assert_eq!(names(&fetch), ["pragma", "cache-control", "sec-ch-ua-platform", "user-agent", "sec-ch-ua", "dnt", "sec-ch-ua-mobile", "accept", "sec-fetch-site", "sec-fetch-mode", "sec-fetch-dest", "referer", "accept-encoding", "accept-language", "priority", "X-Custom"]);
    }

    async fn fixture_server(
        status_line: &str,
        headers: &str,
        body: &str,
    ) -> (String, tokio::task::JoinHandle<Vec<u8>>) {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .await
            .expect("fixture listener");
        let address = listener.local_addr().expect("fixture address");
        let status_line = status_line.to_owned();
        let headers = headers.to_owned();
        let body = body.to_owned();
        let task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("fixture connection");
            let mut request = Vec::new();
            let mut buffer = [0_u8; 1024];
            while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                let count = socket.read(&mut buffer).await.expect("fixture request read");
                if count == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..count]);
            }
            let header_end = request
                .windows(4)
                .position(|window| window == b"\r\n\r\n")
                .map(|position| position + 4)
                .unwrap_or(request.len());
            let request_header = String::from_utf8_lossy(&request[..header_end]);
            let request_body_length = request_header
                .lines()
                .find_map(|line| {
                    line.strip_prefix("Content-Length:")
                        .or_else(|| line.strip_prefix("content-length:"))
                })
                .and_then(|value| value.trim().parse::<usize>().ok())
                .unwrap_or(0);
            while request.len() < header_end + request_body_length {
                let count = socket.read(&mut buffer).await.expect("fixture body read");
                if count == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..count]);
            }
            let headers = headers.trim_end_matches("\r\n");
            let response = format!(
                "{status_line}\r\nConnection: close\r\nContent-Length: {}\r\n{headers}\r\n\r\n{body}",
                body.len()
            );
            socket
                .write_all(response.as_bytes())
                .await
                .expect("fixture response write");
            socket.flush().await.expect("fixture response flush");
            tokio::time::sleep(Duration::from_millis(100)).await;
            request
        });
        (format!("http://{address}/resource"), task)
    }

    #[tokio::test(flavor = "current_thread")]
    async fn sends_binary_request_and_preserves_manual_redirect_response() {
        let (url, task) = fixture_server(
            "HTTP/1.0 302 Found",
            "Location: https://redirect.test/next\r\nX-Fixture: yes",
            "redirect",
        )
        .await;
        let mut config = FetchConfig::default();
        config.set_http_proxy(Some("http://127.0.0.1:1".to_owned()));
        let transport = WreqTransport::new(&config).expect("wreq transport");
        let request = Request::new_bytes(
            "POST",
            &url,
            Some(vec![0, 1, 2]),
            vec![("x-test".to_owned(), "value".to_owned())],
        )
        .expect("request")
        .with_http_proxy_override(Some(String::new()));
        let response = transport
            .send_with_cookie_header_at_url(
                &request,
                &request.url,
                None,
                RequestHttpVersion::PreferHttp2,
                None,
                &mut None,
            )
            .await
            .expect("response");
        assert_eq!(response.status, 302);
        assert_eq!(response.headers["x-fixture"], "yes");
        assert_eq!(&response.body.bytes().await.expect("response body")[..], b"redirect");
        let wire_request = task.await.expect("fixture task");
        let header_end = wire_request
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .map(|position| position + 4)
            .expect("request headers");
        let headers = String::from_utf8_lossy(&wire_request[..header_end]);
        assert!(
            headers
                .lines()
                .any(|line| line.eq_ignore_ascii_case("content-length: 3")),
            "{headers}"
        );
        assert_eq!(&wire_request[header_end..], &[0, 1, 2]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn sends_through_page_proxy_without_using_environment_proxy() {
        let (proxy_url, task) =
            fixture_server("HTTP/1.0 200 OK", "X-Proxy: yes", "proxied").await;
        let mut config = FetchConfig::default();
        config.set_http_proxy(Some("http://127.0.0.1:1".to_owned()));
        let transport = WreqTransport::new(&config).expect("wreq transport");
        let request = Request::get("http://example.test/resource").expect("request");
        let proxy = proxy_url
            .strip_suffix("/resource")
            .expect("fixture path")
            .to_owned();
        let request = request.with_http_proxy_override(Some(proxy));
        let response = transport
            .send_with_cookie_header_at_url(
                &request,
                &request.url,
                None,
                RequestHttpVersion::PreferHttp2,
                None,
                &mut None,
            )
            .await
            .expect("proxied response");
        assert_eq!(response.status, 200);
        assert_eq!(response.headers["x-proxy"], "yes");
        assert_eq!(&response.body.bytes().await.expect("response body")[..], b"proxied");
        task.await.expect("fixture task");
    }

    /// 验证套件缓存懒创建/clone共享及释放，无参数，构建错误或断言失败panic；只验原生Key，不替代真实ClientHello回归。
    #[tokio::test(flavor = "current_thread")]
    async fn emulation_pool_keys_are_lazy_shared_and_runtime_owned() {
        let config = FetchConfig::default();
        let transport = WreqTransport::new(&config).expect("default transport");
        assert_eq!(transport.clients.lock().entries.len(), 0);
        let request = Request::get("https://example.test/").unwrap().with_emulation(moli_browser_profile::ChromeEmulation::Chrome100);
        let route = moli_curl::ProxyRoute::Direct;
        transport.client_for(&request, &request.url, &route, RequestHttpVersion::PreferHttp2).expect("chrome100 pool");
        transport.client_for(&request, &request.url, &route, RequestHttpVersion::PreferHttp2).expect("reuse chrome100 pool");
        assert_eq!(transport.clients.lock().entries.len(), 1);
        assert!(transport.clients.lock().entries.contains_key(&(moli_browser_profile::TransportEmulation::from(moli_browser_profile::ChromeEmulation::Chrome100), false)));
        let cloned = transport.clone(); assert!(std::sync::Arc::ptr_eq(&transport.clients, &cloned.clients));
        let weak = std::sync::Arc::downgrade(&transport.clients); drop(transport); drop(cloned); assert!(weak.upgrade().is_none());
    }

    /// 验证TLS/CA初始化错误在请求选择客户端时返回，且失败不占池；无参数，断言失败panic，不发送网络请求。
    #[tokio::test(flavor = "current_thread")]
    async fn client_configuration_errors_leave_the_lazy_pool_empty() {
        let mut config = FetchConfig::default(); config.set_tls_credentials(Some(std::path::PathBuf::from("moli-missing-ca-fixture/no-ca.pem")), None, None, None);
        let transport = WreqTransport::new(&config).expect("configuration defers CA initialization");
        let request = Request::get("https://example.test/").unwrap();
        assert!(transport.client_for(&request, &request.url, &moli_curl::ProxyRoute::Direct, RequestHttpVersion::PreferHttp2).is_err());
        assert!(transport.clients.lock().entries.is_empty()); assert!(transport.clients.lock().order.is_empty());
    }

    /// 验证64组FIFO上限与淘汰后已借出Client仍可用；无参数，断言失败panic；共用真实基础Client只测试缓存策略，不冒称TLS线行为。
    #[tokio::test(flavor = "current_thread")]
    async fn emulation_pool_fifo_evicts_only_cached_references() {
        use moli_browser_profile::{ChromeEmulation, EmulationConfig, Http2Overrides, TransportEmulation};
        let base = TransportEmulation::default();
        let clients = super::WreqClients::new(&FetchConfig::default(), None, &base, false).unwrap();
        let active = clients.direct.clone();
        let mut pools = super::WreqClientPools::default(); pools.insert((base.clone(), false), clients.clone());
        let mut first = None;
        for value in 1..=65 {
            let key = (TransportEmulation::new(EmulationConfig { schema_version: 1, base: ChromeEmulation::Chrome145, tls: None, http2: Some(Http2Overrides { header_table_size: Some(value), ..Default::default() }) }).unwrap(), false);
            if first.is_none() { first = Some(key.clone()); }
            pools.insert(key, clients.clone()); assert!(pools.entries.len() <= 64); assert_eq!(pools.entries.len(), pools.order.len());
        }
        assert_eq!(pools.entries.len(), 64); assert!(!pools.entries.contains_key(&(base, false))); assert!(!pools.entries.contains_key(first.as_ref().unwrap()));
        drop(pools); active.request(wreq::Method::GET, "https://example.test/").build().expect("client clone survives cache eviction");
    }

    #[test]
    fn empty_certificate_environment_keeps_bundled_roots() {
        assert!(!custom_cert_store_requested(Some(OsStr::new("")), None));
        assert!(!custom_cert_store_requested(None, Some(OsStr::new(""))));
        assert!(!custom_cert_store_requested(None, None));
        assert!(custom_cert_store_requested(Some(OsStr::new("ca.pem")), None));
        assert!(custom_cert_store_requested(None, Some(OsStr::new("certs"))));
    }

    #[test]
    fn finalizes_content_length_from_the_actual_request_body() {
        let config = FetchConfig::default();
        let request = Request::new_bytes(
            "POST",
            "http://example.test/",
            Some(vec![1, 2, 3]),
            Vec::new(),
        )
        .expect("request");
        let headers = finalize_wreq_request_headers(
            &config,
            &request,
            crate::RequestHeaders::default(),
        );
        assert!(
            headers.iter().any(|(name, value)| {
                name.eq_ignore_ascii_case("content-length") && value == b"3"
            }),
            "{headers:?}"
        );
    }
}
