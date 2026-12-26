//! Chromium 系请求头：默认值、按资源类型的线上顺序、头名大小写与协议差异。
//!
//! 顺序表以真 Chrome 154 实测为准。
use crate::blink_order;
use crate::origin_gate::OriginGate;
use anyhow::{Context, Result};
use std::collections::HashSet;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use url::{Host, Url};
use wreq::header::{ACCEPT_ENCODING, ACCESS_CONTROL_REQUEST_METHOD, CACHE_CONTROL, CONNECTION, CONTENT_LENGTH, HOST, HeaderMap, HeaderName, HeaderValue, ORIGIN, OrigHeaderMap, PRAGMA};
use wreq_proto::ext::OnPreserveHeaderCallback;

/// 请求扮演的资源类型，决定默认头的取值与顺序。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ResourceType {
    /// 地址栏或链接打开的页面。
    #[default]
    Document,
    /// 页面脚本里的 `fetch()`。
    Fetch,
    /// 页面脚本里的 `XMLHttpRequest`（axios、jQuery）；仅自定义头的排列与 `Fetch` 有别。
    Xhr,
    /// WebSocket 握手；由 WebSocket 接口内部使用，不是 `resourceType` 的可选值。
    WebSocket,
}

impl ResourceType {
    /// 是否由页面脚本发起。
    pub(crate) fn is_script(self) -> bool {
        matches!(self, Self::Fetch | Self::Xhr)
    }
}

/// 表内占位：自定义头与未列出的头按原有先后放在此处。
const EXTRA: &str = "*";

const NAVIGATION: &[&str] = &[
    "Content-Length", "Pragma", "Cache-Control", "sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-full-version", "sec-ch-ua-arch",
    "sec-ch-ua-platform", "sec-ch-ua-platform-version", "sec-ch-ua-model", "sec-ch-ua-bitness", "sec-ch-ua-wow64",
    "sec-ch-ua-full-version-list", "sec-ch-ua-form-factors", "DNT", "Upgrade-Insecure-Requests", EXTRA, "User-Agent", "Origin",
    "Accept", "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-User", "Sec-Fetch-Dest", "Sec-Fetch-Storage-Access", "Referer",
    "Accept-Encoding", "Accept-Language", "Cookie", "Priority",
];
/// 页面脚本请求：散列表之前的头。
const PAGE_HEAD: &[&str] = &["Content-Length", "Pragma", "Cache-Control"];
/// 页面脚本请求：浏览器在用户的头之后依次插入散列表的头。
const PAGE_HINTS: &[&str] = &[
    "sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-arch", "sec-ch-ua-platform", "sec-ch-ua-platform-version", "sec-ch-ua-model",
    "sec-ch-ua-full-version", "sec-ch-ua-full-version-list", "sec-ch-ua-bitness", "sec-ch-ua-wow64", "sec-ch-ua-form-factors",
    "User-Agent", "DNT",
];
/// 页面脚本请求：离开页面后由网络层追加的头。
const PAGE_TAIL: &[&str] = &[
    "Accept", "Origin", "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-Dest", "Sec-Fetch-Storage-Access", "Referer",
    "Accept-Encoding", "Accept-Language", "Cookie", "Range", "Priority",
];
const EVENT_SOURCE: &[&str] = &[
    "Pragma", "Cache-Control", "sec-ch-ua-platform", "User-Agent", "Accept", "sec-ch-ua", "DNT", EXTRA, "sec-ch-ua-mobile", "Origin",
    "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-Dest", "Sec-Fetch-Storage-Access", "Referer", "Accept-Encoding", "Accept-Language",
    "Cookie", "Priority",
];
const MEDIA: &[&str] = &[
    "sec-ch-ua-platform", "Accept-Encoding", "User-Agent", "sec-ch-ua", "DNT", EXTRA, "sec-ch-ua-mobile", "Accept", "Origin",
    "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-Dest", "Sec-Fetch-Storage-Access", "Referer", "Accept-Language", "Cookie", "Range", "Priority",
];
const WORKER_SCRIPT: &[&str] = &[
    "Cache-Control", "DNT", EXTRA, "Accept", "Service-Worker", "Origin", "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-Dest", "Referer",
    "User-Agent", "Accept-Encoding", "Accept-Language", "Cookie", "Priority",
];
const WEBSOCKET: &[&str] = &[
    "Pragma", "Cache-Control", "User-Agent", "Upgrade", "Origin", EXTRA, "Sec-WebSocket-Version", "Accept-Encoding", "Accept-Language",
    "Cookie", "Sec-WebSocket-Key", "Sec-WebSocket-Extensions", "Sec-WebSocket-Protocol",
];
const PREFLIGHT: &[&str] = &[
    "Accept", "Access-Control-Request-Method", "Access-Control-Request-Headers", EXTRA, "Origin", "User-Agent", "Sec-Fetch-Mode",
    "Sec-Fetch-Site", "Sec-Fetch-Dest", "Referer", "Accept-Encoding", "Accept-Language", "Priority",
];

