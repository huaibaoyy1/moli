//! 权限策略：`Permissions-Policy`（及旧 `Feature-Policy`）响应头、iframe 的 `allow` 系列属性，
//! 以及它们在框架之间的继承。规则与 Chrome 逐项对照，见 `doc/references/IFRAME_PERMISSIONS_DIFF.md`。

use std::sync::Arc;
use url::{Origin, Url};

/// 默认对所有来源开放的功能。
const DEFAULT_ALL: &[&str] = &[
    "aria-notify",
    "attribution-reporting",
    "browsing-topics",
    "ch-save-data",
    "ch-ua",
    "ch-ua-high-entropy-values",
    "ch-ua-mobile",
    "ch-ua-platform",
    "deferred-fetch-minimal",
    "focus-without-user-activation",
    "gamepad",
    "interest-cohort",
    "join-ad-interest-group",
    "media-playback-while-not-visible",
    "picture-in-picture",
    "private-aggregation",
    "private-state-token-issuance",
    "private-state-token-redemption",
    "run-ad-auction",
    "shared-storage",
    "shared-storage-select-url",
    "storage-access",
    "sync-xhr",
    "unload",
];

/// 默认只对自己来源开放的功能。
const DEFAULT_SELF: &[&str] = &[
    "accelerometer",
    "autoplay",
    "camera",
    "captured-surface-control",
    "ch-device-memory",
    "ch-downlink",
    "ch-dpr",
    "ch-ect",
    "ch-prefers-color-scheme",
    "ch-prefers-reduced-motion",
    "ch-prefers-reduced-transparency",
    "ch-rtt",
    "ch-ua-arch",
    "ch-ua-bitness",
    "ch-ua-form-factors",
    "ch-ua-full-version",
    "ch-ua-full-version-list",
    "ch-ua-model",
    "ch-ua-platform-version",
    "ch-ua-wow64",
    "ch-viewport-height",
    "ch-viewport-width",
    "ch-width",
    "clipboard-read",
    "clipboard-write",
    "compute-pressure",
    "cross-origin-isolated",
    "deferred-fetch",
    "digital-credentials-create",
    "digital-credentials-get",
    "display-capture",
    "encrypted-media",
    "fullscreen",
    "geolocation",
    "gyroscope",
    "hid",
    "identity-credentials-get",
    "idle-detection",
    "keyboard-map",
    "language-detector",
    "language-model",
    "local-fonts",
    "local-network",
    "local-network-access",
    "loopback-network",
    "magnetometer",
    "microphone",
    "midi",
    "on-device-speech-recognition",
    "otp-credentials",
    "payment",
    "publickey-credentials-create",
    "publickey-credentials-get",
    "screen-wake-lock",
    "serial",
    "speaker-selection",
    "summarizer",
    // WebMCP 使用，不出现在 `featurePolicy.features()` 里。
    "tools",
    "translator",
    "usb",
    "web-app-installation",
    "window-management",
    "xr-spatial-tracking",
];

/// 功能在位图里的序号：先 `DEFAULT_ALL`，再 `DEFAULT_SELF`，最后一位代表配置里出现的未知功能。
const UNKNOWN_FEATURE: usize = DEFAULT_ALL.len() + DEFAULT_SELF.len();
const _: () = assert!(UNKNOWN_FEATURE < 128);

/// 功能名（区分大小写）对应的序号；不认识的返回 `None`。
fn feature_index(name: &str) -> Option<usize> {
    DEFAULT_ALL
        .iter()
        .position(|feature| *feature == name)
        .or_else(|| {
            DEFAULT_SELF
                .iter()
                .position(|feature| *feature == name)
                .map(|index| DEFAULT_ALL.len() + index)
        })
}

/// 一份文档的权限策略。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DocumentPermissionsPolicy {
    /// 对文档自己的来源生效的功能，按功能序号取位。
    enabled: u128,
    /// 父文档与容器放开的功能；没有放开的，响应头也要不回来。
    inherited: u128,
    /// 响应头里写明的功能与允许名单。
    declared: Option<Arc<[(usize, Allowlist)]>>,
}

