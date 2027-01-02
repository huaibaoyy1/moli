//! iframe 的 `csp` 属性（CSP Embedded Enforcement）：属性校验、`Allow-CSP-From` 判定，
//! 以及“子页返回的策略是否不宽于要求”的比较。
//! <https://w3c.github.io/webappsec-cspee/>

use std::collections::BTreeSet;

use url::Url;

use super::{
    CHILD_SRC, CONNECT_SRC, DEFAULT_SRC, FRAME_SRC, IMG_SRC, MANIFEST_SRC, MEDIA_SRC, OBJECT_SRC,
    REQUIRE_TRUSTED_TYPES_FOR, SANDBOX, SCRIPT_SRC, SCRIPT_SRC_ATTR, SCRIPT_SRC_ELEM, STYLE_SRC,
    STYLE_SRC_ATTR, STYLE_SRC_ELEM, TRUSTED_TYPES, WORKER_SRC, csp_hash_source_value,
    csp_keyword_eq, csp_nonce_source_value, default_port_for_scheme, directive_source_list,
    parse_host_source, parsed_directives,
};

/// Chrome 忽略超过这个长度的 `csp` 属性。
const MAX_REQUIRED_CSP_LENGTH: usize = 4096;

/// 参与比较的指令与各自的回退顺序，第一项是指令自身。
const DIRECTIVES: &[&[&str]] = &[
    &[CHILD_SRC, DEFAULT_SRC],
    &[CONNECT_SRC, DEFAULT_SRC],
    &["font-src", DEFAULT_SRC],
    &[FRAME_SRC, CHILD_SRC, DEFAULT_SRC],
    &[IMG_SRC, DEFAULT_SRC],
    &[MANIFEST_SRC, DEFAULT_SRC],
    &[MEDIA_SRC, DEFAULT_SRC],
    &[OBJECT_SRC, DEFAULT_SRC],
    &[SCRIPT_SRC, DEFAULT_SRC],
    &[SCRIPT_SRC_ATTR, SCRIPT_SRC, DEFAULT_SRC],
    &[SCRIPT_SRC_ELEM, SCRIPT_SRC, DEFAULT_SRC],
    &[STYLE_SRC, DEFAULT_SRC],
    &[STYLE_SRC_ATTR, STYLE_SRC, DEFAULT_SRC],
    &[STYLE_SRC_ELEM, STYLE_SRC, DEFAULT_SRC],
    &[WORKER_SRC, CHILD_SRC, SCRIPT_SRC, DEFAULT_SRC],
    &["base-uri"],
    &["frame-ancestors"],
    &["form-action"],
];

type Directives<'a> = Vec<(&'a str, Vec<&'a str>)>;

/// 校验 `csp` 属性，返回可以写进 `Sec-Required-CSP` 的策略；不合法时整条忽略。
///
/// 只接受一条策略：不能有逗号、控制字符、非法指令名，也不能带上报指令。
pub(crate) fn valid_required_csp(attribute: &str) -> Option<String> {
    let policy = attribute.trim_matches(' ');
    if policy.is_empty()
        || attribute.len() > MAX_REQUIRED_CSP_LENGTH
        || !policy.bytes().all(|byte| matches!(byte, b' '..=b'~') && byte != b',')
    {
        return None;
    }
    let directives = parsed_directives(policy);
    let valid = !directives.is_empty()
        && directives.iter().all(|(name, _)| {
            name.bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                && !name.eq_ignore_ascii_case("report-uri")
                && !name.eq_ignore_ascii_case("report-to")
        });
    valid.then(|| policy.to_owned())
}

/// 响应的 `Allow-CSP-From` 是否同意嵌入方直接附加策略。
pub(crate) fn allow_csp_from_matches(
    headers: &[(String, Vec<u8>)],
    embedder: &moli_url::WebOrigin,
) -> bool {
    let mut values = headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("allow-csp-from"))
        .filter_map(|(_, value)| std::str::from_utf8(value).ok());
    let (Some(value), None) = (values.next(), values.next()) else {
        return false;
    };
    let value = value.trim_ascii();
    value == "*"
        || Url::parse(value)
            .is_ok_and(|url| moli_url::WebOrigin::from_url(&url).same_origin(embedder))
}