/// 缓存校验用的条件头。
const CONDITIONAL: &[&str] = &["if-match", "if-none-match", "if-modified-since", "if-unmodified-since", "if-range"];

/// Chromium 生成 `sec-ch-ua` 的规则：大版本号决定占位品牌的写法与三项的排列。
pub(crate) fn brand_list(version: u32) -> String {
    const CHARS: [&str; 11] = [" ", "(", ":", "-", ".", "/", ")", ";", "=", "?", "_"];
    const VERSIONS: [&str; 3] = ["8", "99", "24"];
    const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let seed = version as usize;
    let brands = [
        format!("\"Not{}A{}Brand\";v=\"{}\"", CHARS[seed % 11], CHARS[(seed + 1) % 11], VERSIONS[seed % 3]),
        format!("\"Chromium\";v=\"{version}\""),
        format!("\"Google Chrome\";v=\"{version}\""),
    ];
    let mut sorted = [""; 3];
    for (brand, position) in brands.iter().zip(ORDERS[seed % 6]) {
        sorted[position] = brand;
    }
    sorted.join(", ")
}

/// 是否为浏览器眼中的可信来源；只有这类地址才会带 `sec-ch-ua*` 与 `Sec-Fetch-*`。
fn is_trustworthy(url: &Url) -> bool {
    matches!(url.scheme(), "https" | "wss")
        || match url.host() {
            Some(Host::Domain(name)) => {
                let name = name.trim_end_matches('.');
                name == "localhost" || name.ends_with(".localhost")
            }
            Some(Host::Ipv4(ip)) => ip.is_loopback(),
            Some(Host::Ipv6(ip)) => ip.is_loopback(),
            None => false,
        }
}

/// 两个地址是否同站：协议相同，且主机相同或可注册域名相同。
fn same_site(a: &Url, b: &Url) -> bool {
    let site = |url: &Url| match url.host() {
        Some(Host::Domain(name)) => Some(psl::domain_str(name).unwrap_or(name).to_owned()),
        Some(host) => Some(host.to_string()),
        None => None,
    };
    a.scheme() == b.scheme() && site(a) == site(b)
}

/// 导航请求的头名顺序，供只读查询预设头时使用。
pub(crate) fn document_order() -> OrigHeaderMap {
    let mut names = OrigHeaderMap::new();
    for name in NAVIGATION.iter().filter(|name| **name != EXTRA) {
        names.insert(*name);
    }
    names
}

