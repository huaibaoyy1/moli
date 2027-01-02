
pub(super) type DomHandle = NativeNodeId;
pub(crate) type ParserStreamHandle = crate::live_document_parser::DocumentParserStreamHandle;
type ParserStreamWeakHandle = Weak<RefCell<crate::parser::DocumentStream>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HtmlFragmentCustomElementUpgradeTiming {
    InReturnedFragment,
    AfterInsertion,
}

#[derive(Debug)]
pub(crate) enum DocumentProcessingAction {
    PostParsePageOwnedWork(Box<PostParsePageOwnedWork>),
    DispatchConnectedStyleLoad(ReadyConnectedStyleLoad),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocumentProcessingWakeSource {
    InjectedPageTask,
    TaskSourceLoadCompletion,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParseTimeWakeSource {
    InjectedPageTask,
    TaskSourceLoadCompletion,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParseTimeWakeObservation {
    ReadyNow,
    Arrived(ParseTimeWakeSource),
    TimedOutNoReady,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocumentProcessingWakeObservation {
    ReadyNow,
    Arrived(DocumentProcessingWakeSource),
    NoWake,
}

#[derive(Clone, Copy)]
pub(crate) struct PostParseOwnerReadiness {
    pub(crate) should_poll_document_processing: bool,
    pub(crate) blocks_page_task_pop: bool,
    pub(crate) has_pending_progress_source: bool,
}

#[derive(Debug)]
pub(crate) enum PostParseOwnerDriverStep {
    Ready(Box<DocumentProcessingAction>),
    NeedsContinuation,
    AwaitProgress,
    Idle,
}

#[derive(Debug)]
struct ParserConnectedScriptContext {
    bridge: ParserConnectedScriptBridge,
    _input_context: ParserInputContext,
}

#[derive(Debug)]
struct CurrentScriptContext {
    handle: Option<DomHandle>,
    parser_connected: Option<ParserConnectedScriptContext>,
}

#[derive(Debug, Clone)]
pub(crate) struct CurrentScriptContextSpec {
    pub(crate) handle: Option<DomHandle>,
    pub(crate) parser_write_insertion_point_active: bool,
    pub(crate) parser_bridge: Option<ParserConnectedScriptBridge>,
}

#[derive(Clone)]
pub(crate) struct ParserInsertionController {
    input_session: ParserInputSession,
    parser_stream: ParserStreamWeakHandle,
}

impl std::fmt::Debug for ParserInsertionController {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParserInsertionController")
            .field("input_session", &self.input_session)
            .finish()
    }
}

impl ParserInsertionController {
    pub(crate) fn for_stream(stream: &ParserStreamHandle) -> Self {
        let input_session = stream.borrow().script_input_session();
        Self {
            input_session,
            parser_stream: std::rc::Rc::downgrade(stream),
        }
    }

    pub(crate) fn input_session(&self) -> ParserInputSession {
        self.input_session.clone()
    }

    pub(crate) fn with_parser_stream<R>(
        &self,
        operation: impl FnOnce(&crate::parser::DocumentStream) -> R,
    ) -> R {
        let stream = self
            .parser_stream
            .upgrade()
            .expect("synchronous parser insertion permission outlived its parser session");
        let stream = stream.borrow();
        operation(&stream)
    }
}

/// The explicit bridge between parser-connected script execution and the
/// phase-owned parser session.
///
/// The insertion controller is deliberately limited to synchronous input
/// insertion. Pump/suspend/script-nesting transitions are reported through
/// the separate session control handle so retaining insertion permission can
/// never itself authorize parser finalization.
#[derive(Clone)]
pub(crate) struct ParserConnectedScriptBridge {
    insertion_controller: ParserInsertionController,
    parser_control: DocumentParserSessionControlHandle,
}

impl std::fmt::Debug for ParserConnectedScriptBridge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParserConnectedScriptBridge")
            .field("insertion_controller", &self.insertion_controller)
            .field("session_id", &self.parser_control.session_id())
            .field("run_state", &self.parser_control.run_state())
            .field(
                "pump_session_nesting_level",
                &self.parser_control.pump_session_nesting_level(),
            )
            .field(
                "parser_script_nesting_level",
                &self.parser_control.parser_script_nesting_level(),
            )
            .field(
                "finish_request_state",
                &self.parser_control.finish_request_state(),
            )
            .finish()
    }
}

impl ParserConnectedScriptBridge {
    #[cfg(test)]
    pub(crate) fn for_stream(stream: &ParserStreamHandle) -> Self {
        Self {
            insertion_controller: ParserInsertionController::for_stream(stream),
            parser_control: DocumentParserSessionControlHandle::new(),
        }
    }

