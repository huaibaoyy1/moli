//! 页面 WebSocket 的打开握手。
//!
//! 与网页请求共用 wreq 的 TLS 套件、代理、DNS 与证书实现，只在三处不同：固定 HTTP/1.1；不发 ALPS 扩展
//! （Chrome 只在可能协商 HTTP/2 的连接上发送）；明文 `ws://` 经 HTTP(S) 代理时也先建立 CONNECT 隧道。
//! 本层只负责拿到升级后的字节流，帧编解码与浏览器侧校验由 `moli-websocket` 完成。
use std::fmt;

use http::{HeaderName, StatusCode, header};
use tokio::sync::watch;
use url::Position;
use wreq::header::OrigHeaderMap;

use super::*;
use crate::{RequestHeaders, TlsConfig, blocking::encode_basic_auth, proxy::SelectedProxy};

/// 升级成功后的双向字节流；丢弃即断开连接。
pub use wreq::Upgraded as WebSocketIo;

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

/// 表内占位：页面自定义头按原有先后放在此处。
const EXTRA: &str = "*";

/// 握手头的线上顺序与大小写，以真 Chrome 156 实测为准。
const HANDSHAKE_ORDER: &[&str] = &[
    "Host", "Connection", "Pragma", "Cache-Control", "User-Agent", "Upgrade", "Origin", EXTRA, "Sec-WebSocket-Version", "Accept-Encoding",
    "Accept-Language", "Cookie", "Sec-WebSocket-Key", "Sec-WebSocket-Extensions", "Sec-WebSocket-Protocol",
];

/// 一次打开握手的参数。
#[derive(Debug, Clone)]
pub struct WebSocketRequest {
    /// `ws` 或 `wss` 地址，不含用户名、密码与片段。
    pub url: Url,
    /// 请求头；`Host`、`Connection`、`Upgrade`、`Sec-WebSocket-Version` 与 `Sec-WebSocket-Key` 由本层生成，不得包含。
    pub headers: RequestHeaders,
    /// 空字符串表示明确直连，`None` 表示沿用环境变量。
    pub http_proxy: Option<String>,
    pub http_no_proxy: Option<String>,
    pub http_host_resolve: Vec<String>,
    pub proxy_bearer_token: Option<String>,
    pub tls: TlsConfig,
    pub emulation: TransportEmulation,
}

/// 服务器对握手的答复；是否接受由调用方校验。
#[derive(Debug)]
pub struct WebSocketHandshake {
    /// 按线上顺序与大小写排列的实际请求头，不含发给代理的 CONNECT 头。
    pub request_headers: RequestHeaders,
    pub status: StatusCode,
    pub response_headers: HeaderMap,
    /// 仅当状态码为 101 时存在。
    pub io: Option<WebSocketIo>,
    pub shutdown: WebSocketShutdown,
}

/// 所属运行时的关闭信号；持有它不会延长运行时的生命周期。
#[derive(Debug, Clone)]
pub struct WebSocketShutdown(watch::Receiver<bool>);

impl WebSocketShutdown {
    /// 等到运行时关闭；已经关闭时立即返回。可反复调用，也可随时放弃等待。
    pub async fn wait(&mut self) {
        // 发送端已释放同样表示运行时不在了。
        let _ = self.0.wait_for(|closed| *closed).await;
    }
}

/// WebSocket 连接的归属方；丢弃后拒绝新连接，并通知已有连接断开。
#[derive(Debug)]
pub struct WebSocketRuntime {
    owner: Arc<Owner>,
}

/// 发起连接的能力；克隆不延长所属运行时的生命周期。
#[derive(Debug, Clone)]
pub struct WebSocketConnector {
    owner: Arc<Owner>,
}

struct Owner {
    config: FetchConfig,
    clients: Mutex<VecDeque<(ClientKey, wreq::Client)>>,
    closed: watch::Sender<bool>,
}

impl fmt::Debug for Owner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Owner").field("closed", &self.closed).finish_non_exhaustive()
    }
}

/// 决定一个传输客户端能否复用的全部配置；复用客户端才能像浏览器一样恢复 TLS 会话。
#[derive(PartialEq)]
struct ClientKey {
    config: FetchConfig,
    emulation: TransportEmulation,
    proxied: bool,
    secure: bool,
}

impl WebSocketRuntime {
    /// 参数为所属网络配置，连接沿用其中的地址限制与超时；不启动线程，无错误。
    pub fn new(config: &FetchConfig) -> Self {
        Self {
            owner: Arc::new(Owner {
                config: config.clone(),
                clients: Mutex::default(),
                closed: watch::Sender::new(false),
            }),
        }
    }

