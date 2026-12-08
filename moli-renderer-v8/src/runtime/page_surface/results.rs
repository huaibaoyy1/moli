#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererPageDumpFormat {
    Html,
    Markdown,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RendererPageDumpStripOptions {
    pub js: bool,
    pub ui: bool,
    pub css: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RendererPageDumpOptions {
    pub format: RendererPageDumpFormat,
    pub strip: RendererPageDumpStripOptions,
    pub with_base: bool,
    pub with_frames: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RendererDomSnapshotCaptureOptions {
    pub computed_styles: Vec<String>,
    pub include_paint_order: bool,
    pub include_dom_rects: bool,
    pub include_blended_background_colors: bool,
    pub include_text_color_opacities: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererDomSnapshotCapturePayload {
    protocol_payload: Value,
}

impl RendererDomSnapshotCapturePayload {
    pub(crate) fn from_protocol_payload(protocol_payload: Value) -> Self {
        Self { protocol_payload }
    }

    pub fn into_protocol_payload(self) -> Value {
        self.protocol_payload
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererRuntimeEvaluationResult {
    protocol_payload: Value,
}

impl RendererRuntimeEvaluationResult {
    pub(crate) fn from_protocol_payload(protocol_payload: Value) -> Self {
        Self { protocol_payload }
    }

    pub fn as_protocol_payload(&self) -> &Value {
        &self.protocol_payload
    }

    pub fn into_protocol_payload(self) -> Value {
        self.protocol_payload
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RendererCapturedScreenshot {
    pub mime_type: String,
    pub width: u32,
    pub height: u32,
    pub bytes: Arc<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RendererCaptureScreenshotReply {
    Captured(RendererCapturedScreenshot),
    LayoutDisabled,
    NoDocument,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RendererCapturedScreencastFrame {
    /// Native viewport dimensions before the encoded frame is fitted to limits.
    pub viewport_size: (u32, u32),
    pub image: RendererCapturedScreenshot,
    pub visual_state: RendererVisualStateToken,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RendererCaptureScreencastFrameReply {
    Captured(RendererCapturedScreencastFrame),
    Unchanged,
    LayoutDisabled,
    NoDocument,
}

pub enum RendererPageReply {
    #[cfg(feature = "devtools-protocol")]
    WebMcp(std::result::Result<Option<u64>, moli_page_types::RendererWebMcpError>),
    NativeCommandReady(Box<RendererNativeCommandReadyResponse>),
    NativeCommandPublished,
    ElementClickPreparation(Result<RendererElementClickTarget, RendererElementClickError>),
    ElementClickDispatch(Result<RendererInputDispatchOutcome, RendererElementClickError>),
    RuntimeEvaluationResult(RendererRuntimeEvaluationResult),
    #[cfg(feature = "devtools-protocol")]
    RuntimeInspectorProtocolMessages(RendererRuntimeCommandOutput),
    #[cfg(feature = "devtools-protocol")]
    RuntimeConsoleMessageSnapshots(Vec<RuntimeConsoleMessageSnapshot>),
    #[cfg(feature = "devtools-protocol")]
    RuntimeHeapUsage(Box<RendererRuntimeHeapUsage>),
    #[cfg(feature = "devtools-protocol")]
    PerformanceMetricSnapshot(Box<RendererPerformanceMetricSnapshot>),
    RuntimeRealmInventory(Vec<RendererRuntimeRealmInfo>),
    ExecutionContextId(i64),
    ExecutionContextIds(Vec<i64>),
    OptionalExecutionContextId(Option<i64>),
    OptionalDocumentNodeObjectSnapshot(Box<Option<DocumentNodeObjectSnapshot>>),
    OptionalDomSnapshotCapturePayload(Option<RendererDomSnapshotCapturePayload>),
    OptionalDocumentChildNodeSnapshots(Option<RendererDocumentChildNodeSnapshots>),
    OptionalDocumentChildNodeSnapshotEvents(Option<RendererDocumentChildNodeSnapshotEvents>),
    DocumentQuerySelectorResolution(RendererDocumentQuerySelectorResolution),
    DocumentQuerySelectorNode(RendererDocumentQuerySelectorNode),
    DocumentQuerySelectorWithChildNodeSnapshotEvents(
        RendererDocumentQuerySelectorWithChildNodeSnapshotEvents,
    ),
    DocumentPerformSearch(RendererDomSearchRegistration),
    DocumentSearchResults(RendererDomSearchResultsResolution),
    DocumentSearchResultsDiscarded,
    #[cfg(feature = "devtools-protocol")]
    DocumentNodeStackTracesEnabled,
    #[cfg(feature = "devtools-protocol")]
    DocumentNodeStackTrace(RendererDomNodeStackTraceResolution),
    DocumentFrontendNodeBinding(RendererDomFrontendNodeBindingResolution),
    #[cfg(feature = "devtools-protocol")]
    DocumentBidiNodeBinding(RendererDomBidiNodeBindingResolution),
    #[cfg(feature = "devtools-protocol")]
    DocumentBidiNodeSharedId(RendererDomBidiNodeSharedIdResolution),
    #[cfg(feature = "devtools-protocol")]
    DocumentBidiNodeBindingRegistered,
    DocumentNodeAttributesResolution(RendererDocumentNodeAttributesResolution),
    DocumentNodeTextResolution(RendererDocumentNodeTextResolution),
    DocumentNodePropertyResolution(RendererDocumentNodePropertyResolution),
    OptionalAccessibilityPayloads(Option<Vec<Value>>),
    OptionalAccessibilityPayload(Option<Value>),
    OptionalAccessibilityPayloadsForObjectId(Option<RendererAccessibilityPayloadsForObjectId>),
    OptionalStyleSheetPayload(Option<RendererStyleSheetPayload>),
    StyleSheetInventory(RendererStyleSheetInventoryUpdate),
    DocumentFrontendNodeIds(RendererDocumentFrontendNodeIdsResolution),
    OptionalDocumentNodeReference(Option<RendererDocumentNodeReference>),
    OptionalClientRect(Option<ClientRect>),
    OptionalDocumentNodeClientRect(Option<RendererDocumentNodeClientRect>),
    OptionalDocumentNodeGeometry(Option<RendererDocumentNodeGeometry>),
    OptionalDocumentHitTest(Option<RendererDocumentHitTestResult>),
    #[cfg(feature = "devtools-protocol")]
    RuntimeRemoteObjectResolution(RendererRuntimeRemoteObjectResolution),
    #[cfg(feature = "devtools-protocol")]
    DomDebuggerEventListeners(RendererDomDebuggerEventListenersResolution),
    #[cfg(feature = "devtools-protocol")]
    DomDebuggerDomBreakpoint(RendererDomDebuggerDomBreakpointResolution),
    BlobUuid(String),
    OptionalBlobBytes(Option<Arc<[u8]>>),
    ComputedStyleProperties(Option<Vec<(String, String)>>),
    DomAttributeMutationOutcome(RendererDomAttributeMutationOutcome),
    DomEditOutcome(RendererDomEditOutcome),
    DomFocusOutcome(RendererDomFocusOutcome),
    AutofillTriggerOutcome(RendererAutofillTriggerOutcome),
    DocumentStorageKey(String),
    ResourceTextSearchOutcome(RendererResourceTextSearchOutcome),
    NetworkResourceLoadPreparation(crate::network::RendererNetworkResourceLoadPreparation),
    AppManifestLoadPreparation(crate::RendererAppManifestLoadPreparation),
    ChildFrameTreeSnapshots(Vec<ChildFrameTreeSnapshot>),
    DocumentStartScriptResult(Option<(i64, bool)>),
    #[cfg(test)]
    DocumentLifecycleEvents(Vec<RendererDocumentLifecycleEvent>),
    PendingSubresourceContinueOutcome(crate::PendingSubresourceContinueOutcome),
    #[cfg(feature = "devtools-protocol")]
    PageDiagnosticsSnapshot(RendererPageDiagnosticsSnapshot),
    InputDispatchOutcome(RendererInputDispatchOutcome),
    SetDocumentContentResult(RendererSetDocumentContentResult),
    ScrollIntoViewResult(RendererScrollIntoViewResult),
    Bool(bool),
    OptionalBool(Option<bool>),
    OptionalString(Option<String>),
    SerializedDocument {
        url: String,
        html: String,
    },
    OptionalU64(Option<u64>),
    Usize(usize),
    CookieFacadeSnapshot(Box<RendererPageCookieFacadeSnapshotReply>),
    LayoutMetrics(RendererLayoutMetrics),
    CaptureScreenshot(RendererCaptureScreenshotReply),
    CaptureScreencastFrame(RendererCaptureScreencastFrameReply),
    Unit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RendererTextSearchMatch {
    pub line_number: usize,
    pub line_content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RendererResourceTextSearchOutcome {
    Matches(Vec<RendererTextSearchMatch>),
    FrameNotFound,
    ResourceNotFound,
    ContentUnavailable,
}

#[derive(Debug, Default)]
struct RendererPageTableState {
    terminal: bool,
    pages: HashMap<PageId, RendererPageSlotHandle>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct RendererPageTable {
    inner: Arc<Mutex<RendererPageTableState>>,
}

impl RendererPageTable {
    pub(super) fn contains_page(&self, page_id: PageId) -> bool {
        self.inner.lock().pages.contains_key(&page_id)
    }

    pub(super) fn insert_new_slot(
        &self,
        page_id: PageId,
        slot: RendererPageSlotHandle,
    ) -> Result<RendererPageSlotHandle> {
        let mut state = self.inner.lock();
        if state.terminal {
            drop(state);
            slot.cancel_page_context(RendererPageContextCancelReason::ContextDropped);
            bail!("renderer browser context owner was dropped before Page attachment");
        }
        let previous = state.pages.insert(page_id, slot.clone());
        assert!(
            previous.is_none(),
            "renderer owner page-slot attach must not replace page {}",
            page_id.as_u64()
        );
        Ok(slot)
    }

    pub(crate) fn refresh(
        &self,
        page_id: PageId,
        vm_creation_id: u64,
        view_generation: u64,
        requested_url: Url,
        final_url: Url,
        document_title: String,
        status: u16,
    ) -> Result<()> {
        let Some(slot) = self.slot(page_id) else {
            bail!(
                "renderer owner has never tracked page {} for refresh",
                page_id.as_u64()
            );
        };
        slot.refresh(RendererPageView {
            page_id,
            vm_creation_id,
            view_generation,
            page_state: Arc::new(RendererPageState {
                snapshot_revision: Default::default(),
                requested_url,
                navigation_initiator_url: None,
                navigation_redirected: false,
                navigation_redirect_count: 0,
                navigation_redirect_chain: Vec::new(),
                final_url,
                document_title,
                document_activity: Default::default(),
                status,
                headers: Vec::new(),
                script_execution: Arc::new(ScriptExecutionReport::default()),
                idle_override: None,
                service_worker_client_id: 0,
                document_isolate_identity: 0,
                #[cfg(feature = "devtools-protocol")]
                dedicated_worker_running_worker_isolate_count: 0,
                #[cfg(feature = "devtools-protocol")]
                performance_metric_snapshot: RendererPerformanceMetricSnapshot::default(),
            }),
        })
    }

    pub(crate) fn remove(&self, page_id: PageId) {
        let Some(slot) = self.slot(page_id) else {
            return;
        };
        slot.remove();
    }

    /// Permanently closes Page admission before cancelling the current slot
    /// snapshot. The terminal bit and slot map share one mutex, so an attach
    /// either commits before this boundary and is present in the snapshot, or
    /// observes terminal and rejects itself.
    pub(crate) fn terminate_and_cancel_all_contexts(
        &self,
        reason: RendererPageContextCancelReason,
    ) {
        let slots = {
            let mut state = self.inner.lock();
            state.terminal = true;
            state.pages.values().cloned().collect::<Vec<_>>()
        };
        for slot in slots {
            slot.cancel_page_context(reason);
        }
    }

    pub(super) fn is_terminal(&self) -> bool {
        self.inner.lock().terminal
    }

    fn slot(&self, page_id: PageId) -> Option<RendererPageSlotHandle> {
        let state = self.inner.lock();
        state.pages.get(&page_id).cloned()
    }

    pub(super) fn owns_slot(&self, slot: &RendererPageSlotHandle) -> bool {
        let page_id = slot.page_id();
        self.slot(page_id)
            .map(|tracked| tracked.same_slot(slot))
            .unwrap_or(false)
    }

    fn entry(&self, page_id: PageId) -> Option<RendererPageEntry> {
        self.slot(page_id).map(|slot| slot.entry())
    }

    pub(crate) fn record(&self, page_id: PageId) -> Option<RendererPageRecord> {
        self.entry(page_id).and_then(|entry| entry.active_record())
    }

    pub(super) fn active_vm_creation_id(&self, page_id: PageId) -> Option<u64> {
        self.entry(page_id)
            .filter(RendererPageEntry::is_active)
            .map(|entry| entry.vm_creation_id())
    }

    pub(crate) fn len(&self) -> usize {
        let state = self.inner.lock();
        state
            .pages
            .values()
            .filter(|slot| slot.entry().is_active())
            .count()
    }

    pub(crate) fn command_epoch(&self, page_id: PageId) -> Option<u64> {
        self.entry(page_id)
            .filter(|entry| entry.is_active())
            .map(|entry| entry.command_epoch())
    }

    pub(crate) fn in_flight_command_epoch(&self, page_id: PageId) -> Option<u64> {
        self.entry(page_id)
            .filter(|entry| entry.is_active())
            .and_then(|entry| entry.in_flight_command_epoch)
    }
}

impl RendererPageReply {
    pub(crate) fn input_dispatch_outcome(&self) -> Option<&RendererInputDispatchOutcome> {
        match self {
            Self::InputDispatchOutcome(outcome) | Self::ElementClickDispatch(Ok(outcome)) => {
                Some(outcome)
            }
            Self::NativeCommandReady(ready) => ready.input_dispatch_outcome(),
            _ => None,
        }
    }

    pub(crate) fn input_dispatch_outcome_mut(
        &mut self,
    ) -> Option<&mut RendererInputDispatchOutcome> {
        match self {
            Self::InputDispatchOutcome(outcome) | Self::ElementClickDispatch(Ok(outcome)) => {
                Some(outcome)
            }
            Self::NativeCommandReady(ready) => ready.input_dispatch_outcome_mut(),
            _ => None,
        }
    }
}
