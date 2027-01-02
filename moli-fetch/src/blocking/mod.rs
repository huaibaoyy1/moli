mod cache;
mod collectors;
mod priority;

use std::{net::IpAddr, str};

use anyhow::{Context, Result, anyhow};
use moli_cookie_jar::{
    NetworkCookieRequestContext, SharedBrowserCookieStore, StoredCookieQueryReport,
    StoredCookieSetReport, same_site_urls,
};
use moli_url::is_potentially_trustworthy_url;
use url::{Host, Url};

pub(crate) use self::cache::{
    CachedStreamingResponseLookup, cached_streaming_response_body_exceeds_response_limit,
    cached_streaming_response_is_stale, create_streaming_cache_body_writer_for_response_parts,
    finish_streaming_cached_response, load_cached_streaming_response_lookup,
    merge_cached_not_modified_streaming_response_lookup, next_followed_redirect_url_from_parts,
    next_redirect_url_from_parts, remove_cached_response, response_headers_forbid_cache_storage,
    validation_headers_for_cached_streaming_response_lookup,
};
pub use self::cache::{
    clear_http_cache, clear_http_cache_for_origin, clear_http_cache_root,
    clear_http_cache_root_for_origin, http_cache_stats, trim_http_cache,
};
pub(crate) use self::collectors::{
    RawStreamingResponseCollector, ResponseSink, StreamingCachePlan, log_request_completion,
};

use crate::{
    BrowserRequestMetadata, FetchConfig, NegotiatedHttpVersion, NetworkRequestExtraInfo,
    RedirectInfo, Request, RequestAuthScheme, RequestAuthTarget, ResponseHead,
    host_resolve::HostResolveOverrides,
};

const MAX_REDIRECTS: usize = 10;
// 普通请求按浏览器头值顺序协商，四种编码均由当前 HTTP 传输解码。
const DEFAULT_ACCEPT_ENCODING: &str = "gzip, deflate, br, zstd";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RequestHttpVersion {
    #[default]
    PreferHttp2,
    Http1Only,
}

#[derive(Debug)]
pub struct StreamingHtmlResponseStart {
    pub final_url: Url,
    pub status: u16,
    pub headers: Vec<(String, Vec<u8>)>,
    pub request_cookie_report: Option<StoredCookieQueryReport>,
    pub cookie_set_reports: Vec<StoredCookieSetReport>,
    pub redirected: bool,
    pub redirect_chain: Vec<RedirectInfo>,
    pub from_cache: bool,
    pub negotiated_http_version: Option<NegotiatedHttpVersion>,
    pub network_request_extra_info: Option<NetworkRequestExtraInfo>,
}

impl StreamingHtmlResponseStart {
    pub fn into_head(self) -> ResponseHead {
        ResponseHead {
            final_url: self.final_url,
            status: self.status,
            headers: self.headers,
            request_cookie_report: self.request_cookie_report,
            cookie_set_reports: self.cookie_set_reports,
            redirected: self.redirected,
            redirect_chain: self.redirect_chain,
            from_cache: self.from_cache,
            negotiated_http_version: self.negotiated_http_version,
        }
    }
}

pub use collectors::StreamingResponseCollector;

pub fn cookie_header_for_request(
    cookie_store: &SharedBrowserCookieStore,
    request_url: &Url,
    request_context: NetworkCookieRequestContext,
) -> Result<Option<String>> {
    let request_cookie_report =
        cookie_access_report_for_request(cookie_store, request_url, request_context)?;
    Ok(cookie_header_from_report(request_cookie_report.as_ref()))
}

pub(crate) fn cookie_access_report_for_request(
    cookie_store: &SharedBrowserCookieStore,
    request_url: &Url,
    request_context: NetworkCookieRequestContext,
) -> Result<Option<StoredCookieQueryReport>> {
    let mut cookie_store = cookie_store.lock();
    let report = cookie_store.cookie_access_report_for_request(request_url, request_context);
    Ok(
        (!report.included_cookies.is_empty() || !report.excluded_cookies.is_empty())
            .then_some(report),
    )
}

pub fn observe_cookie_access_report_for_request(
    cookie_store: &SharedBrowserCookieStore,
    request_url: &Url,
    request_context: NetworkCookieRequestContext,
) -> Result<Option<StoredCookieQueryReport>> {
    let mut cookie_store = cookie_store.lock();
    let report =
        cookie_store.observe_cookie_access_report_for_request(request_url, request_context);
    Ok(
        (!report.included_cookies.is_empty() || !report.excluded_cookies.is_empty())
            .then_some(report),
    )
}

pub(crate) fn cookie_header_from_report(
    report: Option<&StoredCookieQueryReport>,
) -> Option<String> {
    let report = report?;
    if report.included_cookies.is_empty() {
        return None;
    }
    Some(
        report
            .included_cookies
            .iter()
            .map(|entry| format!("{}={}", entry.cookie.name, entry.cookie.value))
            .collect::<Vec<_>>()
            .join("; "),
    )
}

#[cfg(any(test, feature = "test-support"))]
pub fn outgoing_request_headers(
    config: &FetchConfig,
    request: &Request,
    cookie_header: Option<&str>,
) -> Vec<(String, String)> {
    outgoing_request_headers_for_url(config, request, &request.url, cookie_header)
}

// String views used by observation and cache metadata are isomorphic byte
// projections. The transport itself keeps the encoded representation below.
pub(crate) fn outgoing_request_headers_for_url(
    config: &FetchConfig,
    request: &Request,
    request_url: &Url,
    cookie_header: Option<&str>,
) -> Vec<(String, String)> {
    outgoing_request_header_bytes_for_url(config, request, request_url, cookie_header)
        .to_byte_strings()
}