impl Default for DocumentPermissionsPolicy {
    fn default() -> Self {
        Self {
            enabled: u128::MAX,
            inherited: u128::MAX,
            declared: None,
        }
    }
}

/// iframe 元素上影响权限的属性。
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ContainerPermissions<'a> {
    pub(crate) allow: Option<&'a str>,
    pub(crate) allow_fullscreen: bool,
    pub(crate) allow_payment: bool,
    /// `<object>`、`<embed>` 里的文档不能全屏。
    pub(crate) forbids_fullscreen: bool,
}

impl DocumentPermissionsPolicy {
    /// 文档自己能否使用该功能；不认识的功能按默认只给自己处理。
    pub(crate) fn allows(&self, feature: &str) -> bool {
        bit(
            self.enabled,
            feature_index(feature).unwrap_or(UNKNOWN_FEATURE),
        )
    }

    pub(crate) fn gamepad_enabled(&self) -> bool {
        self.allows("gamepad")
    }

    /// 文档是否获准使用全屏；决定 `document.fullscreenEnabled`。
    pub(crate) fn fullscreen_enabled(&self) -> bool {
        self.allows("fullscreen")
    }

    pub(crate) fn tools_enabled(&self) -> bool {
        self.allows("tools")
    }

    /// `featurePolicy.allowsFeature(feature, origin)`；`own` 是文档自己的来源。
    pub(crate) fn allows_origin(&self, feature: &str, origin: &Origin, own: &Origin) -> bool {
        self.feature_allows_origin(
            feature_index(feature).unwrap_or(UNKNOWN_FEATURE),
            origin,
            own,
        )
    }

    /// `featurePolicy.getAllowlistForFeature(feature)`；不透明来源没有可写出的名字，不列。
    pub(crate) fn allowlist(&self, feature: &str, own: &Origin) -> Vec<String> {
        let index = feature_index(feature).unwrap_or(UNKNOWN_FEATURE);
        if !bit(self.inherited, index) {
            return Vec::new();
        }
        let own = matches!(own, Origin::Tuple(..)).then(|| own.ascii_serialization());
        match self.declared_allowlist(index) {
            Some(list) if list.all => vec!["*".to_owned()],
            Some(list) => own
                .filter(|_| list.matches_self)
                .into_iter()
                .chain(list.origins.iter().map(AllowedOrigin::serialization))
                .collect(),
            None if index < DEFAULT_ALL.len() => vec!["*".to_owned()],
            None => own.into_iter().collect(),
        }
    }

    fn declared_allowlist(&self, index: usize) -> Option<&Allowlist> {
        self.declared
            .iter()
            .flat_map(|declared| declared.iter())
            .find(|(feature, _)| *feature == index)
            .map(|(_, list)| list)
    }

    fn feature_allows_origin(&self, index: usize, origin: &Origin, own: &Origin) -> bool {
        bit(self.inherited, index)
            && match self.declared_allowlist(index) {
                Some(list) => list.matches(origin, own),
                None => index < DEFAULT_ALL.len() || origin == own,
            }
    }

    /// 在继承来的策略 `self` 上叠加文档自己响应头的策略。
    pub(crate) fn intersect(&self, response: &Self) -> Self {
        Self {
            enabled: self.enabled & response.enabled,
            inherited: self.inherited & response.inherited,
            declared: response.declared.clone(),
        }
    }

    /// 解析响应头。`Permissions-Policy` 语法有错时整条作废；同名功能以它为准，旧头只补它没写的。
    pub(crate) fn from_navigation_response_headers(
        headers: &[(String, Vec<u8>)],
        document_url: &Url,
    ) -> Self {
        let mut declared: Vec<(usize, Allowlist)> = Vec::new();
        for (feature, list) in parse_permissions_policy_header(&joined_header(
            headers,
            "permissions-policy",
            ", ",
        ))
        .unwrap_or_default()
        {
            let Some(index) = feature_index(&feature) else {
                continue;
            };
            // 同名取最后一条。
            declared.retain(|(existing, _)| *existing != index);
            declared.push((index, list));
        }
        for directive in joined_header(headers, "feature-policy", ";").split([';', ',']) {
            if let Some((index, tokens)) = split_directive(directive)
                && !declared.iter().any(|(existing, _)| *existing == index)
            {
                declared.push((index, parse_legacy_allowlist(&tokens)));
            }
        }
        if declared.is_empty() {
            return Self::default();
        }
        Self {
            declared: Some(declared.into()),
            ..Self::default()
        }
        .for_document_origin(&document_url.origin())
    }

