use std::net::IpAddr;

use anyhow::{Context, Result, bail};
use cidr::AnyIpCidr;
use url::{Position, Url};

use crate::host_resolve::HostResolveOverrides;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyScheme {
    Http,
    Https,
    Socks5h,
    Socks4a,
}

impl ProxyScheme {
    pub fn uses_http_headers(self) -> bool {
        matches!(self, Self::Http | Self::Https)
    }
}

/// Parsed proxy selected for a single request target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedProxy {
    /// Proxy URL as configured by the caller, retained for diagnostics.
    url: Url,
    /// 交给传输库的等价地址，端口总是写明，域名解析固定在代理端。
    transport_url: String,
    scheme: ProxyScheme,
    endpoint_port: u16,
}

impl SelectedProxy {
    pub fn parse(raw: &str) -> Result<Self> {
        let normalized = if raw.contains("://") {
            raw.to_owned()
        } else {
            format!("http://{raw}")
        };
        let url = Url::parse(&normalized)
            .with_context(|| format!("failed to parse proxy URL `{raw}`"))?;
        // Chromium's public `socks`/`socks5` spelling always sends the target
        // hostname to the proxy. The transport assigns local-DNS semantics to
        // `socks5`, so use its explicit `socks5h` spelling internally. The
        // analogous SOCKS4 hostname form is `socks4a`. Keeping `url` unchanged
        // preserves useful diagnostics while `transport_url` carries this
        // semantic translation.
        let (scheme, transport_scheme) = match url.scheme() {
            "http" => (ProxyScheme::Http, "http"),
            "https" => (ProxyScheme::Https, "https"),
            "socks" | "socks5" | "socks5h" => (ProxyScheme::Socks5h, "socks5h"),
            "socks4" | "socks4a" => (ProxyScheme::Socks4a, "socks4a"),
            scheme => bail!(
                "unsupported proxy scheme `{scheme}`; expected http, https, socks, socks5, socks5h, socks4, or socks4a"
            ),
        };
        if url.host().is_none() {
            bail!("proxy URL `{raw}` is missing a host");
        }
        // 未写端口时 HTTPS 代理用 443，HTTP 与 SOCKS 用 1080，与已有配置的含义一致。
        // Read the explicit port from the
        // original authority because `url::Url` deliberately drops explicit
        // default ports such as `:80` and `:443`.
        let default_port = match scheme {
            ProxyScheme::Https => 443,
            _ => 1080,
        };
        let endpoint_port = explicit_proxy_port(&normalized)?.unwrap_or(default_port);
        let mut transport_url = url.clone();
        transport_url
            .set_scheme(transport_scheme)
            .map_err(|()| anyhow::anyhow!("failed to normalize proxy URL `{raw}` for the transport"))?;
        transport_url
            .set_port(None)
            .map_err(|()| anyhow::anyhow!("failed to normalize proxy URL `{raw}` for the transport"))?;
        // Always spell out the chosen port. Apart from preserving explicit
        // `:80`/`:443`, this keeps DNS pinning and the proxy connection on the
        // exact same endpoint.
        let transport_url = format!(
            "{}:{endpoint_port}{}",
            &transport_url[..Position::AfterHost],
            &transport_url[Position::AfterHost..]
        );
        Ok(Self {
            url,
            transport_url,
            scheme,
            endpoint_port,
        })
    }

    pub fn url(&self) -> &str {
        self.url.as_str()
    }

    /// Proxy URL passed to the transport after applying Moli's remote-DNS semantics.
    pub fn transport_url(&self) -> &str {
        &self.transport_url
    }

    /// 代理地址中的用户名与密码（已解码）；两者都未写时返回 `None`。
    pub fn credentials(&self) -> Option<(String, String)> {
        let (username, password) = (self.url.username(), self.url.password());
        (!username.is_empty() || password.is_some()).then(|| {
            (moli_url::percent_decode_userinfo(username), moli_url::percent_decode_userinfo(password.unwrap_or_default()))
        })
    }

    pub fn scheme(&self) -> ProxyScheme {
        self.scheme
    }

    pub fn endpoint_host(&self) -> &str {
        self.url
            .host_str()
            .expect("selected proxy was validated with a host")
    }

    pub fn endpoint_port(&self) -> u16 {
        self.endpoint_port
    }
}

fn explicit_proxy_port(raw_url: &str) -> Result<Option<u16>> {
    let (_, remainder) = raw_url
        .split_once("://")
        .expect("proxy URL is normalized with a scheme");
    let authority = remainder
        .split(['/', '?', '#'])
        .next()
        .expect("split always yields the authority");
    let host_and_port = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host_and_port)| host_and_port);

    let port = if let Some(bracketed) = host_and_port.strip_prefix('[') {
        let closing_bracket = bracketed
            .find(']')
            .expect("proxy URL parser validated the IPv6 host");
        bracketed[closing_bracket + 1..].strip_prefix(':')
    } else {
        host_and_port.rsplit_once(':').map(|(_, port)| port)
    };

    port.map(|port| {
        port.parse::<u16>()
            .with_context(|| format!("proxy URL `{raw_url}` has an invalid port"))
    })
    .transpose()
}

