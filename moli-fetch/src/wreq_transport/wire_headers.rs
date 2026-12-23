//! 请求头的线上顺序、大小写与协议相关字段；各表以真 Chrome 154（Linux arm64，有界面）逐资源实测为准。
use http::{HeaderMap, HeaderValue, header};
use wreq::header::OrigHeaderMap;
use wreq_proto::ext::OnPreserveHeaderCallback;

use crate::{BrowserRequestMetadata as Kind, Request, RequestHeaders};

/// 表内占位：页面自定义头与未列出的头按原有先后放在此处。
const EXTRA: &str = "*";

const NAVIGATION: &[&str] = &[
    "Content-Length", "Pragma", "Cache-Control", "sec-ch-ua", "sec-ch-ua-mobile", "sec-ch-ua-full-version", "sec-ch-ua-arch",
    "sec-ch-ua-platform", "sec-ch-ua-platform-version", "sec-ch-ua-model", "sec-ch-ua-bitness", "sec-ch-ua-wow64",
    "sec-ch-ua-full-version-list", "sec-ch-ua-form-factors", "DNT", "Upgrade-Insecure-Requests", EXTRA, "User-Agent", "Origin",
    "Accept", "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-User", "Sec-Fetch-Dest", "Sec-Fetch-Storage-Access", "Referer",
    "Accept-Encoding", "Accept-Language", "Cookie", "Priority",
];

// Chrome 的子资源头来自哈希表遍历：自定义头会按名称散列穿插，且条目变多时整体重排。
// shortcut: 这里只还原“无高熵提示”和“带全部高熵提示”两种实测排列，自定义头统一放在 EXTRA；需要逐名一致时再实现 Blink 的散列顺序。
const SUBRESOURCE: &[&str] = &[
    "Content-Length", "Pragma", "Cache-Control", "sec-ch-ua-platform", "User-Agent", "sec-ch-ua", "DNT", EXTRA, "sec-ch-ua-mobile",
    "Accept", "Origin", "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-Dest", "Sec-Fetch-Storage-Access", "Referer",
    "Accept-Encoding", "Accept-Language", "Cookie", "Priority",
];
const SUBRESOURCE_HINTED: &[&str] = &[
    "Content-Length", "Pragma", "Cache-Control", "sec-ch-ua-full-version-list", "sec-ch-ua-platform", "sec-ch-ua", "sec-ch-ua-bitness",
    "sec-ch-ua-model", "sec-ch-ua-mobile", "sec-ch-ua-form-factors", "sec-ch-ua-wow64", "sec-ch-ua-arch", "sec-ch-ua-full-version",
    "User-Agent", "DNT", EXTRA, "sec-ch-ua-platform-version", "Accept", "Origin", "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-Dest",
    "Sec-Fetch-Storage-Access", "Referer", "Accept-Encoding", "Accept-Language", "Cookie", "Priority",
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
    "Cache-Control", "DNT", EXTRA, "Accept", "Service-Worker", "Origin", "Sec-Fetch-Site", "Sec-Fetch-Mode", "Sec-Fetch-Dest", "Referer", "User-Agent", "Accept-Encoding",
    "Accept-Language", "Cookie", "Priority",
];
const PREFLIGHT: &[&str] = &[
    "Accept", "Access-Control-Request-Method", "Access-Control-Request-Headers", EXTRA, "Origin", "User-Agent", "Sec-Fetch-Mode",
    "Sec-Fetch-Site", "Sec-Fetch-Dest", "Referer", "Accept-Encoding", "Accept-Language", "Priority",
];

fn has(headers: &RequestHeaders, expected: &str) -> bool { headers.iter().any(|(name, _)| name.eq_ignore_ascii_case(expected)) }

/// 选择请求对应的线上顺序表；参数为已分类请求与最终请求头，非浏览器请求返回空表（保持调用方顺序），无错误。
fn browser_order(request: &Request, headers: &RequestHeaders) -> &'static [&'static str] {
    if request.is_navigation_request() { return NAVIGATION; }
    let Some(kind) = request.browser_request_metadata() else { return &[]; };
    if crate::blocking::is_cors_preflight(request) { return PREFLIGHT; }
    match kind {
        Kind::EventSource => EVENT_SOURCE,
        Kind::Audio | Kind::Video => MEDIA,
        _ if request.is_worker_main_script() => WORKER_SCRIPT,
        _ if has(headers, "sec-ch-ua-arch") || has(headers, "sec-ch-ua-full-version-list") => SUBRESOURCE_HINTED,
        _ => SUBRESOURCE,
    }
}