/// `required` 是否包含 `returned` 合起来的效果，即子页实际策略不宽于要求。
pub(crate) fn required_csp_subsumes(required: &str, returned: &[String], self_url: &Url) -> bool {
    let required = parsed_directives(required);
    let returned = returned
        .iter()
        .map(|policy| parsed_directives(policy))
        .collect::<Vec<_>>();
    DIRECTIVES
        .iter()
        .all(|names| fetch_directive_subsumes(names, &required, &returned, self_url))
        && sandbox_subsumes(&required, &returned)
        && (!requires_trusted_types_for_script(&required)
            || returned.iter().any(|policy| requires_trusted_types_for_script(policy)))
        && trusted_types_subsumes(&required, &returned)
}

/// 取指令的生效来源列表；回退到 `default-src` 时按指令自身算，否则按命中的指令算。
fn effective_directive<'a>(
    names: &[&'static str],
    directives: &'a Directives<'_>,
) -> Option<(&'static str, &'a [&'a str])> {
    names.iter().find_map(|name| {
        directive_source_list(directives, name).map(|sources| {
            let name = if *name == DEFAULT_SRC { names[0] } else { *name };
            (name, sources)
        })
    })
}

fn fetch_directive_subsumes(
    names: &[&'static str],
    required: &Directives<'_>,
    returned: &[Directives<'_>],
    self_url: &Url,
) -> bool {
    let Some((name, sources)) = effective_directive(names, required) else {
        return true;
    };
    let required = SourceList::parse(sources, self_url);
    let returned = returned
        .iter()
        .filter_map(|policy| effective_directive(names, policy))
        .map(|(_, sources)| SourceList::parse(sources, self_url))
        .collect::<Vec<_>>();
    let Some((first, rest)) = returned.split_first() else {
        return false;
    };
    let is_script = name.starts_with(SCRIPT_SRC);
    if is_script || name.starts_with(STYLE_SRC) {
        let nonces_intersect = first
            .nonces
            .iter()
            .any(|nonce| rest.iter().all(|list| list.nonces.contains(nonce)));
        let hashes_allowed = first
            .hashes
            .iter()
            .filter(|hash| rest.iter().all(|list| list.hashes.contains(*hash)))
            .all(|hash| required.hashes.contains(hash));
        if (nonces_intersect && required.nonces.is_empty())
            || !hashes_allowed
            || (!required.unsafe_eval && returned.iter().all(|list| list.unsafe_eval))
            || (!required.unsafe_hashes && returned.iter().all(|list| list.unsafe_hashes))
            || (!required.allows_all_inline(is_script)
                && returned.iter().all(|list| list.allows_all_inline(is_script)))
        {
            return false;
        }
    }
    let sources = rest.iter().fold(first.sources.clone(), |sources, list| {
        sources
            .iter()
            .flat_map(|left| list.sources.iter().filter_map(|right| left.intersect(right)))
            .collect()
    });
    let returned_dynamic = returned.iter().all(|list| list.strict_dynamic);
    if is_script && (required.strict_dynamic || returned_dynamic) {
        // `'strict-dynamic'` 让地址来源失效，只剩它自己能否对上。
        return required.strict_dynamic && (returned_dynamic || sources.is_empty());
    }
    sources
        .iter()
        .all(|source| required.sources.iter().any(|allowed| allowed.subsumes(source)))
}

/// `sandbox` 要求：返回的策略合起来放开的标志不能多于要求。
fn sandbox_subsumes(required: &Directives<'_>, returned: &[Directives<'_>]) -> bool {
    let Some(required) = directive_source_list(required, SANDBOX) else {
        return true;
    };
    let returned = returned
        .iter()
        .filter_map(|policy| directive_source_list(policy, SANDBOX))
        .collect::<Vec<_>>();
    let contains =
        |list: &[&str], token: &str| list.iter().any(|item| item.eq_ignore_ascii_case(token));
    returned.split_first().is_some_and(|(first, rest)| {
        first
            .iter()
            .filter(|token| rest.iter().all(|list| contains(list, token)))
            .all(|token| contains(required, token))
    })
}

fn requires_trusted_types_for_script(directives: &Directives<'_>) -> bool {
    directive_source_list(directives, REQUIRE_TRUSTED_TYPES_FOR)
        .is_some_and(|values| values.iter().any(|value| csp_keyword_eq(value, "script")))
}

#[derive(Default)]
struct TrustedTypesNames<'a> {
    any: bool,
    allow_duplicates: bool,
    names: BTreeSet<&'a str>,
}

impl<'a> TrustedTypesNames<'a> {
    fn parse(values: &[&'a str]) -> Self {
        let mut list = Self::default();
        for value in values {
            if *value == "*" {
                list.any = true;
            } else if csp_keyword_eq(value, "allow-duplicates") {
                list.allow_duplicates = true;
            } else if !value.starts_with('\'') {
                list.names.insert(*value);
            }
        }
        list
    }
}

/// `trusted-types` 要求返回策略的交集与要求完全一致，更严也不行。
fn trusted_types_subsumes(required: &Directives<'_>, returned: &[Directives<'_>]) -> bool {
    let Some(required) =
        directive_source_list(required, TRUSTED_TYPES).map(TrustedTypesNames::parse)
    else {
        return true;
    };
    let returned = returned
        .iter()
        .filter_map(|policy| directive_source_list(policy, TRUSTED_TYPES))
        .map(TrustedTypesNames::parse)
        .collect::<Vec<_>>();
    if returned.is_empty() {
        return false;
    }
    let any = returned.iter().all(|list| list.any);
    if required.any || any {
        return required.any == any;
    }
    let names = returned
        .iter()
        .flat_map(|list| list.names.iter().copied())
        .filter(|name| returned.iter().all(|list| list.any || list.names.contains(name)))
        .collect::<BTreeSet<_>>();
    names == required.names
        && (names.is_empty()
            || required.allow_duplicates == returned.iter().all(|list| list.allow_duplicates))
}

#[derive(Default)]
struct SourceList<'a> {
    sources: Vec<Source>,
    nonces: BTreeSet<&'a str>,
    hashes: BTreeSet<&'a str>,
    unsafe_inline: bool,
    unsafe_eval: bool,
    unsafe_hashes: bool,
    strict_dynamic: bool,
}