/// 按目标地址与调用方给出的来源推导 `Sec-Fetch-Site`；没有来源时取 `fallback`。
fn fetch_site(target: &Url, source: Option<&str>, fallback: &'static str) -> &'static str {
    let Some(source) = source.and_then(|value| Url::parse(value).ok()) else {
        return fallback;
    };
    if source.origin() == target.origin() {
        "same-origin"
    } else if same_site(&source, target) {
        "same-site"
    } else {
        "cross-site"
    }
}

/// 合并预设头与调用方请求头，得到最终请求头（调用方同名头整体覆盖预设）。
///
/// 非安全来源（普通 `http://` 站点）按 Chrome 的做法去掉 `sec-ch-ua*`、`Sec-Fetch-*`，并只声明 gzip/deflate。
/// `body_len` 为正文字节数。头名或头值不合法时返回错误。
// shortcut: 只按首个地址计算一次；重定向跨越 http/https 或站点时不重算，需要时改为逐跳处理。
pub(crate) fn build(
    defaults: &HeaderMap,
    kind: ResourceType,
    url: &str,
    method: &str,
    body_len: Option<usize>,
    user: &[(String, String)],
) -> Result<HeaderMap> {
    let target = Url::parse(url).with_context(|| format!("Invalid URL: {url}"))?;
    let mut headers = defaults.clone();
    if kind.is_script() {
        headers.remove("upgrade-insecure-requests");
        headers.remove("sec-fetch-user");
        headers.insert("accept", HeaderValue::from_static("*/*"));
        headers.insert("sec-fetch-mode", HeaderValue::from_static("cors"));
        headers.insert("sec-fetch-dest", HeaderValue::from_static("empty"));
        // 早期 Chrome 预设没有 Priority，不能凭空补上。
        if headers.contains_key("priority") {
            headers.insert("priority", HeaderValue::from_static("u=1, i"));
        }
    }
    if is_trustworthy(&target) {
        let find = |name: &str| user.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.as_str());
        let fallback = if kind.is_script() { "same-origin" } else { "none" };
        let site = fetch_site(&target, find("origin").or_else(|| find("referer")), fallback);
        if headers.contains_key("sec-fetch-site") {
            headers.insert("sec-fetch-site", HeaderValue::from_static(site));
        }
    } else {
        let secure_only: Vec<HeaderName> = headers
            .keys()
            .filter(|name| name.as_str().starts_with("sec-ch-ua") || name.as_str().starts_with("sec-fetch-"))
            .cloned()
            .collect();
        for name in secure_only {
            headers.remove(name);
        }
        limit_accept_encoding(&mut headers);
    }
    if kind.is_script() {
        let has = |names: &[&str]| user.iter().any(|(key, _)| names.iter().any(|name| key.eq_ignore_ascii_case(name)));
        // 分段内容不能压缩，Chrome 会改为只接受原文；脚本自带条件头时 Chrome 会要求沿途缓存重新校验。
        if has(&["range"]) {
            headers.insert(ACCEPT_ENCODING, HeaderValue::from_static("identity"));
        }
        if has(CONDITIONAL) {
            headers.insert(CACHE_CONTROL, HeaderValue::from_static("max-age=0"));
        }
    }
    merge_user(&mut headers, user)?;
    // Chrome 把 Content-Length 放在最前，须在排序前就写入。
    let length = body_len.or_else(|| matches!(method, "POST" | "PUT").then_some(0));
    if let Some(length) = length
        && !headers.contains_key(CONTENT_LENGTH)
    {
        headers.insert(CONTENT_LENGTH, HeaderValue::from(length));
    }
    Ok(headers)
}

/// WebSocket 握手的请求头：去掉预设里只属于打开页面的头，补上 Chrome 固定发送的禁用缓存头。
/// `Upgrade`、`Sec-WebSocket-*` 由传输层补。
// shortcut: 不发 `Sec-WebSocket-Extensions`，底层不支持 permessage-deflate，声明后会收到无法解压的帧；底层支持后再补。
pub(crate) fn build_websocket(defaults: &HeaderMap, url: &str, user: &[(String, String)]) -> Result<HeaderMap> {
    let target = Url::parse(url).with_context(|| format!("Invalid URL: {url}"))?;
    let mut headers = defaults.clone();
    let page_only: Vec<HeaderName> = headers
        .keys()
        .filter(|name| {
            let name = name.as_str();
            name.starts_with("sec-") || matches!(name, "accept" | "upgrade-insecure-requests" | "priority")
        })
        .cloned()
        .collect();
    for name in page_only {
        headers.remove(name);
    }
    if !is_trustworthy(&target) {
        limit_accept_encoding(&mut headers);
    }
    headers.insert(PRAGMA, HeaderValue::from_static("no-cache"));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    merge_user(&mut headers, user)?;
    Ok(headers)
}