/// Concrete route selected exactly once for a request target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProxyRoute {
    Direct,
    Proxy(SelectedProxy),
}

impl ProxyRoute {
    pub fn from_proxy_url(raw: &str) -> Result<Self> {
        Ok(Self::Proxy(SelectedProxy::parse(raw)?))
    }

    pub fn is_proxy(&self) -> bool {
        matches!(self, Self::Proxy(_))
    }

    pub fn proxy(&self) -> Option<&SelectedProxy> {
        match self {
            Self::Direct => None,
            Self::Proxy(proxy) => Some(proxy),
        }
    }

    /// 校验固定解析与路由是否矛盾。
    ///
    /// 代理自己解析目标域名，给目标写的固定解析不会生效；此时返回错误，而不是让调用方误以为地址已固定。
    /// 目标与代理恰为同一端点时例外，该条固定的是本地到代理的连接。
    pub fn validate_host_resolve(
        &self,
        request_url: &Url,
        host_resolve: &HostResolveOverrides,
    ) -> Result<()> {
        let request_host = request_url
            .host_str()
            .with_context(|| format!("request URL `{request_url}` is missing a host"))?;
        let request_port = request_url
            .port_or_known_default()
            .with_context(|| format!("request URL `{request_url}` has no port"))?;
        let Self::Proxy(proxy) = self else {
            return Ok(());
        };
        let proxy_is_request_endpoint = proxy.endpoint_host().eq_ignore_ascii_case(request_host)
            && proxy.endpoint_port() == request_port;
        if !proxy_is_request_endpoint
            && host_resolve
                .addresses_for(request_host, request_port)
                .is_some()
        {
            bail!(
                "--http-host-resolve entry for proxied target `{request_host}:{request_port}` would be ignored; remote-DNS proxy `{}` resolves request target hostnames",
                proxy.url()
            );
        }
        Ok(())
    }
}

pub fn select_proxy_route(
    target: &Url,
    configured_proxy: Option<&str>,
    configured_no_proxy: Option<&str>,
) -> Result<ProxyRoute> {
    select_proxy_route_with_env(target, configured_proxy, configured_no_proxy, |name| {
        std::env::var(name).ok()
    })
}

pub fn select_proxy_route_with_env(
    target: &Url,
    configured_proxy: Option<&str>,
    configured_no_proxy: Option<&str>,
    mut env: impl FnMut(&str) -> Option<String>,
) -> Result<ProxyRoute> {
    let proxy = match configured_proxy {
        Some("") => return Ok(ProxyRoute::Direct),
        Some(proxy) => Some(proxy.to_owned()),
        None => env_proxy_for_scheme(target.scheme(), &mut env),
    };
    let Some(proxy) = proxy.filter(|proxy| !proxy.is_empty()) else {
        return Ok(ProxyRoute::Direct);
    };

    let no_proxy = match configured_no_proxy {
        Some(no_proxy) => Some(no_proxy.to_owned()),
        None => env_no_proxy(&mut env),
    };
    if let Some(host) = target.host_str()
        && no_proxy_matches(host, no_proxy.as_deref())
    {
        return Ok(ProxyRoute::Direct);
    }

    ProxyRoute::from_proxy_url(&proxy)
}

fn env_proxy_for_scheme(
    scheme: &str,
    env: &mut impl FnMut(&str) -> Option<String>,
) -> Option<String> {
    let names: &[&str] = match scheme {
        // Deliberately ignore uppercase HTTP_PROXY because CGI servers
        // commonly expose an attacker-controlled Proxy header under that name.
        "http" | "ws" => &["http_proxy"],
        "https" | "wss" => &["https_proxy", "HTTPS_PROXY"],
        _ => &[],
    };
    for name in names {
        if let Some(value) = env(name).filter(|value| !value.is_empty()) {
            return Some(value);
        }
    }
    for name in ["all_proxy", "ALL_PROXY"] {
        if let Some(value) = env(name).filter(|value| !value.is_empty()) {
            return Some(value);
        }
    }
    None
}

fn env_no_proxy(env: &mut impl FnMut(&str) -> Option<String>) -> Option<String> {
    env("no_proxy")
        .filter(|value| !value.is_empty())
        .or_else(|| env("NO_PROXY").filter(|value| !value.is_empty()))
}