impl<'a> SourceList<'a> {
    fn parse(tokens: &[&'a str], self_url: &Url) -> Self {
        let mut list = Self::default();
        for token in tokens {
            if csp_keyword_eq(token, "self") {
                list.sources.extend(Source::from_url(self_url));
            } else if csp_keyword_eq(token, "unsafe-inline") {
                list.unsafe_inline = true;
            } else if csp_keyword_eq(token, "unsafe-eval") {
                list.unsafe_eval = true;
            } else if csp_keyword_eq(token, "unsafe-hashes") {
                list.unsafe_hashes = true;
            } else if csp_keyword_eq(token, "strict-dynamic") {
                list.strict_dynamic = true;
            } else if csp_nonce_source_value(token).is_some() {
                list.nonces.insert(*token);
            } else if csp_hash_source_value(token).is_some() {
                list.hashes.insert(*token);
            } else if *token == "*" {
                list.sources.extend(
                    ["ftp", "ws", "http", self_url.scheme()].map(Source::scheme_only),
                );
            } else {
                list.sources.extend(Source::parse(token, self_url.scheme()));
            }
        }
        list
    }

    /// 是否放行所有内联代码；`nonce`、哈希与脚本的 `'strict-dynamic'` 会让 `'unsafe-inline'` 失效。
    fn allows_all_inline(&self, is_script: bool) -> bool {
        self.unsafe_inline
            && self.nonces.is_empty()
            && self.hashes.is_empty()
            && !(is_script && self.strict_dynamic)
    }
}

/// 一条地址来源表达式。`host` 不含前导 `*.`，单独的 `*` 存成空主机加通配。
#[derive(Clone, Debug)]
struct Source {
    scheme: String,
    scheme_only: bool,
    host: String,
    host_wildcard: bool,
    port: Option<u16>,
    port_wildcard: bool,
    path: String,
}

impl Source {
    fn scheme_only(scheme: &str) -> Self {
        Self {
            scheme: scheme.to_ascii_lowercase(),
            scheme_only: true,
            host: String::new(),
            host_wildcard: false,
            port: None,
            port_wildcard: false,
            path: String::new(),
        }
    }

