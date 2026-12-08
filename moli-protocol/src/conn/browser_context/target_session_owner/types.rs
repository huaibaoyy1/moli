pub(super) struct TargetSessionOwnerMut<'a> {
    pub(super) browser_context: &'a mut BrowserContext,
    pub(super) target_id: String,
    /// Frontend session that issued the command. This is distinct from
    /// `session_key`: primary Page work may originate from either the root
    /// frontend (`None`) or the Page's primary wire session.
    pub(super) command_session_id: Option<String>,
    pub(super) session_key: DevToolsSessionKey,
}

pub(super) struct TargetSessionOwnerRef<'a> {
    pub(super) browser_context: &'a BrowserContext,
    pub(super) target_id: String,
    pub(super) session_key: DevToolsSessionKey,
}

type FetchDisableStateWithSubresourceConfig = (
    super::fetch_owner::SessionOwnerPendingFetchState,
    (bool, Option<SubresourceResourceType>),
    bool,
);

fn empty_pending_fetch_state() -> super::fetch_owner::SessionOwnerPendingFetchState {
    (
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
}

pub(crate) struct ClosedPageTarget {
    pub(crate) target_id: String,
    pub(crate) primary_session_id: Option<String>,
    pub(crate) attached_session_ids: Vec<String>,
}

impl ClosedPageTarget {
    pub(crate) fn inspector_detached_session_ids(&self) -> impl Iterator<Item = &str> {
        self.primary_session_id
            .as_deref()
            .into_iter()
            .chain(self.attached_session_ids.iter().map(String::as_str))
    }

    pub(crate) fn into_detach_cleanup_plan(
        self,
        reason: Option<&str>,
    ) -> crate::conn::TargetClosureCleanupPlan {
        crate::conn::TargetClosureCleanupPlan::from_primary_and_attached_sessions(
            self.target_id,
            reason,
            self.primary_session_id,
            self.attached_session_ids,
        )
    }
}

pub(super) struct TargetSessionStateMut<'a> {
    pub(super) devtools_session_state: &'a mut DevToolsSessionState,
    pub(super) network_policy: &'a mut TargetNetworkPolicyState,
    pub(super) tls_verify_host_override: &'a mut Option<bool>,
}

pub(crate) struct TargetLoadedNavigationCommitState {
    pub(crate) browser_context_id: String,
    pub(crate) runtime_frontend_enabled: bool,
    pub(crate) renderer_runtime_inspector_session_id: Option<String>,
    pub(crate) runtime_inspector_session_restore_snapshots:
        Vec<RendererInspectorSessionRestoreSnapshot>,
    pub(crate) stored_runtime_bindings: Vec<RuntimeBindingDefinition>,
    pub(crate) session_runtime_bindings: Vec<RuntimeBindingDefinition>,
    pub(crate) fetch_subresource_config: (bool, Option<moli_core::page::SubresourceResourceType>),
}

pub(crate) struct TargetNavigationRequestPreflight {
    pub(crate) frame_id: String,
    pub(crate) session_id: Option<String>,
    pub(crate) document_fetch_event_session_id: Option<String>,
    pub(crate) inherited_security_origin: String,
    pub(crate) inherited_secure_context_type: String,
    pub(crate) request_headers: moli_fetch::RequestHeaders,
    pub(crate) document_fetch_request_stage: Option<FetchRequestStage>,
    pub(crate) document_fetch_response_stage_candidate: bool,
    pub(crate) document_auth_required: bool,
    pub(crate) document_auth_required_blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
    pub(crate) document_loader_id: String,
    pub(crate) document_request_id: Option<String>,
    pub(crate) fetch_navigation_request_id: Option<String>,
}

#[derive(Clone)]
pub(crate) struct TargetNavigationStorageHandles {
    page_handles: BrowserContextPageStorageHandles,
}

impl TargetNavigationStorageHandles {
    fn from_page_handles(page_handles: BrowserContextPageStorageHandles) -> Self {
        Self { page_handles }
    }

    fn resource_storage_handles(&self) -> BrowserContextResourceStorageHandles {
        BrowserContextResourceStorageHandles {
            cookie_store: self.page_handles.cookie_store.clone(),
            web_storage_store: self.page_handles.web_storage_store.clone(),
            session_storage_store: self.page_handles.session_storage_store.clone(),
        }
    }

    pub(crate) fn page_storage_handles(&self) -> BrowserContextPageStorageHandles {
        self.page_handles.clone()
    }
}

fn apply_referrer_header(headers: &mut moli_fetch::RequestHeaders, referrer: Option<&str>) {
    let Some(referrer) = referrer else {
        return;
    };
    headers.retain(|(name, _)| !name.eq_ignore_ascii_case("referer"));
    headers.push(("Referer".to_owned(), referrer.as_bytes().to_vec()));
}

fn apply_user_agent_header(headers: &mut moli_fetch::RequestHeaders, user_agent: &str) {
    if !headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("user-agent"))
    {
        headers.push(("User-Agent".to_owned(), user_agent.as_bytes().to_vec()));
    }
}

fn target_navigation_initiator_url(target_url: &str, loaded_page: Option<&Page>) -> Option<Url> {
    if let Some(loaded_page) = loaded_page {
        let url = loaded_page.final_url().clone();
        if url.host_str().is_some() {
            return Some(url);
        }
    }

    let url = Url::parse(target_url).ok()?;
    url.host_str().is_some().then_some(url)
}

fn clear_page_runtime_remote_object_tracking(state: &mut crate::conn::state::PageTargetHost) {
    for session in state.devtools_sessions.states_mut() {
        session.clear_runtime_remote_object_tracking();
    }
}

fn clear_page_loaded_document_session_state(state: &mut crate::conn::state::PageTargetHost) {
    clear_page_runtime_remote_object_tracking(state);
    for session in state.devtools_sessions.states_mut() {
        session
            .page_session_state
            .clear_loaded_document_context_state();
    }
}

fn renderer_runtime_inspector_session_id(session_key: &DevToolsSessionKey) -> Option<String> {
    session_key.wire_session_id().map(str::to_owned)
}

