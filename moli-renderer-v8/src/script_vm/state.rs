#[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
type ScriptGlobalsBaseline = Vec<String>;

fn recover_bootstrap_dom_host_from_holder(
    renderer_document_isolate: RendererDocumentIsolateHandle,
    renderer_document_isolate_teardown: RendererDocumentIsolateTeardown,
    context_host: Rc<RefCell<JsContextHost>>,
    document_runtime: Box<DocumentRuntime>,
) -> DomHost {
    drop(context_host);
    renderer_document_isolate_teardown
        .unregister_platform_on_context_teardown(&renderer_document_isolate);
    drop(renderer_document_isolate);
    document_runtime.into_dom_host()
}

fn register_main_window_execution_context_for_bootstrap(
    renderer_document_isolate: &RendererDocumentIsolateHandle,
    context_host: &Rc<RefCell<JsContextHost>>,
    context: &v8::Global<v8::Context>,
) -> Result<()> {
    renderer_document_isolate
        .with_entered_renderer_document_isolate(|isolate| {
            let scope = pin!(v8::HandleScope::new(isolate));
            let scope = &mut scope.init();
            let context = v8::Local::new(scope, context);
            let scope = &mut v8::ContextScope::new(scope, context);
            let host = &mut *context_host.borrow_mut();
            let binding = host
                .current_window_execution_context_binding(
                    scope,
                    crate::native_bridge::OwnerDispatchScope::Top,
                )
                .ok_or_else(|| anyhow!("main LocalWindow execution context is unavailable"))?;
            host.register_window_execution_context(binding);
            Ok(())
        })
        .context("failed to register main LocalWindow execution context")
}

pub(super) struct ScriptVmDocumentRuntimeOwner {
    document_runtime: Option<Box<DocumentRuntime>>,
}

impl ScriptVmDocumentRuntimeOwner {
    fn new(document_runtime: Box<DocumentRuntime>) -> Self {
        Self {
            document_runtime: Some(document_runtime),
        }
    }

    fn take_for_retained_document_host(&mut self) -> Option<Box<DocumentRuntime>> {
        self.document_runtime.take()
    }
}

impl Deref for ScriptVmDocumentRuntimeOwner {
    type Target = DocumentRuntime;

    fn deref(&self) -> &Self::Target {
        self.document_runtime
            .as_deref()
            .expect("ScriptVm DocumentRuntime must remain owned until ScriptVm drop")
    }
}

impl DerefMut for ScriptVmDocumentRuntimeOwner {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.document_runtime
            .as_deref_mut()
            .expect("ScriptVm DocumentRuntime must remain owned until ScriptVm drop")
    }
}