pub(crate) fn outgoing_request_header_bytes_for_url(
    config: &FetchConfig,
    request: &Request,
    request_url: &Url,
    cookie_header: Option<&str>,
) -> crate::RequestHeaders {
    let mut outgoing = crate::RequestHeaders::default();

    if let Some(cookie_header) = cookie_header {
        outgoing.push(("Cookie".to_owned(), cookie_header.as_bytes().to_vec()));
    }

    for (name, value) in config.default_request_headers() {
        if cookie_header.is_some() && name.eq_ignore_ascii_case("cookie") {
            continue;
        }
        outgoing.push((name.clone(), value.as_bytes().to_vec()));
    }

    for (name, value) in request.request_headers.iter() {
        if cookie_header.is_some() && name.eq_ignore_ascii_case("cookie") {
            continue;
        }
        outgoing.push((name.clone(), value.clone()));
    }

    // wreq 在任何 Range 请求上强制 identity；发送、观察和 Vary 统一使用这个值。
    if header_present(&outgoing, "range") {
        outgoing.retain(|(name, _)| !name.eq_ignore_ascii_case("accept-encoding"));
        outgoing.push(("Accept-Encoding".to_owned(), b"identity".to_vec()));
    } else if !header_present(&outgoing, "accept-encoding") {
        outgoing.push(("Accept-Encoding".to_owned(), DEFAULT_ACCEPT_ENCODING.as_bytes().to_vec()));
    }

    if request.has_browser_identity_override() {
        append_encoded_header_if_missing(
            &mut outgoing,
            "User-Agent",
            request.browser_identity(config).user_agent().to_owned(),
        );
    }

    append_browser_navigation_headers(&mut outgoing, config, request, request_url);
    append_browser_subresource_headers(&mut outgoing, config, request, request_url);
    append_browser_storage_access_header(&mut outgoing, request, request_url);

    if let Some(origin) = request_origin_header_value(request, request_url) {
        append_encoded_header_if_missing(&mut outgoing, "Origin", origin);
    }

    if !header_present(&outgoing, "referer")
        && let Some(referer) = referrer_header_value_for_request(request, request_url)
    {
        outgoing.push(("Referer".to_owned(), referer.into_bytes()));
    }

    if !header_present(&outgoing, "authorization")
        && let Some((username, password)) =
            request.preemptive_server_basic_auth_for_url(request_url)
    {
        // Basic auth is a deterministic request header. Sending it
        // preemptively lets streaming transports avoid an intermediate 401
        // retry body while Digest/NTLM/Negotiate stay on the buffered path.
        outgoing.push((
            "Authorization".to_owned(),
            format!("Basic {}", encode_basic_auth(username, password)).into_bytes(),
        ));
    }

    if let Some(auth) = request.auth()
        && auth.target == RequestAuthTarget::Server
        && auth.scheme == RequestAuthScheme::Basic
        && !header_present(&outgoing, "authorization")
    {
        outgoing.push((
            "Authorization".to_owned(),
            format!(
                "Basic {}",
                encode_basic_auth(&auth.username, &auth.password)
            )
            .into_bytes(),
        ));
    }

    outgoing
}

pub(crate) fn outgoing_request_header_bytes_for_url_with_auth(
    config: &FetchConfig,
    request: &Request,
    request_url: &Url,
    cookie_header: Option<&str>,
) -> Result<crate::RequestHeaders> {
    let mut outgoing =
        outgoing_request_header_bytes_for_url(config, request, request_url, cookie_header);
    if let Some(web_bot_auth) = config.web_bot_auth() {
        let mut signed_headers = outgoing.to_byte_strings();
        web_bot_auth
            .append_request_headers(&mut signed_headers, &request.method, request_url)
            .with_context(|| anyhow!("failed to sign web bot auth request for {request_url}"))?;
        outgoing = crate::RequestHeaders::from_byte_strings(&signed_headers)?;
    }
    Ok(outgoing)
}

pub(crate) fn network_request_extra_info_from_headers(
    config: &FetchConfig,
    outgoing_headers: &[(String, String)],
    cookie_report: Option<&StoredCookieQueryReport>,
) -> NetworkRequestExtraInfo {
    let mut headers = outgoing_headers.to_vec();
    append_header_if_missing(&mut headers, "User-Agent", config.user_agent().to_owned());
    NetworkRequestExtraInfo {
        headers,
        cookie_report: cookie_report.cloned().unwrap_or_default(),
    }
}

fn header_present<V>(headers: &[(String, V)], name: &str) -> bool {
    headers
        .iter()
        .any(|(header_name, _)| header_name.eq_ignore_ascii_case(name))
}

fn header_utf8_byte_string(value: &str) -> String {
    crate::headers::decode_http_header_bytes(value.as_bytes()).into_owned()
}

fn append_header_if_missing(headers: &mut Vec<(String, String)>, name: &str, value: String) {
    if !header_present(headers, name) {
        headers.push((name.to_owned(), header_utf8_byte_string(&value)));
    }
}

fn append_encoded_header_if_missing(
    headers: &mut crate::RequestHeaders,
    name: &str,
    value: String,
) {
    if !header_present(headers, name) {
        headers.push((name.to_owned(), value.into_bytes()));
    }
}

fn append_browser_navigation_headers(
    outgoing: &mut crate::RequestHeaders,
    config: &FetchConfig,
    request: &Request,
    request_url: &Url,
) {
    if !request.is_navigation_request() || !matches!(request_url.scheme(), "http" | "https") {
        return;
    }

    if matches!(request.cache_mode(), crate::RequestCacheMode::Bypass | crate::RequestCacheMode::NoStore) {
        append_encoded_header_if_missing(outgoing, "Pragma", "no-cache".to_owned());
        append_encoded_header_if_missing(outgoing, "Cache-Control", "no-cache".to_owned());
    }
    append_do_not_track_header(outgoing, request.browser_identity(config));

    append_encoded_header_if_missing(
        outgoing,
        "Accept",
        NAVIGATION_ACCEPT.to_owned(),
    );
    append_encoded_header_if_missing(
        outgoing,
        "Accept-Language",
        request
            .browser_identity(config)
            .accept_language()
            .to_owned(),
    );
    append_encoded_header_if_missing(outgoing, "Upgrade-Insecure-Requests", "1".to_owned());
    append_encoded_header_if_missing(outgoing, "Sec-Fetch-Mode", "navigate".to_owned());
    append_encoded_header_if_missing(
        outgoing,
        "Sec-Fetch-Dest",
        if request.is_subframe_navigation_request() {
            "iframe"
        } else {
            "document"
        }
        .to_owned(),
    );
    append_encoded_header_if_missing(
        outgoing,
        "Sec-Fetch-Site",
        request_sec_fetch_site(request, request_url),
    );

    if request.is_top_level_navigation_request() && request.cookie_context.initiator_url.is_none() {
        append_encoded_header_if_missing(outgoing, "Sec-Fetch-User", "?1".to_owned());
    }

    // Chrome 对重载与 POST 导航都要求重新验证缓存。
    if request.browser_navigation_kind() == crate::BrowserNavigationRequestKind::Reload || request.method.eq_ignore_ascii_case("POST") {
        append_encoded_header_if_missing(outgoing, "Cache-Control", "max-age=0".to_owned());
    }

    append_encoded_header_if_missing(outgoing, "Priority", "u=0, i".to_owned());

    append_browser_client_hints(outgoing, request.browser_identity(config));
}