    /// 子文档从父文档得到的策略：父文档自己可用、父文档响应头允许子来源、容器属性也放开。
    ///
    /// `source_origin` 是 `src` 声明的来源，`child_origin` 是跳转后文档的实际来源。
    pub(crate) fn delegated_to_child(
        &self,
        parent_origin: &Origin,
        child_origin: &Origin,
        source_origin: &Origin,
        container: ContainerPermissions<'_>,
    ) -> Self {
        let container = container.allowlists(parent_origin, source_origin);
        let allowed = (0..=UNKNOWN_FEATURE)
            .filter(|index| {
                bit(self.enabled, *index)
                    && self
                        .declared_allowlist(*index)
                        .is_none_or(|list| list.matches(child_origin, parent_origin))
                    && match container.iter().find(|(feature, _)| feature == index) {
                        Some((_, list)) => list.matches(child_origin, parent_origin),
                        None => *index < DEFAULT_ALL.len() || child_origin == parent_origin,
                    }
            })
            .fold(0, |bits, index| bits | (1 << index));
        Self {
            enabled: allowed,
            inherited: allowed,
            declared: None,
        }
    }

    /// 按文档的实际来源重新计算自己可用的功能；沙箱会让来源与地址不同。
    pub(crate) fn for_document_origin(&self, origin: &Origin) -> Self {
        let enabled = (0..=UNKNOWN_FEATURE)
            .filter(|index| self.feature_allows_origin(*index, origin, origin))
            .fold(0, |bits, index| bits | (1 << index));
        Self {
            enabled,
            ..self.clone()
        }
    }
}

fn bit(bits: u128, index: usize) -> bool {
    bits >> index & 1 == 1
}

impl ContainerPermissions<'_> {
    /// 每个功能的允许名单；同名以第一条为准，`allowfullscreen` 等属性只补 `allow` 没写的。
    fn allowlists(&self, parent_origin: &Origin, source_origin: &Origin) -> Vec<(usize, Allowlist)> {
        let mut lists: Vec<(usize, Allowlist)> = Vec::new();
        let add = |feature: usize, list: Allowlist, lists: &mut Vec<(usize, Allowlist)>| {
            if !lists.iter().any(|(existing, _)| *existing == feature) {
                lists.push((feature, list));
            }
        };
        for directive in self.allow.unwrap_or_default().split(';') {
            if let Some((index, tokens)) = split_directive(directive) {
                let list = parse_container_allowlist(&tokens, parent_origin, source_origin);
                add(index, list, &mut lists);
            }
        }
        let attribute = |enabled: bool, feature: &str, all: bool| {
            enabled
                .then(|| feature_index(feature))
                .flatten()
                .map(|index| {
                    let list = Allowlist {
                        all,
                        ..Allowlist::default()
                    };
                    (index, list)
                })
        };
        for (index, list) in [
            attribute(self.forbids_fullscreen, "fullscreen", false),
            attribute(self.allow_fullscreen, "fullscreen", true),
            attribute(self.allow_payment, "payment", true),
        ]
        .into_iter()
        .flatten()
        {
            add(index, list, &mut lists);
        }
        lists
    }
}

/// 一个功能的允许名单。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Allowlist {
    all: bool,
    matches_self: bool,
    /// `'src'` 指向不透明来源（`data:`、沙箱）时，任何不透明来源都算匹配。
    matches_opaque_source: bool,
    origins: Vec<AllowedOrigin>,
}