    fn from_url(url: &Url) -> Option<Self> {
        Some(Self {
            scheme_only: false,
            host: url.host_str()?.to_ascii_lowercase(),
            port: url.port_or_known_default(),
            ..Self::scheme_only(url.scheme())
        })
    }

    fn parse(token: &str, default_scheme: &str) -> Option<Self> {
        if let Some(scheme) = token.strip_suffix(':') {
            let mut bytes = scheme.bytes();
            let valid = bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic())
                && bytes.all(|byte| {
                    byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')
                });
            return valid.then(|| Self::scheme_only(scheme));
        }
        let source = parse_host_source(token)?;
        let (host, host_wildcard) = match source.host {
            "*" => ("", true),
            host => host
                .strip_prefix("*.")
                .map_or((host, false), |host| (host, true)),
        };
        Some(Self {
            scheme_only: false,
            host: host.to_ascii_lowercase(),
            host_wildcard,
            port: source.port.and_then(|port| port.parse().ok()),
            port_wildcard: source.port == Some("*"),
            path: source.path.unwrap_or_default().to_owned(),
            ..Self::scheme_only(source.scheme.unwrap_or(default_scheme))
        })
    }

    fn effective_port(&self) -> Option<u16> {
        self.port.or_else(|| default_port_for_scheme(&self.scheme))
    }

    /// `self` 是否包含 `other`。
    fn subsumes(&self, other: &Self) -> bool {
        if !scheme_subsumes(&self.scheme, &other.scheme) {
            return false;
        }
        if self.scheme_only || other.scheme_only {
            return self.scheme_only;
        }
        self.host_subsumes(other) && self.port_subsumes(other) && self.path_subsumes(other)
    }

    fn host_subsumes(&self, other: &Self) -> bool {
        if !self.host_wildcard {
            return !other.host_wildcard && self.host == other.host;
        }
        self.host.is_empty()
            || (other.host_wildcard && other.host == self.host)
            || other
                .host
                .strip_suffix(self.host.as_str())
                .is_some_and(|prefix| prefix.ends_with('.'))
    }

    fn port_subsumes(&self, other: &Self) -> bool {
        if self.port_wildcard {
            return true;
        }
        if other.port_wildcard {
            return false;
        }
        let (left, right) = (self.effective_port(), other.effective_port());
        left == right
            || (self.port.is_none() && other.port.is_none())
            || (left == Some(80)
                && right == Some(443)
                && is_secure_upgrade(&self.scheme, &other.scheme))
    }

    fn path_subsumes(&self, other: &Self) -> bool {
        self.path.is_empty()
            || self.path == "/"
            || if self.path.ends_with('/') {
                other.path.starts_with(&self.path)
            } else {
                self.path == other.path
            }
    }