    pub(crate) fn for_session(parser: &DocumentParserSession) -> Option<Self> {
        let stream = parser.html_stream_handle()?;
        Some(Self {
            insertion_controller: ParserInsertionController::for_stream(&stream),
            parser_control: parser.control_handle(),
        })
    }

    pub(crate) fn insertion_controller(&self) -> &ParserInsertionController {
        &self.insertion_controller
    }

    pub(crate) fn enter_parser_script_nesting(
        &self,
    ) -> crate::live_document_parser::DocumentParserScriptNestingGuard {
        self.parser_control.enter_parser_script_nesting()
    }

    pub(crate) fn run_state(&self) -> DocumentParserRunState {
        self.parser_control.run_state()
    }

    pub(crate) fn suspend(&self, cause: ParserSuspensionCause) -> ParserResumePermit {
        self.parser_control
            .suspend(cause, ParserResumeOwner::DocumentWrite)
    }

    pub(crate) fn resume(&self, permit: ParserResumePermit) -> bool {
        self.parser_control
            .resume(permit, ParserResumeOwner::DocumentWrite)
    }

    pub(crate) fn begin_pump(&self) -> crate::live_document_parser::DocumentParserPumpGuard {
        self.parser_control.begin_pump()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct StylesheetLinkPromotionTrace {
    promotion_count: u64,
    inspected_link_states: u64,
    promoted_clients: u64,
    max_indexed_link_clients: usize,
    total_elapsed_us: u128,
}

struct StylesheetLifecycleState {
    pending_connected_loads: VecDeque<Arc<QueuedConnectedStyleLoad>>,
    /// Synthetic ready events used only by low-level ordering tests.
    ///
    /// Async stylesheet work never enters this queue; it always publishes a
    /// typed DOM-manipulation task through `task_producer`.
    #[cfg(test)]
    injected_ready_connected_loads: VecDeque<ReadyConnectedStyleLoad>,
    /// Owners already processed through a connected mutation before the
    /// one-time post-parse discovery scan.
    ///
    /// Their event tasks may finish before that scan now that DOM work has a
    /// stable Page source, so transient event residence cannot be used as the
    /// discovery deduplication fact.
    pre_initial_scan_processed_owners: HashSet<DomHandle>,
    ready_connected_load_network_results: VecDeque<ConnectedLoadNetworkResult>,
    /// Client completions accepted while applying the selected physical
    /// stylesheet Networking task.
    ready_stylesheet_link_client_terminals: VecDeque<StylesheetLinkClientTerminal>,
    linked_stylesheet_import_graphs: LinkedStylesheetImportGraphs,
    // One canonical entry owns each stylesheet-related owner's operation,
    // completion/event disposition, and link state.
    owner_states: StylesheetOwnerRuntimeStates,
    link_client_index: StylesheetLinkClientIndex,
    link_promotion_trace: StylesheetLinkPromotionTrace,
    fetches: StylesheetBlockingState,
    task_sender: crate::page_task_queue::RendererPageStylesheetTaskSender,
    task_producer: Option<crate::page_task_queue::RendererPageStylesheetTaskProducer>,
    service_worker_connected_link_context: Option<ServiceWorkerConnectedLinkContext>,
    #[cfg(test)]
    task_test_residence: Option<crate::page_task_queue::RendererPageStylesheetTaskTestResidence>,
}

impl StylesheetLifecycleState {
    fn new(task_sender: crate::page_task_queue::RendererPageStylesheetTaskSender) -> Self {
        Self {
            pending_connected_loads: VecDeque::new(),
            #[cfg(test)]
            injected_ready_connected_loads: VecDeque::new(),
            pre_initial_scan_processed_owners: HashSet::new(),
            ready_connected_load_network_results: VecDeque::new(),
            ready_stylesheet_link_client_terminals: VecDeque::new(),
            linked_stylesheet_import_graphs: LinkedStylesheetImportGraphs::default(),
            owner_states: StylesheetOwnerRuntimeStates::default(),
            link_client_index: StylesheetLinkClientIndex::default(),
            link_promotion_trace: StylesheetLinkPromotionTrace::default(),
            fetches: StylesheetBlockingState::default(),
            task_sender,
            task_producer: None,
            service_worker_connected_link_context: None,
            #[cfg(test)]
            task_test_residence: None,
        }
    }

    fn set_service_worker_connected_link_context(
        &mut self,
        browser_context_runtime: RendererBrowserContextRuntime,
        client_id: ServiceWorkerClientId,
    ) {
        self.service_worker_connected_link_context = Some(ServiceWorkerConnectedLinkContext {
            browser_context_runtime,
            client_id,
        });
    }
}

#[derive(Clone)]
struct ServiceWorkerConnectedLinkContext {
    browser_context_runtime: RendererBrowserContextRuntime,
    client_id: ServiceWorkerClientId,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ConnectedStyleImportRoot {
    pub(crate) owner: DomHandle,
    pub(crate) stylesheet_id: crate::live_stylesheet::StylesheetId,
    pub(crate) contents_revision: u64,
    pub(crate) import_generation: u64,
    pub(crate) root_resource_url: Option<Url>,
}

impl ConnectedStyleImportRoot {
    pub(crate) fn new(
        owner: DomHandle,
        stylesheet: &crate::live_stylesheet::LiveStylesheetRef,
        root_is_external_resource: bool,
    ) -> Self {
        Self {
            owner,
            stylesheet_id: stylesheet.id(),
            contents_revision: stylesheet.contents_revision(),
            import_generation: stylesheet.import_generation(),
            root_resource_url: root_is_external_resource.then(|| stylesheet.base_url().clone()),
        }
    }

    pub(crate) fn matches_stylesheet(
        &self,
        stylesheet: &crate::live_stylesheet::LiveStylesheetRef,
    ) -> bool {
        stylesheet.id() == self.stylesheet_id
            && stylesheet.contents_revision() == self.contents_revision
            && stylesheet.import_generation() == self.import_generation
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ConnectedLoadNetworkResult {
    pub(crate) stylesheet_fetch: Option<crate::stylesheet_blocking::StylesheetFetch>,
    pub(crate) blocking_operation: Option<crate::stylesheet_blocking::StylesheetBlockingOperation>,
    pub(crate) source_operation: Option<Arc<ConnectedLoadOperation>>,
    pub(crate) import_roots: Vec<ConnectedStyleImportRoot>,
    pub(crate) document_url: Url,
    pub(crate) request_url: Url,
    pub(crate) source_owners: Vec<DomHandle>,
    pub(crate) resource_type: SubresourceResourceType,
    pub(crate) start_unix_millis: Option<f64>,
    pub(crate) origin_clean: bool,
    pub(crate) result: std::result::Result<crate::protocol_types::NavigationResponse, String>,
}

#[derive(Debug)]
struct DocumentWriteExternalScriptStart {
    node: DomHandle,
    host_script_handle: String,
    script: PreparedScript,
}

#[derive(Debug)]
struct SuspendedDocumentWriteInsertion {
    document_handle: DomHandle,
    document_incarnation: DocumentRuntimeIncarnationIdentity,
    parser_bridge: ParserConnectedScriptBridge,
    resume_permit: ParserResumePermit,
    resume_permit_consumed: bool,
}

#[derive(Debug)]
enum SuspendedDocumentWriteContinuation {
    ResumeAfterCompleted {
        start: DocumentWriteExternalScriptStart,
        insertion: SuspendedDocumentWriteInsertion,
    },
    StartExternal {
        start: DocumentWriteExternalScriptStart,
        insertion: SuspendedDocumentWriteInsertion,
        blocking_signatures_before: HashSet<DocumentBlockingStylesheetSignature>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DocumentWriteExternalScriptLoadApplication {
    Applied,
    SupersededDuringApplication,
    RejectedStaleTarget,
}

#[derive(Debug)]
struct DocumentWriteScriptPreload {
    request: crate::runtime::BufferedScriptPreloadRequest,
    target: crate::types::DocumentWriteExternalScriptFetchTarget,
    ready_completion: Option<crate::types::DocumentWriteExternalScriptLoadCompletion>,
}

#[derive(Debug)]
enum DocumentWriteScriptRunOutcome {
    Complete,
    Suspend(Box<DocumentWriteExternalScriptStart>),
}

impl std::fmt::Debug for StylesheetLifecycleState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut debug = f.debug_struct("StylesheetLifecycleState");
        debug.field(
            "pending_connected_loads_len",
            &self.pending_connected_loads.len(),
        );
        #[cfg(test)]
        debug.field(
            "injected_ready_connected_loads_len",
            &self.injected_ready_connected_loads.len(),
        );
        debug
            .field("owner_states_len", &self.owner_states.len())
            .field(
                "indexed_stylesheet_link_clients",
                &self.link_client_index.len(),
            )
            .field("link_promotion_trace", &self.link_promotion_trace)
            .finish_non_exhaustive()
    }
}

#[derive(Clone)]
enum DocumentRuntimeIncarnationIdentity {
    MainFrame(FrameDocumentTaskOwner),
    Standalone(Arc<()>),
}

impl DocumentRuntimeIncarnationIdentity {
    fn standalone() -> Self {
        Self::Standalone(Arc::new(()))
    }
}

impl std::fmt::Debug for DocumentRuntimeIncarnationIdentity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MainFrame(owner) => formatter.debug_tuple("MainFrame").field(owner).finish(),
            Self::Standalone(token) => formatter
                .debug_tuple("Standalone")
                .field(&Arc::as_ptr(token))
                .finish(),
        }
    }
}

impl PartialEq for DocumentRuntimeIncarnationIdentity {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::MainFrame(left), Self::MainFrame(right)) => left == right,
            (Self::Standalone(left), Self::Standalone(right)) => Arc::ptr_eq(left, right),
            (Self::MainFrame(_), Self::Standalone(_))
            | (Self::Standalone(_), Self::MainFrame(_)) => false,
        }
    }
}