/// 一次请求的头部写出规则；按实际协商的协议分别处理，因此 HTTPS 回落到 HTTP/1.1 时也正确。
#[derive(Debug)]
pub(super) struct WireHeaders {
    names: OrigHeaderMap,
    /// HTTP/1.1 的连接头；非浏览器请求为 `None`，保持传输库原有行为。
    connection: Option<header::HeaderName>,
}

impl WireHeaders {
    /// 构建写出规则。
    ///
    /// 参数：`request` 为已分类请求；`headers` 为最终请求头，自定义头的大小写取自这里；`forward_proxy` 表示
    /// 明文请求直接交给 HTTP 代理（不经隧道），此时 Chrome 用 `Proxy-Connection` 代替 `Connection`。
    /// 返回规则；头名合法性由传输映射阶段校验，本函数无错误。
    pub(super) fn new(request: &Request, headers: &RequestHeaders, forward_proxy: bool) -> Self {
        let order = browser_order(request, headers);
        let mut names = OrigHeaderMap::with_capacity(order.len() + headers.len() + 2);
        if order.is_empty() {
            for (name, _) in headers.iter() { if !names.iter().any(|(known, _)| known.as_str().eq_ignore_ascii_case(name)) { names.insert(name.to_owned()); } }
            return Self { names, connection: None };
        }
        let connection = if forward_proxy { header::HeaderName::from_static("proxy-connection") } else { header::CONNECTION };
        names.insert("Host");
        names.insert(if forward_proxy { "Proxy-Connection" } else { "Connection" });
        // 样式、脚本、图片、字体等以 CORS 模式请求时，Chrome 把 Origin 放在最前；Worker 内的模块导入没有 Client Hints，改在 User-Agent 之后。
        let origin_early = !request.is_navigation_request() && !request.is_worker_main_script() && matches!(request.browser_request_metadata(), Some(Kind::Style | Kind::Script | Kind::Image | Kind::Font | Kind::JsonModule | Kind::StyleModule | Kind::AudioWorklet | Kind::Worker | Kind::SharedWorker | Kind::ServiceWorker)) && has(headers, "origin");
        if origin_early && !request.is_from_worker() { names.insert("Origin"); }
        for name in order {
            if *name == EXTRA {
                for (extra, _) in headers.iter() {
                    if !order.iter().any(|known| known.eq_ignore_ascii_case(extra)) && !names.iter().any(|(known, _)| known.as_str().eq_ignore_ascii_case(extra)) { names.insert(extra.to_owned()); }
                }
            } else if !(origin_early && *name == "Origin") {
                names.insert(*name);
                if origin_early && request.is_from_worker() && *name == "User-Agent" { names.insert("Origin"); }
            }
        }
        Self { names, connection: Some(connection) }
    }

    /// 取出头名顺序；无参数，仅供单测断言。
    #[cfg(test)]
    pub(super) fn names(&self) -> Vec<String> { self.names.iter().map(|(_, name)| String::from_utf8_lossy(name.as_ref()).into_owned()).collect() }

    /// 把规则装到传输请求上；参数为待发送请求，无返回值与错误。须在 `execute` 前调用，且不得再设置 `orig_headers`，否则会被覆盖。
    pub(super) fn install(self, request: &mut wreq::Request) {
        let mut carrier = http::Request::new(());
        wreq_proto::ext::on_preserve_header(&mut carrier, self);
        request.extensions_mut().extend(std::mem::take(carrier.extensions_mut()));
    }
}

impl OnPreserveHeaderCallback for WireHeaders {
    /// HTTP/2：只调整顺序，头名由协议统一小写。
    fn call(&self, headers: &mut HeaderMap) { self.names.call(headers); }