    pub fn connector(&self) -> WebSocketConnector {
        WebSocketConnector { owner: Arc::clone(&self.owner) }
    }

    /// 拒绝新连接并通知已有连接断开；可重复调用。
    pub fn shutdown(&self) {
        self.owner.closed.send_replace(true);
        self.owner.clients.lock().clear();
    }
}

impl Drop for WebSocketRuntime {
    fn drop(&mut self) { self.shutdown(); }
}

impl WebSocketConnector {
    /// 完成一次打开握手；须在启用网络与计时器的 Tokio 运行时中调用，丢弃返回的 future 即放弃连接。
    ///
    /// # 错误
    ///
    /// 运行时已关闭、地址被策略拒绝、代理拒绝隧道、TLS 校验失败或握手超时时返回错误；服务器以其他状态码答复不算错误。
    pub async fn connect(&self, request: WebSocketRequest) -> Result<WebSocketHandshake> {
        let mut shutdown = WebSocketShutdown(self.owner.closed.subscribe());
        let (request_headers, (status, response_headers, io)) = tokio::select! {
            biased;
            () = shutdown.wait() => bail!("WebSocket runtime is closed"),
            opened = tokio::time::timeout(HANDSHAKE_TIMEOUT, self.open(&request)) => opened.context("WebSocket handshake timed out")??,
        };
        Ok(WebSocketHandshake { request_headers, status, response_headers, io, shutdown })
    }

    async fn open(&self, request: &WebSocketRequest) -> Result<(RequestHeaders, Answer)> {
        let mut config = self.owner.config.clone();
        config.set_proxy_options(request.http_proxy.clone(), request.proxy_bearer_token.clone());
        config.set_http_no_proxy(request.http_no_proxy.clone());
        config.set_http_host_resolve(request.http_host_resolve.clone());
        config.set_tls_config(request.tls.clone());

        let secure = request.url.scheme() == "wss";
        let mut target = request.url.clone();
        target
            .set_scheme(if secure { "https" } else { "http" })
            .map_err(|()| anyhow::anyhow!("WebSocket URL must use ws or wss"))?;
        let route = select_proxy_route(&target, config.http_proxy(), config.http_no_proxy())?;
        if !route.is_proxy() {
            enforce_request_target_address_policy(&config, &target)?;
        }
        let user_agent = request.headers.iter().find(|(name, _)| name.eq_ignore_ascii_case("user-agent")).map(|(_, value)| value.as_slice());
        let proxy = route.proxy().map(|proxy| transport_proxy(proxy, &config, user_agent)).transpose()?;
        let client = self.client(&config, &request.emulation, &route, &target, secure)?;

        let fields = handshake_fields(&target, &request.headers)?;
        let (headers, names) = header_map(&fields)?;
        let fields = RequestHeaders::from_bytes(fields);
        // 传输库会把明文请求直接转发给 HTTP 代理；Chrome 对 WebSocket 一律使用隧道。
        if let (false, Some(selected), Some(proxy)) = (secure, route.proxy().filter(|proxy| proxy.scheme().uses_http_headers()), &proxy) {
            let tunnel = open_tunnel(&client, selected, proxy.clone(), &target, &config, user_agent).await?;
            return Ok((fields, handshake_over_tunnel(tunnel, &target, headers, names).await?));
        }

        let mut builder = client.request(wreq::Method::GET, target.as_str()).headers(headers).orig_headers(names);
        if let Some(proxy) = proxy { builder = builder.proxy(proxy); }
        let response = builder.send().await.context("WebSocket handshake failed")?;
        let (status, headers) = (response.status(), response.headers().clone());
        let io = match status {
            StatusCode::SWITCHING_PROTOCOLS => Some(response.upgrade().await.context("WebSocket upgrade failed")?),
            _ => None,
        };
        Ok((fields, (status, headers, io)))
    }

