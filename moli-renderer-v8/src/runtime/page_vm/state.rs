#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScannedStylesheetAdmission {
    Admitted,
    DeferredToParser(ScannedStylesheetDeferral),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScannedStylesheetDeferral {
    FetchInterception,
    MediaMismatch,
    ContentSecurityPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScannedImageAdmission {
    Admitted,
    DeferredToParser(ScannedImageDeferral),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScannedImageDeferral {
    Disabled,
    FetchInterception,
    ContentSecurityPolicy,
    ServiceWorker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScannedScriptAdmission {
    Admitted,
    DeferredToParser(ScannedScriptDeferral),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScannedScriptDeferral {
    ScriptExecutionDisabled,
    FetchInterception,
    ContentSecurityPolicy,
}

pub(crate) struct PageVm {
    pub(super) page_id: PageId,
    pub(super) creation_id: u64,
    state_capture_sequence: u64,
    pub(super) document_lifecycle: RendererDocumentLifecycleJournalHandle,
    #[cfg(feature = "devtools-protocol")]
    pub(super) runtime_command_settlement: super::RendererRuntimeCommandOutputSettlement,
    #[cfg(feature = "devtools-protocol")]
    pub(super) pending_runtime_command_output: Option<PageVmRuntimeCommandOutputScope>,
    #[cfg(feature = "devtools-protocol")]
    pub(super) next_runtime_command_output_scope_id: u64,
    pub(super) vm: Option<ScriptVm>,
    pub(super) report: ScriptExecutionReport,
    report_snapshot_cache: Option<(
        ScriptExecutionReportSnapshotSignature,
        Arc<ScriptExecutionReport>,
    )>,
    dom_agent_state: RendererDomAgentState,
    #[cfg(feature = "devtools-protocol")]
    pending_dom_mutation_event_batches: Vec<RendererDomMutationEventBatch>,
    last_published_document_title: String,
    #[cfg(feature = "devtools-protocol")]
    css_agent_sessions: HashMap<Option<String>, RendererCssAgentSessionState>,
    // Page-owned task queue lives on the page VM itself so parse-time turns and later lifecycle
    // turns share one owner-lane carrier. The runtime still uses it in narrow slices today, but
    // it is now a page resource rather than two unrelated local queues created in different
    // phases.
    pub(super) page_task_queue: PageTaskQueue,
    clock_synchronization: Option<page_clock::PendingClockSynchronization>,
    page_action_window: page_action_window::RendererPageActionWindow,
    next_module_script_evaluation_reaction_id: u64,
    target_stage: PageVmInitStage,
    /// Page-level transport/policy view used by navigation and owner-loop
    /// orchestration.
    ///
    /// This is deliberately not a `DocumentResourceLoader`. The authoritative
    /// committed-Document loader lives only in `ScriptVm`'s exact-owner
    /// registry and may change across `document.open()` or navigation.
    pub(super) request_client: ResourceRequestClient,
    /// Identity exposed by the current Document's Navigator. This is distinct
    /// from the request transport identity when multiple DevTools sessions
    /// contribute Emulation overrides.
    pub(super) navigator_identity: moli_browser_profile::BrowserIdentityProfile,
    pub(super) runtime_isolated_worlds: Vec<crate::protocol_types::RuntimeIsolatedWorldDefinition>,
    pub(super) permission_overrides: Vec<crate::protocol_types::PermissionOverrideRegistration>,
    pub(super) document_start_scripts: Vec<std::sync::Arc<DocumentStartScript>>,
    #[cfg(feature = "devtools-protocol")]
    pub(super) runtime_bindings: Vec<crate::protocol_types::RuntimeBindingRegistration>,
    #[cfg(feature = "devtools-protocol")]
    pub(super) runtime_inspector_protocol_configurations:
        BTreeMap<DevToolsSessionKey, RendererInspectorProtocolConfiguration>,
    pub(super) extra_http_headers: moli_fetch::RequestHeaders,
    pub(super) document_settings: moli_page_types::DocumentSettings,
    pub(super) network_offline: bool,
    pub(super) blocked_url_patterns: Vec<String>,
    pub(super) indexed_db_manager: Option<crate::context_bootstrap::WeakIndexedDbManager>,
    pub(super) storage_bucket_store: Option<crate::context_bootstrap::SharedStorageBucketStore>,
    pub(super) fetch_subresource_interception_enabled: bool,
    pub(super) fetch_subresource_interception_resource_type: Option<crate::SubresourceResourceType>,
    pub(super) layout_configuration: moli_page_types::LayoutConfiguration,
    pub(super) wpt_extensions_enabled: bool,
    pub(crate) runtime_hooks: PageVmRuntimeHooks,
    pub(super) navigation_response: Option<PageVmNavigationResponse>,
    /// Exact cross-document navigation whose response installed this PageVm.
    /// The owner-local publication boundary consumes this identity exactly
    /// once before phase one may resume.
    replacement_document_commit_handoff:
        Option<crate::page_task_queue::RendererTopLevelNavigationHandoff>,
    pub(super) local_executor: JsLocalExecutor,
}

#[cfg(test)]
enum PostParseLifecycleLoopAdvance {
    Continue(Box<Option<PostParsePageOwnedTask>>),
    Complete(PostParseLifecycleCompletionAction),
}

pub(in crate::runtime) fn renderer_document_lifecycle_milestone_for_stage(
    stage: PageVmInitStage,
) -> RendererDocumentLifecycleMilestone {
    match stage {
        PageVmInitStage::DomContentLoaded => RendererDocumentLifecycleMilestone::DomContentLoaded,
        PageVmInitStage::Load => RendererDocumentLifecycleMilestone::Load,
    }
}

pub(super) enum ParseTimeLiveExecution {
    ParserOwnedClassicScript {
        execution_context: ParserOwnedClassicScriptExecutionContext,
        script: Box<PreparedScript>,
    },
    ConnectedStyleLoad {
        ready: crate::document_runtime::ReadyConnectedStyleLoad,
    },
    PageOwnedDocumentScript {
        lane: crate::document_script_scheduler::DocumentScriptExecutionLane,
        script: Box<PreparedScript>,
        load_delay_binding: Option<crate::frame_owner_model::MainDocumentScriptLoadDelayLease>,
    },
    PageOwnedWork {
        work: Box<PostParsePageOwnedWork>,
    },
}

pub(super) struct ParseTimeLiveExecutionOutcome {
    navigation_triggered: bool,
    parser_owned_classic_script_completion: Option<ParserOwnedClassicScriptCompletion>,
    main_parser_completion: Option<parser_continuation::MainParserContinuationCompletion>,
}

impl ParseTimeLiveExecutionOutcome {
    fn new(
        navigation_triggered: bool,
        parser_owned_classic_script_completion: Option<ParserOwnedClassicScriptCompletion>,
        main_parser_completion: Option<parser_continuation::MainParserContinuationCompletion>,
    ) -> Self {
        Self {
            navigation_triggered,
            parser_owned_classic_script_completion,
            main_parser_completion,
        }
    }

    pub(super) fn navigation_triggered(&self) -> bool {
        self.navigation_triggered
    }

    pub(super) fn into_parser_owned_classic_script_completion(
        self,
    ) -> Option<ParserOwnedClassicScriptCompletion> {
        self.parser_owned_classic_script_completion
    }

    pub(super) fn into_main_parser_completion(
        self,
    ) -> Option<parser_continuation::MainParserContinuationCompletion> {
        self.main_parser_completion
    }
}

impl fmt::Debug for PageVm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PageVm").finish_non_exhaustive()
    }
}

impl Drop for PageVm {
    fn drop(&mut self) {
        self.clock_synchronization.take();
        let Some(mut vm) = self.vm.take() else {
            return;
        };

        // Stop accepting foreground work before dropping tasks that V8 had
        // already transferred to this PageVm. The isolate remains alive until
        // its ScriptVm and owner pin finish teardown below.
        vm.unregister_document_isolate_platform_for_context_teardown();
        self.page_task_queue.clear_document_owned_tasks();

        // SharedWorker owner membership is not a V8 disposal detail, so release
        // it as soon as the PageVm leaves the renderer owner. Only legacy
        // standalone test construction can require deferred LIFO teardown;
        // production per-page isolates dispose immediately on their owner lane.
        vm.detach_default_inspector_context_for_context_teardown();
        vm.close_page_context_resources_for_context_teardown();
        if vm.requires_deferred_lifo_drop() {
            defer_page_vm_drop(self.creation_id, vm);
        } else {
            drop(vm);
        }
    }
}

#[derive(Default)]
pub(super) struct PageVmDropTracker {
    next_id: u64,
    creation_order: Vec<u64>,
    pending: HashMap<u64, ScriptVm>,
}
