#[non_exhaustive]
pub enum RendererPageCommand {
    #[cfg(feature = "devtools-protocol")]
    WebMcp {
        session: DevToolsSessionKey,
        command: moli_page_types::RendererWebMcpCommand,
    },
    // The call fits inline; its operation boxes the recursively contained page command.
    Native(RendererCdpCall),
    SetHostPaused { paused: bool },
    HostNavigate { url: url::Url, approval: Option<u64> },
    HostWebIdl { source: String },
    #[cfg(feature = "devtools-protocol")]
    Inspector(RendererInspectorCommandEnvelope),
    EvaluateExpression {
        expression: String,
        await_promise: bool,
    },
    EvaluateExpressionByValue {
        expression: String,
        /// Promise wait budget in milliseconds; `None` keeps the renderer default.
        await_timeout_ms: Option<u64>,
        /// Run as a host control call bound to the pristine `huaibao` table.
        host_control: bool,
    },
    EvaluateExpressionAndFollowPendingNavigation {
        expression: String,
        await_promise: bool,
    },
    EvaluateExpressionInExecutionContext {
        execution_context_id: i64,
        expression: String,
        await_promise: bool,
    },
    EvaluateExpressionInExecutionContextAndFollowPendingNavigation {
        execution_context_id: i64,
        expression: String,
        await_promise: bool,
    },
    WaitForSelector {
        selector: String,
        timeout_ms: u64,
        loader: ResourceRequestClient,
    },
    WaitForScriptTruthy {
        expression: String,
        timeout_ms: u64,
        loader: ResourceRequestClient,
    },
    WaitForSubresourceResponse {
        criteria: SubresourceResponseWaitCriteria,
        timeout_ms: u64,
        loader: ResourceRequestClient,
    },
    CompleteChildFrameLifecycleWorkBestEffort {
        timeout_ms: u64,
        loader: ResourceRequestClient,
    },
    SetDocumentContent {
        frame_id: String,
        html: String,
    },
    NavigateChildFrame {
        frame_id: String,
        url: String,
    },
    NavigateTopLevelSameDocument {
        url: String,
        replace_current: bool,
    },
    RefreshFullPageState,
    #[cfg(feature = "devtools-protocol")]
    PageDiagnosticsSnapshot,
    HasPendingLocationNavigation,
    DispatchPreparedElementClick(RendererPreparedPointerClick),
    DispatchMouseEventAtPoint {
        x: f64,
        y: f64,
        event_name: String,
        button: i32,
        buttons: Option<i32>,
        click_count: i32,
        delta_x: f64,
        delta_y: f64,
        pointer: RendererPointerEventProperties,
        modifiers: u8,
    },
    DispatchTouchEvent {
        points: Vec<RendererTouchPoint>,
        event_name: String,
        activate: bool,
    },
    DispatchDragEventAtPoint {
        x: f64,
        y: f64,
        event_name: String,
        data: RendererDragData,
        modifiers: u8,
    },
    ClearActiveDragDataTransfer,
    InsertTextIntoActiveControl(String),
    DispatchKeyEvent {
        event_name: String,
        key: String,
        code: String,
        text: String,
        modifiers: u8,
        auto_repeat: bool,
        should_insert_text: bool,
    },
    #[cfg(feature = "devtools-protocol")]
    DomDebuggerConfigureEventListenerBreakpoint {
        inspector_session_id: Option<String>,
        breakpoint: RendererDomDebuggerEventListenerBreakpoint,
        enabled: bool,
    },
    #[cfg(feature = "devtools-protocol")]
    DomDebuggerConfigureXhrBreakpoint {
        inspector_session_id: Option<String>,
        breakpoint: RendererDomDebuggerXhrBreakpoint,
        enabled: bool,
    },
    #[cfg(feature = "devtools-protocol")]
    DomDebuggerConfigureDomBreakpoint {
        inspector_session_id: Option<String>,
        frontend_node_id: u32,
        breakpoint_type: String,
        enabled: bool,
    },
    CreateIsolatedWorld {
        name: String,
        grant_universal_access: bool,
        frame_id: Option<String>,
    },
    CreateIsolatedWorldRuntimeActivity {
        #[cfg(feature = "devtools-protocol")]
        inspector_session_id: Option<String>,
        frame_id: Option<String>,
        name: String,
        grant_universal_access: bool,
    },
    #[cfg(feature = "devtools-protocol")]
    InstallRuntimeBinding {
        name: String,
        execution_context_name: Option<String>,
        execution_context_id: Option<i64>,
    },
    #[cfg(feature = "devtools-protocol")]
    RemoveRuntimeBinding(String),
    #[cfg(feature = "devtools-protocol")]
    RemoveDefaultRuntimeBinding(String),
    QueueTopLevelHistoryTraversalByDelta(i64),
    RunPageSurfaceOverrideScript {
        source: String,
    },
    AddDocumentStartScriptRuntimeActivity {
        #[cfg(feature = "devtools-protocol")]
        inspector_session_id: Option<String>,
        script: DocumentStartScript,
        run_immediately: bool,
    },
    RemoveDocumentStartScriptByRegistryKey(String),
    #[cfg(test)]
    SetStoredDocumentStartScripts(Vec<DocumentStartScript>),
    #[cfg(feature = "devtools-protocol")]
    SetRuntimeBindingState {
        inspector_session_id: Option<String>,
        stored_runtime_bindings: Vec<crate::protocol_types::RuntimeBindingRegistration>,
        session_runtime_bindings: Vec<crate::protocol_types::RuntimeBindingRegistration>,
    },
    DefaultExecutionContextId,
    DefaultOrInitialExecutionContextId,
    HasIsolatedWorldNamed {
        name: String,
        frame_id: Option<String>,
    },
    HasIsolatedExecutionContextId(i64),
    #[cfg(feature = "devtools-protocol")]
    EnsureIsolatedWorldsAttachedToInspector,
    #[cfg(feature = "devtools-protocol")]
    InspectorExecutionContextIdForIsolatedContext(i64),
    #[cfg(feature = "devtools-protocol")]
    IsolatedExecutionContextIdForInspectorContext(i64),
    RuntimeRealmInventory,
    LiveChildDefaultRuntimeRealmInventory,
    ChildFrameIdForDefaultExecutionContextId(i64),
    ChildDefaultExecutionContextIdForFrameId(String),
    #[cfg(feature = "devtools-protocol")]
    RuntimeConsoleMessagesWithContext,
    #[cfg(feature = "devtools-protocol")]
    RuntimeHeapUsage,
    #[cfg(feature = "devtools-protocol")]
    PerformanceMetricSnapshot,
    #[cfg(feature = "devtools-protocol")]
    RuntimeCollectGarbage,
    #[cfg(test)]
    TakeDocumentLifecycleEvents,
    StopDocumentLifecycle,
    ComputedStyleProperties {
        reference: RendererDomNodeReference,
    },
    #[cfg(feature = "devtools-protocol")]
    SetInlineStyleSheetTextForStyleSheetId {
        inspector_session_id: Option<String>,
        style_sheet_id: String,
        text: String,
    },
    ScrollNodeIntoViewIfNeeded {
        reference: RendererDomNodeReference,
        rect: Option<moli_page_types::DomScrollIntoViewRect>,
    },
    ClientRectForBackendNodeId {
        backend_node_id: u32,
    },
    DocumentGeometryForNode {
        reference: RendererDomNodeReference,
    },
    DocumentHitTest {
        inspector_session_id: Option<String>,
        x: f64,
        y: f64,
        include_user_agent_shadow_dom: bool,
        ignore_pointer_events_none: bool,
    },
    NodeHasGeometryForBackendNodeId {
        backend_node_id: u32,
    },
    RemoveDocumentNode {
        reference: RendererDomNodeReference,
    },
    MutateDocumentNodeAttribute {
        reference: RendererDomNodeReference,
        mutation: RendererDomAttributeMutation,
    },
    EditDocumentNode {
        inspector_session_id: Option<String>,
        edit: RendererDomEdit,
    },
    FocusDocumentNode {
        reference: RendererDomNodeReference,
    },
    TriggerAutofill(RendererAutofillTriggerRequest),
    ResetNavigationHistory,
    SetFileInputFilesForBackendNodeId {
        backend_node_id: u32,
        files: Vec<crate::dom::native::SelectedFile>,
        append: bool,
    },
    DocumentNodeExistsForBackendNodeId {
        backend_node_id: u32,
    },
    DocumentNodeSnapshotForBackendNodeId {
        backend_node_id: u32,
        depth: i32,
        pierce: bool,
    },
    DocumentNodeSnapshotForNodeInInspectorSession {
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        reference: RendererDomNodeReference,
        depth: i32,
        pierce: bool,
    },
    DocumentNodeSnapshotForDocument {
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        depth: i32,
        pierce: bool,
    },
    DiscardDomAgentFrontendBindings {
        inspector_session_id: Option<String>,
    },
    DomSnapshotCapture {
        top_frame_id: String,
        options: RendererDomSnapshotCaptureOptions,
    },
    DocumentChildNodeSnapshotEventsForNode {
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        reference: RendererDomNodeReference,
        depth: i32,
        pierce: bool,
    },
    DocumentQuerySelectorForDocument {
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        selector: String,
        multiple: bool,
    },
    DocumentQuerySelectorForChildFrameNode {
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        frame_id: String,
        root: RendererDomNodeReference,
        selector: String,
        multiple: bool,
    },
    DocumentQuerySelectorForNode {
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        root: RendererDomNodeReference,
        selector: String,
        multiple: bool,
    },
    DocumentQuerySelectorWithChildNodeSnapshotEventsForNode {
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        root: RendererDomNodeReference,
        selector: String,
        multiple: bool,
    },
    #[cfg(feature = "devtools-protocol")]
    DocumentPerformSearch {
        inspector_session_id: Option<String>,
        query: String,
        include_user_agent_shadow_dom: bool,
        include_whitespace: bool,
    },
    #[cfg(feature = "devtools-protocol")]
    DocumentGetSearchResults {
        inspector_session_id: Option<String>,
        search_id: String,
        from_index: usize,
        to_index: usize,
    },
    #[cfg(feature = "devtools-protocol")]
    DocumentDiscardSearchResults {
        inspector_session_id: Option<String>,
        search_id: String,
    },
    #[cfg(feature = "devtools-protocol")]
    DocumentSetNodeStackTracesEnabled {
        inspector_session_id: Option<String>,
        enabled: bool,
    },
    #[cfg(feature = "devtools-protocol")]
    DocumentNodeStackTrace {
        inspector_session_id: Option<String>,
        frontend_node_id: u32,
    },
    DocumentFrontendNodeBinding {
        inspector_session_id: Option<String>,
        frontend_node_id: u32,
    },
    #[cfg(feature = "devtools-protocol")]
    RegisterDocumentBidiNodeBinding {
        inspector_session_id: Option<String>,
        shared_id: String,
        backend_node_id: u32,
    },
    #[cfg(feature = "devtools-protocol")]
    DocumentBidiNodeBinding {
        inspector_session_id: Option<String>,
        shared_id: String,
    },
    #[cfg(feature = "devtools-protocol")]
    DocumentBidiNodeSharedIdForBackendNodeId {
        inspector_session_id: Option<String>,
        backend_node_id: u32,
    },
    DocumentNodeAttributes {
        reference: RendererDomNodeReference,
    },
    DocumentNodeText {
        reference: RendererDomNodeReference,
    },
    DocumentNodeProperty {
        reference: RendererDomNodeReference,
        name: String,
    },
    AccessibilityTreePayloadsForDocument {
        max_depth: Option<i32>,
    },
    AccessibilityNodePayloadForDocument,
    AccessibilityTreePayloadsForNode {
        reference: RendererDomNodeReference,
        max_depth: Option<i32>,
    },
    AccessibilityNodePayloadForNode {
        reference: RendererDomNodeReference,
    },
    AccessibilityNodeAndAncestorPayloadsForNode {
        reference: RendererDomNodeReference,
    },
    AccessibilityChildNodePayloadsForNode {
        reference: RendererDomNodeReference,
    },
    AccessibilityPartialTreePayloadsForNode {
        reference: RendererDomNodeReference,
        fetch_relatives: bool,
    },
    AccessibilityTreePayloadsForChildFrame {
        frame_id: String,
        max_depth: Option<i32>,
    },
    AccessibilityNodePayloadForChildFrame {
        frame_id: String,
    },
    #[cfg(feature = "devtools-protocol")]
    StyleSheetPayloadForStyleSheetId {
        inspector_session_id: Option<String>,
        style_sheet_id: String,
    },
    #[cfg(feature = "devtools-protocol")]
    StyleSheetInventoryForDocument {
        inspector_session_id: Option<String>,
    },
    #[cfg(feature = "devtools-protocol")]
    ResetCssAgentSession {
        inspector_session_id: Option<String>,
    },
    OuterHtmlForDocument {
        include_shadow_dom: bool,
    },
    OuterHtmlForNode {
        reference: RendererDomNodeReference,
        include_shadow_dom: bool,
    },
    RenderPageDump {
        options: RendererPageDumpOptions,
    },
    SerializeDocument,
    LayoutMetrics,
    PublishLayout,
    CaptureScreenshot(RendererCaptureScreenshotRequest),
    CaptureScreencastFrame(RendererCaptureScreencastFrameRequest),
    #[cfg(feature = "devtools-protocol")]
    BlobBytesForUuid {
        uuid: String,
    },
    DocumentFrontendNodeIdsForBackendNodeIds {
        inspector_session_id: Option<String>,
        backend_node_ids: Vec<u32>,
    },
    DocumentStorageKeySnapshot,
    SearchResourceByLines(Box<RendererResourceSearchRequest>),
    ChildFrameTreeSnapshot,
    ChildFrameOwnerNodeReference {
        inspector_session_id: Option<String>,
        frame_id: String,
    },
    ChildFrameDocumentRootNodeReference {
        inspector_session_id: Option<String>,
        frame_id: String,
    },
    ContinuePendingSubresourceFetch {
        internal_id: u64,
        url: Option<Url>,
        method: Option<String>,
        body: Option<Option<String>>,
        headers: Option<moli_fetch::RequestHeaderOverride>,
        intercept_response: bool,
        handle_auth_requests: bool,
    },
    ContinuePendingSubresourceAuth {
        internal_id: u64,
        auth: crate::SubresourceAuthCredentials,
    },
    CancelPendingSubresourceAuth {
        internal_id: u64,
    },
    FailPendingSubresourceAuth {
        internal_id: u64,
        error_text: String,
    },
    FailPendingSubresourceFetch {
        internal_id: u64,
        error_text: String,
    },
    FulfillPendingSubresourceFetch {
        internal_id: u64,
        response_code: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: RendererSyntheticResponseBody,
    },
    ContinuePendingSubresourceResponse {
        internal_id: u64,
        response_code: Option<u16>,
        response_headers: Option<Vec<(String, Vec<u8>)>>,
    },
    FailPendingSubresourceResponse {
        internal_id: u64,
        error_text: String,
    },
    FulfillPendingSubresourceResponse {
        internal_id: u64,
        response_code: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: RendererSyntheticResponseBody,
    },
    ReceiveSyntheticWebSocketText {
        socket_id: u64,
        data: String,
    },
    ReceiveSyntheticWebSocketBinary {
        socket_id: u64,
        data: Vec<u8>,
    },
    CloseSyntheticWebSocketFromServer {
        socket_id: u64,
        code: Option<u16>,
        reason: String,
    },
    PendingSubresourceRequestCount,
    SetFetchSubresourceInterception {
        enabled: bool,
        resource_type: Option<crate::SubresourceResourceType>,
    },
    SetJavaScriptDialogHandlerEnabled(bool),
    ReplaceBrowserResourceRuntime {
        resource_runtime: crate::network::BrowserResourceRuntime,
        navigator_identity: moli_browser_profile::BrowserIdentityProfile,
    },
    RetireDocumentResourceAuthorities,
    ApplyDocumentCookieFacadeOverrides(moli_cookie_jar::BrowserCookieFacadeOverrides),
    ClearDocumentCookieFacadeOverrides,
    DocumentCookieTelemetrySnapshot,
    DocumentCookieOwnerSnapshot,
    #[cfg(feature = "devtools-protocol")]
    PrepareNetworkResourceLoad {
        frame_id: String,
        url: Url,
        disable_cache: bool,
        include_credentials: bool,
    },
    PrepareAppManifestLoad,
    PublishAppManifestLoad(Box<crate::RendererAppManifestLoadPublication>),
    SetExtraHttpHeaders(moli_fetch::RequestHeaders),
    SetNetworkRequestPolicy {
        extra_http_headers: moli_fetch::RequestHeaders,
        bypass_service_worker: bool,
        cache_disabled: bool,
        blocked_url_patterns: Vec<String>,
    },
    SetPermissionOverrides(Vec<crate::protocol_types::PermissionOverrideRegistration>),
    SetIdleOverride(Option<crate::protocol_types::EmulatedIdleOverride>),
    SetNavigatorOverrides(moli_page_types::NavigatorOverrides),
    SetNavigatorAndDocumentActivity {
        navigator_overrides: moli_page_types::NavigatorOverrides,
        document_activity: moli_page_types::DocumentActivity,
    },
    SetDocumentActivity(moli_page_types::DocumentActivity),
    SetScriptExecutionDisabled(bool),
    SetScrollbarsHidden(bool),
    SetBypassContentSecurityPolicy(bool),
    SetEmulatedMedia(crate::protocol_types::EmulatedMediaOverrides),
    SetViewportSurface(Option<crate::protocol_types::ViewportSurface>),
    SetNetworkOffline(bool),
    SetBypassServiceWorker(bool),
    SetBlockedUrlPatterns(Vec<String>),
    MsToNextTimeout,
    #[cfg(debug_assertions)]
    #[doc(hidden)]
    PanicForTesting,
}