/// 非安全来源上 Chrome 只声明 gzip 与 deflate。
fn limit_accept_encoding(headers: &mut HeaderMap) {
    if headers.contains_key(ACCEPT_ENCODING) {
        headers.insert(ACCEPT_ENCODING, HeaderValue::from_static("gzip, deflate"));
    }
}

/// 写入调用方请求头：首次出现的头名覆盖预设，重复出现的追加。
fn merge_user(headers: &mut HeaderMap, user: &[(String, String)]) -> Result<()> {
    let mut replaced = HashSet::new();
    for (name, value) in user {
        let key = HeaderName::from_bytes(name.as_bytes()).with_context(|| format!("Invalid header name: {name}"))?;
        let value = HeaderValue::from_bytes(value.as_bytes()).with_context(|| format!("Invalid header value for {name}"))?;
        if replaced.insert(key.clone()) {
            headers.insert(key, value);
        } else {
            headers.append(key, value);
        }
    }
    Ok(())
}

/// 顺序表的一格：已解析的头名与 HTTP/1.1 上的写法；`None` 为自定义头的位置。
type Slot = Option<(HeaderName, &'static str)>;

/// 预先解析全部顺序表，避免每个请求重复解析头名。
static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let parse = |names: &[&'static str]| -> Vec<Slot> {
        let slot = |name: &&'static str| {
            (*name != EXTRA).then(|| (HeaderName::from_bytes(name.as_bytes()).expect("valid header name"), *name))
        };
        names.iter().map(slot).collect()
    };
    Tables {
        navigation: parse(NAVIGATION),
        page_head: parse(PAGE_HEAD),
        page_hints: parse(PAGE_HINTS),
        page_tail: parse(PAGE_TAIL),
        event_source: parse(EVENT_SOURCE),
        media: parse(MEDIA),
        worker_script: parse(WORKER_SCRIPT),
        preflight: parse(PREFLIGHT),
        websocket: parse(WEBSOCKET),
    }
});

struct Tables {
    navigation: Vec<Slot>,
    page_head: Vec<Slot>,
    page_hints: Vec<Slot>,
    page_tail: Vec<Slot>,
    event_source: Vec<Slot>,
    media: Vec<Slot>,
    worker_script: Vec<Slot>,
    preflight: Vec<Slot>,
    websocket: Vec<Slot>,
}

/// 取头值的文本；没有或不是可见字符时为空串。
fn text<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
    headers.get(name).and_then(|value| value.to_str().ok()).unwrap_or_default()
}

/// 一次请求的头部写出规则；在协议协商完成后才生效，因此 HTTPS 回落到 HTTP/1.1 时也正确。
#[derive(Debug)]
pub(crate) struct WireHeaders {
    kind: ResourceType,
    /// 调用方写的头名，用于在 HTTP/1.1 上保留自定义头的大小写。
    names: Vec<String>,
    /// 首次写出时通知的闸门；重定向后的写出属于别的站点，不再通知。
    gate: Mutex<Option<Arc<OriginGate>>>,
}

impl WireHeaders {
    pub(crate) fn new(kind: ResourceType, user: &[(String, String)]) -> Self {
        Self { kind, names: user.iter().map(|(name, _)| name.clone()).collect(), gate: Mutex::new(None) }
    }

    pub(crate) fn notify(mut self, gate: Option<Arc<OriginGate>>) -> Self {
        self.gate = Mutex::new(gate);
        self
    }

    fn written(&self, http1: bool) {
        let gate = self.gate.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(gate) = gate {
            gate.written(http1);
        }
    }