    /// 取得匹配全部连接配置的客户端；有固定解析时端点写在客户端里，只用一次。
    fn client(&self, config: &FetchConfig, emulation: &TransportEmulation, route: &ProxyRoute, target: &Url, secure: bool) -> Result<wreq::Client> {
        let host_resolve = HostResolveOverrides::parse(config.http_host_resolve())?;
        route.validate_host_resolve(target, &host_resolve)?;
        let (host, port) = route_endpoint(route, target)?;
        let pinned = host_resolve.addresses_for(host, port).map(|addresses| (host, port, addresses));
        // 客户端证书只属于目标站点；明文连接没有可出示的对象，不能转而交给 HTTPS 代理。
        let build = || {
            let identity = if secure { load_client_identity(config)? } else { None };
            let address_policy = (!route.is_proxy()).then(|| config.network_address_policy());
            client_builder(config, address_policy, identity.as_ref(), pinned, RequestHttpVersion::Http1Only, emulation::build_websocket(emulation)?, true)?
                // 升级后的连接不归还；失败的握手也不留给下一次连接。
                .pool_max_idle_per_host(0)
                .build()
                .context("failed to build WebSocket client")
        };
        if !config.http_host_resolve().is_empty() { return build(); }
        let key = ClientKey { config: config.clone(), emulation: emulation.clone(), proxied: route.is_proxy(), secure };
        let mut clients = self.owner.clients.lock();
        if let Some((_, client)) = clients.iter().find(|(known, _)| *known == key) { return Ok(client.clone()); }
        let client = build()?;
        if clients.len() == MAX_EMULATION_POOLS { clients.pop_front(); }
        clients.push_back((key, client.clone()));
        Ok(client)
    }
}

/// 状态码、响应头与升级后的字节流。
type Answer = (StatusCode, HeaderMap, Option<WebSocketIo>);

fn host_and_port(url: &Url) -> Result<(&str, u16)> {
    Ok((url.host_str().context("WebSocket URL is missing a host")?, url.port_or_known_default().context("WebSocket URL has no port")?))
}

/// 补上协议控制头，并按 Chrome 的线上顺序与大小写排好；未列出的头保留原写法。
fn handshake_fields(target: &Url, headers: &RequestHeaders) -> Result<Vec<(String, Vec<u8>)>> {
    let host = host_and_port(target)?.0;
    let mut nonce = [0u8; 16];
    moli_crypto::fill_secure_random(&mut nonce).context("failed to generate Sec-WebSocket-Key")?;
    let mut fields = vec![
        ("Host".to_owned(), target.port().map_or_else(|| host.to_owned(), |port| format!("{host}:{port}")).into_bytes()),
        ("Connection".to_owned(), b"Upgrade".to_vec()),
        ("Upgrade".to_owned(), b"websocket".to_vec()),
        ("Sec-WebSocket-Version".to_owned(), b"13".to_vec()),
        ("Sec-WebSocket-Key".to_owned(), crate::blocking::encode_base64(&nonce).into_bytes()),
    ];
    for (name, value) in headers.iter() {
        let listed = HANDSHAKE_ORDER.iter().find(|known| known.eq_ignore_ascii_case(name));
        fields.push((listed.copied().unwrap_or(name).to_owned(), value.to_vec()));
    }
    let position = |name: &str| HANDSHAKE_ORDER.iter().position(|known| *known == name || *known == EXTRA && !HANDSHAKE_ORDER.iter().any(|known| *known == name));
    // 稳定排序：同名头与自定义头保持原有先后。
    fields.sort_by_key(|(name, _)| position(name));
    Ok(fields)
}

/// 转为传输库的请求头及其书写顺序；头名或头值非法时返回错误。
fn header_map(fields: &[(String, Vec<u8>)]) -> Result<(HeaderMap, OrigHeaderMap)> {
    let mut headers = HeaderMap::with_capacity(fields.len());
    let mut names = OrigHeaderMap::with_capacity(fields.len());
    for (name, value) in fields {
        let key = name.parse::<HeaderName>().with_context(|| format!("invalid WebSocket request header name `{name}`"))?;
        headers.append(key, HeaderValue::from_bytes(value).with_context(|| format!("invalid WebSocket request header value for `{name}`"))?);
        names.insert(name.clone());
    }
    Ok((headers, names))
}

/// 生成传输库的代理配置；`wss` 经 HTTP(S) 代理时由它建立隧道并发送这里的头。
fn transport_proxy(proxy: &SelectedProxy, config: &FetchConfig, user_agent: Option<&[u8]>) -> Result<wreq::Proxy> {
    let mut native = wreq::Proxy::all(proxy.transport_url()).with_context(|| format!("invalid WebSocket proxy `{}`", proxy.url()))?;
    if !proxy.scheme().uses_http_headers() {
        if config.proxy_bearer_token().is_some() { bail!("proxy bearer authentication requires an HTTP(S) proxy"); }
        return Ok(native);
    }
    let mut headers = HeaderMap::new();
    headers.insert("proxy-connection", HeaderValue::from_static("keep-alive"));
    if let Some(user_agent) = user_agent { headers.insert(header::USER_AGENT, HeaderValue::from_bytes(user_agent)?); }
    native = native.custom_http_headers(headers);
    if let Some(token) = config.proxy_bearer_token() {
        native = native.custom_http_auth(HeaderValue::from_str(&format!("Bearer {token}")).context("invalid proxy bearer token")?);
    }
    Ok(native)
}