pub enum RendererPageCookieFacadeSnapshotReply {
    Telemetry(crate::DocumentCookieFacadeTelemetrySnapshot),
    Owner(Box<crate::DocumentCookieOwnerSnapshot>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RendererSetDocumentContentResult {
    Updated,
    FrameNotFound,
    DocumentNotFound,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RendererScrollIntoViewResult {
    ScrolledOrAlreadyVisible,
    NodeNotFound,
    NodeDetached,
    NodeDoesNotHaveLayoutObject,
}

#[cfg(feature = "devtools-protocol")]
pub enum RendererRuntimeRemoteObjectResolution {
    Found(RendererRuntimeRemoteObject),
    MissingContext,
    MissingNode,
}

#[cfg(feature = "devtools-protocol")]
impl RendererPageCommand {
    fn inspector_command(
        inspector_session_id: Option<String>,
        command: RendererInspectorPageCommand,
    ) -> Self {
        Self::Inspector(RendererInspectorCommandEnvelope::new(
            inspector_session_id,
            command,
        ))
    }

    pub fn dispatch_runtime_protocol_message(
        inspector_session_id: Option<String>,
        raw_json: String,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::DispatchRuntimeProtocolMessage { raw_json },
        )
    }

    pub fn dispatch_runtime_protocol_message_with_deferred_response(
        inspector_session_id: Option<String>,
        raw_json: String,
        deferred_response: RendererRuntimeInspectorResponseSender,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::DispatchRuntimeProtocolMessageWithDeferredResponse {
                raw_json,
                deferred_response,
            },
        )
    }

    pub fn dispatch_runtime_protocol_message_with_context_resolution(
        inspector_session_id: Option<String>,
        action: String,
        raw_json: String,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::DispatchRuntimeProtocolMessageWithContextResolution {
                action,
                raw_json,
            },
        )
    }