/// Chrome 156 导航请求的 `Accept`（155 起含 `image/jxl`）；`<link rel=prefetch>` 也用它。
const NAVIGATION_ACCEPT: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,image/jxl,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7";

fn append_browser_subresource_headers(
    outgoing: &mut crate::RequestHeaders,
    config: &FetchConfig,
    request: &Request,
    request_url: &Url,
) {
    let Some(metadata) = request.browser_request_metadata() else {
        return;
    };
    if !matches!(request_url.scheme(), "http" | "https") {
        return;
    }

    if matches!(request.cache_mode(), crate::RequestCacheMode::Bypass | crate::RequestCacheMode::NoStore) {
        append_encoded_header_if_missing(outgoing, "Pragma", "no-cache".to_owned());
        append_encoded_header_if_missing(outgoing, "Cache-Control", "no-cache".to_owned());
    } else if request.cache_mode() == crate::RequestCacheMode::Validate {
        append_encoded_header_if_missing(outgoing, "Cache-Control", "max-age=0".to_owned());
    }

    match metadata {
        BrowserRequestMetadata::Audio
        | BrowserRequestMetadata::AudioWorklet
        | BrowserRequestMetadata::Beacon
        | BrowserRequestMetadata::EventSource
        | BrowserRequestMetadata::Fetch
        | BrowserRequestMetadata::Font
        | BrowserRequestMetadata::Image
        | BrowserRequestMetadata::JsonModule
        | BrowserRequestMetadata::Manifest
        | BrowserRequestMetadata::Ping
        | BrowserRequestMetadata::Prefetch
        | BrowserRequestMetadata::Script
        | BrowserRequestMetadata::ServiceWorker
        | BrowserRequestMetadata::SharedWorker
        | BrowserRequestMetadata::Style
        | BrowserRequestMetadata::StyleModule
        | BrowserRequestMetadata::TextTrack
        | BrowserRequestMetadata::Video
        | BrowserRequestMetadata::Worker
        | BrowserRequestMetadata::Xhr => {
            let accept = match metadata {
                BrowserRequestMetadata::Image => {
                    "image/jxl,image/avif,image/webp,image/apng,image/svg+xml,image/*,*/*;q=0.8"
                }
                BrowserRequestMetadata::EventSource => "text/event-stream",
                BrowserRequestMetadata::Style | BrowserRequestMetadata::StyleModule => "text/css,*/*;q=0.1",
                BrowserRequestMetadata::JsonModule => "application/json,*/*;q=0.5",
                BrowserRequestMetadata::Prefetch => NAVIGATION_ACCEPT,
                BrowserRequestMetadata::Manifest => "*/*",
                BrowserRequestMetadata::TextTrack => "text/vtt,*/*;q=0.1",
                _ => "*/*",
            };
            append_encoded_header_if_missing(outgoing, "Accept", accept.to_owned());
            append_encoded_header_if_missing(
                outgoing,
                "Accept-Language",
                request
                    .browser_identity(config)
                    .accept_language()
                    .to_owned(),
            );
            append_encoded_header_if_missing(
                outgoing,
                "Sec-Fetch-Site",
                request_sec_fetch_site(request, request_url),
            );
            append_do_not_track_header(outgoing, request.browser_identity(config));
            append_encoded_header_if_missing(
                outgoing,
                "Sec-Fetch-Mode",
                request.request_mode.as_ref().to_owned(),
            );
            let destination = match metadata {
                BrowserRequestMetadata::Audio => "audio",
                BrowserRequestMetadata::AudioWorklet => "audioworklet",
                BrowserRequestMetadata::Font => "font",
                BrowserRequestMetadata::Image => "image",
                BrowserRequestMetadata::JsonModule => "json",
                BrowserRequestMetadata::Manifest => "manifest",
                BrowserRequestMetadata::Script => "script",
                BrowserRequestMetadata::ServiceWorker => "serviceworker",
                BrowserRequestMetadata::SharedWorker => "sharedworker",
                BrowserRequestMetadata::Worker => "worker",
                BrowserRequestMetadata::Style | BrowserRequestMetadata::StyleModule => "style",
                BrowserRequestMetadata::TextTrack => "track",
                BrowserRequestMetadata::Video => "video",
                BrowserRequestMetadata::Beacon
                | BrowserRequestMetadata::EventSource
                | BrowserRequestMetadata::Fetch
                | BrowserRequestMetadata::Ping
                | BrowserRequestMetadata::Prefetch
                | BrowserRequestMetadata::Xhr => "empty",
            };
            append_encoded_header_if_missing(outgoing, "Sec-Fetch-Dest", destination.to_owned());
            if let Some(value) = priority::subresource_priority_header(request, metadata) {
                append_encoded_header_if_missing(outgoing, "Priority", value.to_owned());
            }
            if metadata == BrowserRequestMetadata::Prefetch { append_encoded_header_if_missing(outgoing, "Sec-Purpose", "prefetch".to_owned()); }
            if metadata == BrowserRequestMetadata::ServiceWorker && request.is_worker_main_script() { append_encoded_header_if_missing(outgoing, "Service-Worker", "script".to_owned()); }
            // Chrome 154 实测：CORS 预检、Worker 主脚本以及 Worker 内部发出的一切请求都不带 Client Hints。
            if !is_cors_preflight(request) && !request.is_worker_main_script() && !request.is_from_worker() {
                append_browser_client_hints(outgoing, request.browser_identity(config));
            }
        }
    }
}

fn request_origin_header_value(request: &Request, request_url: &Url) -> Option<String> {
    request.request_origin()?;
    if !matches!(request_url.scheme(), "http" | "https") {
        return None;
    }
    let safe_method =
        request.method.eq_ignore_ascii_case("GET") || request.method.eq_ignore_ascii_case("HEAD");
    // Chrome 154 实测：`crossorigin` 标签、模块与字体的 CORS 请求即使同源也带 Origin；fetch/XHR 同源 GET 不带。
    let element_cors = matches!(request.browser_request_metadata(), Some(BrowserRequestMetadata::Style | BrowserRequestMetadata::Script | BrowserRequestMetadata::Image | BrowserRequestMetadata::Font | BrowserRequestMetadata::JsonModule | BrowserRequestMetadata::StyleModule | BrowserRequestMetadata::AudioWorklet | BrowserRequestMetadata::Worker | BrowserRequestMetadata::SharedWorker | BrowserRequestMetadata::ServiceWorker));
    if safe_method
        && (request.request_mode != crate::RequestMode::Cors
            || !(element_cors || request.has_cross_origin_url(request_url)))
    {
        return None;
    }
    Some(request.serialized_origin())
}

