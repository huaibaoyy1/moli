const LIGHTWEIGHT_POPUP_EVENT_LISTENERS_SLOT: &str = "__lmLightweightPopupEventListeners";
const LIGHTWEIGHT_POPUP_ID_SLOT: &str = "__lmLightweightPopupId";
const LIGHTWEIGHT_POPUP_OPENER_SLOT: &str = "__lmLightweightPopupOpener";
const ACTIVE_LIGHTWEIGHT_POPUP_ID_SLOT: &str = "__lmActiveLightweightPopupId";
const LIGHTWEIGHT_POPUP_JAVASCRIPT_POPUP_ID_SLOT: &str = "__lmLightweightPopupJavascriptPopupId";
const LIGHTWEIGHT_POPUP_JAVASCRIPT_DOCUMENT_ID_SLOT: &str =
    "__lmLightweightPopupJavascriptDocumentId";
const LIGHTWEIGHT_POPUP_JAVASCRIPT_NAVIGATION_ID_SLOT: &str =
    "__lmLightweightPopupJavascriptNavigationId";
const LIGHTWEIGHT_POPUP_JAVASCRIPT_SOURCE_SLOT: &str = "__lmLightweightPopupJavascriptSource";
const LIGHTWEIGHT_POPUP_DOCUMENT_WRITE_SESSION_SLOT: &str =
    "__lmLightweightPopupDocumentWriteSession";
const LIGHTWEIGHT_POPUP_VIEWPORT_SURFACE_PROPERTIES: &[&str] = &[
    "innerWidth",
    "innerHeight",
    "outerWidth",
    "outerHeight",
    "devicePixelRatio",
];

/// Whether applying a popup response entered author code or an event-dispatch
/// algorithm before returning to the enclosing Page resource task.
///
/// This is an execution-produced fact, not scheduler metadata. The caller uses
/// it only to choose the already-selected task's completion boundary.
#[must_use = "popup body activity determines the enclosing task completion"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PopupDocumentLoadBodyActivity {
    NoPageCodeOrEventDispatch,
    PageCodeOrEventDispatchAttempted,
}

/// Result of consuming one exact popup-document response terminal.
///
/// `NotApplied` means the inner popup target disappeared after the outer Page
/// owner had authorized the task. `Applied` remains distinct even if author
/// code replaced the popup while the body was running: any code already
/// entered still owns the surrounding task-end checkpoint.
#[must_use = "popup application determines the enclosing task completion"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PopupDocumentLoadApplication {
    NotApplied,
    Applied {
        body_activity: PopupDocumentLoadBodyActivity,
    },
}

#[must_use = "popup script application determines the enclosing task completion"]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PopupClassicScriptLoadApplication {
    NotApplied,
    Applied {
        body_activity: PopupDocumentLoadBodyActivity,
    },
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct LightweightPopupDocumentStreamMethodsDeclaration<'scope> {
    popup_id: v8::Local<'scope, v8::BigInt>,
    #[webapi(
        method,
        callback = lightweight_popup_document_open_callback,
        data = self.popup_id
    )]
    open: (),
    #[webapi(
        method,
        callback = lightweight_popup_document_write_callback,
        data = self.popup_id
    )]
    write: (),
    #[webapi(
        method,
        callback = lightweight_popup_document_writeln_callback,
        data = self.popup_id
    )]
    writeln: (),
    #[webapi(
        method,
        callback = lightweight_popup_document_close_callback,
        data = self.popup_id
    )]
    close: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct LightweightPopupPopStateInitDeclaration<'scope> {
    #[webapi(data_property)]
    state: v8::Local<'scope, v8::Value>,
}

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct LightweightPopupWindowMethodsDeclaration {
    #[webapi(method, length = 0, callback = lightweight_popup_close_callback)]
    close: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment)]