    pub fn dispatch_runtime_protocol_message_with_context_resolution_and_deferred_response(
        inspector_session_id: Option<String>,
        action: String,
        raw_json: String,
        deferred_response: RendererRuntimeInspectorResponseSender,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::DispatchRuntimeProtocolMessageWithContextResolutionAndDeferredResponse {
                action,
                raw_json,
                deferred_response,
            },
        )
    }

    pub fn runtime_enable_events(inspector_session_id: Option<String>) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::RuntimeEnableEvents,
        )
    }

    pub fn apply_runtime_protocol_state(
        inspector_session_id: Option<String>,
        session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        isolated_worlds: Vec<crate::protocol_types::RuntimeIsolatedWorldDefinition>,
        stored_runtime_bindings: Vec<crate::protocol_types::RuntimeBindingRegistration>,
        session_runtime_bindings: Vec<crate::protocol_types::RuntimeBindingRegistration>,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::ApplyRuntimeProtocolState {
                session_restore_snapshots,
                isolated_worlds,
                stored_runtime_bindings,
                session_runtime_bindings,
            },
        )
    }

    pub fn detach_runtime_inspector_session(
        inspector_session_id: Option<String>,
        pause_guard: RendererRuntimeInspectorSessionDetachGuard,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::DetachRuntimeInspectorSession { pause_guard },
        )
    }

    pub fn add_runtime_binding(
        inspector_session_id: Option<String>,
        name: String,
        execution_context_name: Option<String>,
        execution_context_id: Option<i64>,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::AddRuntimeBinding {
                name,
                execution_context_name,
                execution_context_id,
            },
        )
    }

    pub fn dom_debugger_get_event_listeners(
        inspector_session_id: Option<String>,
        object_id: String,
        depth: i32,
        pierce: bool,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::DomDebuggerGetEventListeners {
                object_id,
                depth,
                pierce,
            },
        )
    }

    pub fn computed_style_properties_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::ComputedStylePropertiesForObjectId { object_id },
        )
    }

    pub fn prepare_element_click(inspector_session_id: Option<String>, object_id: String) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::PrepareElementClick { object_id },
        )
    }

    pub fn scroll_object_node_into_view_if_needed(
        inspector_session_id: Option<String>,
        object_id: String,
        rect: Option<moli_page_types::DomScrollIntoViewRect>,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::ScrollObjectNodeIntoViewIfNeeded { object_id, rect },
        )
    }

    pub fn client_rect_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::ClientRectForObjectId { object_id },
        )
    }

    pub fn document_geometry_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::DocumentGeometryForObjectId { object_id },
        )
    }

    pub fn node_has_geometry_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::NodeHasGeometryForObjectId { object_id },
        )
    }

    pub fn focus_document_node_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::FocusDocumentNodeForObjectId { object_id },
        )
    }

    pub fn set_file_input_files_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
        files: Vec<crate::dom::native::SelectedFile>,
        append: bool,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::SetFileInputFilesForObjectId {
                object_id,
                files,
                append,
            },
        )
    }

    pub fn document_node_snapshot_for_object_id(
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        object_id: String,
        depth: i32,
        pierce: bool,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::DocumentNodeSnapshotForObjectId {
                include_whitespace,
                object_id,
                depth,
                pierce,
            },
        )
    }

    pub fn accessibility_tree_payloads_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::AccessibilityTreePayloadsForObjectId { object_id },
        )
    }

    pub fn accessibility_node_and_ancestor_payloads_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::AccessibilityNodeAndAncestorPayloadsForObjectId {
                object_id,
            },
        )
    }

    pub fn accessibility_partial_tree_payloads_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
        fetch_relatives: bool,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::AccessibilityPartialTreePayloadsForObjectId {
                object_id,
                fetch_relatives,
            },
        )
    }

    pub fn outer_html_for_object_id(
        inspector_session_id: Option<String>,
        object_id: String,
        include_shadow_dom: bool,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::OuterHtmlForObjectId {
                object_id,
                include_shadow_dom,
            },
        )
    }

    pub fn resolve_runtime_object_for_backend_node_id(
        inspector_session_id: Option<String>,
        backend_node_id: u32,
        execution_context_id: Option<i64>,
        object_group: Option<String>,
    ) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::ResolveRuntimeObjectForBackendNodeId {
                backend_node_id,
                execution_context_id,
                object_group,
            },
        )
    }

    pub fn resolve_blob_object(inspector_session_id: Option<String>, object_id: String) -> Self {
        Self::inspector_command(
            inspector_session_id,
            RendererInspectorPageCommand::ResolveBlobObject { object_id },
        )
    }

    pub fn resolve_bidi_window(session_id: Option<String>, object_id: String, target_context: String) -> Self {
        Self::inspector_command(session_id, RendererInspectorPageCommand::ResolveBidiWindow { object_id, target_context })
    }
}