/// 判断是否为浏览器自动发出的 CORS 预检；参数为请求，返回布尔，无错误。该头名禁止脚本设置，故可作唯一标志。
pub(crate) fn is_cors_preflight(request: &Request) -> bool {
    request.method.eq_ignore_ascii_case("OPTIONS") && header_present(&request.request_headers, "access-control-request-method")
}

/// 仅当身份声明 `navigator.doNotTrack === "1"` 时补 `DNT: 1`，与页面可见值保持一致；参数为出站头与身份，无返回值和错误。
fn append_do_not_track_header(outgoing: &mut crate::RequestHeaders, identity: &moli_browser_profile::BrowserIdentityProfile) {
    if identity.do_not_track() { append_encoded_header_if_missing(outgoing, "DNT", "1".to_owned()); }
}

fn append_browser_client_hints(
    outgoing: &mut crate::RequestHeaders,
    identity: &moli_browser_profile::BrowserIdentityProfile,
) {
    let Some(sec_ch_ua) = identity.sec_ch_ua_value() else {
        return;
    };
    append_encoded_header_if_missing(outgoing, "Sec-CH-UA", sec_ch_ua);
    append_encoded_header_if_missing(
        outgoing,
        "Sec-CH-UA-Mobile",
        if identity.mobile() { "?1" } else { "?0" }.to_owned(),
    );
    append_encoded_header_if_missing(
        outgoing,
        "Sec-CH-UA-Platform",
        format!("\"{}\"", identity.platform()),
    );
}

fn append_browser_storage_access_header(
    outgoing: &mut crate::RequestHeaders,
    request: &Request,
    request_url: &Url,
) {
    if request.credentials_mode != crate::RequestCredentialsMode::Include
        || (!request.is_navigation_request() && request.browser_request_metadata().is_none())
        || !matches!(request_url.scheme(), "http" | "https")
        || !is_potentially_trustworthy_url(request_url)
    {
        return;
    }

    let Some(site_for_cookies) = request.cookie_context.browser_context.site_basis_url() else {
        return;
    };
    if same_site_urls(site_for_cookies, request_url, true) {
        return;
    }

    // Chromium reports `active` whenever a third-party, credentialed request
    // has unpartitioned cookie access, even when no cookie happens to match.
    // Moli does not currently expose a third-party-cookie blocking mode,
    // so its network cookie policy has the same effective state. If such a
    // blocker is added, this value must be derived from that policy instead.
    append_encoded_header_if_missing(outgoing, "Sec-Fetch-Storage-Access", "active".to_owned());
}

fn request_sec_fetch_site(request: &Request, request_url: &Url) -> String {
    if request.is_navigation_request() && request.cookie_context.initiator_url.is_none() {
        return "none".to_owned();
    }
    let Some(origin) = request.request_origin() else {
        return "none".to_owned();
    };
    let Ok(initiator_url) = Url::parse(origin.ascii_serialization()) else {
        return "cross-site".to_owned();
    };
    let urls = request.url_list(request_url);
    if !urls.has_cross_origin_url(origin) {
        "same-origin".to_owned()
    } else if urls.has_cross_site_url(&initiator_url) {
        "cross-site".to_owned()
    } else {
        "same-site".to_owned()
    }
}

fn referrer_header_value_for_request(request: &Request, request_url: &Url) -> Option<String> {
    if !request.infers_referrer_from_initiator() {
        return None;
    }
    let referrer_url = request.cookie_context.initiator_url.as_ref()?;
    let (referrer_policy, document_referrer_policy) = request
        .subresource_request_metadata()
        .map(|metadata| {
            (
                metadata.referrer_policy.as_deref(),
                metadata.document_referrer_policy.as_deref(),
            )
        })
        .unwrap_or((request.navigation_referrer_policy(), None));
    // 重定向逐跳计算：某一跳已缩成只有来源或为空，后面即使转回同源也不恢复完整地址。
    let mut referrer_url = referrer_url.clone();
    for redirect in request
        .redirect_chain()
        .iter()
        .filter(|redirect| !matches!(redirect.source, crate::RedirectSource::Internal))
    {
        let value = crate::referrer_value(
            &referrer_url,
            &redirect.from_url,
            referrer_policy,
            document_referrer_policy,
        )?;
        referrer_url = Url::parse(&value).ok()?;
    }
    crate::referrer_header_value(
        &referrer_url,
        request_url,
        referrer_policy,
        document_referrer_policy,
    )
}

pub(crate) fn store_response_cookies(
    cookie_store: &SharedBrowserCookieStore,
    response_url: &Url,
    headers: &[(String, Vec<u8>)],
    request_context: &NetworkCookieRequestContext,
) -> Result<Vec<StoredCookieSetReport>> {
    let mut cookie_store = cookie_store.lock();
    Ok(cookie_store.store_response_headers_with_context_reports(
        response_url,
        headers,
        request_context,
    ))
}

pub(crate) fn proxy_header_authorization(request: &Request) -> Option<String> {
    request
        .auth()
        .filter(|auth| auth.target == RequestAuthTarget::ProxyHeader)
        .map(|auth| {
            format!(
                "Basic {}",
                encode_basic_auth(&auth.username, &auth.password)
            )
        })
}

pub(crate) fn enforce_request_target_address_policy(
    config: &FetchConfig,
    request_url: &Url,
) -> Result<()> {
    if !config.block_private_networks() && config.block_cidrs().is_empty() {
        return Ok(());
    }

    let Some(host) = request_url.host() else {
        return Ok(());
    };
    let host_text = request_url
        .host_str()
        .expect("a parsed URL host must have text");
    let port = request_url
        .port_or_known_default()
        .ok_or_else(|| anyhow!("could not determine port for request url `{request_url}`"))?;

    let policy = config.network_address_policy();
    if let Some(addresses) =
        resolve_host_resolve_override_ips(config.http_host_resolve(), host_text, port)?
    {
        return policy.check_addresses(&addresses, request_url.as_str());
    }

    match host {
        Host::Ipv4(address) => policy.check_address(IpAddr::V4(address), request_url.as_str()),
        Host::Ipv6(address) => policy.check_address(IpAddr::V6(address), request_url.as_str()),
        Host::Domain(_) => Ok(()),
    }
}

pub(crate) fn resolve_host_resolve_override_ips(
    entries: &[String],
    host: &str,
    port: u16,
) -> Result<Option<Vec<IpAddr>>> {
    Ok(HostResolveOverrides::parse(entries)?
        .addresses_for(host, port)
        .map(<[IpAddr]>::to_vec))
}

