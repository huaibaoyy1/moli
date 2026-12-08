use super::*;

/// Residence that owns a request-stage subresource Fetch pause.
///
/// Runtime requests belong to an installed target-local Page. Parser-blocking
/// script fetches can pause while the destination Page is still being built;
/// their one-shot continuation capability is the authority and no installed Page
/// residence exists yet. Keeping these states disjoint prevents both a stale
/// Page request from reaching a replacement and an in-progress parser request
/// from being rejected merely because its Page has not been installed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PendingSubresourceFetchResidence {
    InstalledPage(crate::conn::state::TargetPageResidenceIdentity),
    DetachedParserScript(DetachedParserScriptFetchContinuation),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PendingSubresourceFetchRequest {
    pub(crate) residence: PendingSubresourceFetchResidence,
    pub owner_session_id: Option<String>,
    pub action_session_id: Option<String>,
    pub owner_kind: PendingSubresourceFetchOwnerKind,
    pub internal_id: u64,
    pub network_request_id: String,
    pub network_request_handle: Option<SubresourceNetworkRequestHandle>,
    pub frame_id: String,
    pub document_url: Url,
    pub resource_type: SubresourceResourceType,
    pub websocket_socket_id: Option<u64>,
    pub request_stage_chain: Option<Box<PendingSubresourceFetchRequestStageChain>>,
}

impl PendingSubresourceFetchRequest {
    pub(crate) fn installed_page_owner(
        &self,
    ) -> Option<&crate::conn::state::TargetPageResidenceIdentity> {
        match &self.residence {
            PendingSubresourceFetchResidence::InstalledPage(owner) => Some(owner),
            PendingSubresourceFetchResidence::DetachedParserScript(_) => None,
        }
    }

    pub(crate) fn detached_parser_script_fetch_continuation(
        &self,
    ) -> Option<&DetachedParserScriptFetchContinuation> {
        match &self.residence {
            PendingSubresourceFetchResidence::InstalledPage(_) => None,
            PendingSubresourceFetchResidence::DetachedParserScript(continuation) => {
                Some(continuation)
            }
        }
    }
}

impl PendingSubresourceFetchRequest {
    pub fn apply_request_stage_continue_modifications(
        &mut self,
        url: Option<Url>,
        method: Option<String>,
        body: Option<String>,
        headers: Option<moli_fetch::RequestHeaderOverride>,
    ) {
        let Some(chain) = self.request_stage_chain.as_mut() else {
            return;
        };
        if let Some(url) = url {
            chain.url = url;
        }
        if let Some(method) = method {
            chain.method = method;
        }
        if let Some(body) = body {
            chain.body = Some(body);
        }
        if let Some(headers) = headers {
            chain.headers = headers.headers().clone();
            chain.header_override = Some(headers);
            chain.request_cookie_report = None;
        }
    }

    pub fn accumulated_request_stage_continue_modifications(
        &self,
    ) -> (
        Option<Url>,
        Option<String>,
        Option<Option<String>>,
        Option<moli_fetch::RequestHeaderOverride>,
    ) {
        let Some(chain) = self.request_stage_chain.as_ref() else {
            return (None, None, None, None);
        };
        (
            Some(chain.url.clone()),
            Some(chain.method.clone()),
            Some(chain.body.clone()),
            chain.header_override.clone(),
        )
    }

    pub fn pop_next_request_stage_pause(&mut self) -> Option<PendingSubresourceFetchRequestStage> {
        let chain = self.request_stage_chain.as_mut()?;
        let next = chain.remaining_sessions.first().cloned()?;
        chain.remaining_sessions.remove(0);
        Some(next)
    }