impl RendererPageCommand {
    /// Metadata is structurally present for every command that can access a
    /// frontend V8 Inspector session; no command-variant allowlist is involved.
    #[cfg(all(test, feature = "devtools-protocol"))]
    pub(crate) fn inspector_ticket(&self) -> Option<&RendererInspectorIngressTicket> {
        match self {
            Self::Inspector(envelope) => Some(envelope.ticket()),
            _ => None,
        }
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn bind_inspector_attachment(&mut self, attachment: RendererAgentAttachmentId) {
        if let Self::Native(command) = self {
            command
                .operation
                .command
                .bind_inspector_attachment(attachment);
            return;
        }
        if let Self::Inspector(envelope) = self {
            envelope.bind_attachment(attachment);
        }
    }

    pub(crate) fn interruptible_by_javascript_dialog(&self) -> bool {
        if let Self::Native(command) = self {
            return command
                .operation
                .command
                .interruptible_by_javascript_dialog();
        }
        #[cfg(test)]
        if matches!(self, Self::TakeDocumentLifecycleEvents) {
            return true;
        }
        #[cfg(feature = "devtools-protocol")]
        if matches!(
            self,
            Self::PageDiagnosticsSnapshot | Self::RuntimeConsoleMessagesWithContext
        ) {
            return true;
        }
        matches!(
            self,
            Self::HasPendingLocationNavigation
                | Self::LiveChildDefaultRuntimeRealmInventory
                | Self::ChildFrameTreeSnapshot
                | Self::PendingSubresourceRequestCount
        )
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn cdp_nav_timing_label(&self) -> Option<&'static str> {
        match self {
            Self::Native(command) => command.operation.command.cdp_nav_timing_label(),
            Self::Inspector(envelope) => envelope.cdp_nav_timing_label(),
            Self::DocumentStorageKeySnapshot => Some("DocumentStorageKeySnapshot"),
            Self::SearchResourceByLines(..) => Some("SearchResourceByLines"),
            Self::CreateIsolatedWorldRuntimeActivity { .. } => {
                Some("CreateIsolatedWorldRuntimeActivity")
            }
            Self::AddDocumentStartScriptRuntimeActivity { .. } => {
                Some("AddDocumentStartScriptRuntimeActivity")
            }
            Self::RemoveDocumentStartScriptByRegistryKey(_) => {
                Some("RemoveDocumentStartScriptByRegistryKey")
            }
            Self::SetRuntimeBindingState { .. } => Some("SetRuntimeBindingState"),
            Self::ChildFrameTreeSnapshot => Some("ChildFrameTreeSnapshot"),
            Self::ChildFrameOwnerNodeReference { .. } => Some("ChildFrameOwnerNodeReference"),
            Self::ChildFrameDocumentRootNodeReference { .. } => {
                Some("ChildFrameDocumentRootNodeReference")
            }
            Self::DocumentNodeExistsForBackendNodeId { .. } => {
                Some("DocumentNodeExistsForBackendNodeId")
            }
            Self::DocumentNodeSnapshotForBackendNodeId { .. } => {
                Some("DocumentNodeSnapshotForBackendNodeId")
            }
            Self::DocumentNodeSnapshotForNodeInInspectorSession { .. } => {
                Some("DocumentNodeSnapshotForNodeInInspectorSession")
            }
            Self::DocumentNodeSnapshotForDocument { .. } => Some("DocumentNodeSnapshotForDocument"),
            Self::DiscardDomAgentFrontendBindings { .. } => Some("DiscardDomAgentFrontendBindings"),
            Self::DomSnapshotCapture { .. } => Some("DomSnapshotCapture"),
            Self::DocumentChildNodeSnapshotEventsForNode { .. } => {
                Some("DocumentChildNodeSnapshotEventsForNode")
            }
            Self::DocumentQuerySelectorForDocument { .. } => {
                Some("DocumentQuerySelectorForDocument")
            }
            Self::DocumentQuerySelectorForChildFrameNode { .. } => {
                Some("DocumentQuerySelectorForChildFrameNode")
            }
            Self::DocumentQuerySelectorForNode { .. } => Some("DocumentQuerySelectorForNode"),
            Self::DocumentQuerySelectorWithChildNodeSnapshotEventsForNode { .. } => {
                Some("DocumentQuerySelectorWithChildNodeSnapshotEventsForNode")
            }
            Self::DocumentPerformSearch { .. } => Some("DocumentPerformSearch"),
            Self::DocumentGetSearchResults { .. } => Some("DocumentGetSearchResults"),
            Self::DocumentSetNodeStackTracesEnabled { .. } => {
                Some("DocumentSetNodeStackTracesEnabled")
            }
            Self::DocumentNodeStackTrace { .. } => Some("DocumentNodeStackTrace"),
            Self::DocumentDiscardSearchResults { .. } => Some("DocumentDiscardSearchResults"),
            Self::DocumentFrontendNodeBinding { .. } => Some("DocumentFrontendNodeBinding"),
            Self::RegisterDocumentBidiNodeBinding { .. } => Some("RegisterDocumentBidiNodeBinding"),
            Self::DocumentBidiNodeBinding { .. } => Some("DocumentBidiNodeBinding"),
            Self::DocumentBidiNodeSharedIdForBackendNodeId { .. } => {
                Some("DocumentBidiNodeSharedIdForBackendNodeId")
            }
            Self::DocumentNodeAttributes { .. } => Some("DocumentNodeAttributes"),
            Self::DocumentNodeText { .. } => Some("DocumentNodeText"),
            Self::DocumentNodeProperty { .. } => Some("DocumentNodeProperty"),
            Self::AccessibilityTreePayloadsForDocument { .. } => {
                Some("AccessibilityTreePayloadsForDocument")
            }
            Self::AccessibilityNodePayloadForDocument => {
                Some("AccessibilityNodePayloadForDocument")
            }
            Self::AccessibilityTreePayloadsForNode { .. } => {
                Some("AccessibilityTreePayloadsForNode")
            }
            Self::AccessibilityNodePayloadForNode { .. } => Some("AccessibilityNodePayloadForNode"),
            Self::AccessibilityNodeAndAncestorPayloadsForNode { .. } => {
                Some("AccessibilityNodeAndAncestorPayloadsForNode")
            }
            Self::AccessibilityChildNodePayloadsForNode { .. } => {
                Some("AccessibilityChildNodePayloadsForNode")
            }
            Self::AccessibilityPartialTreePayloadsForNode { .. } => {
                Some("AccessibilityPartialTreePayloadsForNode")
            }
            Self::AccessibilityTreePayloadsForChildFrame { .. } => {
                Some("AccessibilityTreePayloadsForChildFrame")
            }
            Self::AccessibilityNodePayloadForChildFrame { .. } => {
                Some("AccessibilityNodePayloadForChildFrame")
            }
            Self::OuterHtmlForDocument { .. } => Some("OuterHtmlForDocument"),
            Self::OuterHtmlForNode { .. } => Some("OuterHtmlForNode"),
            Self::RenderPageDump { .. } => Some("RenderPageDump"),
            Self::SerializeDocument => Some("SerializeDocument"),
            Self::LayoutMetrics => Some("LayoutMetrics"),
            Self::PublishLayout => Some("PublishLayout"),
            Self::CaptureScreenshot(_) => Some("CaptureScreenshot"),
            Self::CaptureScreencastFrame(_) => Some("CaptureScreencastFrame"),
            Self::ScrollNodeIntoViewIfNeeded { .. } => Some("ScrollNodeIntoViewIfNeeded"),
            Self::ClientRectForBackendNodeId { .. } => Some("ClientRectForBackendNodeId"),
            Self::DocumentGeometryForNode { .. } => Some("DocumentGeometryForNode"),
            Self::DocumentHitTest { .. } => Some("DocumentHitTest"),
            Self::NodeHasGeometryForBackendNodeId { .. } => Some("NodeHasGeometryForBackendNodeId"),
            Self::RemoveDocumentNode { .. } => Some("RemoveDocumentNode"),
            Self::EditDocumentNode { .. } => Some("EditDocumentNode"),
            Self::TriggerAutofill(_) => Some("TriggerAutofill"),
            Self::WebMcp { .. } => Some("WebMCP"),
            Self::ComputedStyleProperties { .. } => Some("ComputedStyleProperties"),
            Self::SetFileInputFilesForBackendNodeId { .. } => {
                Some("SetFileInputFilesForBackendNodeId")
            }
            Self::BlobBytesForUuid { .. } => Some("BlobBytesForUuid"),
            Self::DocumentFrontendNodeIdsForBackendNodeIds { .. } => {
                Some("DocumentFrontendNodeIdsForBackendNodeIds")
            }
            Self::EnsureIsolatedWorldsAttachedToInspector => {
                Some("EnsureIsolatedWorldsAttachedToInspector")
            }
            Self::RuntimeRealmInventory => Some("RuntimeRealmInventory"),
            Self::LiveChildDefaultRuntimeRealmInventory => {
                Some("LiveChildDefaultRuntimeRealmInventory")
            }
            _ => None,
        }
    }
}

#[cfg(all(test, feature = "devtools-protocol"))]
mod renderer_inspector_command_envelope_tests {
    use super::*;