struct LightweightPopupWindowStateDeclaration {
    #[webapi(accessor_property, enumerable, getter = lightweight_popup_closed_getter)]
    closed: (),
    #[webapi(accessor_property, enumerable, getter = lightweight_popup_opener_getter, setter = lightweight_popup_opener_setter)]
    opener: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = lightweight_popup_window_name_getter,
        setter = lightweight_popup_window_name_setter
    )]
    name: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct LightweightPopupComputedStyleMethodDeclaration<'scope> {
    document: v8::Local<'scope, v8::BigInt>,
    #[webapi(
        method,
        length = 1,
        callback = lightweight_popup_get_computed_style_callback,
        data = self.document
    )]
    get_computed_style: (),
}

#[derive(Debug, Clone)]
pub(super) struct PendingLightweightPopupDocumentLoad {
    pub(super) target_url: Url,
    pub(super) previous_url: Url,
    pub(super) target: LightweightPopupDocumentFetchTarget,
    pub(super) document_state: LightweightPopupDocumentState,
    pub(super) resource_loader: Option<crate::network::navigation::NavigationResourceLoader>,
    history_traversal: bool,
}

struct LightweightPopupClassicScriptContinuation {
    task: LightweightPopupNavigationTaskToken,
    document_handle: DomHandle,
    document_url: Url,
    scripts: Vec<DomHandle>,
    next_script_index: usize,
    response_content_security_policies: Vec<String>,
    response_content_security_report_only_policies: Vec<String>,
    response_content_security_reporting_endpoints:
        crate::content_security_policy::ContentSecurityPolicyReportingEndpoints,
}

enum LightweightPopupClassicScriptAdvance {
    Completed(PopupDocumentLoadBodyActivity),
    Pending(PopupDocumentLoadBodyActivity),
}

struct LightweightPopupDocumentProjectionSource<'a> {
    task: LightweightPopupNavigationTaskToken,
    document_url: &'a Url,
    markup: &'a str,
    content_type: Option<&'a str>,
    character_set: Option<&'a str>,
    policy_container: &'a DocumentPolicyContainer,
}

struct LightweightPopupDocumentProjectionApplication {
    document_handle: Option<DomHandle>,
    body_activity: PopupDocumentLoadBodyActivity,
    classic_script_load_pending: bool,
}

pub(super) struct PendingLightweightPopupClassicScriptLoad {
    target: LightweightPopupClassicScriptFetchTarget,
    script_handle: DomHandle,
    request_url: Url,
    continuation: LightweightPopupClassicScriptContinuation,
    cancel_handle: moli_fetch::FetchCancelHandle,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct LightweightPopupNavigationId(u64);

impl LightweightPopupNavigationId {
    fn new(value: u64) -> Self {
        Self(value)
    }

    fn as_u64(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy)]
enum LightweightPopupNavigationDocumentTarget {
    CurrentDocument,
    NewDocument,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct LightweightPopupNavigationTaskToken {
    document_owner: LightweightPopupDocumentOwner,
    navigation_id: LightweightPopupNavigationId,
}

impl LightweightPopupNavigationTaskToken {
    #[cfg(test)]
    pub(crate) fn for_test(
        document_owner: LightweightPopupDocumentOwner,
        navigation_id: u64,
    ) -> Self {
        Self {
            document_owner,
            navigation_id: LightweightPopupNavigationId::new(navigation_id),
        }
    }

    fn from_parts(
        document_owner: LightweightPopupDocumentOwner,
        navigation_id: LightweightPopupNavigationId,
    ) -> Self {
        Self {
            document_owner,
            navigation_id,
        }
    }

    pub(crate) fn document_owner(self) -> LightweightPopupDocumentOwner {
        self.document_owner
    }

    pub(crate) fn popup_id(self) -> u64 {
        self.document_owner.popup_id()
    }