impl Allowlist {
    fn matches(&self, origin: &Origin, own: &Origin) -> bool {
        self.all
            || (self.matches_self && origin == own)
            || (self.matches_opaque_source && matches!(origin, Origin::Opaque(_)))
            || self.origins.iter().any(|allowed| allowed.matches(origin))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum AllowedOrigin {
    Exact(Origin),
    /// `https://*.example.com`：`suffix` 含开头的点。
    Subdomains {
        scheme: String,
        suffix: String,
        port: u16,
        text: String,
    },
}

impl AllowedOrigin {
    fn parse(value: &str) -> Option<Self> {
        if let Some((scheme, rest)) = value.split_once("://*.") {
            let base = Url::parse(&format!("{scheme}://{rest}")).ok()?;
            return Some(Self::Subdomains {
                scheme: base.scheme().to_owned(),
                suffix: format!(".{}", base.host_str()?),
                port: base.port_or_known_default()?,
                text: value.to_owned(),
            });
        }
        let origin = Url::parse(value).ok()?.origin();
        matches!(origin, Origin::Tuple(..)).then_some(Self::Exact(origin))
    }

    fn matches(&self, origin: &Origin) -> bool {
        match (self, origin) {
            (Self::Exact(allowed), origin) => allowed == origin,
            (
                Self::Subdomains {
                    scheme,
                    suffix,
                    port,
                    ..
                },
                Origin::Tuple(origin_scheme, host, origin_port),
            ) => scheme == origin_scheme && port == origin_port && host.to_string().ends_with(suffix),
            (Self::Subdomains { .. }, Origin::Opaque(_)) => false,
        }
    }

    fn serialization(&self) -> String {
        match self {
            Self::Exact(origin) => origin.ascii_serialization(),
            Self::Subdomains { text, .. } => text.clone(),
        }
    }
}

fn joined_header(headers: &[(String, Vec<u8>)], name: &str, separator: &str) -> String {
    headers
        .iter()
        .filter(|(header, _)| header.eq_ignore_ascii_case(name))
        .map(|(_, value)| moli_fetch::decode_header_value(value))
        .collect::<Vec<_>>()
        .join(separator)
}

/// 拆开 `名字 来源 来源…`；名字不认识或大小写不符时整条忽略。
fn split_directive(directive: &str) -> Option<(usize, Vec<&str>)> {
    let mut tokens = directive.split_ascii_whitespace();
    let index = feature_index(tokens.next()?)?;
    Some((index, tokens.collect()))
}

/// `allow` 属性的名单：缺省等于 `'src'`；`'none'` 与别的值同写时被忽略，单写则名单为空。
fn parse_container_allowlist(
    tokens: &[&str],
    parent_origin: &Origin,
    source_origin: &Origin,
) -> Allowlist {
    let mut list = Allowlist::default();
    let tokens = if tokens.is_empty() {
        &["'src'"][..]
    } else {
        tokens
    };
    for token in tokens {
        if *token == "*" {
            list.all = true;
        } else if token.eq_ignore_ascii_case("'self'") {
            list.origins.push(AllowedOrigin::Exact(parent_origin.clone()));
        } else if token.eq_ignore_ascii_case("'src'") {
            if matches!(source_origin, Origin::Opaque(_)) {
                list.matches_opaque_source = true;
            } else {
                list.origins.push(AllowedOrigin::Exact(source_origin.clone()));
            }
        } else {
            list.origins.extend(AllowedOrigin::parse(token));
        }
    }
    list
}

/// 旧 `Feature-Policy` 响应头的名单：缺省等于 `'self'`。
fn parse_legacy_allowlist(tokens: &[&str]) -> Allowlist {
    let mut list = Allowlist {
        matches_self: tokens.is_empty(),
        ..Allowlist::default()
    };
    for token in tokens {
        if *token == "*" {
            list.all = true;
        } else if token.eq_ignore_ascii_case("'self'") {
            list.matches_self = true;
        } else {
            list.origins.extend(AllowedOrigin::parse(token));
        }
    }
    list
}

/// 按结构化字段字典解析 `Permissions-Policy`；任何一处语法错误都返回 `None`。
/// <https://www.rfc-editor.org/rfc/rfc8941#section-4.2.2>
fn parse_permissions_policy_header(value: &str) -> Option<Vec<(String, Allowlist)>> {
    let mut parser = FieldParser {
        rest: value.trim_matches(' ').as_bytes(),
    };
    let mut members = Vec::new();
    while !parser.rest.is_empty() {
        let key = parser.key()?;
        let mut list = Allowlist::default();
        if parser.take(b'=') {
            if parser.take(b'(') {
                loop {
                    while parser.take(b' ') {}
                    if parser.take(b')') {
                        break;
                    }
                    parser.item()?.add_to(&mut list);
                    if !matches!(parser.rest.first(), Some(b' ' | b')')) {
                        return None;
                    }
                }
                parser.parameters()?;
            } else {
                parser.item()?.add_to(&mut list);
            }
        } else {
            parser.parameters()?;
        }
        members.push((key, list));
        parser.skip_blank();
        if parser.rest.is_empty() {
            break;
        }
        if !parser.take(b',') {
            return None;
        }
        parser.skip_blank();
        if parser.rest.is_empty() {
            return None;
        }
    }
    Some(members)
}

/// 名单里的一项；数字、布尔等其他类型不表示任何来源。
enum FieldItem {
    Token(String),
    String(String),
    Other,
}

impl FieldItem {
    fn add_to(self, list: &mut Allowlist) {
        match self {
            Self::Token(token) if token == "*" => list.all = true,
            Self::Token(token) if token == "self" => list.matches_self = true,
            Self::String(value) => list.origins.extend(AllowedOrigin::parse(&value)),
            Self::Token(_) | Self::Other => {}
        }
    }
}

struct FieldParser<'a> {
    rest: &'a [u8],
}

impl FieldParser<'_> {
    fn take(&mut self, byte: u8) -> bool {
        let matched = self.rest.first() == Some(&byte);
        if matched {
            self.rest = &self.rest[1..];
        }
        matched
    }