    /// 两条来源同时满足时剩下的来源；没有交集返回 `None`。
    fn intersect(&self, other: &Self) -> Option<Self> {
        let scheme = if scheme_subsumes(&self.scheme, &other.scheme) {
            other.scheme.clone()
        } else if scheme_subsumes(&other.scheme, &self.scheme) {
            self.scheme.clone()
        } else {
            return None;
        };
        if self.scheme_only || other.scheme_only {
            let narrower = if self.scheme_only { other } else { self };
            return Some(Self {
                scheme,
                ..narrower.clone()
            });
        }
        let pick = |left: bool, right: bool| {
            if left {
                Some(other)
            } else {
                right.then_some(self)
            }
        };
        let host = pick(self.host_subsumes(other), other.host_subsumes(self))?;
        let port = pick(self.port_subsumes(other), other.port_subsumes(self))?;
        let path = pick(self.path_subsumes(other), other.path_subsumes(self))?;
        Some(Self {
            scheme,
            scheme_only: false,
            host: host.host.clone(),
            host_wildcard: host.host_wildcard,
            port: port.port,
            port_wildcard: port.port_wildcard,
            path: path.path.clone(),
        })
    }
}

fn is_secure_upgrade(from: &str, to: &str) -> bool {
    matches!((from, to), ("http", "https") | ("ws", "wss"))
}

fn scheme_subsumes(required: &str, returned: &str) -> bool {
    required == returned || is_secure_upgrade(required, returned)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 用例取自 WPT `content-security-policy/embedded-enforcement/subsumption_algorithm-*`，
    /// 每条是 `[要求, [返回的策略...], 是否应当加载]`。
    #[test]
    fn required_csp_subsumption_matches_wpt() {
        let cases: Vec<(String, Vec<String>, bool)> =
            serde_json::from_str(include_str!("embedded_enforcement_cases.json"))
                .expect("subsumption cases should parse");
        let self_url = Url::parse("http://x.test:8000/").unwrap();
        let mismatches = cases
            .iter()
            .filter(|(required, returned, expected)| {
                required_csp_subsumes(required, returned, &self_url) != *expected
            })
            .collect::<Vec<_>>();
        assert!(mismatches.is_empty(), "{mismatches:#?}");
    }

    #[test]
    fn required_csp_attribute_rejects_unsafe_values() {
        for valid in [
            "script-src 'unsafe-inline'",
            "completely wrong csp",
            "media-src http://example.com; invalid-policy-name http://example.com",
            "script-src 'unsafe-inline' 127.0.0.1:8000/path?query=string",
        ] {
            assert_eq!(valid_required_csp(valid).as_deref(), Some(valid));
        }
        for invalid in [
            "",
            " ; ",
            "script-src 'self', object-src 'none'",
            "media-src%20127.0.0.1%3A8000",
            "i//nvalid-policy-name http://example.com",
            "script-src 'unsafe-inline'; report-uri /r",
            "script-src 'unsafe-inline'; Report-To r",
            "style-src\r\nTest-Header-Injection: dummy",
            "style-src\n'unsafe-inline'",
        ] {
            assert_eq!(valid_required_csp(invalid), None, "{invalid:?}");
        }
        assert_eq!(
            valid_required_csp(&format!("style-src {}", "a ".repeat(2044))),
            None
        );
    }

    #[test]
    fn allow_csp_from_requires_single_star_or_embedder_origin() {
        let embedder =
            moli_url::WebOrigin::from_url(&Url::parse("http://e.test:8000/page").unwrap());
        let allows = |values: &[&str]| {
            let headers = values
                .iter()
                .map(|value| ("Allow-CSP-From".to_owned(), value.as_bytes().to_vec()))
                .collect::<Vec<_>>();
            allow_csp_from_matches(&headers, &embedder)
        };
        assert!(allows(&["*"]));
        assert!(allows(&["http://e.test:8000"]));
        assert!(!allows(&[]));
        assert!(!allows(&[""]));
        assert!(!allows(&["http://example.com:888"]));
        assert!(!allows(&["* \u{a2}"]));
    }
}
