#[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ScriptGlobalsSnapshotState {
    #[default]
    Uncaptured,
    Fresh,
    Dirty,
}

#[derive(Debug, Clone, Default)]
pub struct ScriptExecutionReport {
    pub runs: Vec<ScriptRun>,
    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    globals: Arc<BTreeMap<String, JsValueSnapshot>>,
    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    globals_snapshot_state: ScriptGlobalsSnapshotState,
    observable_output_items: Vec<ScriptObservableOutputItem>,
    console_messages: Vec<String>,
    lifecycle_errors: Vec<String>,
    #[cfg(any(test, feature = "devtools-protocol"))]
    inspector_issues: Vec<InspectorIssueSnapshot>,
    subresource_network_records: Vec<SubresourceNetworkRecord>,
    staged_subresource_lifecycle: Option<Box<StagedSubresourceReportState>>,
    websocket_network_events: Vec<WebSocketNetworkEvent>,
    websocket_lifecycle_events: Vec<WebSocketLifecycleEvent>,
}

#[derive(Debug, Clone, Default)]
struct StagedSubresourceReportState {
    requests: BTreeMap<u64, SubresourceRequestStarted>,
    responses: BTreeMap<u64, SubresourceResponseStarted>,
    bodies: BTreeMap<u64, SubresourceBodyFinished>,
    completed_handles: BTreeSet<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScriptNetworkOutput {
    items: Vec<ScriptNetworkOutputItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptNetworkOutputItem {
    SubresourceNetworkRecord(Box<SubresourceNetworkRecord>),
    SubresourceRequestStarted(Box<SubresourceRequestStarted>),
    SubresourceResponseStarted(Box<SubresourceResponseStarted>),
    SubresourceDataReceived(SubresourceDataReceived),
    SubresourceEventSourceMessageReceived(Box<SubresourceEventSourceMessageReceived>),
    SubresourceBodyFinished(Box<SubresourceBodyFinished>),
    WebSocketNetworkEvent(WebSocketNetworkEvent),
    WebSocketLifecycleEvent(WebSocketLifecycleEvent),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScriptObservableOutput {
    items: Vec<ScriptObservableOutputItem>,
    console_messages: Vec<String>,
    lifecycle_errors: Vec<String>,
    #[cfg(any(test, feature = "devtools-protocol"))]
    inspector_issues: Vec<InspectorIssueSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptObservableOutputItem {
    ConsoleMessage(String),
    LifecycleError(String),
    #[cfg(any(test, feature = "devtools-protocol"))]
    InspectorIssue(Box<InspectorIssueSnapshot>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InspectorIssueSnapshot {
    QuirksMode(QuirksModeIssueSnapshot),
    ContentSecurityPolicy(ContentSecurityPolicyIssueSnapshot),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuirksModeIssueSnapshot {
    is_limited_quirks_mode: bool,
    document_node_id: u32,
    url: String,
}

impl QuirksModeIssueSnapshot {
    pub fn new(is_limited_quirks_mode: bool, document_node_id: u32, url: String) -> Self {
        Self {
            is_limited_quirks_mode,
            document_node_id,
            url,
        }
    }

    pub fn is_limited_quirks_mode(&self) -> bool {
        self.is_limited_quirks_mode
    }

    pub fn document_node_id(&self) -> u32 {
        self.document_node_id
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentSecurityPolicyViolationType {
    Eval,
    WasmEval,
    Inline,
    TrustedTypesPolicy,
    TrustedTypesSink,
    Url,
    SubresourceIntegrity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectorSourceCodeLocationSnapshot {
    url: String,
    line_number: u32,
    column_number: u32,
}

impl InspectorSourceCodeLocationSnapshot {
    pub fn new(url: String, line_number: u32, column_number: u32) -> Self {
        Self {
            url,
            line_number,
            column_number,
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn line_number(&self) -> u32 {
        self.line_number
    }

    pub fn column_number(&self) -> u32 {
        self.column_number
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentSecurityPolicyIssueSnapshot {
    is_report_only: bool,
    violated_directive: String,
    violation_type: ContentSecurityPolicyViolationType,
    blocked_url: Option<String>,
    source_code_location: Option<InspectorSourceCodeLocationSnapshot>,
    violating_node_id: Option<u32>,
}

impl ContentSecurityPolicyIssueSnapshot {
    pub fn new(
        is_report_only: bool,
        violated_directive: String,
        violation_type: ContentSecurityPolicyViolationType,
    ) -> Self {
        Self {
            is_report_only,
            violated_directive,
            violation_type,
            blocked_url: None,
            source_code_location: None,
            violating_node_id: None,
        }
    }

    pub fn with_blocked_url(mut self, blocked_url: Option<String>) -> Self {
        self.blocked_url = blocked_url;
        self
    }

    pub fn with_source_code_location(
        mut self,
        source_code_location: Option<InspectorSourceCodeLocationSnapshot>,
    ) -> Self {
        self.source_code_location = source_code_location;
        self
    }

    pub fn with_violating_node_id(mut self, violating_node_id: Option<u32>) -> Self {
        self.violating_node_id = violating_node_id;
        self
    }

    pub fn is_report_only(&self) -> bool {
        self.is_report_only
    }

    pub fn violated_directive(&self) -> &str {
        &self.violated_directive
    }

    pub fn violation_type(&self) -> ContentSecurityPolicyViolationType {
        self.violation_type
    }

    pub fn blocked_url(&self) -> Option<&str> {
        self.blocked_url.as_deref()
    }

    pub fn source_code_location(&self) -> Option<&InspectorSourceCodeLocationSnapshot> {
        self.source_code_location.as_ref()
    }

    pub fn violating_node_id(&self) -> Option<u32> {
        self.violating_node_id
    }
}

impl ScriptNetworkOutput {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn from_items(items: impl IntoIterator<Item = ScriptNetworkOutputItem>) -> Self {
        let mut output = Self::default();
        for item in items {
            output.push_item(item);
        }
        output
    }

    pub fn into_items(self) -> impl Iterator<Item = ScriptNetworkOutputItem> {
        self.items.into_iter()
    }

    pub fn push_item(&mut self, item: ScriptNetworkOutputItem) {
        self.items.push(item);
    }
}

impl ScriptObservableOutput {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn from_items(items: impl IntoIterator<Item = ScriptObservableOutputItem>) -> Self {
        let mut output = Self::default();
        for item in items {
            output.push_item(item);
        }
        output
    }

    pub fn into_items(self) -> impl Iterator<Item = ScriptObservableOutputItem> {
        self.items.into_iter()
    }

    pub fn push_item(&mut self, item: ScriptObservableOutputItem) {
        self.items.push(item.clone());
        match item {
            ScriptObservableOutputItem::ConsoleMessage(message) => {
                self.console_messages.push(message);
            }
            ScriptObservableOutputItem::LifecycleError(error) => {
                self.lifecycle_errors.push(error);
            }
            #[cfg(any(test, feature = "devtools-protocol"))]
            ScriptObservableOutputItem::InspectorIssue(issue) => {
                self.inspector_issues.push(*issue);
            }
        }
    }
}

impl ScriptExecutionReport {
    pub fn runs(&self) -> &[ScriptRun] {
        &self.runs
    }

    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    pub fn globals(&self) -> &BTreeMap<String, JsValueSnapshot> {
        &self.globals
    }

    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    pub fn global(&self, name: &str) -> Option<&JsValueSnapshot> {
        self.globals.get(name)
    }

    /// Whether [`Self::globals`] reflects the current JavaScript realm.
    ///
    /// [`ScriptGlobalsSnapshotState::Uncaptured`] means the realm was created
    /// without the opt-in diagnostics needed to distinguish browser-provided
    /// globals from page-created globals. Protocol turns deliberately avoid
    /// refreshing an enabled snapshot. While this is
    /// [`ScriptGlobalsSnapshotState::Dirty`], `globals()` and `global()` expose
    /// the last complete snapshot for backward compatibility; callers that
    /// require current values must first request an asynchronous full
    /// page-state refresh.
    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    pub fn globals_snapshot_state(&self) -> ScriptGlobalsSnapshotState {
        self.globals_snapshot_state
    }

    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    pub fn globals_are_fresh(&self) -> bool {
        self.globals_snapshot_state == ScriptGlobalsSnapshotState::Fresh
    }

    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    pub fn fresh_globals(&self) -> Option<&BTreeMap<String, JsValueSnapshot>> {
        self.globals_are_fresh().then_some(self.globals())
    }

    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    pub fn mark_globals_snapshot_dirty(&mut self) -> bool {
        match self.globals_snapshot_state {
            ScriptGlobalsSnapshotState::Fresh => {
                self.globals_snapshot_state = ScriptGlobalsSnapshotState::Dirty;
                true
            }
            ScriptGlobalsSnapshotState::Uncaptured | ScriptGlobalsSnapshotState::Dirty => false,
        }
    }

    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    pub fn replace_globals_snapshot(&mut self, globals: BTreeMap<String, JsValueSnapshot>) -> bool {
        if self.globals_snapshot_state == ScriptGlobalsSnapshotState::Fresh
            && self.globals.as_ref() == &globals
        {
            return false;
        }
        self.globals = Arc::new(globals);
        self.globals_snapshot_state = ScriptGlobalsSnapshotState::Fresh;
        true
    }

    pub fn console_messages(&self) -> &[String] {
        &self.console_messages
    }

    pub fn lifecycle_errors(&self) -> &[String] {
        &self.lifecycle_errors
    }

    #[cfg(any(test, feature = "devtools-protocol"))]
    pub fn inspector_issues(&self) -> &[InspectorIssueSnapshot] {
        &self.inspector_issues
    }

    pub fn subresource_network_records(&self) -> &[SubresourceNetworkRecord] {
        &self.subresource_network_records
    }

    pub fn websocket_network_events(&self) -> &[WebSocketNetworkEvent] {
        &self.websocket_network_events
    }

    pub fn websocket_lifecycle_events(&self) -> &[WebSocketLifecycleEvent] {
        &self.websocket_lifecycle_events
    }

    pub fn observable_output_items(&self) -> &[ScriptObservableOutputItem] {
        &self.observable_output_items
    }

    pub fn extend_observable_output(&mut self, output: ScriptObservableOutput) {
        for item in output.into_items() {
            self.push_observable_output_item(item);
        }
    }

    pub fn extend_network_output(&mut self, output: ScriptNetworkOutput) {
        for item in output.into_items() {
            self.push_network_output_item(item);
        }
    }

    fn push_observable_output_item(&mut self, item: ScriptObservableOutputItem) {
        self.observable_output_items.push(item.clone());
        match item {
            ScriptObservableOutputItem::ConsoleMessage(message) => {
                self.console_messages.push(message);
            }
            ScriptObservableOutputItem::LifecycleError(error) => {
                self.lifecycle_errors.push(error);
            }
            #[cfg(any(test, feature = "devtools-protocol"))]
            ScriptObservableOutputItem::InspectorIssue(issue) => {
                self.inspector_issues.push(*issue);
            }
        }
    }

    fn push_network_output_item(&mut self, item: ScriptNetworkOutputItem) {
        match item {
            ScriptNetworkOutputItem::SubresourceNetworkRecord(record) => {
                if let Some(handle) = record.request_handle() {
                    let handle = handle.get();
                    let state = self.staged_subresource_report_state_mut();
                    state.requests.remove(&handle);
                    state.responses.remove(&handle);
                    state.bodies.remove(&handle);
                    if !state.completed_handles.insert(handle) {
                        return;
                    }
                }
                self.subresource_network_records.push(*record);
            }
            ScriptNetworkOutputItem::SubresourceRequestStarted(request) => {
                let handle = request.handle().get();
                let state = self.staged_subresource_report_state_mut();
                if state.completed_handles.contains(&handle) {
                    return;
                }
                state.requests.insert(handle, *request);
                self.try_materialize_staged_subresource_record(handle);
            }
            ScriptNetworkOutputItem::SubresourceResponseStarted(response) => {
                let handle = response.handle().get();
                let state = self.staged_subresource_report_state_mut();
                if state.completed_handles.contains(&handle) {
                    return;
                }
                state.responses.insert(handle, *response);
                self.try_materialize_staged_subresource_record(handle);
            }
            ScriptNetworkOutputItem::SubresourceBodyFinished(body) => {
                let handle = body.handle().get();
                let state = self.staged_subresource_report_state_mut();
                if state.completed_handles.contains(&handle) {
                    return;
                }
                state.bodies.insert(handle, *body);
                self.try_materialize_staged_subresource_record(handle);
            }
            ScriptNetworkOutputItem::SubresourceDataReceived(_)
            | ScriptNetworkOutputItem::SubresourceEventSourceMessageReceived(_) => {}
            ScriptNetworkOutputItem::WebSocketNetworkEvent(event) => {
                self.websocket_network_events.push(event);
            }
            ScriptNetworkOutputItem::WebSocketLifecycleEvent(event) => {
                self.websocket_lifecycle_events.push(event);
            }
        }
    }

    fn staged_subresource_report_state_mut(&mut self) -> &mut StagedSubresourceReportState {
        self.staged_subresource_lifecycle
            .get_or_insert_with(|| Box::new(StagedSubresourceReportState::default()))
    }

    fn try_materialize_staged_subresource_record(&mut self, handle: u64) {
        let record = {
            let Some(state) = self.staged_subresource_lifecycle.as_ref() else {
                return;
            };
            let Some(request) = state.requests.get(&handle) else {
                return;
            };
            let Some(body) = state.bodies.get(&handle) else {
                return;
            };
            let response = state.responses.get(&handle);
            let Some(record) =
                SubresourceNetworkRecord::from_staged_lifecycle(request, response, body)
            else {
                return;
            };
            record
        };

        let state = self
            .staged_subresource_lifecycle
            .as_mut()
            .expect("staged subresource state should remain allocated");
        state.requests.remove(&handle);
        state.responses.remove(&handle);
        state.bodies.remove(&handle);
        if state.completed_handles.insert(handle) {
            self.subresource_network_records.push(record);
        }
    }
}

#[cfg(feature = "devtools-protocol")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BidiPreloadChannelHandoff {
    pub handoff_id: String,
    pub token: String,
    pub channel: String,
    pub ownership: Option<String>,
    pub serialization_options: Option<Value>,
}

/// 宿主 `addInitScript` 的执行范围。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InitScriptTarget {
    /// 主页面、iframe 与弹窗。
    #[default]
    Page,
    /// 仅 Dedicated（含嵌套）与 Shared Worker；登记时只检查语法。
    Worker,
    /// 以上全部。
    All,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentStartScript {
    pub registry_key: Option<String>,
    /// 宿主 `addInitScript` 登记的范围；CDP 与启动参数登记的脚本为 `None`，只在文档中执行且不传给弹窗。
    pub host_target: Option<InitScriptTarget>,
    /// DevTools session whose Page agent owns a named-world script.
    ///
    /// Blink keeps `InspectorPageAgent` state per DevTools session, so equal
    /// `worldName` values from two sessions must materialize different worlds.
    /// `None` is reserved for non-CDP registrations such as configured and
    /// WebDriver BiDi preloads.
    #[cfg(feature = "devtools-protocol")]
    pub devtools_session: Option<DevToolsSessionKey>,
    pub source: String,
    pub world_name: Option<String>,
    #[cfg(feature = "devtools-protocol")]
    pub has_bidi_channel_argument: bool,
    #[cfg(feature = "devtools-protocol")]
    pub bidi_channel_handoffs: Vec<BidiPreloadChannelHandoff>,
}

impl Default for DocumentStartScript {
    fn default() -> Self {
        Self {
            registry_key: None,
            host_target: None,
            #[cfg(feature = "devtools-protocol")]
            devtools_session: None,
            source: String::new(),
            world_name: None,
            #[cfg(feature = "devtools-protocol")]
            has_bidi_channel_argument: false,
            #[cfg(feature = "devtools-protocol")]
            bidi_channel_handoffs: Vec::new(),
        }
    }
}

impl DocumentStartScript {
    /// 是否在文档（主页面、iframe、弹窗）中执行；无参数，返回布尔，无错误。
    pub fn runs_in_documents(&self) -> bool {
        self.host_target != Some(InitScriptTarget::Worker)
    }

    /// 是否传给 Worker 执行；无参数，返回布尔，无错误。
    pub fn runs_in_workers(&self) -> bool {
        matches!(self.host_target, Some(InitScriptTarget::Worker | InitScriptTarget::All))
    }

    pub fn with_registry_key(&self, registry_key: impl Into<String>) -> Self {
        let mut script = self.clone();
        script.registry_key = Some(registry_key.into());
        script
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn with_devtools_session(&self, devtools_session: DevToolsSessionKey) -> Self {
        let mut script = self.clone();
        script.devtools_session = Some(devtools_session);
        script
    }
}