    pub(crate) fn navigation_id(self) -> u64 {
        self.navigation_id.as_u64()
    }
}

/// Exact PageVm-local authorization target for one popup navigation fetch.
///
/// The navigation task binds the stable popup browsing context, the Document
/// owner that the response may commit, and the navigation generation. The
/// load id distinguishes the concrete in-flight request within that
/// navigation. A stable Page queue adds the producing root Document token to
/// namespace these PageVm-local counters across replacement.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct LightweightPopupDocumentFetchTarget {
    load_id: u64,
    task: LightweightPopupNavigationTaskToken,
}

impl LightweightPopupDocumentFetchTarget {
    fn new(load_id: u64, task: LightweightPopupNavigationTaskToken) -> Self {
        Self { load_id, task }
    }

    #[cfg(test)]
    pub(crate) fn for_test(load_id: u64, task: LightweightPopupNavigationTaskToken) -> Self {
        Self::new(load_id, task)
    }

    pub(crate) fn load_id(self) -> u64 {
        self.load_id
    }

    pub(crate) fn task(self) -> LightweightPopupNavigationTaskToken {
        self.task
    }
}

/// Exact owner of one parser-blocking classic script fetch in a lightweight
/// popup Document. The navigation token prevents a delayed response from
/// entering a replacement Document; `load_id` distinguishes successive
/// parser scripts in the same Document.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct LightweightPopupClassicScriptFetchTarget {
    load_id: u64,
    task: LightweightPopupNavigationTaskToken,
}

impl LightweightPopupClassicScriptFetchTarget {
    fn new(load_id: u64, task: LightweightPopupNavigationTaskToken) -> Self {
        Self { load_id, task }
    }

    pub(crate) fn load_id(self) -> u64 {
        self.load_id
    }