fn no_proxy_matches(host: &str, no_proxy: Option<&str>) -> bool {
    let Some(no_proxy) = no_proxy else {
        return false;
    };
    if host.is_empty() {
        return false;
    }
    // Matching only receives a hostname: a port suffix
    // is not a request-port constraint. Its wildcard applies only when the
    // entire setting is "*", not when "*" occurs inside a comma-separated list.
    if no_proxy == "*" {
        return true;
    }
    // Remove only one trailing dot from the hostname and at most
    // one dot at each end of a domain token. Removing repeated dots could
    // turn malformed input into a broader proxy bypass rule.
    let host = host.trim_matches(['[', ']']);
    let host = host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase();
    let host_ip = host.parse::<IpAddr>().ok();
    no_proxy.split(',').any(|token| {
        let token = token.trim();
        if token.is_empty() {
            return false;
        }
        if let Some(host_ip) = host_ip {
            // IPv6 entries in NO_PROXY are bare addresses, without brackets.
            return token.parse::<IpAddr>().is_ok_and(|ip| ip == host_ip)
                || token
                    .parse::<AnyIpCidr>()
                    .is_ok_and(|cidr| cidr.contains(&host_ip));
        }
        let token_host = token.strip_suffix('.').unwrap_or(token);
        let token_host = token_host
            .strip_prefix('.')
            .unwrap_or(token_host)
            .to_ascii_lowercase();
        if token_host.is_empty() {
            return false;
        }
        host == token_host
            || host
                .strip_suffix(&token_host)
                .is_some_and(|prefix| prefix.ends_with('.'))
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn route(
        raw_target: &str,
        configured_proxy: Option<&str>,
        configured_no_proxy: Option<&str>,
        env: &[(&str, &str)],
    ) -> Result<ProxyRoute> {
        let env = env
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect::<HashMap<_, _>>();
        select_proxy_route_with_env(
            &Url::parse(raw_target).expect("test URL should parse"),
            configured_proxy,
            configured_no_proxy,
            |name| env.get(name).cloned(),
        )
    }

    #[test]
    fn explicit_proxy_and_no_proxy_select_one_route() {
        assert_eq!(
            route(
                "https://api.example.test/path",
                Some("http://proxy.test:8080"),
                None,
                &[],
            )
            .unwrap(),
            ProxyRoute::from_proxy_url("http://proxy.test:8080").unwrap()
        );
        assert_eq!(
            route(
                "https://api.example.test/path",
                Some("http://proxy.test:8080"),
                Some(".example.test"),
                &[],
            )
            .unwrap(),
            ProxyRoute::Direct
        );
    }

    #[test]
    fn environment_proxy_selection_is_shared_by_http_and_websocket_schemes() {
        assert!(
            route(
                "http://example.test/path",
                None,
                None,
                &[("http_proxy", "http://proxy.test:8080")],
            )
            .unwrap()
            .is_proxy()
        );
        assert!(
            route(
                "ws://example.test/socket",
                None,
                None,
                &[("http_proxy", "http://proxy.test:8080")],
            )
            .unwrap()
            .is_proxy()
        );
        assert!(
            route(
                "wss://example.test/socket",
                None,
                None,
                &[("HTTPS_PROXY", "http://proxy.test:8080")],
            )
            .unwrap()
            .is_proxy()
        );
        assert_eq!(
            route(
                "ws://example.test/socket",
                None,
                None,
                &[("HTTP_PROXY", "http://proxy.test:8080")],
            )
            .unwrap(),
            ProxyRoute::Direct
        );
    }

    #[test]
    fn empty_explicit_proxy_disables_environment_proxy_fallback() {
        assert_eq!(
            route(
                "http://example.test/path",
                Some(""),
                None,
                &[("http_proxy", "http://proxy.test:8080")],
            )
            .unwrap(),
            ProxyRoute::Direct
        );
    }

    #[test]
    fn no_proxy_handles_domains_ip_cidrs_and_trailing_dots() {
        assert!(no_proxy_matches("api.example.test", Some("example.test")));
        assert!(!no_proxy_matches(
            "api.example.test",
            Some("example.test:8443")
        ));
        assert!(!no_proxy_matches("notexample.test", Some("example.test")));
        assert!(no_proxy_matches("anything.test", Some("*")));
        assert!(no_proxy_matches("api.example.test.", Some("example.test.")));
        assert!(no_proxy_matches("192.0.2.42", Some("192.0.2.0/24")));
        assert!(!no_proxy_matches("198.51.100.42", Some("192.0.2.0/24")));
        assert!(no_proxy_matches("[::1]", Some("::1")));
        assert!(!no_proxy_matches("[::1]", Some("[::1]")));
        assert!(!no_proxy_matches("[::1]", Some("[::1]:8443")));
    }

    /// 期望值取自与 libcurl 逐项对照过的结果：主机名只去一个末尾点，规则两端各去一个点，`*` 只有独占整项配置时才生效。
    #[test]
    fn no_proxy_handles_dots_and_wildcards_narrowly() {
        for (no_proxy, one_dot, two_dots) in [
            ("", false, false),
            ("api.example.test", true, false),
            (".example.test", true, false),
            (".example.test.", true, false),
            ("..example.test", false, false),
            ("example.test..", false, true),
            ("example.test:1", false, false),
            ("*", true, true),
            ("*,unrelated.test", false, false),
            ("unrelated.test,*,.example.test", true, false),
            (" * ", false, false),
        ] {
            for (host, expected) in [
                ("api.example.test", one_dot),
                ("api.example.test.", one_dot),
                ("api.example.test..", two_dots),
            ] {
                assert_eq!(no_proxy_matches(host, Some(no_proxy)), expected, "{host} NO_PROXY={no_proxy:?}");
            }
        }
    }

    #[test]
    fn proxy_parser_normalizes_socks_schemes_to_remote_dns() {
        for (raw, scheme, port, transport_url) in [
            (
                "proxy.test:8080",
                ProxyScheme::Http,
                8080,
                "http://proxy.test:8080/",
            ),
            (
                "https://proxy.test",
                ProxyScheme::Https,
                443,
                "https://proxy.test:443/",
            ),
            (
                "socks://proxy.test",
                ProxyScheme::Socks5h,
                1080,
                "socks5h://proxy.test:1080",
            ),
            (
                "socks5://proxy.test",
                ProxyScheme::Socks5h,
                1080,
                "socks5h://proxy.test:1080",
            ),
            (
                "socks5h://proxy.test",
                ProxyScheme::Socks5h,
                1080,
                "socks5h://proxy.test:1080",
            ),
            (
                "socks4://proxy.test",
                ProxyScheme::Socks4a,
                1080,
                "socks4a://proxy.test:1080",
            ),
            (
                "socks4a://proxy.test",
                ProxyScheme::Socks4a,
                1080,
                "socks4a://proxy.test:1080",
            ),
        ] {
            let proxy = SelectedProxy::parse(raw).unwrap();
            assert_eq!(proxy.scheme(), scheme);
            assert_eq!(proxy.endpoint_host(), "proxy.test");
            assert_eq!(proxy.endpoint_port(), port);
            assert_eq!(proxy.transport_url(), transport_url);
            if raw.contains("://") {
                assert_eq!(
                    Url::parse(proxy.url()).unwrap().scheme(),
                    raw.split_once("://").unwrap().0
                );
            }
        }
    }

    #[test]
    fn proxy_parser_keeps_transport_port_aligned_with_dns_endpoint() {
        for (raw, expected_port, expected_url) in [
            ("http://proxy.test", 1080, "http://proxy.test:1080/"),
            ("https://proxy.test", 443, "https://proxy.test:443/"),
            ("http://proxy.test:80", 80, "http://proxy.test:80/"),
            ("https://proxy.test:443", 443, "https://proxy.test:443/"),
            ("http://proxy.test:8080", 8080, "http://proxy.test:8080/"),
            ("https://proxy.test:8443", 8443, "https://proxy.test:8443/"),
        ] {
            let proxy = SelectedProxy::parse(raw).unwrap();
            assert_eq!(proxy.endpoint_port(), expected_port, "{raw}");
            assert_eq!(proxy.transport_url(), expected_url, "{raw}");
        }
    }

    #[test]
    fn proxy_endpoint_override_is_allowed_and_target_override_is_rejected() {
        let target = Url::parse("https://origin.test/path").unwrap();
        let proxy = ProxyRoute::from_proxy_url("http://proxy.test:8080").unwrap();
        let proxy_override =
            HostResolveOverrides::parse(&["proxy.test:8080:192.0.2.1".to_owned()]).unwrap();
        proxy.validate_host_resolve(&target, &proxy_override).unwrap();

        let target_override =
            HostResolveOverrides::parse(&["origin.test:443:198.51.100.1".to_owned()]).unwrap();
        ProxyRoute::Direct.validate_host_resolve(&target, &target_override).unwrap();
        let error = proxy.validate_host_resolve(&target, &target_override).unwrap_err();
        assert!(error.to_string().contains("would be ignored"), "{error:#}");
    }

    #[test]
    fn environment_fallback_and_no_proxy_apply_to_websocket_schemes() {
        assert!(route("wss://target.test/socket", None, None, &[("ALL_PROXY", "http://127.0.0.1:9000")]).unwrap().is_proxy());
        assert_eq!(
            route("ws://api.example.com/socket", None, None, &[("http_proxy", "http://127.0.0.1:8080"), ("NO_PROXY", ".example.com")]).unwrap(),
            ProxyRoute::Direct
        );
    }
}