    fn take_while(&mut self, accept: impl Fn(u8) -> bool) -> String {
        let end = self
            .rest
            .iter()
            .position(|byte| !accept(*byte))
            .unwrap_or(self.rest.len());
        let (taken, rest) = self.rest.split_at(end);
        self.rest = rest;
        taken.iter().map(|byte| char::from(*byte)).collect()
    }

    fn skip_blank(&mut self) {
        while self.take(b' ') || self.take(b'\t') {}
    }

    fn key(&mut self) -> Option<String> {
        self.rest
            .first()
            .filter(|byte| byte.is_ascii_lowercase() || **byte == b'*')?;
        Some(self.take_while(|byte| {
            byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || matches!(byte, b'_' | b'-' | b'.' | b'*')
        }))
    }

    fn bare_item(&mut self) -> Option<FieldItem> {
        match *self.rest.first()? {
            b'"' => {
                self.take(b'"');
                let mut value = String::new();
                loop {
                    let (byte, rest) = self.rest.split_first()?;
                    self.rest = rest;
                    match byte {
                        b'"' => return Some(FieldItem::String(value)),
                        b'\\' => {
                            let (escaped, rest) = self.rest.split_first()?;
                            self.rest = rest;
                            if !matches!(escaped, b'"' | b'\\') {
                                return None;
                            }
                            value.push(char::from(*escaped));
                        }
                        b' '..=b'~' => value.push(char::from(*byte)),
                        _ => return None,
                    }
                }
            }
            b'?' => {
                self.take(b'?');
                (self.take(b'0') || self.take(b'1')).then_some(FieldItem::Other)
            }
            b'-' | b'0'..=b'9' => {
                self.take(b'-');
                let number = self.take_while(|byte| byte.is_ascii_digit() || byte == b'.');
                number
                    .parse::<f64>()
                    .ok()
                    .filter(|_| number.starts_with(|char: char| char.is_ascii_digit()))
                    .map(|_| FieldItem::Other)
            }
            byte if byte.is_ascii_alphabetic() || byte == b'*' => {
                Some(FieldItem::Token(self.take_while(|byte| {
                    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~:/".contains(&byte)
                })))
            }
            _ => None,
        }
    }

    fn item(&mut self) -> Option<FieldItem> {
        let item = self.bare_item()?;
        self.parameters()?;
        Some(item)
    }