    pub(crate) fn task(self) -> LightweightPopupNavigationTaskToken {
        self.task
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LightweightPopupStorageScope {
    origin: String,
    area_key: String,
    storage_key: MoliStorageKey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LightweightPopupDocumentState {
    pub(super) base_url: Url,
    pub(super) policy_container: DocumentPolicyContainer,
    pub(super) document_domain_override: Option<String>,
}

struct LightweightPopupDocumentRecord {
    owner: LightweightPopupDocumentOwner,
    local_window_id: LightweightPopupLocalWindowId,
    url: Url,
    access_origin: super::window_security_tokens::WindowAccessOrigin,
    state: LightweightPopupDocumentState,
    storage_scope: LightweightPopupStorageScope,
    wrapper: Option<v8::Global<v8::Object>>,
    handle: Option<DomHandle>,
    script_globals: HashMap<String, v8::Global<v8::Value>>,
    incomplete_child_frame_loads: HashSet<DomHandle>,
    pending_load_event: Option<LightweightPopupNavigationTaskToken>,
    queued_load_event: Option<LightweightPopupNavigationTaskToken>,
    load_event_dispatched: bool,
}

struct LightweightPopupDocumentCommit {
    owner: LightweightPopupDocumentOwner,
    location_url: Url,
    origin: LightweightPopupDocumentCommitOrigin,
    state: LightweightPopupDocumentState,
    storage_scope: LightweightPopupStorageScope,
    navigation_loader: Option<crate::network::navigation::NavigationResourceLoader>,
}

enum LightweightPopupDocumentCommitOrigin {
    RetainCurrent,
    InheritExact(super::window_security_tokens::WindowAccessOrigin),
    FromNavigationResponse(String),
}

#[derive(Debug)]
struct LightweightPopupDocumentTransition {
    retired_owner: Option<LightweightPopupDocumentOwner>,
    retired_local_window_id: Option<LightweightPopupLocalWindowId>,
    retired_document_handle: Option<DomHandle>,
    current_local_window_id: LightweightPopupLocalWindowId,
}

#[derive(Debug)]
struct LightweightPopupCloseTransition {
    retired_owner: LightweightPopupDocumentOwner,
    retired_local_window_id: LightweightPopupLocalWindowId,
    retired_document_handle: Option<DomHandle>,
}

struct LightweightPopupOpenState {
    document: LightweightPopupDocumentRecord,
    session_storage_store: SharedWebStorageStore,
}

enum LightweightPopupLifecycle {
    Open(Box<LightweightPopupOpenState>),
    Closed,
}

pub(super) struct LightweightPopupBrowsingContextRecord {
    name: crate::runtime::RendererBrowsingContextName,
    auxiliary_window: crate::runtime::RendererAuxiliaryWindow,
    name_lookup_allowed: bool,
    window_proxy: v8::Global<v8::Object>,
    opener: Option<super::PendingWindowMessageEndpoint>,
    location_url: Url,
    opener_sandbox_policy: Option<DocumentSandboxPolicy>,
    lifecycle: LightweightPopupLifecycle,
    navigation_id: LightweightPopupNavigationId,
}

impl LightweightPopupBrowsingContextRecord {
    fn is_open(&self) -> bool {
        !self.auxiliary_window.is_closed()
            && matches!(self.lifecycle, LightweightPopupLifecycle::Open(_))
    }
}

pub(crate) struct OpenedLightweightPopup<'scope> {
    pub(crate) window: v8::Local<'scope, v8::Object>,
    pub(crate) popup_id: u64,
    pub(crate) created_new_browsing_context: bool,
    pub(crate) document_response: Option<crate::runtime::RendererAuxiliaryDocumentResponse>,
}

fn inherit_lightweight_popup_opener_sandbox(
    target: &mut DocumentSandboxPolicy,
    opener: Option<DocumentSandboxPolicy>,
) {
    let Some(opener) = opener else {
        return;
    };
    target.forces_opaque_origin |= opener.forces_opaque_origin;
    target.allows_scripts &= opener.allows_scripts;
    target.allows_modals &= opener.allows_modals;
    target.allows_popups_to_escape &= opener.allows_popups_to_escape;
    target.sandboxes_document_domain |= opener.sandboxes_document_domain;
}

impl LightweightPopupDocumentState {
    fn new(base_url: Url, policy_container: DocumentPolicyContainer) -> Self {
        Self {
            base_url,
            policy_container,
            document_domain_override: None,
        }
    }

    fn reset_for_empty_document(&mut self, base_url: Url) {
        self.base_url = base_url;
        self.document_domain_override = None;
    }

    fn apply_navigation_response(
        mut self,
        base_url: Url,
        response: DocumentPolicyContainer,
    ) -> Self {
        self.base_url = base_url;
        self.document_domain_override = None;
        self.policy_container.referrer_policy = response.referrer_policy;
        self.policy_container.cross_origin_embedder_policy = response.cross_origin_embedder_policy;
        self.policy_container.document_isolation_policy = response.document_isolation_policy;
        self.policy_container.cross_origin_isolated = response.cross_origin_isolated;
        self.policy_container.document_content_security_policies =
            response.document_content_security_policies;
        self.policy_container.response_content_security_policies =
            response.response_content_security_policies;
        self.policy_container
            .response_content_security_report_only_policies =
            response.response_content_security_report_only_policies;
        self.policy_container.content_security_reporting_endpoints =
            response.content_security_reporting_endpoints;
        self.policy_container.sandbox = response.sandbox;
        self
    }
}

impl LightweightPopupStorageScope {
    fn new(origin: String, area_key: String, storage_key: MoliStorageKey) -> Self {
        Self {
            origin,
            area_key,
            storage_key,
        }
    }

    fn from_web_storage_scope(scope: super::child_frames::WebStorageScope) -> Self {
        let (origin, area_key, storage_key) = scope.into_parts();
        Self {
            origin,
            area_key,
            storage_key,
        }
    }

    pub(super) fn origin(&self) -> &str {
        &self.origin
    }

    pub(super) fn area_key(&self) -> &str {
        &self.area_key
    }

    pub(super) fn storage_key(&self) -> &MoliStorageKey {
        &self.storage_key
    }
}