/// 经 HTTP(S) 代理为明文 WebSocket 建立隧道；代理答复非 200 时返回错误。
async fn open_tunnel(client: &wreq::Client, selected: &SelectedProxy, proxy: wreq::Proxy, target: &Url, config: &FetchConfig, user_agent: Option<&[u8]>) -> Result<WebSocketIo> {
    let (host, port) = host_and_port(target)?;
    let authority = format!("{host}:{port}");
    let mut fields = vec![("Host".to_owned(), authority.clone().into_bytes()), ("Proxy-Connection".to_owned(), b"keep-alive".to_vec())];
    if let Some(user_agent) = user_agent { fields.push(("User-Agent".to_owned(), user_agent.to_vec())); }
    // 传输库只在自建隧道时附带代理凭据，直接发送 CONNECT 须自行写入。
    let authorization = match config.proxy_bearer_token() {
        Some(token) => Some(format!("Bearer {token}")),
        None => selected.credentials().map(|(username, password)| format!("Basic {}", encode_basic_auth(&username, &password))),
    };
    if let Some(authorization) = authorization { fields.push(("Proxy-Authorization".to_owned(), authorization.into_bytes())); }
    let (headers, names) = header_map(&fields)?;
    let response = client
        .request(wreq::Method::CONNECT, format!("http://{authority}/"))
        .headers(headers)
        .orig_headers(names)
        .proxy(proxy)
        .send()
        .await
        .context("WebSocket proxy CONNECT failed")?;
    if response.status() != StatusCode::OK { bail!("WebSocket proxy CONNECT returned HTTP status {}", response.status()); }
    response.upgrade().await.context("WebSocket proxy CONNECT failed")
}

/// 在已建立的隧道上完成 HTTP/1.1 握手。
async fn handshake_over_tunnel(tunnel: WebSocketIo, target: &Url, headers: HeaderMap, names: OrigHeaderMap) -> Result<Answer> {
    let (mut sender, connection) = wreq_proto::conn::http1::Builder::default()
        .options(http1_options())
        .handshake::<_, wreq::Body>(tunnel)
        .await
        .context("WebSocket handshake failed")?;
    tokio::spawn(connection.with_upgrades());
    let mut request = http::Request::get(&target[Position::BeforePath..Position::AfterQuery]).body(wreq::Body::default())?;
    *request.headers_mut() = headers;
    wreq_proto::ext::on_preserve_header(&mut request, names);
    let response = sender.try_send_request(request).await.map_err(|error| error.into_error()).context("WebSocket handshake failed")?;
    let (status, headers) = (response.status(), response.headers().clone());
    let io = match status {
        StatusCode::SWITCHING_PROTOCOLS => Some(wreq_proto::upgrade::on(response).await.context("WebSocket upgrade failed")?),
        _ => None,
    };
    Ok((status, headers, io))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 线上顺序与大小写同 Chrome；自定义头落在 Origin 之后并保留写法，同名头相邻。
    #[test]
    fn handshake_fields_follow_the_chrome_order_and_case() {
        let names = ["cookie", "X-Raw", "accept-language", "sec-websocket-protocol", "user-agent", "origin", "x-raw", "pragma", "accept-encoding", "cache-control"];
        let headers = RequestHeaders::from_utf8(names.iter().map(|name| ((*name).to_owned(), "v".to_owned())).collect());
        let fields = handshake_fields(&Url::parse("http://[::1]:8080/a").unwrap(), &headers).unwrap();
        assert_eq!(
            fields.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
            ["Host", "Connection", "Pragma", "Cache-Control", "User-Agent", "Upgrade", "Origin", "X-Raw", "x-raw", "Sec-WebSocket-Version", "Accept-Encoding", "Accept-Language", "Cookie", "Sec-WebSocket-Key", "Sec-WebSocket-Protocol"]
        );
        assert_eq!(fields[0].1, b"[::1]:8080");
        let default_port = handshake_fields(&Url::parse("https://example.test/").unwrap(), &RequestHeaders::default()).unwrap();
        assert_eq!(default_port[0].1, b"example.test");
    }
}