pub(super) struct ScriptVm {
    resource_owner_id: crate::resource_owner::ResourceOwnerId,
    /// Page/target-facing inspector state. This must drop before the renderer
    /// document isolate handle because the V8 inspector session touches the
    /// isolate-level backend while being destroyed.
    page_inspector: DocumentInspectorBinding,
    renderer_document_isolate_teardown: RendererDocumentIsolateTeardown,
    renderer_page_script_environment: Option<RendererPageScriptEnvironment>,
    page_default_context: v8::Global<v8::Context>,
    page_default_bridge_ref: Option<JsContextHostBridgeRef>,
    page_isolated_world_contexts: PageIsolatedWorldRegistry,
    child_frame_realm_store: child_frame_realm::ChildFrameRealmStore,
    prebootstrapped_child_default_contexts: SharedPrebootstrappedChildDefaultContexts,
    child_document_modulator_store: ChildDocumentModulatorStore,
    page_default_runtime_observable_context_token: RuntimeObservableContextToken,
    root_frame_id: Option<String>,
    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    baseline_globals: ScriptGlobalsBaseline,
    // `JsContextHost` stores a non-owning pointer into `document_runtime`, so it
    // must be dropped before the runtime field during normal Rust field teardown.
    _context_host: Rc<RefCell<JsContextHost>>,
    pub(super) document_runtime: ScriptVmDocumentRuntimeOwner,
    post_domcontentloaded_page_task_tx: PageTaskSender,
    page_runtime_wake_tx: PageRuntimeWakeSender,
    queued_main_document_runtime_continuation_owner:
        Option<crate::frame_owner_model::FrameDocumentTaskOwner>,
    queued_main_document_module_continuation_owner:
        Option<crate::frame_owner_model::FrameDocumentTaskOwner>,
    queued_main_document_parser_module_continuation_owner:
        Option<crate::frame_owner_model::FrameDocumentTaskOwner>,
    #[cfg(debug_assertions)]
    script_execution_memory: ScriptExecutionMemoryCounters,
    runtime_observable_source_queue: RendererRuntimeObservableSourceQueue,
    page_context_cancel_tx: RendererPageContextCancelSender,
    pressed_mouse_buttons: i32,
    pending_mouse_press: Option<PendingMousePress>,
    element_pointer_press: Option<crate::runtime::RendererPreparedPointerClick>,
    mouse_root_position: Option<(f64,f64)>,
    hovered_mouse_handle: Option<DomHandle>,
    /// Root-frame to local-frame transform for `hovered_mouse_handle`. Blink
    /// keeps this conversion on LocalFrameView; retaining the last affine map
    /// lets exit events use the old frame after a new hit enters another one.
    hovered_mouse_root_to_frame: moli_layout::LayoutTransform2D,
    active_touch_pointer_handle: Option<DomHandle>,
    active_touch_pointer_handles: BTreeMap<i32, DomHandle>,
    active_touch_event_handle: Option<DomHandle>,
    active_touch_point: Option<crate::runtime::RendererTouchPoint>,
    active_touch_points: BTreeMap<i32, ActiveTouchPoint>,
    suppress_next_keypress_after_canceled_raw_keydown: bool,
    suppress_compat_mouse_events: bool,
    active_scrollbar_drag: Option<ActiveScrollbarDrag>,
    active_drag_session: Option<ActiveDragSession>,
    promise_reject_dispatch: PromiseRejectDispatchSlot,
    next_internal_runtime_evaluate_call_id: i32,
    #[cfg(feature = "devtools-protocol")]
    next_internal_frontend_inspector_call_id: i32,
    #[cfg(feature = "devtools-protocol")]
    pending_inspector_runtime_evaluates:
        HashMap<i32, tokio::sync::oneshot::Receiver<RendererRuntimeInspectorAsyncCompletion>>,
    pending_internal_runtime_evaluates:
        HashMap<i32, (Option<i64>, crate::execution::PendingExecution)>,
    indexed_db_manager: Option<crate::context_bootstrap::WeakIndexedDbManager>,
    storage_bucket_store: crate::context_bootstrap::SharedStorageBucketStore,
    app_manifest_cache: Option<app_manifest::ScriptVmAppManifestCache>,
    #[cfg(test)]
    test_next_timeout_failure: Option<String>,
    #[cfg(test)]
    _page_task_residence_for_executor_test:
        Option<crate::page_task_queue::RendererPageTaskTestResidence>,
    // Native and V8 per-document state must drop before the final isolate
    // handle; retained realms then release their host through its GC queue.
    renderer_document_isolate: RendererDocumentIsolateHandle,
}

impl moli_layout::GeometryProvider for ScriptVm {
    type NodeId = DomHandle;

    fn answer(
        &mut self,
        queries: &moli_layout::LayoutQueryBatch<Self::NodeId>,
    ) -> Result<moli_layout::LayoutAnswers<Self::NodeId>, moli_layout::LayoutError> {
        self._context_host.borrow_mut().answer(queries)
    }
}

pub(super) struct ScriptVmCommandTurnOutputScope {
    context_host: Rc<RefCell<JsContextHost>>,
    recorder: crate::runtime::RendererCommandTurnOutputRecorder,
    #[cfg(feature = "devtools-protocol")]
    _inspector_scope: ScriptVmInspectorCommandTurnOutputScope,
}

pub(super) struct ScriptVmOrdinaryPageTurnNavigationHandoffScope {
    context_host: Rc<RefCell<JsContextHost>>,
}

impl Drop for ScriptVmOrdinaryPageTurnNavigationHandoffScope {
    fn drop(&mut self) {
        self.context_host
            .borrow_mut()
            .end_ordinary_page_turn_navigation_handoff();
    }
}

impl Drop for ScriptVmCommandTurnOutputScope {
    fn drop(&mut self) {
        self.context_host
            .borrow_mut()
            .end_command_turn_output(&self.recorder);
    }
}

struct LiveChildDefaultContextEntry {
    handle: DomHandle,
    frame_id: String,
    owner_realm_id: Option<FrameRealmId>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ActiveTouchPoint {
    pub x: f64,
    pub y: f64,
    pub target: DomHandle,
}

pub(super) struct ActiveDragSession {
    pub data_transfer: v8::Global<v8::Object>,
    pub drop_allowed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ActiveScrollbarDrag {
    pub source: DomHandle,
    pub scrollbar: moli_layout::LayoutScrollbarGeometry,
    pub pointer_origin: f32,
    pub viewport_to_local: moli_layout::LayoutTransform2D,
}

struct PageRuntimeObservableContext {
    execution_context_id: Option<i64>,
    context_token: RuntimeObservableContextToken,
    context: *const v8::Global<v8::Context>,
}

pub(super) struct ScriptVmRendererDocumentIsolateOps<'a> {
    vm: &'a mut ScriptVm,
}