    fn assert_ticket(
        command: &RendererPageCommand,
        session: DevToolsSessionKey,
        route: RendererInspectorCommandRoute,
    ) {
        let ticket = command
            .inspector_ticket()
            .expect("every frontend V8 Inspector operation must carry an ingress ticket");
        assert_eq!(ticket.session(), &session);
        assert_eq!(ticket.route(), route);
        assert!(ticket.sequence() > 0);
    }

    #[test]
    fn raw_special_and_runtime_object_commands_share_one_inspector_boundary() {
        let attached = Some("SID-envelope".to_owned());
        let main_thread_commands = [
            RendererPageCommand::runtime_enable_events(attached.clone()),
            RendererPageCommand::apply_runtime_protocol_state(
                attached.clone(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ),
            RendererPageCommand::add_runtime_binding(
                attached.clone(),
                "binding".to_owned(),
                None,
                None,
            ),
            RendererPageCommand::computed_style_properties_for_object_id(
                attached,
                "runtime-object".to_owned(),
            ),
        ];
        for command in &main_thread_commands {
            assert_ticket(
                command,
                DevToolsSessionKey::Attached("SID-envelope".to_owned()),
                RendererInspectorCommandRoute::MainThread,
            );
        }

        assert!(
            RendererPageCommand::PageDiagnosticsSnapshot
                .inspector_ticket()
                .is_none(),
            "ordinary Page commands must remain outside Inspector lanes"
        );
    }

    #[test]
    fn empty_wire_session_id_normalizes_to_the_primary_session() {
        let command = RendererPageCommand::runtime_enable_events(Some(String::new()));
        assert_ticket(
            &command,
            DevToolsSessionKey::Primary,
            RendererInspectorCommandRoute::MainThread,
        );
    }

    #[test]
    fn ingress_tickets_bind_one_attachment_and_allocate_monotonic_sequences() {
        let mut first = RendererPageCommand::runtime_enable_events(Some("SID-first".to_owned()));
        let second = RendererPageCommand::runtime_enable_events(Some("SID-second".to_owned()));
        let first_sequence = first
            .inspector_ticket()
            .expect("first Inspector ticket")
            .sequence();
        let second_sequence = second
            .inspector_ticket()
            .expect("second Inspector ticket")
            .sequence();
        assert!(second_sequence > first_sequence);

        let attachment = RendererAgentAttachmentId::allocate();
        first.bind_inspector_attachment(attachment);
        first.bind_inspector_attachment(attachment);
        assert_eq!(
            first
                .inspector_ticket()
                .expect("bound Inspector ticket")
                .attachment(),
            Some(attachment)
        );
    }

    #[test]
    #[should_panic(expected = "cannot be retargeted to another attachment")]
    fn ingress_ticket_cannot_be_retargeted_during_navigation() {
        let mut command = RendererPageCommand::runtime_enable_events(None);
        command.bind_inspector_attachment(RendererAgentAttachmentId::allocate());
        command.bind_inspector_attachment(RendererAgentAttachmentId::allocate());
    }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg(feature = "devtools-protocol")]
pub struct RendererRuntimeRemoteObject {
    protocol_value: Value,
}

#[cfg(feature = "devtools-protocol")]
impl RendererRuntimeRemoteObject {
    pub(crate) fn from_protocol_value(protocol_value: Value) -> Option<Self> {
        let is_object = protocol_value.get("type").and_then(Value::as_str) == Some("object");
        let is_node = protocol_value.get("subtype").and_then(Value::as_str) == Some("node");
        (is_object || is_node).then_some(Self { protocol_value })
    }