    /// 装到传输请求上。须在 `execute` 前调用，且该请求与客户端都不能再设 `orig_headers`，否则会被覆盖。
    pub(crate) fn install(self, request: &mut wreq::Request) {
        let mut carrier = http::Request::new(());
        wreq_proto::ext::on_preserve_header(&mut carrier, self);
        request.extensions_mut().extend(std::mem::take(carrier.extensions_mut()));
    }

    /// 以最终请求头里的 `Sec-Fetch-Dest` 选表，调用方自行改写该头时顺序随之变化。
    ///
    /// 返回 `None` 时没有固定顺序，由 [`Self::visit_page`] 推算。
    fn table(&self, headers: &HeaderMap) -> Option<&'static [Slot]> {
        if self.kind == ResourceType::WebSocket {
            return Some(&TABLES.websocket);
        }
        if headers.contains_key(ACCESS_CONTROL_REQUEST_METHOD) {
            return Some(&TABLES.preflight);
        }
        match text(headers, "sec-fetch-dest") {
            "document" | "iframe" | "frame" | "embed" | "object" => Some(&TABLES.navigation),
            "" if self.kind == ResourceType::Document => Some(&TABLES.navigation),
            "audio" | "video" => Some(&TABLES.media),
            "worker" | "sharedworker" | "serviceworker" => Some(&TABLES.worker_script),
            // EventSource 不能带自定义头；带了就是用 `fetch()` 读事件流，按普通脚本请求排。
            _ if text(headers, "accept") == "text/event-stream"
                && headers.keys().all(|name| name == HOST || name == CONNECTION || TABLES.event_source.iter().flatten().any(|(known, _)| known == name)) =>
            {
                Some(&TABLES.event_source)
            }
            _ => None,
        }
    }

    /// 页面脚本请求：用户的头与浏览器的标识头混在同一张散列表里，其余头位置固定。
    fn visit_page(&self, headers: &HeaderMap, emit: &mut impl FnMut(&HeaderName, &str)) {
        let has = |name: &str| headers.contains_key(name);
        let conditional = CONDITIONAL.iter().any(|name| has(*name));
        // 同时出现说明是浏览器“停用缓存”时补的，而不是脚本写的。
        let bypass = text(headers, "pragma") == "no-cache" && text(headers, "cache-control") == "no-cache";
        // 图片、样式等请求的 Accept 由网络层补；`*/*` 是脚本没写时的默认值。
        let own_accept = matches!(text(headers, "sec-fetch-dest"), "" | "empty") && text(headers, "accept") != "*/*";
        let front = |name: &HeaderName| match name.as_str() {
            "content-length" => true,
            "pragma" => bypass,
            "cache-control" => bypass || conditional,
            _ => false,
        };
        // 普通 GET 的 Range 由缓存层取下后重新追加；正文长度只有非 GET 请求才有。
        let late_range = !has("content-length") && !conditional;
        let late = |name: &HeaderName| match name.as_str() {
            "accept" => !own_accept,
            "range" => late_range,
            _ => TABLES.page_tail.iter().flatten().any(|(known, _)| known == name),
        };
        let hint = |name: &HeaderName| TABLES.page_hints.iter().flatten().any(|(known, _)| known == name);

        let others = headers.keys().map(HeaderName::as_str);
        let mut user: Vec<String> = self.names.iter().map(|name| name.to_ascii_lowercase()).chain(others.map(str::to_owned)).collect();
        user.retain(|name| {
            HeaderName::from_bytes(name.as_bytes()).is_ok_and(|name| {
                // 被缓存层移走的头仍占过桶位，须参与排列。
                let moved = name.as_str() == "range" || (name == CACHE_CONTROL && conditional && !bypass && self.wrote("cache-control"));
                name != HOST && name != CONNECTION && !hint(&name) && (moved || !(front(&name) || late(&name)))
            })
        });
        // `fetch()` 先按头名排序再入表；XHR 自己另有一张同样的表，取其遍历顺序。
        let user: Vec<&str> = if self.kind == ResourceType::Xhr {
            blink_order::order(user.iter().map(String::as_str))
        } else {
            user.sort_unstable();
            user.iter().map(String::as_str).collect()
        };
        let hints = TABLES.page_hints.iter().flatten().filter(|(name, _)| headers.contains_key(name));
        let mapped = blink_order::order(user.into_iter().chain(hints.map(|(name, _)| name.as_str())));

        for (name, written) in TABLES.page_head.iter().flatten().filter(|(name, _)| headers.contains_key(name) && front(name)) {
            emit(name, written);
        }
        for name in mapped {
            let Ok(name) = HeaderName::from_bytes(name.as_bytes()) else {
                continue;
            };
            if !headers.contains_key(&name) || front(&name) || late(&name) {
                continue;
            }
            let written = TABLES.page_hints.iter().flatten().find(|(known, _)| *known == name).map(|(_, written)| *written);
            emit(&name, written.unwrap_or_else(|| self.casing(&name)));
        }
        for (name, written) in TABLES.page_tail.iter().flatten().filter(|(name, _)| headers.contains_key(name) && late(name)) {
            emit(name, written);
        }
    }

    /// 调用方是否写过该头。
    fn wrote(&self, name: &str) -> bool {
        self.names.iter().any(|written| written.eq_ignore_ascii_case(name))
    }

    /// 自定义头按调用方的大小写写出。
    fn casing<'a>(&'a self, name: &'a HeaderName) -> &'a str {
        self.names.iter().find(|written| written.eq_ignore_ascii_case(name.as_str())).map_or(name.as_str(), String::as_str)
    }

    /// 按线上顺序逐个给出实际存在的头名及其 HTTP/1.1 写法；每个头名恰好出现一次。
    fn visit(&self, headers: &HeaderMap, mut emit: impl FnMut(&HeaderName, &str)) {
        // 样式、脚本、图片、字体以 CORS 模式请求时，Chrome 把 Origin 放在最前。
        let origin_early = headers.contains_key(ORIGIN)
            && headers.get("sec-fetch-dest").is_some_and(|dest| ["style", "script", "image", "font", "json", "audioworklet"].iter().any(|value| dest == value));
        for (name, written) in [(HOST, "Host"), (CONNECTION, "Connection")] {
            if headers.contains_key(&name) {
                emit(&name, written);
            }
        }
        if origin_early {
            emit(&ORIGIN, "Origin");
        }
        let Some(table) = self.table(headers) else {
            return self.visit_page(headers, &mut |name: &HeaderName, written: &str| {
                if !(origin_early && name == ORIGIN) {
                    emit(name, written);
                }
            });
        };
        for slot in table {
            if let Some((name, written)) = slot {
                if headers.contains_key(name) && !(origin_early && name == ORIGIN) {
                    emit(name, written);
                }
                continue;
            }
            for name in headers.keys() {
                if name == HOST || name == CONNECTION || table.iter().flatten().any(|(known, _)| known == name) {
                    continue;
                }
                emit(name, self.casing(name));
            }
        }
    }
}