    /// 跳过 `;名字=值` 参数，只校验语法。
    fn parameters(&mut self) -> Option<()> {
        while self.take(b';') {
            while self.take(b' ') {}
            self.key()?;
            if self.take(b'=') {
                self.bare_item()?;
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl DocumentPermissionsPolicy {
        fn delegated_to_child_urls(
            &self,
            parent: &Url,
            child: &Url,
            inherits: bool,
            allow: Option<&str>,
        ) -> Self {
            let parent_origin = parent.origin();
            let child_origin = if inherits {
                parent_origin.clone()
            } else {
                child.origin()
            };
            let container = ContainerPermissions {
                allow,
                ..ContainerPermissions::default()
            };
            self.delegated_to_child(&parent_origin, &child_origin, &child_origin, container)
        }
    }

    fn url(value: &str) -> Url {
        Url::parse(value).unwrap()
    }

    #[test]
    fn tools_headers_bind_self_to_the_sandboxed_document_origin() {
        let document = url("https://parent.test/child");
        for (allowlist, expected) in [
            ("tools=(self)", true),
            ("tools=*", true),
            ("tools=(\"https://parent.test\")", false),
        ] {
            let policy =
                crate::document_runtime::DocumentPolicyContainer::from_navigation_response_headers(
                    &[
                        ("permissions-policy".into(), allowlist.as_bytes().to_vec()),
                        (
                            "content-security-policy".into(),
                            b"sandbox allow-scripts".to_vec(),
                        ),
                    ],
                    &document,
                );
            assert!(policy.sandbox.forces_opaque_origin);
            assert_eq!(
                policy.permissions_policy.tools_enabled(),
                expected,
                "{allowlist}"
            );
        }
    }

    #[test]
    fn tools_policy_defaults_to_self_and_requires_both_parent_and_container_permission() {
        let parent = url("https://parent.test/");
        let same = url("https://parent.test/child");
        let other = url("https://other.test/");
        let allowed = DocumentPermissionsPolicy::default();
        assert!(
            allowed
                .delegated_to_child_urls(&parent, &same, false, None)
                .tools_enabled()
        );
        assert!(
            !allowed
                .delegated_to_child_urls(&parent, &other, false, None)
                .tools_enabled()
        );
        assert!(
            allowed
                .delegated_to_child_urls(&parent, &other, false, Some("tools *"))
                .tools_enabled()
        );
        assert!(
            !allowed
                .delegated_to_child_urls(&parent, &same, false, Some("tools 'none'"))
                .tools_enabled()
        );
        let denied = DocumentPermissionsPolicy::from_navigation_response_headers(
            &[("Permissions-Policy".into(), b"tools=()".to_vec())],
            &parent,
        );
        assert!(
            !denied
                .delegated_to_child_urls(&parent, &other, false, Some("tools *"))
                .tools_enabled()
        );
        assert!(denied.gamepad_enabled());
    }

    #[test]
    fn tools_response_allowlist_bounds_container_delegation() {
        let parent = url("https://parent.test/");
        for (header, child, allowed) in [
            ("tools=(self)", "https://parent.test/child", true),
            ("tools=(self)", "https://other.test/child", false),
            ("tools=()", "https://parent.test/child", false),
            ("tools=*", "https://other.test/child", true),
            (
                "tools=(self \"https://allowed.test\")",
                "https://allowed.test/child",
                true,
            ),
            (
                "tools=(self \"https://allowed.test\")",
                "https://other.test/child",
                false,
            ),
            (
                "tools=(\"https://allowed.test\")",
                "https://allowed.test/child",
                false,
            ),
        ] {
            let policy = DocumentPermissionsPolicy::from_navigation_response_headers(
                &[("Permissions-Policy".into(), header.as_bytes().to_vec())],
                &parent,
            );
            assert_eq!(
                policy
                    .delegated_to_child_urls(&parent, &url(child), false, Some("tools *"))
                    .tools_enabled(),
                allowed,
                "{header} -> {child}"
            );
        }
        let policy = DocumentPermissionsPolicy::from_navigation_response_headers(
            &[("Permissions-Policy".into(), b"tools=(self)".to_vec())],
            &parent,
        );
        assert!(
            policy
                .delegated_to_child_urls(&parent, &url("about:blank"), true, None)
                .tools_enabled()
        );
        let inherited = DocumentPermissionsPolicy::default().delegated_to_child_urls(
            &parent,
            &url("https://child.test/"),
            false,
            Some("tools *"),
        );
        let child_header = DocumentPermissionsPolicy::from_navigation_response_headers(
            &[("Permissions-Policy".into(), b"tools=(self)".to_vec())],
            &url("https://child.test/"),
        );
        let child = inherited.intersect(&child_header);
        assert!(
            !child
                .delegated_to_child_urls(
                    &url("https://child.test/"),
                    &parent,
                    false,
                    Some("tools *")
                )
                .tools_enabled()
        );
    }

    #[test]
    fn permissions_policy_header_takes_precedence_over_legacy_feature_policy() {
        let policy = DocumentPermissionsPolicy::from_navigation_response_headers(
            &[
                ("Permissions-Policy".to_owned(), b"gamepad=*".to_vec()),
                ("Feature-Policy".to_owned(), b"gamepad 'none'".to_vec()),
            ],
            &url("https://example.test/document"),
        );
        assert!(policy.gamepad_enabled());
    }

    #[test]
    fn permissions_policy_response_none_disables_recognized_features() {
        let policy = DocumentPermissionsPolicy::from_navigation_response_headers(
            &[("permissions-policy".to_owned(), b"gamepad=()".to_vec())],
            &url("https://example.test/document"),
        );
        assert!(!policy.gamepad_enabled());
    }

    #[test]
    fn iframe_gamepad_policy_uses_default_wildcard_allowlist_and_explicit_delegation() {
        let parent = url("https://parent.test/page");
        let same_origin = url("https://parent.test/child");
        let cross_origin = url("data:text/html,child");
        let policy = DocumentPermissionsPolicy::default();

        let same = policy.delegated_to_child_urls(&parent, &same_origin, false, None);
        assert!(same.gamepad_enabled());

        let cross = policy.delegated_to_child_urls(&parent, &cross_origin, false, None);
        assert!(cross.gamepad_enabled());

        let delegated = policy.delegated_to_child_urls(
            &parent,
            &cross_origin,
            false,
            Some("payment; gamepad *"),
        );
        assert!(delegated.gamepad_enabled());
    }

    #[test]
    fn iframe_none_and_parent_policy_cannot_be_overridden() {
        let parent = url("https://parent.test/page");
        let child = url("https://parent.test/child");
        let denied = DocumentPermissionsPolicy::default().delegated_to_child_urls(
            &parent,
            &child,
            false,
            Some("gamepad 'none'"),
        );
        assert!(!denied.gamepad_enabled());

        let parent_denied = DocumentPermissionsPolicy::from_navigation_response_headers(
            &[("Permissions-Policy".into(), b"gamepad=()".to_vec())],
            &parent,
        );
        let delegated = parent_denied.delegated_to_child_urls(
            &parent,
            &url("https://other.test/child"),
            false,
            Some("gamepad *"),
        );
        assert!(!delegated.gamepad_enabled());
    }

    fn header_policy(name: &str, value: &str) -> DocumentPermissionsPolicy {
        DocumentPermissionsPolicy::from_navigation_response_headers(
            &[(name.to_owned(), value.as_bytes().to_vec())],
            &url("https://a.test/"),
        )
    }

    /// 与 Chrome 实测的“各种写法”一致。
    #[test]
    fn permissions_policy_header_follows_structured_field_rules() {
        let own = url("https://a.test/").origin();
        let policy = header_policy(
            "Permissions-Policy",
            "geolocation=(), geolocation=*, camera=(self \"https://a.test\" \"https://*.b.test\"), microphone=self, midi=(\"https://c.test\"), usb=(SELF), hid=\"x\", serial, gyroscope=(none), fullscreen=( self ), payment=*;report-to=a, nope=()",
        );
        assert_eq!(policy.allowlist("geolocation", &own), ["*"]);
        assert_eq!(
            policy.allowlist("camera", &own),
            ["https://a.test", "https://a.test", "https://*.b.test"]
        );
        assert!(policy.allows_origin("camera", &url("https://x.b.test/").origin(), &own));
        assert!(!policy.allows_origin("camera", &url("https://b.test/").origin(), &own));
        assert!(policy.allows("microphone") && policy.allows("fullscreen"));
        assert_eq!(policy.allowlist("payment", &own), ["*"]);
        assert!(!policy.allows("midi"));
        assert_eq!(policy.allowlist("midi", &own), ["https://c.test"]);
        for denied in ["usb", "hid", "serial", "gyroscope"] {
            assert!(!policy.allows(denied), "{denied}");
            assert!(policy.allowlist(denied, &own).is_empty(), "{denied}");
        }
        // 语法错误时整条作废。
        assert!(header_policy("Permissions-Policy", "geolocation=() camera=()").allows("camera"));
        assert!(header_policy("Permissions-Policy", "camera=(),").allows("camera"));
    }

    #[test]
    fn legacy_feature_policy_only_fills_features_missing_from_the_new_header() {
        let policy = header_policy("Feature-Policy", "geolocation 'none'; camera 'self'; microphone *");
        assert!(!policy.allows("geolocation") && policy.allows("camera"));
        let own = url("https://a.test/").origin();
        assert_eq!(policy.allowlist("microphone", &own), ["*"]);
        let both = DocumentPermissionsPolicy::from_navigation_response_headers(
            &[
                ("Permissions-Policy".into(), b"geolocation=*".to_vec()),
                (
                    "Feature-Policy".into(),
                    b"geolocation 'none'; camera 'none'".to_vec(),
                ),
            ],
            &url("https://a.test/"),
        );
        assert!(both.allows("geolocation") && !both.allows("camera"));
    }

    #[test]
    fn container_attributes_follow_chrome_allow_syntax() {
        let (parent, child) = (url("https://a.test/"), url("https://b.test/"));
        let policy = DocumentPermissionsPolicy::default().delegated_to_child_urls(
            &parent,
            &child,
            false,
            Some(
                "GEOLOCATION; camera  *  ; microphone 'SELF' 'src'; midi none; usb \"https://b.test\"; fullscreen 'none' *; payment 'src' 'none'; gamepad; gamepad 'none'; autoplay;;; accelerometer=(self); magnetometer: *",
            ),
        );
        for allowed in ["camera", "microphone", "fullscreen", "payment", "gamepad", "autoplay", "sync-xhr"] {
            assert!(policy.allows(allowed), "{allowed}");
        }
        for denied in ["geolocation", "midi", "usb", "accelerometer", "magnetometer"] {
            assert!(!policy.allows(denied), "{denied}");
        }
    }

    #[test]
    fn container_source_stays_bound_to_the_declared_address() {
        let base = DocumentPermissionsPolicy::default();
        let (parent, child) = (
            url("https://a.test/").origin(),
            url("https://b.test/").origin(),
        );
        let camera = ContainerPermissions {
            allow: Some("camera; gamepad"),
            ..ContainerPermissions::default()
        };
        // 跳到别的来源后，写明的功能（含默认全开的）都不再给。
        let redirected = base.delegated_to_child(&parent, &child, &parent, camera);
        assert!(!redirected.allows("camera") && !redirected.allows("gamepad"));
        // `data:`、沙箱的来源不透明，`'src'` 仍然匹配。
        let opaque = Origin::new_opaque();
        let data = base.delegated_to_child(&parent, &opaque, &Origin::new_opaque(), camera);
        assert!(data.allows("camera") && data.allowlist("camera", &opaque).is_empty());
        let attributes = ContainerPermissions {
            allow: Some("fullscreen 'none'"),
            allow_fullscreen: true,
            allow_payment: true,
            ..ContainerPermissions::default()
        };
        let conflicted = base.delegated_to_child(&parent, &child, &child, attributes);
        assert!(!conflicted.allows("fullscreen") && conflicted.allows("payment"));
        let object = ContainerPermissions {
            forbids_fullscreen: true,
            ..ContainerPermissions::default()
        };
        assert!(!base.delegated_to_child(&parent, &parent, &parent, object).allows("fullscreen"));
    }
}