    /// HTTP/1.1：写出原始大小写；补连接头，并去掉 Chrome 只在 HTTP/2 以上发送的 `Priority`。
    fn call_visit(&self, headers: &mut HeaderMap, dst: &mut dyn FnMut(&dyn AsRef<[u8]>, &HeaderValue)) {
        if let Some(connection) = &self.connection {
            headers.remove("priority");
            // 传输层关闭长连接时已写入 `Connection: close`，不能覆盖。
            if !headers.contains_key(header::CONNECTION) { headers.insert(connection.clone(), HeaderValue::from_static("keep-alive")); }
        }
        self.names.call_visit(headers, dst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RequestMode;

    fn headers(names: &[&str]) -> RequestHeaders { RequestHeaders::from_utf8(names.iter().map(|name| ((*name).to_owned(), "v".to_owned())).collect()) }
    fn request(kind: Kind) -> Request { Request::get("https://example.test/").unwrap().with_request_mode(RequestMode::Cors).with_browser_request_metadata(kind) }

    /// 执行 HTTP/1.1 写出并返回“头名: 值”，用于断言大小写、连接头与 Priority。
    fn http1(wire: &WireHeaders, names: &[&str]) -> Vec<String> {
        let mut map = HeaderMap::new();
        for name in names { map.append(name.parse::<header::HeaderName>().unwrap(), HeaderValue::from_static("v")); }
        let mut lines = Vec::new();
        wire.call_visit(&mut map, &mut |name, value| lines.push(format!("{}: {}", String::from_utf8_lossy(name.as_ref()), value.to_str().unwrap())));
        lines
    }

    /// HTTP/1.1 导航：Host、Connection 在最前，大小写同 Chrome，不发 Priority，Cookie 在末尾。
    #[test]
    fn http1_navigation_uses_chrome_case_and_connection_without_priority() {
        let names = ["Cookie", "Accept", "Priority", "Sec-CH-UA", "User-Agent", "Host", "Upgrade-Insecure-Requests"];
        let wire = WireHeaders::new(&Request::get("http://example.test/").unwrap(), &headers(&names), false);
        assert_eq!(http1(&wire, &names), ["Host: v", "Connection: keep-alive", "sec-ch-ua: v", "Upgrade-Insecure-Requests: v", "User-Agent: v", "Accept: v", "Cookie: v"]);
        let proxied = WireHeaders::new(&Request::get("http://example.test/").unwrap(), &headers(&names), true);
        assert_eq!(http1(&proxied, &names)[1], "Proxy-Connection: keep-alive");
    }

    /// HTTP/2 保留 Priority 且不出现连接头。
    #[test]
    fn http2_keeps_priority_last_and_adds_no_connection_header() {
        let names = ["Cookie", "Priority", "Accept", "User-Agent"];
        let wire = WireHeaders::new(&request(Kind::Fetch), &headers(&names), false);
        let mut map = HeaderMap::new();
        for name in names { map.append(name.parse::<header::HeaderName>().unwrap(), HeaderValue::from_static("v")); }
        wire.call(&mut map);
        assert_eq!(map.keys().map(|name| name.as_str()).collect::<Vec<_>>(), ["user-agent", "accept", "cookie", "priority"]);
    }

    /// 子资源：自定义头保留原大小写并位于 UA 提示之后；CORS 脚本的 Origin 在最前；高熵提示使用另一张实测表。
    #[test]
    fn subresource_orders_follow_measured_tables() {
        let present = |wire: &WireHeaders, names: &[&str]| wire.names().into_iter().filter(|name| names.iter().any(|known| known.eq_ignore_ascii_case(name))).collect::<Vec<_>>();
        let names = ["Cookie", "X-Custom", "content-type", "Origin", "Accept", "User-Agent", "Sec-CH-UA", "Sec-CH-UA-Mobile", "Content-Length"];
        assert_eq!(present(&WireHeaders::new(&request(Kind::Fetch), &headers(&names), false), &names), ["Content-Length", "User-Agent", "sec-ch-ua", "X-Custom", "content-type", "sec-ch-ua-mobile", "Accept", "Origin", "Cookie"]);
        let names = ["Accept", "Origin", "sec-ch-ua-platform"];
        assert_eq!(present(&WireHeaders::new(&request(Kind::Script), &headers(&names), false), &names), ["Origin", "sec-ch-ua-platform", "Accept"]);
        let names = ["Accept", "Origin", "User-Agent", "Referer"];
        assert_eq!(present(&WireHeaders::new(&request(Kind::Worker).with_worker_client(true), &headers(&names), false), &names), ["User-Agent", "Origin", "Accept", "Referer"]);
        let names = ["User-Agent", "Service-Worker", "Accept", "Cache-Control", "Sec-Fetch-Dest"];
        assert_eq!(present(&WireHeaders::new(&request(Kind::ServiceWorker).with_request_mode(RequestMode::SameOrigin), &headers(&names), false), &names), ["Cache-Control", "Accept", "Service-Worker", "Sec-Fetch-Dest", "User-Agent"]);
        let names = ["User-Agent", "Sec-CH-UA", "Sec-CH-UA-Arch", "Sec-CH-UA-Platform", "Sec-CH-UA-Platform-Version"];
        assert_eq!(present(&WireHeaders::new(&request(Kind::Image), &headers(&names), false), &names), ["sec-ch-ua-platform", "sec-ch-ua", "sec-ch-ua-arch", "User-Agent", "sec-ch-ua-platform-version"]);
    }

    /// 没有浏览器分类的普通请求保持调用方顺序，也不额外补连接头。
    #[test]
    fn unclassified_request_keeps_caller_order() {
        let names = ["X-B", "Accept", "X-A"];
        let plain = Request::get("http://example.test/").unwrap().with_request_mode(RequestMode::Cors);
        assert_eq!(http1(&WireHeaders::new(&plain, &headers(&names), false), &names), ["X-B: v", "Accept: v", "X-A: v"]);
    }
}