    pub fn as_protocol_value(&self) -> &Value {
        &self.protocol_value
    }

    pub fn into_protocol_value(self) -> Value {
        self.protocol_value
    }
}

pub enum RendererDocumentNodeClientRect {
    Found(ClientRect),
    FoundNonElement(ClientRect),
    NotElement,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RendererGeometryQuad {
    pub points: [f64; 8],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RendererDocumentBoxModel {
    pub content: RendererGeometryQuad,
    pub padding: RendererGeometryQuad,
    pub border: RendererGeometryQuad,
    pub margin: RendererGeometryQuad,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RendererDocumentNodeGeometry {
    FoundElement {
        box_model: Box<RendererDocumentBoxModel>,
        content_quads: Vec<RendererGeometryQuad>,
    },
    FoundNonElement {
        content_quads: Vec<RendererGeometryQuad>,
    },
    NoLayoutObject,
    NotElement,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RendererDocumentHitTestResult {
    pub node: RendererDocumentNodeReference,
    pub frame_id: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RendererLayoutMetrics {
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub page_x: f64,
    pub page_y: f64,
    pub content_width: f64,
    pub content_height: f64,
    pub device_pixel_ratio: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererDocumentChildNodeSnapshots {
    pub top_snapshot_node_id: crate::dom::NodeId,
    pub snapshots: Vec<DocumentNodeSnapshot>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererDocumentChildNodeSnapshotEvent {
    pub parent_frontend_node_id: u32,
    pub snapshots: Vec<DocumentNodeSnapshot>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererDocumentChildNodeSnapshotEvents {
    pub top_snapshot_node_id: crate::dom::NodeId,
    pub events: Vec<RendererDocumentChildNodeSnapshotEvent>,
}