impl OnPreserveHeaderCallback for WireHeaders {
    /// HTTP/2：只调整顺序，头名由协议统一小写。
    fn call(&self, headers: &mut HeaderMap) {
        self.written(false);
        let mut sorted = HeaderMap::with_capacity(headers.len());
        self.visit(headers, |name, _| {
            for value in headers.get_all(name) {
                sorted.append(name.clone(), value.clone());
            }
        });
        *headers = sorted;
    }

    /// HTTP/1.1：写出原始大小写；补连接头，并去掉 Chrome 只在 HTTP/2 以上发送的 `Priority`。
    fn call_visit(&self, headers: &mut HeaderMap, dst: &mut dyn FnMut(&dyn AsRef<[u8]>, &HeaderValue)) {
        self.written(true);
        if !self.names.iter().any(|name| name.eq_ignore_ascii_case("priority")) {
            headers.remove("priority");
        }
        if self.kind == ResourceType::WebSocket {
            // 底层写的是小写 `upgrade`。
            headers.insert(CONNECTION, HeaderValue::from_static("Upgrade"));
        } else if !headers.contains_key(CONNECTION) {
            // 传输层关闭长连接时已写入 `Connection: close`，不能覆盖。
            headers.insert(CONNECTION, HeaderValue::from_static("keep-alive"));
        }
        self.visit(headers, |name, written| {
            for value in headers.get_all(name) {
                dst(&written, value);
            }
        });
        // 已全部写出；清空以免被再写一遍。
        headers.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> HeaderMap {
        let mut headers = HeaderMap::new();
        for name in ["sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-platform", "upgrade-insecure-requests", "user-agent", "accept", "sec-fetch-site", "sec-fetch-mode", "sec-fetch-user", "accept-encoding", "accept-language", "priority"] {
            headers.insert(HeaderName::from_static(name), HeaderValue::from_static("v"));
        }
        headers.insert("sec-fetch-dest", HeaderValue::from_static("document"));
        headers
    }

    fn user(headers: &[(&str, &str)]) -> Vec<(String, String)> {
        headers.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect()
    }

    /// 按 HTTP/2 排序后的头名。
    fn http2(kind: ResourceType, url: &str, method: &str, body: Option<usize>, extra: &[(&str, &str)]) -> Vec<String> {
        let extra = user(extra);
        let mut headers = build(&defaults(), kind, url, method, body, &extra).unwrap();
        WireHeaders::new(kind, &extra).call(&mut headers);
        headers.keys().map(|name| name.as_str().to_owned()).collect()
    }

    /// 期望值取自真 Chrome 154 对同名场景的抓包。
    #[test]
    fn http2_order_matches_captured_chrome() {
        assert_eq!(
            http2(ResourceType::Document, "https://a.test/", "GET", None, &[]),
            ["sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-platform", "upgrade-insecure-requests", "user-agent", "accept", "sec-fetch-site", "sec-fetch-mode", "sec-fetch-user", "sec-fetch-dest", "accept-encoding", "accept-language", "priority"]
        );
        assert_eq!(
            http2(ResourceType::Fetch, "https://a.test/x", "POST", Some(3), &[("Referer", "https://a.test/"), ("Origin", "https://a.test"), ("Cookie", "a=1"), ("Content-Type", "application/json")]),
            ["content-length", "sec-ch-ua-platform", "user-agent", "sec-ch-ua", "content-type", "sec-ch-ua-mobile", "accept", "origin", "sec-fetch-site", "sec-fetch-mode", "sec-fetch-dest", "referer", "accept-encoding", "accept-language", "cookie", "priority"]
        );
    }

    /// 自定义头与书写先后无关，`Accept` 等被脚本改写后也进入散列表；`XMLHttpRequest` 的冲突次序不同。
    #[test]
    fn script_headers_interleave_like_chrome() {
        let order = |kind, body, extra: &[(&str, &str)]| {
            let names = http2(kind, "https://a.test/x", if body { "POST" } else { "GET" }, body.then_some(2), extra);
            let end = names.iter().position(|name| name == "sec-fetch-site").unwrap();
            names[..end].join(" ")
        };
        let fetch = |extra: &[(&str, &str)]| order(ResourceType::Fetch, false, extra);
        let expected = "sec-ch-ua-platform x2 user-agent x1 sec-ch-ua sec-ch-ua-mobile accept";
        assert_eq!(fetch(&[("x1", "1"), ("x2", "2")]), expected);
        assert_eq!(fetch(&[("x2", "2"), ("x1", "1")]), expected);
        assert_eq!(fetch(&[("Authorization", "v")]), "sec-ch-ua-platform authorization user-agent sec-ch-ua sec-ch-ua-mobile accept");
        assert_eq!(
            order(ResourceType::Fetch, true, &[("Content-Type", "application/json"), ("Authorization", "v"), ("X-Requested-With", "v")]),
            "content-length sec-ch-ua-platform authorization x-requested-with user-agent sec-ch-ua content-type sec-ch-ua-mobile accept"
        );
        assert_eq!(fetch(&[("If-None-Match", "v")]), "cache-control if-none-match sec-ch-ua-platform user-agent sec-ch-ua sec-ch-ua-mobile accept");
        // 默认的 `*/*` 即使写出来也按浏览器默认位置排。
        assert_eq!(fetch(&[("Accept", "*/*")]), "sec-ch-ua-platform user-agent sec-ch-ua sec-ch-ua-mobile accept");
    }

    #[test]
    fn range_moves_behind_the_network_headers() {
        let names = http2(ResourceType::Fetch, "https://a.test/x", "GET", None, &[("Range", "bytes=0-1"), ("Cookie", "a=1")]);
        assert_eq!(names[names.len() - 5..], ["accept-encoding", "accept-language", "cookie", "range", "priority"]);
        let headers = build(&defaults(), ResourceType::Fetch, "https://a.test/", "GET", None, &user(&[("Range", "bytes=0-1")])).unwrap();
        assert_eq!(headers["accept-encoding"], "identity");
    }

    #[test]
    fn http1_writes_chrome_case_connection_and_no_priority() {
        let extra = user(&[("X-Custom", "1")]);
        let mut headers = build(&defaults(), ResourceType::Document, "https://a.test/", "GET", None, &extra).unwrap();
        headers.insert("host", HeaderValue::from_static("a.test"));
        let mut lines = Vec::new();
        WireHeaders::new(ResourceType::Document, &extra).call_visit(&mut headers, &mut |name, _| lines.push(String::from_utf8_lossy(name.as_ref()).into_owned()));
        assert_eq!(
            lines,
            ["Host", "Connection", "sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-platform", "Upgrade-Insecure-Requests", "X-Custom", "User-Agent", "Accept", "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-User", "Sec-Fetch-Dest", "Accept-Encoding", "Accept-Language"]
        );
    }

    #[test]
    fn repeated_headers_survive_ordering() {
        let extra = user(&[("X-A", "1"), ("X-B", "2"), ("x-a", "3")]);
        let mut headers = build(&defaults(), ResourceType::Fetch, "https://a.test/", "GET", None, &extra).unwrap();
        let count = headers.len();
        WireHeaders::new(ResourceType::Fetch, &extra).call(&mut headers);
        assert_eq!(headers.len(), count);
        assert_eq!(headers.get_all("x-a").iter().collect::<Vec<_>>(), ["1", "3"]);
    }

    #[test]
    fn fetch_site_follows_the_declared_source() {
        let site = |url: &str, extra: &[(&str, &str)]| build(&defaults(), ResourceType::Fetch, url, "GET", None, &user(extra)).unwrap()["sec-fetch-site"].to_str().unwrap().to_owned();
        assert_eq!(site("https://a.example.com/", &[]), "same-origin");
        assert_eq!(site("https://a.example.com/", &[("origin", "https://b.example.com")]), "same-site");
        assert_eq!(site("https://a.example.com/", &[("referer", "https://other.test/x")]), "cross-site");
        assert_eq!(site("https://a.github.io/", &[("origin", "https://b.github.io")]), "cross-site");
        assert_eq!(site("https://127.0.0.1/", &[("origin", "https://10.0.0.1")]), "cross-site");
        assert_eq!(site("https://a.example.com/", &[("Sec-Fetch-Site", "none")]), "none");
    }

    #[test]
    fn insecure_origin_drops_secure_only_headers() {
        let headers = build(&defaults(), ResourceType::Fetch, "http://a.test/", "GET", None, &[]).unwrap();
        assert!(!headers.keys().any(|name| name.as_str().starts_with("sec-")));
        assert_eq!(headers["accept-encoding"], "gzip, deflate");
        assert!(build(&defaults(), ResourceType::Document, "http://localhost:1/", "GET", None, &[]).unwrap().contains_key("sec-ch-ua"));
        assert!(build(&defaults(), ResourceType::Document, "https://a.test/", "GET", None, &user(&[("bad name", "x")])).is_err());
    }
}
