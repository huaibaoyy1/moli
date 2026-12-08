#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSubresourceFetchInfo {
    pub internal_id: u64,
    pub network_request_handle: Option<SubresourceNetworkRequestHandle>,
    pub frame_id: Option<String>,
    pub document_url: Url,
    pub url: Url,
    pub websocket_socket_id: Option<u64>,
    pub method: String,
    pub request_headers: moli_fetch::RequestHeaders,
    pub request_body: Option<String>,
    pub request_body_bytes: Option<Vec<u8>>,
    pub resource_type: SubresourceResourceType,
    pub request_cookie_report: Option<StoredCookieQueryReport>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSubresourceResponseInfo {
    pub internal_id: u64,
    pub url: Url,
    pub final_url: Url,
    pub method: String,
    pub request_headers: moli_fetch::RequestHeaders,
    pub request_body: Option<String>,
    pub resource_type: SubresourceResourceType,
    pub request_cookie_report: Option<StoredCookieQueryReport>,
    pub network_request_headers: Option<Vec<(String, String)>>,
    pub response_status: u16,
    pub response_headers: Vec<(String, Vec<u8>)>,
    /// Exact response bytes plus the lossy compatibility text view needed while
    /// a response-stage Fetch pause is held.
    pub response_body: SubresourceResponseBody,
    pub from_cache: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSubresourceAuthInfo {
    pub internal_id: u64,
    pub url: Url,
    pub method: String,
    pub request_headers: moli_fetch::RequestHeaders,
    pub request_body: Option<String>,
    pub resource_type: SubresourceResourceType,
    pub request_cookie_report: Option<StoredCookieQueryReport>,
    pub network_request_headers: Option<Vec<(String, String)>>,
    pub challenge: SubresourceAuthChallenge,
    pub intercept_response: bool,
    pub response_final_url: Url,
    pub response_status: u16,
    pub response_headers: Vec<(String, Vec<u8>)>,
    pub response_body: SubresourceResponseBody,
    pub response_from_cache: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubresourceAuthChallenge {
    pub source: String,
    pub scheme: String,
    pub realm: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubresourceAuthTarget {
    Server,
    Proxy,
    ProxyHeader,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubresourceAuthScheme {
    Basic,
    Digest,
    Negotiate,
    Ntlm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubresourceAuthCredentials {
    pub target: SubresourceAuthTarget,
    pub scheme: SubresourceAuthScheme,
    pub username: String,
    pub password: String,
}

pub fn extract_subresource_auth_challenge(
    headers: &[(String, Vec<u8>)],
) -> Option<SubresourceAuthChallenge> {
    let mut first_challenge = None;
    for (source, value) in headers.iter().filter_map(|(name, value)| {
        if name.eq_ignore_ascii_case("www-authenticate") {
            Some(("Server", moli_fetch::decode_header_value(value)))
        } else if name.eq_ignore_ascii_case("proxy-authenticate") {
            Some(("Proxy", moli_fetch::decode_header_value(value)))
        } else {
            None
        }
    }) {
        for candidate in parse_auth_challenge_candidates(&value) {
            let challenge = SubresourceAuthChallenge {
                source: source.to_owned(),
                scheme: candidate.scheme,
                realm: candidate.realm,
            };
            if first_challenge.is_none() {
                first_challenge = Some(challenge.clone());
            }
            if subresource_auth_scheme_from_name(&challenge.scheme).is_some() {
                return Some(challenge);
            }
        }
    }
    first_challenge
}

pub fn subresource_auth_credentials_for_challenge(
    challenge: &SubresourceAuthChallenge,
    username: &str,
    password: &str,
) -> Option<SubresourceAuthCredentials> {
    let target = if challenge.source.eq_ignore_ascii_case("proxy") {
        if challenge.scheme.is_empty() || challenge.scheme.eq_ignore_ascii_case("basic") {
            SubresourceAuthTarget::ProxyHeader
        } else {
            SubresourceAuthTarget::Proxy
        }
    } else {
        SubresourceAuthTarget::Server
    };
    let scheme = subresource_auth_scheme_from_name(&challenge.scheme)?;
    Some(SubresourceAuthCredentials {
        target,
        scheme,
        username: username.to_owned(),
        password: password.to_owned(),
    })
}

fn subresource_auth_scheme_from_name(name: &str) -> Option<SubresourceAuthScheme> {
    match name.to_ascii_lowercase().as_str() {
        "" | "basic" => Some(SubresourceAuthScheme::Basic),
        "digest" => Some(SubresourceAuthScheme::Digest),
        "negotiate" => Some(SubresourceAuthScheme::Negotiate),
        "ntlm" => Some(SubresourceAuthScheme::Ntlm),
        _ => None,
    }
}

#[derive(Debug, Clone)]
struct ParsedAuthChallenge {
    scheme: String,
    realm: String,
}

fn parse_auth_challenge_candidates(value: &str) -> Vec<ParsedAuthChallenge> {
    ChallengeParser::new(value)
        .filter_map(Result::ok)
        .map(|challenge| ParsedAuthChallenge {
            scheme: challenge.scheme.to_ascii_lowercase(),
            realm: challenge
                .params
                .iter()
                .find_map(|(name, value)| {
                    name.eq_ignore_ascii_case("realm")
                        .then(|| value.to_unescaped())
                })
                .unwrap_or_default(),
        })
        .collect()
}

impl From<SubresourceAuthCredentials> for RequestAuth {
    fn from(value: SubresourceAuthCredentials) -> Self {
        Self {
            target: match value.target {
                SubresourceAuthTarget::Server => RequestAuthTarget::Server,
                SubresourceAuthTarget::Proxy => RequestAuthTarget::Proxy,
                SubresourceAuthTarget::ProxyHeader => RequestAuthTarget::ProxyHeader,
            },
            scheme: match value.scheme {
                SubresourceAuthScheme::Basic => RequestAuthScheme::Basic,
                SubresourceAuthScheme::Digest => RequestAuthScheme::Digest,
                SubresourceAuthScheme::Negotiate => RequestAuthScheme::Negotiate,
                SubresourceAuthScheme::Ntlm => RequestAuthScheme::Ntlm,
            },
            username: value.username,
            password: value.password,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingSubresourceContinueOutcome {
    Started,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingSubresourceContinueEvent {
    Completed { internal_id: u64 },
    ResponsePaused(PendingSubresourceResponseInfo),
    AuthRequired(PendingSubresourceAuthInfo),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubresourceResourceType {
    Script,
    Stylesheet,
    Image,
    Font,
    Audio,
    Video,
    Media,
    TextTrack,
    Fetch,
    EventSource,
    Xhr,
    Ping,
    CspReport,
    Dictionary,
    Manifest,
    WebSocket,
}

bitflags::bitflags! {
    /// Browser-level opt-ins for resource families that the lightweight
    /// default does not fetch from the network.
    ///
    /// This mask deliberately contains only optional render/media resources.
    /// Script, stylesheet, Fetch/XHR, and other behaviorally required requests
    /// are outside this policy and remain enabled.
    #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
    pub struct OptionalResourceFetchMask: u8 {
        const NONE = 0;
        const IMAGE = 1 << 0;
        const FONT = 1 << 1;
        const AUDIO = 1 << 2;
        const VIDEO = 1 << 3;
        const MEDIA = 1 << 4;
        const TEXT_TRACK = 1 << 5;
        const ALL = Self::IMAGE.bits()
            | Self::FONT.bits()
            | Self::AUDIO.bits()
            | Self::VIDEO.bits()
            | Self::MEDIA.bits()
            | Self::TEXT_TRACK.bits();
    }
}

impl OptionalResourceFetchMask {
    pub const fn for_resource_type(resource_type: SubresourceResourceType) -> Option<Self> {
        match resource_type {
            SubresourceResourceType::Image => Some(Self::IMAGE),
            SubresourceResourceType::Font => Some(Self::FONT),
            SubresourceResourceType::Audio => Some(Self::AUDIO),
            SubresourceResourceType::Video => Some(Self::VIDEO),
            SubresourceResourceType::Media => Some(Self::MEDIA),
            SubresourceResourceType::TextTrack => Some(Self::TEXT_TRACK),
            SubresourceResourceType::Script
            | SubresourceResourceType::Stylesheet
            | SubresourceResourceType::Fetch
            | SubresourceResourceType::EventSource
            | SubresourceResourceType::Xhr
            | SubresourceResourceType::Ping
            | SubresourceResourceType::CspReport
            | SubresourceResourceType::Dictionary
            | SubresourceResourceType::Manifest
            | SubresourceResourceType::WebSocket => None,
        }
    }

    pub const fn allows(self, resource_type: SubresourceResourceType) -> bool {
        match Self::for_resource_type(resource_type) {
            Some(resource) => self.contains(resource),
            None => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubresourceRequestInitiatorType {
    Other,
    Parser,
    Script,
    Css,
}

impl SubresourceRequestInitiatorType {
    pub fn as_cdp_initiator_type(self) -> &'static str {
        match self {
            Self::Parser | Self::Css => "parser",
            Self::Script => "script",
            Self::Other => "other",
        }
    }

    pub fn as_bidi_request_initiator_type(self) -> Option<&'static str> {
        match self {
            Self::Script => Some("script"),
            Self::Css => Some("css"),
            Self::Other | Self::Parser => None,
        }
    }
}

impl SubresourceResourceType {
    pub fn as_cdp_type(self) -> &'static str {
        match self {
            Self::Script => "Script",
            Self::Stylesheet => "Stylesheet",
            Self::Image => "Image",
            Self::Font => "Font",
            Self::Audio | Self::Video => "Media",
            Self::Media => "Media",
            Self::TextTrack => "TextTrack",
            Self::Fetch => "Fetch",
            Self::EventSource => "EventSource",
            Self::Xhr => "XHR",
            Self::Ping => "Ping",
            Self::CspReport => "CSPViolationReport",
            Self::Dictionary => "Other",
            Self::Manifest => "Manifest",
            Self::WebSocket => "WebSocket",
        }
    }

    /// Returns the resource type exposed by the CDP Fetch interception domain.
    ///
    /// Chromium's loader interception receives Fetch, EventSource, and XHR as
    /// Blink's shared `kXhr` resource type. The Network domain still reports
    /// their higher-level types through `as_cdp_type`.
    pub fn as_cdp_fetch_interception_type(self) -> &'static str {
        match self {
            Self::Fetch | Self::EventSource | Self::Xhr => "XHR",
            _ => self.as_cdp_type(),
        }
    }

    pub fn has_same_cdp_fetch_interception_type(self, other: Self) -> bool {
        self.as_cdp_fetch_interception_type() == other.as_cdp_fetch_interception_type()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubresourceNetworkOutcome {
    Success {
        redirect_chain: Vec<NavigationRedirect>,
        final_url: Url,
        status: u16,
        status_text: Option<String>,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: SubresourceResponseBody,
    },
    Failure {
        error_text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSocketNetworkEvent {
    socket_id: u64,
    document_url: Url,
    url: Url,
    direction: WebSocketFrameDirection,
    opcode: WebSocketFrameOpcode,
    payload_length: usize,
}

impl WebSocketNetworkEvent {
    pub fn new(
        socket_id: u64,
        document_url: Url,
        url: Url,
        direction: WebSocketFrameDirection,
        opcode: WebSocketFrameOpcode,
        payload_length: usize,
    ) -> Self {
        Self {
            socket_id,
            document_url,
            url,
            direction,
            opcode,
            payload_length,
        }
    }

    pub fn socket_id(&self) -> u64 {
        self.socket_id
    }

    pub fn document_url(&self) -> &Url {
        &self.document_url
    }

    pub fn url(&self) -> &Url {
        &self.url
    }

    pub fn direction(&self) -> WebSocketFrameDirection {
        self.direction
    }

    pub fn opcode(&self) -> WebSocketFrameOpcode {
        self.opcode
    }

    pub fn payload_length(&self) -> usize {
        self.payload_length
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSocketLifecycleEvent {
    socket_id: u64,
    document_url: Url,
    url: Url,
    kind: WebSocketLifecycleKind,
    error_text: Option<String>,
    close_code: Option<u16>,
    close_reason: Option<String>,
    was_clean: Option<bool>,
}

impl WebSocketLifecycleEvent {
    pub fn open(socket_id: u64, document_url: Url, url: Url) -> Self {
        Self {
            socket_id,
            document_url,
            url,
            kind: WebSocketLifecycleKind::Open,
            error_text: None,
            close_code: None,
            close_reason: None,
            was_clean: None,
        }
    }

    pub fn error(socket_id: u64, document_url: Url, url: Url, error_text: String) -> Self {
        Self {
            socket_id,
            document_url,
            url,
            kind: WebSocketLifecycleKind::Error,
            error_text: Some(error_text),
            close_code: None,
            close_reason: None,
            was_clean: None,
        }
    }

    pub fn closing(socket_id: u64, document_url: Url, url: Url) -> Self {
        Self {
            socket_id,
            document_url,
            url,
            kind: WebSocketLifecycleKind::Closing,
            error_text: None,
            close_code: None,
            close_reason: None,
            was_clean: None,
        }
    }

    pub fn close(
        socket_id: u64,
        document_url: Url,
        url: Url,
        code: u16,
        reason: String,
        was_clean: bool,
    ) -> Self {
        Self {
            socket_id,
            document_url,
            url,
            kind: WebSocketLifecycleKind::Close,
            error_text: None,
            close_code: Some(code),
            close_reason: Some(reason),
            was_clean: Some(was_clean),
        }
    }

    pub fn socket_id(&self) -> u64 {
        self.socket_id
    }

    pub fn document_url(&self) -> &Url {
        &self.document_url
    }

    pub fn url(&self) -> &Url {
        &self.url
    }

    pub fn kind(&self) -> WebSocketLifecycleKind {
        self.kind
    }

    pub fn error_text(&self) -> Option<&str> {
        self.error_text.as_deref()
    }

    pub fn close_code(&self) -> Option<u16> {
        self.close_code
    }

    pub fn close_reason(&self) -> Option<&str> {
        self.close_reason.as_deref()
    }

    pub fn was_clean(&self) -> Option<bool> {
        self.was_clean
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketLifecycleKind {
    Open,
    Error,
    Closing,
    Close,
}

impl WebSocketLifecycleKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Error => "error",
            Self::Closing => "closing",
            Self::Close => "close",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketFrameDirection {
    Sent,
    Received,
}

impl WebSocketFrameDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sent => "sent",
            Self::Received => "received",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketFrameOpcode {
    Text,
    Binary,
}

impl WebSocketFrameOpcode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Binary => "binary",
        }
    }
}