    pub fn request_stage_pause_state(&self) -> Option<&PendingSubresourceFetchRequestStageChain> {
        self.request_stage_chain.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PendingSubresourceFetchRequestStageChain {
    pub header_override: Option<moli_fetch::RequestHeaderOverride>,
    pub url: Url,
    pub method: String,
    pub headers: moli_fetch::RequestHeaders,
    pub body: Option<String>,
    pub request_cookie_report: Option<StoredCookieQueryReport>,
    pub remaining_sessions: Vec<PendingSubresourceFetchRequestStage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSubresourceFetchRequestStage {
    pub session_id: Option<String>,
    pub owner_kind: PendingSubresourceFetchOwnerKind,
    pub request_id: String,
    pub blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
}

#[derive(Debug, Clone)]
pub struct InFlightSubresourceFetchRequest {
    pub request_id: Option<String>,
    pub pending: PendingSubresourceFetchRequest,
    pub response_stage_url_match_policy: ResponseStageUrlMatchPolicy,
    pub response_stage_blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
}

/// Exact protocol-side request state claimed together with one renderer
/// subresource continuation output.
///
/// A terminal completion can race with request-stage pause publication, so it
/// may settle either an already in-flight request or the still-pending pause.
/// Response/auth continuations are only valid for an in-flight request. The
/// fetch owner performs this distinction atomically; output routing must not
/// independently probe both registries by raw `internal_id`.
#[derive(Debug)]
pub(crate) enum ClaimedSubresourceContinueRequest {
    InFlight(InFlightSubresourceFetchRequest),
    PendingCompletion(PendingSubresourceFetchRequest),
}

#[derive(Debug, Clone)]
pub struct PendingSubresourceFetchAuthRequest {
    /// Page residence that owns the paused renderer authentication request.
    pub(crate) page_owner: crate::conn::state::TargetPageResidenceIdentity,
    pub owner_session_id: Option<String>,
    pub action_session_id: Option<String>,
    pub owner_kind: PendingSubresourceFetchOwnerKind,
    pub internal_id: u64,
    pub network_request_id: String,
    pub network_request_handle: Option<SubresourceNetworkRequestHandle>,
    pub frame_id: String,
    pub document_url: Url,
    pub resource_type: SubresourceResourceType,
    pub websocket_socket_id: Option<u64>,
    pub url: Url,
    pub method: String,
    pub request_headers: moli_fetch::RequestHeaders,
    pub request_body: Option<String>,
    pub request_cookie_report: Option<StoredCookieQueryReport>,
    pub challenge: FetchAuthChallenge,
    pub intercept_response: bool,
    pub auth_stage_chain: Option<Box<PendingSubresourceFetchAuthStageChain>>,
}

impl PendingSubresourceFetchAuthRequest {
    pub fn pop_next_auth_required_pause(&mut self) -> Option<PendingSubresourceFetchAuthStage> {
        let chain = self.auth_stage_chain.as_mut()?;
        let next = chain.remaining_sessions.first().cloned()?;
        chain.remaining_sessions.remove(0);
        Some(next)
    }

    pub fn auth_stage_pause_state(&self) -> Option<&PendingSubresourceFetchAuthStageChain> {
        self.auth_stage_chain.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSubresourceFetchAuthStageChain {
    pub remaining_sessions: Vec<PendingSubresourceFetchAuthStage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSubresourceFetchAuthStage {
    pub session_id: Option<String>,
    pub owner_kind: PendingSubresourceFetchOwnerKind,
    pub request_id: String,
    pub blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
}

#[derive(Debug, Clone)]
pub struct PendingSubresourceFetchResponseRequest {
    /// 响应暂停的真实归属；解析器尚无installed Page时保留唯一原生能力。
    pub(crate) residence: PendingSubresourceFetchResidence,
    pub owner_session_id: Option<String>,
    pub action_session_id: Option<String>,
    pub owner_kind: PendingSubresourceFetchOwnerKind,
    pub internal_id: u64,
    pub network_request_id: String,
    pub network_request_handle: Option<SubresourceNetworkRequestHandle>,
    pub frame_id: String,
    pub document_url: Url,
    pub resource_type: SubresourceResourceType,
    pub websocket_socket_id: Option<u64>,
    pub url: Url,
    pub method: String,
    pub request_headers: moli_fetch::RequestHeaders,
    pub request_body: Option<String>,
    pub request_cookie_report: Option<StoredCookieQueryReport>,
    pub response_status: u16,
    pub response_headers: Vec<(String, Vec<u8>)>,
    pub response_head_overridden: bool,
    pub response_body_taken_as_stream: bool,
    /// Exact paused response body for `Fetch.getResponseBody` and IO streams.
    pub response_body: CapturedBody,
    pub response_stage_chain: Option<Box<PendingSubresourceFetchResponseStageChain>>,
}

impl PendingSubresourceFetchResponseRequest {
    /// 返回真实installed归属；detached解析器返回None，不能伪造Page身份。
    pub(crate) fn installed_page_owner(&self) -> Option<&crate::conn::state::TargetPageResidenceIdentity> { match &self.residence { PendingSubresourceFetchResidence::InstalledPage(owner) => Some(owner), PendingSubresourceFetchResidence::DetachedParserScript(_) => None } }
    /// 返回解析器单次能力；installed响应返回None，操作后失效由原生拒绝。
    pub(crate) fn detached_parser_script_fetch_continuation(&self) -> Option<&DetachedParserScriptFetchContinuation> { match &self.residence { PendingSubresourceFetchResidence::DetachedParserScript(continuation) => Some(continuation), PendingSubresourceFetchResidence::InstalledPage(_) => None } }

    pub fn pop_next_response_stage_pause(
        &mut self,
    ) -> Option<PendingSubresourceFetchResponseStage> {
        let chain = self.response_stage_chain.as_mut()?;
        let next = chain.remaining_sessions.first().cloned()?;
        chain.remaining_sessions.remove(0);
        Some(next)
    }

    pub fn response_stage_pause_state(&self) -> Option<&PendingSubresourceFetchResponseStageChain> {
        self.response_stage_chain.as_deref()
    }

    pub fn apply_response_head_override(
        &mut self,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
    ) {
        self.response_status = response_status;
        self.response_headers = response_headers;
        self.response_head_overridden = true;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSubresourceFetchResponseStageChain {
    pub remaining_sessions: Vec<PendingSubresourceFetchResponseStage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSubresourceFetchResponseStage {
    pub session_id: Option<String>,
    pub owner_kind: PendingSubresourceFetchOwnerKind,
    pub request_id: String,
    pub blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
}

#[derive(Debug, Clone)]
pub struct FetchAuthChallenge {
    pub origin: String,
    pub source: String,
    pub scheme: String,
    pub realm: String,
}