impl Eq for DocumentRuntimeIncarnationIdentity {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParserStepOwnerGuard {
    document_incarnation: DocumentRuntimeIncarnationIdentity,
    depth: usize,
}

#[derive(Debug, Default)]
struct ParserReentryState {
    active_step_owner_guard: Option<ParserStepOwnerGuard>,
    custom_element_reaction_queue_active: bool,
    // Counts nested synchronous parser-blocking script execution scopes,
    // including load/error completion dispatched before parser resume. This
    // does not describe parser-inserted ownership, deferred-script execution,
    // parser pause depth, or document.write insertion-point availability.
    script_nesting_level: usize,
    pause_depth: usize,
    insertion_session_depth: usize,
    dynamic_markup_insertion_counters: HashMap<DomHandle, usize>,
}

pub(crate) struct ParserScriptNestingGuard {
    runtime: *mut DocumentRuntime,
    _parser_session: Option<crate::live_document_parser::DocumentParserScriptNestingGuard>,
}

pub(crate) struct ParserPauseGuard {
    runtime: *mut DocumentRuntime,
}

pub(crate) struct ParserInsertionSessionGuard {
    runtime: *mut DocumentRuntime,
}

impl Drop for ParserScriptNestingGuard {
    fn drop(&mut self) {
        // SAFETY: The guard is created from `DocumentRuntime::enter_parser_script_nesting`
        // and is only used on the renderer owner thread while the owning
        // `DocumentRuntime` remains alive. The raw pointer avoids holding a
        // broad mutable borrow across V8 script execution, which can re-enter
        // the runtime through DOM callbacks.
        unsafe { &mut *self.runtime }.exit_parser_script_nesting();
    }
}

impl Drop for ParserPauseGuard {
    fn drop(&mut self) {
        // SAFETY: The guard is created from `DocumentRuntime::enter_parser_pause`
        // and is scoped to the renderer owner thread. The raw pointer avoids
        // holding a broad mutable borrow while V8 executes user constructor code.
        unsafe { &mut *self.runtime }.exit_parser_pause();
    }
}

impl Drop for ParserInsertionSessionGuard {
    fn drop(&mut self) {
        // SAFETY: The guard is created from `DocumentRuntime::enter_parser_insertion_session`
        // and stays on the renderer owner thread. The raw pointer avoids
        // holding a broad mutable borrow across parser pumping and script handoff.
        unsafe { &mut *self.runtime }.exit_parser_insertion_session();
    }
}

struct StructuralMutationGuard {
    runtime: *mut DocumentRuntime,
}

impl Drop for StructuralMutationGuard {
    fn drop(&mut self) {
        // SAFETY: The guard is created from `DocumentRuntime::enter_structural_mutation`
        // and is scoped to the renderer owner thread. The raw pointer avoids
        // holding a broad mutable borrow while the runtime mutates its native
        // DOM storage.
        unsafe { &mut *self.runtime }.exit_structural_mutation();
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DocumentPolicyContainer {
    pub(crate) document_referrer: String,
    pub(crate) referrer_policy: Option<String>,
    pub(crate) cross_origin_embedder_policy:
        crate::cross_origin_isolation::CrossOriginEmbedderPolicy,
    pub(crate) document_isolation_policy: crate::cross_origin_isolation::DocumentIsolationPolicy,
    pub(crate) cross_origin_isolated: bool,
    /// 响应头 `Origin-Agent-Cluster: ?0`：放弃按源隔离，允许用 `document.domain` 放宽来源。
    pub(crate) origin_agent_cluster_opt_out: bool,
    pub(crate) document_content_security_policies: Vec<String>,
    pub(crate) response_content_security_policies: Vec<String>,
    pub(crate) response_content_security_report_only_policies: Vec<String>,
    pub(crate) content_security_reporting_endpoints:
        crate::content_security_policy::ContentSecurityPolicyReportingEndpoints,
    /// 继承父文档策略的本地协议文档用来匹配 `'self'` 的地址；自己有来源的文档为空。
    pub(crate) csp_self_url: Option<Url>,
    /// 嵌入方用 iframe 的 `csp` 属性要求的策略；自己的子框架也要遵守。
    pub(crate) required_csp: Option<String>,
    pub(crate) credentialless: bool,
    pub(crate) credentialless_storage_nonce: Option<moli_storage_key::OpaqueOriginNonce>,
    pub(crate) sandbox: DocumentSandboxPolicy,
    pub(crate) permissions_policy: crate::permissions_policy::DocumentPermissionsPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DocumentSandboxPolicy {
    pub(crate) forces_opaque_origin: bool,
    pub(crate) allows_scripts: bool,
    pub(crate) allows_modals: bool,
    pub(crate) allows_forms: bool,
    pub(crate) allows_popups: bool,
    pub(crate) allows_top_navigation: bool,
    pub(crate) allows_top_navigation_by_user_activation: bool,
    pub(crate) allows_popups_to_escape: bool,
    pub(crate) sandboxes_document_domain: bool,
}

impl Default for DocumentSandboxPolicy {
    fn default() -> Self {
        Self {
            forces_opaque_origin: false,
            allows_scripts: true,
            allows_modals: true,
            allows_forms: true,
            allows_popups: true,
            allows_top_navigation: true,
            allows_top_navigation_by_user_activation: true,
            allows_popups_to_escape: false,
            sandboxes_document_domain: false,
        }
    }
}

impl DocumentSandboxPolicy {
    pub(crate) fn from_response_content_security_policies(policies: &[String]) -> Self {
        let allows = |token| {
            crate::content_security_policy::content_security_policy_sandbox_allows(policies, token)
        };
        Self {
            forces_opaque_origin:
                crate::content_security_policy::content_security_policy_forces_opaque_origin(
                    policies,
                ),
            allows_scripts:
                crate::content_security_policy::content_security_policy_sandbox_allows_scripts(
                    policies,
                ),
            allows_modals:
                crate::content_security_policy::content_security_policy_sandbox_allows_modals(
                    policies,
                ),
            allows_forms: allows("allow-forms"),
            allows_popups: allows("allow-popups"),
            allows_top_navigation: allows("allow-top-navigation"),
            allows_top_navigation_by_user_activation: allows(
                "allow-top-navigation-by-user-activation",
            ),
            allows_popups_to_escape:
                crate::content_security_policy::content_security_policy_sandbox_allows_popups_to_escape(
                    policies,
                ),
            sandboxes_document_domain:
                crate::content_security_policy::content_security_policy_sandboxes_document_domain(
                    policies,
                ),
        }
    }

    pub(crate) fn with_response_content_security_policy(mut self, response: Self) -> Self {
        if response.sandboxes_document_domain {
            self.forces_opaque_origin |= response.forces_opaque_origin;
            self.allows_scripts &= response.allows_scripts;
            self.allows_modals &= response.allows_modals;
            self.allows_forms &= response.allows_forms;
            self.allows_popups &= response.allows_popups;
            self.allows_top_navigation &= response.allows_top_navigation;
            self.allows_top_navigation_by_user_activation &=
                response.allows_top_navigation_by_user_activation;
            self.allows_popups_to_escape = if self.sandboxes_document_domain {
                self.allows_popups_to_escape && response.allows_popups_to_escape
            } else {
                response.allows_popups_to_escape
            };
        }
        self.sandboxes_document_domain |= response.sandboxes_document_domain;
        self
    }
}

#[derive(Debug)]
pub(super) struct DocumentRuntime {
    dom_host: LiveRuntimeDomHost,
    parser_reentry: ParserReentryState,
    pending_parser_post_step_runtime_work: ParserPostStepRuntimeWork,
    /// Used when temporarily parking live shadow-root bindings across compat replacement paths.
    #[cfg(test)]
    parked_live_shadow_root_bindings: Option<Vec<ShadowRootBindingSnapshot>>,
    selector_engine: QueryEngine,
    selector_debug: SelectorDebugCounters,
    document: HostDocumentState,
    script_execution_control: crate::script_execution_control::RendererScriptExecutionControl,
    author_styles_disabled: bool,
    bypass_content_security_policy: bool,
    policy_container: DocumentPolicyContainer,
    delivered_meta_content_security_policies: RefCell<HashMap<DomHandle, Vec<String>>>,
    processed_meta_content_security_policy_handles: RefCell<HashSet<(DomHandle, DomHandle)>>,
    document_character_set: String,
    resource_loader_binding: Option<DocumentResourceLoaderBinding>,
    script_context_stack: Vec<CurrentScriptContext>,
    root_document_parser: Option<DocumentParserSession>,
    post_parse_schedule_invalidated: bool,
    stylesheet_lifecycle: StylesheetLifecycleState,
    main_parser_continuation: main_parser_continuation::MainParserContinuationState,
    pending_stylesheet_source_css_projection_owners: Vec<DomHandle>,
    pending_connected_style_load_prime_result: ConnectedStyleLoadPrimeResult,
    initial_connected_style_loads_queued: bool,
    late_preload_stylesheet_handles: HashSet<DomHandle>,
    in_document_image_priority_boost_count: usize,
    parser_discovered_modulepreloads: HashSet<ModuleMapKey>,
    modulepreload_invalid_as_link_errors: HashSet<DomHandle>,
    style_source_document_sync_pending: bool,
    #[cfg(feature = "devtools-protocol")]
    pending_devtools_dom_mutations: Vec<devtools_mutations::DevToolsDomMutationFact>,
    #[cfg(test)]
    #[cfg(feature = "devtools-protocol")]
    pending_runtime_binding_calls: Vec<native_bridge::PendingRuntimeBindingCall>,
    #[cfg(feature = "devtools-protocol")]
    pending_inspector_issues: Vec<inspector_issues::PendingInspectorIssue>,
    #[cfg(feature = "devtools-protocol")]
    quirks_mode_issue_reported: bool,
    script_lifecycle: DocumentScriptLifecycle,
    parser_script_start_positions: HashMap<DomHandle, ParserScriptStartPosition>,
    timeouts: HostTimeoutScheduler,
    events: HostEventTargetRegistry,
    mutations: MutationCoordinator,
    meta_refresh_scheduler: meta_refresh::MetaRefreshScheduler,
    custom_element_reaction_depth: usize,
    structural_mutation_depth: usize,
    dom_content_loaded_dispatched: bool,
    document_incarnation: DocumentRuntimeIncarnationIdentity,
    document_input_stream_opened: bool,
    next_document_write_external_script_load_id: u64,
    document_write_script_preload_scanner:
        Option<Box<crate::runtime::IncrementalBufferedScriptPreloadScanner>>,
    /// In-flight classic script loads started by the main-document scanner.
    /// The Document shares this resource residence with parser re-entry while
    /// scanner/tokenizer state remains owned by phase one.
    main_document_script_preloads: crate::runtime::DocumentScriptPreloadStore,
    document_write_script_preloads:
        HashMap<crate::runtime::BufferedScriptPreloadKey, DocumentWriteScriptPreload>,
    pending_parser_blocking_work: Option<PendingParserBlockingWork>,
}

#[derive(Clone, Debug)]
struct DocumentResourceLoaderBinding {
    registry: crate::network::context::DocumentResourceLoaderRegistry,
    owner: crate::native_bridge::WindowDocumentOwner,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ParserScriptStartPosition {
    pub(crate) line: u64,
    pub(crate) column: u64,
}

/// Wraps the runtime-owned live `DomHost`.
///
/// The runtime always owns the `DomHost`; parser steps do not move it out and
/// do not put the runtime into a separate DOM-access mode. Parser callbacks
/// call renderer-owned sinks, and each sink short-borrows this same native DOM
/// object graph through `DocumentRuntime`.
///
/// The wrapper centralizes direct `DomHost` borrowing so the parser path can
/// avoid carrying a `DomHost` pointer or borrow token through helper layers.
#[derive(Debug)]
struct LiveRuntimeDomHost {
    dom_host: DomHost,
}

impl LiveRuntimeDomHost {
    fn from_dom_host(dom_host: DomHost) -> Self {
        Self { dom_host }
    }

    #[track_caller]
    fn borrow(&self) -> &DomHost {
        &self.dom_host
    }

    #[track_caller]
    fn borrow_mut(&mut self) -> &mut DomHost {
        &mut self.dom_host
    }

    fn into_dom_host(self) -> DomHost {
        self.dom_host
    }
}