pub(crate) fn encode_basic_auth(username: &str, password: &str) -> String {
    encode_base64(format!("{username}:{password}").as_bytes())
}

pub(crate) fn encode_base64(bytes: &[u8]) -> String {
    const BASE64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        let word = ((b0 as u32) << 16) | ((b1 as u32) << 8) | (b2 as u32);
        out.push(BASE64[((word >> 18) & 0x3f) as usize] as char);
        out.push(BASE64[((word >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            BASE64[((word >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64[(word & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RequestMode;

    fn url(value: &str) -> Url {
        Url::parse(value).expect("valid URL")
    }

    fn header_value(headers: &[(String, String)], name: &str) -> Option<String> {
        headers
            .iter()
            .find(|(header_name, _)| header_name.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.clone())
    }

    fn redirect(from_url: &Url, to_url: &Url) -> RedirectInfo {
        RedirectInfo {
            source: crate::RedirectSource::Network,
            from_url: from_url.clone(),
            to_url: to_url.clone(),
            status: 302,
            headers: Vec::new(),
            network_extra_info_available: true,
            request_extra_info: None,
            response_extra_info: None,
            redirect_has_extra_info: true,
            request_cookie_report: None,
            cookie_set_reports: Vec::new(),
            from_cache: false,
            negotiated_http_version: None,
        }
    }

    #[test]
    fn browser_subresource_origin_header_is_method_mode_and_origin_aware() {
        struct Case {
            name: &'static str,
            method: &'static str,
            mode: RequestMode,
            initiator: Option<&'static str>,
            request_url: &'static str,
            expected: Option<&'static str>,
        }

        let cases = [
            Case {
                name: "same-origin CORS GET",
                method: "GET",
                mode: RequestMode::Cors,
                initiator: Some("https://app.test/page"),
                request_url: "https://app.test/data",
                expected: None,
            },
            Case {
                name: "same-origin CORS HEAD",
                method: "HEAD",
                mode: RequestMode::Cors,
                initiator: Some("https://app.test/page"),
                request_url: "https://app.test/data",
                expected: None,
            },
            Case {
                name: "same-origin CORS POST",
                method: "POST",
                mode: RequestMode::Cors,
                initiator: Some("https://app.test/page"),
                request_url: "https://app.test/data",
                expected: Some("https://app.test"),
            },
            Case {
                name: "cross-origin CORS GET",
                method: "GET",
                mode: RequestMode::Cors,
                initiator: Some("https://app.test/page"),
                request_url: "https://api.test/data",
                expected: Some("https://app.test"),
            },
            Case {
                name: "cross-origin CORS HEAD",
                method: "HEAD",
                mode: RequestMode::Cors,
                initiator: Some("https://app.test/page"),
                request_url: "https://api.test/data",
                expected: Some("https://app.test"),
            },
            Case {
                name: "cross-origin no-CORS GET",
                method: "GET",
                mode: RequestMode::NoCors,
                initiator: Some("https://app.test/page"),
                request_url: "https://api.test/data",
                expected: None,
            },
            Case {
                name: "same-origin no-CORS POST",
                method: "POST",
                mode: RequestMode::NoCors,
                initiator: Some("https://app.test/page"),
                request_url: "https://app.test/beacon",
                expected: Some("https://app.test"),
            },
            Case {
                name: "opaque initiator POST",
                method: "POST",
                mode: RequestMode::Cors,
                initiator: Some("data:text/html,opaque"),
                request_url: "https://api.test/data",
                expected: Some("null"),
            },
            Case {
                name: "missing initiator POST",
                method: "POST",
                mode: RequestMode::Cors,
                initiator: None,
                request_url: "https://api.test/data",
                expected: Some("null"),
            },
        ];

        let config = FetchConfig::default();
        for case in cases {
            let request_url = url(case.request_url);
            let mut request = Request::new(case.method, case.request_url, None, Vec::new())
                .unwrap()
                .with_request_origin(moli_url::WebOrigin::Opaque)
                .with_request_mode(case.mode)
                .with_browser_request_metadata(BrowserRequestMetadata::Fetch);
            if let Some(initiator) = case.initiator {
                request = request
                    .with_initiator_url(&url(initiator))
                    .with_request_origin(moli_url::WebOrigin::from_url(&url(initiator)));
            }

            let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);
            assert_eq!(
                header_value(&headers, "origin").as_deref(),
                case.expected,
                "{}",
                case.name
            );
        }
    }

    #[test]
    fn explicit_origin_header_is_preserved() {
        let config = FetchConfig::default();
        let request_url = url("https://app.test/data");
        let request = Request::new(
            "POST",
            request_url.as_str(),
            None,
            vec![("oRiGiN".to_owned(), "https://explicit.test".to_owned())],
        )
        .unwrap()
        .with_initiator_url(&url("https://app.test/page"))
        .with_request_origin(moli_url::WebOrigin::from_url(&url("https://app.test/page")))
        .with_browser_request_metadata(BrowserRequestMetadata::Xhr);

        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);
        assert_eq!(
            headers
                .iter()
                .filter(|(name, _)| name.eq_ignore_ascii_case("origin"))
                .map(|(_, value)| value.as_str())
                .collect::<Vec<_>>(),
            vec!["https://explicit.test"]
        );
    }

    #[test]
    fn opaque_request_origin_is_cross_origin_and_sends_only_explicit_referrers() {
        let config = FetchConfig::default();
        let request_url = url("https://app.test/data");
        let request = Request::new("GET", request_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&url("https://app.test/sandboxed-frame"))
            .with_request_origin(moli_url::WebOrigin::Opaque)
            .with_browser_request_metadata(BrowserRequestMetadata::Fetch);

        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);

        assert_eq!(header_value(&headers, "origin").as_deref(), Some("null"));
        assert_eq!(
            header_value(&headers, "sec-fetch-site").as_deref(),
            Some("cross-site")
        );
        // Chrome 实测：沙箱、`data:` 页面自己发的请求不带来源，样式表与模块仍带自己的地址。
        assert_eq!(header_value(&headers, "referer"), None);
        let request = request.with_referrer_url(&url("https://app.test/style.css"));
        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);
        assert_eq!(
            header_value(&headers, "referer").as_deref(),
            Some("https://app.test/style.css")
        );
    }

    #[test]
    fn post_navigation_without_an_initiator_serializes_opaque_origin() {
        let config = FetchConfig::default();
        let request_url = url("https://app.test/submit");
        let request = Request::new("POST", request_url.as_str(), None, Vec::new())
            .unwrap()
            .with_request_origin(moli_url::WebOrigin::Opaque)
            .with_top_level_navigation_cookie_context();

        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);
        assert_eq!(header_value(&headers, "origin").as_deref(), Some("null"));
        assert_eq!(
            header_value(&headers, "sec-fetch-site").as_deref(),
            Some("none")
        );
    }

    #[test]
    fn browser_subresource_origin_uses_redirect_target_url() {
        let config = FetchConfig::default();
        let initiator_url = url("http://app.test/page");
        let original_url = url("http://app.test/redirect");
        let redirected_url = url("http://api.test/data");
        let request = Request::new("GET", original_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&initiator_url)
            .with_request_origin(moli_url::WebOrigin::from_url(&initiator_url))
            .with_browser_request_metadata(BrowserRequestMetadata::Fetch);
        let redirect_chain = vec![redirect(&original_url, &redirected_url)];
        let request = request.with_redirect_chain(redirect_chain);

        let headers = outgoing_request_headers_for_url(&config, &request, &redirected_url, None);

        assert_eq!(
            header_value(&headers, "origin"),
            Some("http://app.test".to_owned())
        );
        assert_eq!(
            header_value(&headers, "sec-fetch-site"),
            Some("cross-site".to_owned())
        );
    }

    #[test]
    fn browser_subresource_origin_uses_blob_initiator_tuple_origin() {
        let config = FetchConfig::default();
        let initiator_url = url("blob:https://flights.ctrip.com/1");
        let request_url = url("https://m.ctrip.com/restapi/soa2/20589/SaveTraceInfo");
        let request = Request::new(
            "POST",
            request_url.as_str(),
            Some(String::new()),
            Vec::new(),
        )
        .unwrap()
        .with_initiator_url(&initiator_url)
        .with_request_origin(moli_url::WebOrigin::from_url(&initiator_url))
        .with_browser_request_metadata(BrowserRequestMetadata::Xhr);

        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);

        assert_eq!(
            header_value(&headers, "origin"),
            Some("https://flights.ctrip.com".to_owned())
        );
        assert_eq!(
            header_value(&headers, "sec-fetch-site"),
            Some("same-site".to_owned())
        );
    }

    #[test]
    fn browser_subresource_origin_serializes_null_after_cross_site_redirect() {
        let config = FetchConfig::default();
        let initiator_url = url("http://app.test/page");
        let original_url = url("http://api.test/redirect");
        let redirected_url = url("http://app.test/data");
        let request = Request::new("GET", original_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&initiator_url)
            .with_request_origin(moli_url::WebOrigin::from_url(&initiator_url))
            .with_browser_request_metadata(BrowserRequestMetadata::Fetch);
        let redirect_chain = vec![redirect(&original_url, &redirected_url)];
        let request = request.with_redirect_chain(redirect_chain);

        let headers = outgoing_request_headers_for_url(&config, &request, &redirected_url, None);

        assert_eq!(header_value(&headers, "origin"), Some("null".to_owned()));
        assert_eq!(
            header_value(&headers, "sec-fetch-site"),
            Some("cross-site".to_owned())
        );
    }

    #[test]
    fn browser_subresource_origin_serializes_null_after_same_site_redirect_chain() {
        let config = FetchConfig::default();
        let initiator_url = url("http://app.test:8000/page");
        let original_url = url("http://app.test:8000/redirect");
        let intermediate_url = url("http://app.test:8001/redirect");
        let final_url = url("http://app.test:8000/data");
        let request = Request::new("GET", original_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&initiator_url)
            .with_request_origin(moli_url::WebOrigin::from_url(&initiator_url))
            .with_browser_request_metadata(BrowserRequestMetadata::Fetch);
        let redirect_chain = vec![
            redirect(&original_url, &intermediate_url),
            redirect(&intermediate_url, &final_url),
        ];
        let request = request.with_redirect_chain(redirect_chain);

        let headers = outgoing_request_headers_for_url(&config, &request, &final_url, None);

        assert_eq!(header_value(&headers, "origin"), Some("null".to_owned()));
        assert_eq!(
            header_value(&headers, "sec-fetch-site"),
            Some("same-site".to_owned())
        );
    }

    #[test]
    fn browser_subresource_origin_serializes_null_after_cross_site_redirect_chain_returns_to_origin()
     {
        let config = FetchConfig::default();
        let initiator_url = url("http://app.test/page");
        let original_url = url("http://app.test/redirect");
        let cross_site_url = url("http://cross.test/redirect");
        let final_url = url("http://app.test/data");
        let request = Request::new("GET", original_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&initiator_url)
            .with_request_origin(moli_url::WebOrigin::from_url(&initiator_url))
            .with_browser_request_metadata(BrowserRequestMetadata::Fetch);
        let redirect_chain = vec![
            redirect(&original_url, &cross_site_url),
            redirect(&cross_site_url, &final_url),
        ];
        let request = request.with_redirect_chain(redirect_chain);

        let headers = outgoing_request_headers_for_url(&config, &request, &final_url, None);

        assert_eq!(header_value(&headers, "origin"), Some("null".to_owned()));
        assert_eq!(
            header_value(&headers, "sec-fetch-site"),
            Some("cross-site".to_owned())
        );
    }

    #[test]
    fn browser_subresource_origin_serializes_null_after_cross_site_redirect_chain_stays_cross_site()
    {
        let config = FetchConfig::default();
        let initiator_url = url("http://app.test/page");
        let original_url = url("http://app.test/redirect");
        let cross_site_redirect_url = url("http://cross.test/redirect");
        let final_url = url("http://api.test/data");
        let request = Request::new("GET", original_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&initiator_url)
            .with_request_origin(moli_url::WebOrigin::from_url(&initiator_url))
            .with_browser_request_metadata(BrowserRequestMetadata::Fetch);
        let redirect_chain = vec![
            redirect(&original_url, &cross_site_redirect_url),
            redirect(&cross_site_redirect_url, &final_url),
        ];
        let request = request.with_redirect_chain(redirect_chain);

        let headers = outgoing_request_headers_for_url(&config, &request, &final_url, None);

        assert_eq!(header_value(&headers, "origin"), Some("null".to_owned()));
        assert_eq!(
            header_value(&headers, "sec-fetch-site"),
            Some("cross-site".to_owned())
        );
    }

    #[test]
    fn origin_header_does_not_require_browser_metadata() {
        let config = FetchConfig::default();
        let initiator = url("https://app.test/page");
        for (method, target, mode, expected) in [
            (
                "GET",
                "https://cdn.test/script.js",
                RequestMode::Cors,
                Some("https://app.test"),
            ),
            (
                "HEAD",
                "https://cdn.test/script.js",
                RequestMode::Cors,
                Some("https://app.test"),
            ),
            ("GET", "https://app.test/script.js", RequestMode::Cors, None),
            (
                "GET",
                "https://cdn.test/script.js",
                RequestMode::NoCors,
                None,
            ),
            (
                "POST",
                "https://app.test/data",
                RequestMode::NoCors,
                Some("https://app.test"),
            ),
        ] {
            let request = Request::new(method, target, None, Vec::new())
                .unwrap()
                .with_initiator_url(&initiator)
                .with_request_origin(moli_url::WebOrigin::from_url(&initiator))
                .with_request_mode(mode);
            assert_eq!(request.browser_request_metadata(), None);
            let headers = outgoing_request_headers_for_url(&config, &request, &request.url, None);
            assert_eq!(
                header_value(&headers, "origin").as_deref(),
                expected,
                "{method} {target} {mode:?}"
            );
        }
    }

    #[test]
    fn browser_subresource_sec_fetch_mode_uses_request_mode() {
        let config = FetchConfig::default();
        let request_url = url("https://app.test/assets/script.js");
        let request = Request::new("GET", request_url.as_str(), None, Vec::new())
            .unwrap()
            .with_request_mode(RequestMode::NoCors)
            .with_initiator_url(&url("https://app.test/page"))
            .with_request_origin(moli_url::WebOrigin::from_url(&url("https://app.test/page")))
            .with_browser_request_metadata(BrowserRequestMetadata::Fetch);

        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);

        assert_eq!(
            header_value(&headers, "sec-fetch-mode"),
            Some("no-cors".to_owned())
        );
    }

    #[test]
    fn subframe_navigation_uses_document_headers_without_top_level_activation() {
        let config = FetchConfig::default();
        let request_url = url("https://frame.test/challenge");
        let request = Request::new("GET", request_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&url("https://page.test/"))
            .with_request_origin(moli_url::WebOrigin::from_url(&url("https://page.test/")))
            .with_subframe_navigation_cookie_context();

        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);

        assert_eq!(
            header_value(&headers, "sec-fetch-mode").as_deref(),
            Some("navigate")
        );
        assert_eq!(
            header_value(&headers, "sec-fetch-dest").as_deref(),
            Some("iframe")
        );
        assert_eq!(
            header_value(&headers, "sec-fetch-site").as_deref(),
            Some("cross-site")
        );
        assert_eq!(header_value(&headers, "sec-fetch-user"), None);
        assert_eq!(
            header_value(&headers, "sec-fetch-storage-access").as_deref(),
            Some("active")
        );
        assert!(header_value(&headers, "accept").is_some());
        assert!(header_value(&headers, "sec-ch-ua").is_some());
    }

    /// 脚本发起的顶层导航按发起文档的来源策略计算 `Referer`；宿主（浏览器）发起的导航没有 initiator，
    /// 不发 `Referer`，`Sec-Fetch-Site: none` 且带 `Sec-Fetch-User: ?1`。
    #[test]
    fn top_level_navigation_referrer_follows_initiator_policy_or_browser_initiation() {
        let config = FetchConfig::default();
        let initiator = url("https://page.test/path?q=1");
        let navigation = |target: &str, policy: Option<&str>| {
            let request_url = url(target);
            let request = Request::new("GET", request_url.as_str(), None, Vec::new())
                .unwrap()
                .with_top_level_navigation_cookie_context()
                .with_initiator_url(&initiator)
                .with_request_origin(moli_url::WebOrigin::from_url(&initiator))
                .with_navigation_referrer_policy(policy.map(str::to_owned));
            outgoing_request_headers_for_url(&config, &request, &request_url, None)
        };
        let default = navigation("https://page.test/next", None);
        assert_eq!(header_value(&default, "referer").as_deref(), Some("https://page.test/path?q=1"));
        assert_eq!(header_value(&default, "sec-fetch-site").as_deref(), Some("same-origin"));
        assert_eq!(header_value(&default, "sec-fetch-user"), None);
        assert_eq!(header_value(&navigation("https://other.test/", None), "referer").as_deref(), Some("https://page.test/"));
        assert_eq!(header_value(&navigation("https://page.test/next", Some("no-referrer")), "referer"), None);
        assert_eq!(header_value(&navigation("https://page.test/next", Some("origin")), "referer").as_deref(), Some("https://page.test/"));

        let request_url = url("https://page.test/typed");
        let typed = Request::new("GET", request_url.as_str(), None, Vec::new())
            .unwrap()
            .with_top_level_navigation_cookie_context()
            .with_request_origin(moli_url::WebOrigin::Opaque);
        let typed = outgoing_request_headers_for_url(&config, &typed, &request_url, None);
        assert_eq!(header_value(&typed, "referer"), None);
        assert_eq!(header_value(&typed, "sec-fetch-site").as_deref(), Some("none"));
        assert_eq!(header_value(&typed, "sec-fetch-user").as_deref(), Some("?1"));
    }

    #[test]
    fn redirected_referrer_stays_trimmed_after_a_cross_origin_hop() {
        let initiator = url("https://page.test/path");
        let back = url("https://page.test/back");
        for (first, policy, expected) in [
            ("https://other.test/a", None, Some("https://page.test/")),
            ("https://page.test/a", None, Some("https://page.test/path")),
            ("https://other.test/a", Some("unsafe-url"), Some("https://page.test/path")),
            ("https://other.test/a", Some("same-origin"), None),
        ] {
            let request = Request::new("GET", first, None, Vec::new())
                .unwrap()
                .with_top_level_navigation_cookie_context()
                .with_initiator_url(&initiator)
                .with_request_origin(moli_url::WebOrigin::from_url(&initiator))
                .with_navigation_referrer_policy(policy.map(str::to_owned))
                .with_redirect_chain(vec![redirect(&url(first), &back)]);
            let headers =
                outgoing_request_headers_for_url(&FetchConfig::default(), &request, &back, None);
            assert_eq!(
                header_value(&headers, "referer").as_deref(),
                expected,
                "{first} {policy:?}"
            );
        }
    }

    /// DNT 只在身份声明时发送；缺省身份与页面 `navigator.doNotTrack === null` 一致，不发该头。
    #[test]
    fn do_not_track_header_follows_browser_identity() {
        let request_url = url("https://page.test/");
        let navigation = Request::new("GET", request_url.as_str(), None, Vec::new()).unwrap().with_top_level_navigation_cookie_context();
        let mut config = FetchConfig::default();
        assert_eq!(header_value(&outgoing_request_headers_for_url(&config, &navigation, &request_url, None), "dnt"), None);
        config.set_browser_identity(moli_browser_profile::BrowserIdentityProfile::default().with_do_not_track(true));
        assert_eq!(header_value(&outgoing_request_headers_for_url(&config, &navigation, &request_url, None), "dnt").as_deref(), Some("1"));
    }

    /// 对照 Chrome 154：POST 导航带 max-age=0；样式/JSON 模块的 Accept；预检与 Worker 主脚本不带 Client Hints。
    #[test]
    fn request_header_values_match_measured_chrome_154() {
        let config = FetchConfig::default();
        let request_url = url("https://page.test/a");
        let headers = |request: Request| outgoing_request_headers_for_url(&config, &request, &request_url, None);
        let request = |method: &str, extra: Vec<(String, String)>| Request::new(method, request_url.as_str(), None, extra).unwrap();
        let post = headers(request("POST", Vec::new()).with_top_level_navigation_cookie_context());
        assert_eq!(header_value(&post, "cache-control").as_deref(), Some("max-age=0"));
        let get = headers(request("GET", Vec::new()).with_top_level_navigation_cookie_context());
        assert_eq!(header_value(&get, "cache-control"), None);
        for (kind, accept) in [(BrowserRequestMetadata::Style, "text/css,*/*;q=0.1"), (BrowserRequestMetadata::StyleModule, "text/css,*/*;q=0.1"), (BrowserRequestMetadata::JsonModule, "application/json,*/*;q=0.5"), (BrowserRequestMetadata::Script, "*/*")] {
            assert_eq!(header_value(&headers(request("GET", Vec::new()).with_browser_request_metadata(kind)), "accept").as_deref(), Some(accept));
        }
        let preflight = headers(request("OPTIONS", vec![("Access-Control-Request-Method".into(), "PUT".into())]).with_browser_request_metadata(BrowserRequestMetadata::Fetch));
        assert_eq!(header_value(&preflight, "sec-ch-ua"), None);
        assert_eq!(header_value(&headers(request("GET", Vec::new()).with_request_mode(crate::RequestMode::SameOrigin).with_browser_request_metadata(BrowserRequestMetadata::Worker)), "sec-ch-ua"), None);
        assert_eq!(header_value(&headers(request("GET", Vec::new()).with_browser_request_metadata(BrowserRequestMetadata::Fetch).with_worker_client(true)), "sec-ch-ua"), None);
        let service_worker = headers(request("GET", Vec::new()).with_request_mode(crate::RequestMode::SameOrigin).with_cache_mode(crate::RequestCacheMode::Validate).with_browser_request_metadata(BrowserRequestMetadata::ServiceWorker));
        for (name, value) in [("service-worker", "script"), ("cache-control", "max-age=0"), ("sec-fetch-dest", "serviceworker"), ("sec-fetch-mode", "same-origin"), ("priority", "u=4, i")] { assert_eq!(header_value(&service_worker, name).as_deref(), Some(value), "{name}"); }
        assert_eq!(header_value(&headers(request("GET", Vec::new()).with_browser_request_metadata(BrowserRequestMetadata::Prefetch)), "sec-purpose").as_deref(), Some("prefetch"));
        assert!(header_value(&headers(request("GET", Vec::new()).with_browser_request_metadata(BrowserRequestMetadata::Fetch)), "sec-ch-ua").is_some());
    }

    #[test]
    fn configured_proxy_bearer_token_is_not_an_origin_header() {
        let mut config = FetchConfig::default();
        config.set_proxy_options(
            Some("http://proxy.test:8080".to_owned()),
            Some("secret".to_owned()),
        );
        let request = Request::get("http://example.test/").unwrap();

        let headers = outgoing_request_headers_for_url(&config, &request, &request.url, None);

        assert!(!header_present(&headers, "proxy-authorization"));
    }

    #[test]
    fn third_party_credentialed_request_reports_active_storage_access() {
        let config = FetchConfig::default();
        let request_url = url("https://frame.test/challenge-response");
        let request = Request::new("POST", request_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&url("https://frame.test/challenge"))
            .with_request_origin(moli_url::WebOrigin::from_url(&url(
                "https://frame.test/challenge",
            )))
            .with_site_for_cookies_url(&url("https://page.test/"))
            .with_browser_request_metadata(BrowserRequestMetadata::Fetch)
            .with_credentials_mode(crate::RequestCredentialsMode::Include)
            .with_request_mode(crate::RequestMode::Cors);

        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);

        assert_eq!(
            header_value(&headers, "sec-fetch-site").as_deref(),
            Some("same-origin")
        );
        assert_eq!(
            header_value(&headers, "sec-fetch-storage-access").as_deref(),
            Some("active")
        );
    }

    #[test]
    fn third_party_same_origin_credentials_mode_omits_storage_access() {
        let config = FetchConfig::default();
        let request_url = url("https://frame.test/challenge-response");
        let request = Request::new("POST", request_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&url("https://frame.test/challenge"))
            .with_request_origin(moli_url::WebOrigin::from_url(&url(
                "https://frame.test/challenge",
            )))
            .with_site_for_cookies_url(&url("https://page.test/"))
            .with_browser_request_metadata(BrowserRequestMetadata::Xhr)
            .with_credentials_mode(crate::RequestCredentialsMode::SameOrigin)
            .with_request_mode(crate::RequestMode::Cors);

        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);

        assert_eq!(
            header_value(&headers, "sec-fetch-site").as_deref(),
            Some("same-origin")
        );
        assert_eq!(header_value(&headers, "sec-fetch-storage-access"), None);
    }

    #[test]
    fn untrustworthy_request_omits_storage_access() {
        let config = FetchConfig::default();
        let request_url = url("http://frame.test/challenge-response");
        let request = Request::new("POST", request_url.as_str(), None, Vec::new())
            .unwrap()
            .with_initiator_url(&url("http://frame.test/challenge"))
            .with_request_origin(moli_url::WebOrigin::from_url(&url(
                "http://frame.test/challenge",
            )))
            .with_site_for_cookies_url(&url("http://page.test/"))
            .with_browser_request_metadata(BrowserRequestMetadata::Xhr)
            .with_credentials_mode(crate::RequestCredentialsMode::Include);

        let headers = outgoing_request_headers_for_url(&config, &request, &request_url, None);

        assert_eq!(header_value(&headers, "sec-fetch-storage-access"), None);
    }
}
