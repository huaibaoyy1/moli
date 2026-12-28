use super::*;

pub(super) struct WorkerExecutionState {
    pub(super) worker_isolate: WorkerIsolateState,
    pub(super) clock_participant: Option<moli_time::ClockParticipant>,
    pub(super) page_clock: moli_time::PageClock,
    pub(super) context: v8::Global<v8::Context>,
    pub(super) state: Rc<RefCell<WorkerGlobalState>>,
    pub(super) module_graph_fetch_tx: mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>,
    pub(super) module_graph_fetch_rx: mpsc::UnboundedReceiver<WorkerModuleGraphFetchCompletion>,
    pub(super) module_evaluation_rx: mpsc::UnboundedReceiver<WorkerModuleEvaluationCompletion>,
    pub(super) worker_runtime_wake_rx: mpsc::UnboundedReceiver<()>,
    pub(super) worker_timer_queues: WorkerIsolateTimerQueues,
    pub(super) fetch_completion_rx: mpsc::UnboundedReceiver<WorkerFetchEvent>,
    pub(super) xhr_completion_rx: mpsc::UnboundedReceiver<WorkerXhrCompletion>,
    pub(super) websocket_event_rx: mpsc::Receiver<moli_websocket::Event>,
    pub(super) webcrypto_completion_rx: mpsc::UnboundedReceiver<WorkerWebCryptoCompletion>,
    pub(super) opfs_completion_rx: mpsc::UnboundedReceiver<WorkerOpfsCompletion>,
    pub(super) pending_bootstrap_messages: VecDeque<WorkerMessage>,
    pub(super) pending_module_bootstrap: Option<Box<WorkerModulePendingBootstrap>>,
    pub(super) bootstrap_completion: WorkerBootstrapCompletionReporter,
    pub(super) script_url: String,
    pub(super) rx: mpsc::UnboundedReceiver<WorkerMessage>,
    pub(super) parent_tx: mpsc::UnboundedSender<WorkerToParentMessage>,
    pub(super) isolate_handle: Arc<Mutex<Option<v8::IsolateHandle>>>,
    pub(super) termination_requested: Arc<AtomicBool>,
    pub(super) inspector_task_runner: WorkerInspectorTaskRunner,
    pub(super) resource_owner_id: crate::resource_owner::ResourceOwnerId,
    pub(super) service_worker_worker_client: Option<RegisteredServiceWorkerWorkerClient>,
}

/// 启动Worker并运行所属线程任务；参数为创建时配置/脚本/网络与事件通道，返回空值；安装或脚本失败经bootstrap/父通道报告，配置须在用户脚本前安装且不能引用创建者V8句柄。
pub(super) async fn worker_main(
    page_clock: Option<moli_time::PageClock>,
    fingerprint_profile: Option<Arc<moli_browser_profile::HuaibaoFingerprintProfile>>,
    global_count: Option<u32>,
    init_scripts: crate::worker::init_scripts::WorkerInitScripts,
    canvas_backend: Option<moli_browser_profile::CanvasBackend>,
    rendering: moli_browser_profile::PageRenderingOptions,
    script_source: WorkerScriptSource,
    script_url: String,
    request_client: ResourceRequestClient,
    script_kind: WorkerScriptKind,
    audio_worklet_sample_rate: Option<f64>,
    module_static_import_initiator_url: Option<url::Url>,
    module_credentials_mode: RequestCredentialsMode,
    referrer_policy: Option<String>,
    module_static_import_content_security_policies: Vec<String>,
    content_security_policies: Vec<String>,
    content_security_report_only_policies: Vec<String>,
    content_security_reporting_endpoints: ContentSecurityPolicyReportingEndpoints,
    network_policy: WorkerNetworkPolicy,
    policy_context: crate::types::SubresourcePolicyContext,
    worker_context_runtime: RendererWorkerContextRuntime,
    global_kind: WorkerGlobalKind,
    api_storage_key: Option<BroadcastChannelStorageKey>,
    broadcast_channel_top_level_site: Option<String>,
    creator_storage_key: Option<MoliStorageKey>,
    service_worker_runtime: Option<ServiceWorkerRuntimeService>,
    reserved_service_worker_client_id: Option<ServiceWorkerClientId>,
    indexed_db_manager: Option<crate::context_bootstrap::WeakIndexedDbManager>,
    storage_bucket_store: Option<crate::context_bootstrap::SharedStorageBucketStore>,
    bootstrap_completion_tx: Option<mpsc::UnboundedSender<WorkerBootstrapCompletion>>,
    #[cfg(feature = "devtools-protocol")] pause_evaluation_until_debugger: bool,
    worker_wake_tx: mpsc::UnboundedSender<WorkerMessage>,
    rx: mpsc::UnboundedReceiver<WorkerMessage>,
    parent_tx: mpsc::UnboundedSender<WorkerToParentMessage>,
    isolate_handle: Arc<Mutex<Option<v8::IsolateHandle>>>,
    termination_requested: Arc<AtomicBool>,
    inspector_task_runner: WorkerInspectorTaskRunner,
) {
    #[cfg(feature = "devtools-protocol")]
    let mut rx = rx;
    debug!(url = %script_url, "worker started");
    let mut bootstrap_completion = WorkerBootstrapCompletionReporter::new(bootstrap_completion_tx);
    let resource_task_runner = crate::network::RendererResourceTaskRunner::from_current_tokio()
        .expect("Worker owner loop must expose its resource task runner");
    let loader = resource_loader_for_worker_context(
        request_client,
        &network_policy,
        &global_kind,
        resource_task_runner,
    );

    // ── Create worker-level V8 isolate ─────────────────────────────────────
    let worker_indexed_db_manager = indexed_db_manager.clone();
    let storage_bucket_store = storage_bucket_store.unwrap_or_else(|| {
        indexed_db_manager
            .as_ref()
            .and_then(crate::context_bootstrap::WeakIndexedDbManager::upgrade)
            .map(|manager| {
                crate::context_bootstrap::new_shared_storage_bucket_store_with_indexed_db_manager(
                    &manager,
                )
            })
            .unwrap_or_else(crate::context_bootstrap::new_shared_storage_bucket_store)
    });
    let worker_storage_bucket_store = Some(storage_bucket_store.clone());
    let (worker_runtime_wake_tx, worker_runtime_wake_rx) = mpsc::unbounded_channel::<()>();
    let resource_owner_id = crate::resource_owner::ResourceOwnerId::new();
    let mut worker_isolate = WorkerIsolateState::new(
        crate::v8_platform::V8ForegroundTaskWake::worker(worker_runtime_wake_tx.clone()),
        inspector_task_runner.clone(),
        #[cfg(feature = "devtools-protocol")]
        parent_tx.clone(),
        #[cfg(feature = "devtools-protocol")]
        matches!(global_kind, WorkerGlobalKind::Shared { .. }),
    );
    let shared_page_clock=page_clock.is_some();
    let page_clock=page_clock.unwrap_or_default();
    moli_v8_platform::install_isolate_clock(worker_isolate.worker_isolate_mut(),page_clock.clone());
    let clock_participant=if shared_page_clock { let wake=worker_runtime_wake_tx.clone(); Some(page_clock.register_participant(move|| { let _=wake.send(()); })) } else { None };
    #[cfg(feature = "devtools-protocol")]
    worker_isolate
        .worker_runtime_inspector()
        .bind_request_client(loader.request_client().clone());
    install_worker_promise_rejection_dispatch(
        worker_isolate.worker_isolate_mut(),
        parent_tx.clone(),
        worker_wake_tx.clone(),
        script_url.clone(),
    );

    // Worker-owned isolate timer queues are shared between V8 callbacks and the
    // worker event loop. Document/page runtimes must not depend on this slot.
    let worker_timer_queues = WorkerIsolateTimerQueues::default();
    worker_isolate
        .worker_isolate_mut()
        .set_slot(worker_timer_queues.clone());

    // Worker global state (accessible from JS callbacks).
    let (fetch_completion_tx, fetch_completion_rx) = mpsc::unbounded_channel::<WorkerFetchEvent>();
    let (xhr_completion_tx, xhr_completion_rx) = mpsc::unbounded_channel::<WorkerXhrCompletion>();
    let (module_graph_fetch_tx, module_graph_fetch_rx) =
        mpsc::unbounded_channel::<WorkerModuleGraphFetchCompletion>();
    let (module_evaluation_tx, module_evaluation_rx) =
        mpsc::unbounded_channel::<WorkerModuleEvaluationCompletion>();
    let (websocket_event_tx, websocket_event_rx) =
        tokio::sync::mpsc::channel::<moli_websocket::Event>(1);
    let (webcrypto_completion_tx, webcrypto_completion_rx) =
        mpsc::unbounded_channel::<WorkerWebCryptoCompletion>();
    let (opfs_completion_tx, opfs_completion_rx) =
        mpsc::unbounded_channel::<WorkerOpfsCompletion>();
    let message_port_registry = worker_context_runtime.message_port_registry();
    let broadcast_channel_registry = worker_context_runtime.broadcast_channel_registry();
    let current_script_url = url::Url::parse(&script_url).ok();
    let secure_context = network_policy.secure_context
        || current_script_url
            .as_ref()
            .is_some_and(|url| crate::worker::worker_secure_context_for_script_url(url, false));
    let storage_key = worker_global_storage_key(
        current_script_url.as_ref(),
        api_storage_key.clone(),
        broadcast_channel_top_level_site.clone(),
        creator_storage_key,
        &broadcast_channel_registry,
        &global_kind,
    );
    let broadcast_channel_storage_key = worker_broadcast_channel_storage_key(
        current_script_url.as_ref(),
        &storage_key,
        &global_kind,
    );
    let service_worker_worker_client = register_service_worker_worker_client(
        service_worker_runtime.clone(),
        reserved_service_worker_client_id,
        current_script_url.as_ref(),
        &storage_key,
        &global_kind,
        secure_context,
        worker_wake_tx.clone(),
    );
    let service_worker_client_id = service_worker_worker_client
        .as_ref()
        .map(|client| client.client_id);
    let state = Rc::new(RefCell::new(WorkerGlobalState {
        file_reading_tasks: VecDeque::new(),
        v8_finalizers: crate::v8_finalizer::V8FinalizerRegistry::default(),
        parent_tx: parent_tx.clone(),
        worker_wake_tx,
        termination_requested: Arc::clone(&termination_requested),
        closed: false,
        in_error_reporting_mode: false,
        next_timer_id: 0,
        loader,
        global_kind,
        script_kind,
        audio_worklet: audio_worklet_sample_rate.map(|sample_rate| crate::worker::global_scope::audio_worklet::AudioWorkletThread { sample_rate, document_url: module_static_import_initiator_url.clone() }),
        current_script_url,
        referrer_policy,
        module_static_import_content_security_policies,
        content_security_policies,
        content_security_report_only_policies,
        content_security_reporting_endpoints,
        secure_context,
        permission_overrides: network_policy.permission_overrides,
        extra_http_headers: network_policy.extra_http_headers,
        network_offline: network_policy.network_offline,
        blocked_url_patterns: network_policy.blocked_url_patterns,
        network_partition_key: network_policy.network_partition_key,
        policy_context,
        fetch_subresource_interception_enabled: network_policy
            .fetch_subresource_interception_enabled,
        fetch_subresource_interception_resource_type: network_policy
            .fetch_subresource_interception_resource_type,
        fetch_completion_tx,
        pending_fetches: std::collections::HashMap::new(),
        pending_network_body_sources: std::collections::HashMap::new(),
        pending_network_body_clones: std::collections::HashMap::new(),
        next_fetch_id: 0,
        xhr_completion_tx,
        pending_xhrs: std::collections::HashMap::new(),
        next_xhr_id: 0,
        pending_csp_reports: std::collections::HashMap::new(),
        text_codecs: crate::text_codec::TextCodecStore::default(),
        abort: Rc::new(RefCell::new(
            super::super::abort::WorkerAbortStore::default(),
        )),
        worker_context_runtime,
        service_worker_runtime,
        service_worker_client_id,
        message_port_registry,
        message_port_wrappers: std::collections::HashMap::new(),
        message_port_delivery_tasks: Default::default(),
        shared_worker_connection_ports: std::collections::HashSet::new(),
        broadcast_channel_registry,
        broadcast_channel_storage_key,
        storage_key,
        broadcast_channel_wrappers: std::collections::HashMap::new(),
        indexed_db_manager: worker_indexed_db_manager,
        storage_bucket_store: worker_storage_bucket_store,
        websocket_event_tx,
        websockets: std::collections::HashMap::new(),
        next_websocket_id: 0,
        next_nested_worker_id: 1,
        nested_worker_wrappers: std::collections::HashMap::new(),
        webcrypto_completion_tx,
        pending_webcrypto: std::collections::HashMap::new(),
        next_webcrypto_task_id: 1,
        opfs_completion_tx,
        opfs_owner_state: None,
        pending_service_worker_periodic_sync_events: std::collections::HashMap::new(),
        pending_service_worker_client_queries: std::collections::HashMap::new(),
        pending_service_worker_client_navigates: std::collections::HashMap::new(),
        pending_service_worker_client_focuses: std::collections::HashMap::new(),
        pending_service_worker_clients_open_windows: std::collections::HashMap::new(),
        pending_service_worker_show_notifications: std::collections::HashMap::new(),
        pending_service_worker_get_notifications: std::collections::HashMap::new(),
        pending_service_worker_sync_registrations: std::collections::HashMap::new(),
        pending_service_worker_sync_get_tags: std::collections::HashMap::new(),
        pending_service_worker_periodic_sync_registrations: std::collections::HashMap::new(),
        pending_service_worker_periodic_sync_get_tags: std::collections::HashMap::new(),
        pending_service_worker_periodic_sync_unregistrations: std::collections::HashMap::new(),
        pending_service_worker_push_subscriptions: std::collections::HashMap::new(),
        pending_service_worker_push_get_subscriptions: std::collections::HashMap::new(),
        pending_service_worker_push_unsubscriptions: std::collections::HashMap::new(),
        service_worker_client_query_request_ids: Default::default(),
        service_worker_client_navigate_request_ids: Default::default(),
        service_worker_client_focus_request_ids: Default::default(),
        service_worker_clients_open_window_request_ids: Default::default(),
        service_worker_show_notification_request_ids: Default::default(),
        service_worker_get_notifications_request_ids: Default::default(),
        service_worker_sync_registration_request_ids: Default::default(),
        service_worker_sync_get_tags_request_ids: Default::default(),
        service_worker_periodic_sync_registration_request_ids: Default::default(),
        service_worker_periodic_sync_get_tags_request_ids: Default::default(),
        service_worker_periodic_sync_unregistration_request_ids: Default::default(),
        service_worker_push_subscription_request_ids: Default::default(),
        service_worker_push_get_subscription_request_ids: Default::default(),
        service_worker_push_unsubscription_request_ids: Default::default(),
        service_worker_window_interaction_allowed_count: 0,
        pending_service_worker_lifecycle_events: std::collections::HashMap::new(),
        pending_service_worker_fetch_events: std::collections::HashMap::new(),
        pending_service_worker_navigation_preloads: std::collections::HashMap::new(),
        pending_service_worker_message_events: std::collections::HashMap::new(),
        pending_service_worker_notification_events: std::collections::HashMap::new(),
        pending_service_worker_push_events: std::collections::HashMap::new(),
        pending_service_worker_sync_events: std::collections::HashMap::new(),
    }));
    let context;
    let mut pending_module_bootstrap: Option<Box<WorkerModulePendingBootstrap>> = None;
    // Parent messages received while the initial script is not ready are task
    // queued until bootstrap has installed user handlers.
    let pending_bootstrap_messages: VecDeque<WorkerMessage> = VecDeque::new();
    #[cfg(feature = "devtools-protocol")]
    let mut pending_bootstrap_messages = pending_bootstrap_messages;
    let mut bootstrap_failed = false;
    let mut install_global_failed = false;
    {
        #[cfg(feature = "devtools-protocol")]
        let runtime_inspector = worker_isolate.worker_runtime_inspector_rc();
        let isolate = worker_isolate.worker_isolate_mut();
        let scope = pin!(v8::HandleScope::new(isolate));
        let scope = &mut scope.init();
        *isolate_handle.lock() = Some(scope.thread_safe_handle());
        let worker_templates =
            match prepare_worker_global_scope_templates(scope, &state.borrow().global_kind, state.borrow().audio_worklet.is_some()) {
                Ok(templates) => Some(templates),
                Err(error) => {
                    tracing::error!(
                        url = %script_url,
                        error = %error,
                        "failed to prepare worker global templates"
                    );
                    bootstrap_completion
                        .mark_install_global_failure(&script_url, error.to_string());
                    install_global_failed = true;
                    None
                }
            };
        let global_template = worker_templates
            .as_ref()
            .map(|templates| templates.global_template(scope));
        let ctx = v8::Context::new(
            scope,
            v8::ContextOptions {
                global_template,
                ..Default::default()
            },
        );
        crate::resource_owner::install_resource_owner_for_context(ctx, resource_owner_id);
        crate::context_bootstrap::set_indexed_db_manager_for_context(
            ctx,
            indexed_db_manager.clone(),
        );
        crate::context_bootstrap::set_worker_indexed_db_task_wake_for_context(
            ctx,
            worker_runtime_wake_tx.clone(),
        );
        crate::context_bootstrap::set_storage_bucket_store_for_context(
            ctx,
            Some(storage_bucket_store.clone()),
        );
        context = v8::Global::new(scope, ctx);
        #[cfg(feature = "devtools-protocol")]
        runtime_inspector.attach_context(ctx, v8::Global::new(scope, ctx), &script_url);

        let scope = &mut v8::ContextScope::new(scope, ctx);
        if let Err(error) = crate::context_bootstrap::date_locale_runtime::install(scope, page_clock.timezone(), page_clock.locale()) {
            bootstrap_completion.mark_install_global_failure(&script_url, error.to_string());
            return;
        }
        crate::fingerprint_profile::install(scope, fingerprint_profile);
        crate::worker::global_count::install(scope, global_count);
        if let Err(error) = crate::canvas_backend::install(scope, canvas_backend) { tracing::error!(%error, "failed to select Worker Canvas backend"); return; }
        crate::page_rendering::install(scope,rendering);
        worker_timer_queues.install_controller(scope);
        let global = ctx.global(scope);
        if !install_global_failed {
            if let Err(e) =
                install_worker_global_scope(scope, global, state.clone(), worker_templates.as_ref())
            {
                tracing::error!(url = %script_url, error = %e, "failed to install worker global scope");
                bootstrap_completion.mark_install_global_failure(&script_url, e.to_string());
                install_global_failed = true;
            } else if script_kind == WorkerScriptKind::Classic {
                let referrer_policy = { state.borrow().referrer_policy.clone() };
                install_classic_worker_dynamic_module_runtime(
                    scope,
                    referrer_policy,
                    module_evaluation_tx.clone(),
                );
            }
        }
    }
    if install_global_failed {
        inspector_task_runner.dispose("Worker global installation failed");
        *isolate_handle.lock() = None;
        worker_isolate.unregister_worker_isolate_platform();
        return;
    }
    // Commands can queue before the isolate exists. Arm V8 interrupts only
    // after the worker context and its Inspector routing are fully installed.
    inspector_task_runner.activate_isolate();

    #[cfg(not(feature = "devtools-protocol"))]
    let terminated_before_bootstrap = false;
    #[cfg(feature = "devtools-protocol")]
    let terminated_before_bootstrap = if pause_evaluation_until_debugger
        && !run_worker_pre_bootstrap_debugger_pause(
            &mut worker_isolate,
            &context,
            &state,
            &module_graph_fetch_tx,
            &script_url,
            &mut rx,
            &mut pending_bootstrap_messages,
            &inspector_task_runner,
        )
        .await
    {
        state.borrow_mut().closed = true;
        true
    } else {
        false
    };

    if !terminated_before_bootstrap {
        let isolate = worker_isolate.worker_isolate_mut();
        let scope = pin!(v8::HandleScope::new(isolate));
        let scope = &mut scope.init();
        let ctx = v8::Local::new(scope, &context);
        let scope = &mut v8::ContextScope::new(scope, ctx);
        let global = ctx.global(scope);
        let referrer_policy = { state.borrow().referrer_policy.clone() };

        // 初始化错误必须走现有脚本错误派发；安装失败通道不会向即时Blob Worker交付onerror。
        let start = match crate::worker::global_count::apply(scope, global_count) {
            Ok(()) => {
                crate::worker::init_scripts::run(scope, init_scripts);
                evaluate_worker_bootstrap_script(scope, &script_source, &script_url, script_kind, module_static_import_initiator_url, module_credentials_mode, referrer_policy, module_evaluation_tx.clone())
            }
            Err(error) => {
                let summary = error.to_string();
                let exception = v8::String::new(scope, &summary).map(|message| v8::Exception::error(scope, message));
                let report = V8ExceptionReport { summary, source: Some(script_url.clone()), line: None, column: None, source_line: None, stack: None, callback_context: None, exception: None };
                WorkerBootstrapStart::Failed { error: Box::new((report, exception.map(|value| v8::Global::new(scope, value)), WorkerParentErrorEventKind::ErrorEvent)), phase: WorkerErrorPhase::Bootstrap }
            }
        };
        match start {
            WorkerBootstrapStart::Complete => {
                bootstrap_completion.mark_success(worker_bootstrap_success(scope, global, &state));
            }
            WorkerBootstrapStart::Pending(pending) => {
                if let Some(requests) = pending.pending_requests().cloned() {
                    start_worker_module_graph_fetch_batch(scope, requests, &state, &module_graph_fetch_tx);
                }
                pending_module_bootstrap = Some(pending);
            }
            WorkerBootstrapStart::Failed { error, phase } => {
                let (report, exception, parent_event_kind) = *error;
                let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
                let error_source = if script_kind == WorkerScriptKind::Classic {
                    WorkerErrorSource::InitialScriptEvaluation
                } else {
                    WorkerErrorSource::Runtime
                };
                bootstrap_completion.mark_failure(
                    scope,
                    &report,
                    &script_url,
                    parent_event_kind,
                    phase,
                    error_source,
                );
                let handled = dispatch_worker_exception_with_phase_and_source(
                    scope,
                    global,
                    report,
                    exception,
                    parent_event_kind,
                    phase,
                    error_source,
                    &parent_tx,
                    &script_url,
                );
                bootstrap_failed = phase == WorkerErrorPhase::Bootstrap
                    && !handled
                    && (parent_event_kind == WorkerParentErrorEventKind::Event || script_kind == WorkerScriptKind::Classic);
            }
        }

        // Run microtask checkpoint after initial script evaluation.
        perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
        drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
    }
    if !terminated_before_bootstrap && pending_module_bootstrap.is_none() {
        #[cfg(feature = "devtools-protocol")]
        forward_worker_script_loaded(worker_isolate.worker_runtime_inspector(), &parent_tx);
    }
    if bootstrap_failed {
        state.borrow_mut().closed = true;
    }

    super::runtime_loop::run(WorkerExecutionState {
        worker_isolate,
        clock_participant,
        page_clock,
        context,
        state,
        module_graph_fetch_tx,
        module_graph_fetch_rx,
        module_evaluation_rx,
        worker_runtime_wake_rx,
        worker_timer_queues,
        fetch_completion_rx,
        xhr_completion_rx,
        websocket_event_rx,
        webcrypto_completion_rx,
        opfs_completion_rx,
        pending_bootstrap_messages,
        pending_module_bootstrap,
        bootstrap_completion,
        script_url,
        rx,
        parent_tx,
        isolate_handle,
        termination_requested,
        inspector_task_runner,
        resource_owner_id,
        service_worker_worker_client,
    })
    .await;
}

pub(super) struct RegisteredServiceWorkerWorkerClient {
    runtime: ServiceWorkerRuntimeService,
    client_id: ServiceWorkerClientId,
}

impl Drop for RegisteredServiceWorkerWorkerClient {
    fn drop(&mut self) {
        self.runtime.unregister_client(self.client_id);
    }
}

pub(super) fn register_service_worker_worker_client(
    runtime: Option<ServiceWorkerRuntimeService>,
    reserved_client_id: Option<ServiceWorkerClientId>,
    script_url: Option<&url::Url>,
    storage_key: &MoliStorageKey,
    global_kind: &WorkerGlobalKind,
    secure_context: bool,
    worker_tx: mpsc::UnboundedSender<WorkerMessage>,
) -> Option<RegisteredServiceWorkerWorkerClient> {
    let runtime = runtime?;
    if let Some(client_id) = reserved_client_id {
        if runtime.activate_reserved_worker_client(client_id, worker_tx) {
            return Some(RegisteredServiceWorkerWorkerClient { runtime, client_id });
        }
        runtime.unregister_client(client_id);
        return None;
    }
    let script_url = script_url?;
    if !matches!(script_url.scheme(), "http" | "https") {
        return None;
    }
    let client_type = match global_kind {
        WorkerGlobalKind::Dedicated { .. } => ServiceWorkerClientType::DedicatedWorker,
        WorkerGlobalKind::Shared { .. } => ServiceWorkerClientType::SharedWorker,
        WorkerGlobalKind::Service { .. } => return None,
    };
    let client_id = runtime.register_worker_client_with_storage_key(
        script_url.clone(),
        storage_key.serialized_storage_key(),
        client_type,
        secure_context,
        worker_tx,
    );
    Some(RegisteredServiceWorkerWorkerClient { runtime, client_id })
}

pub(super) fn evaluate_worker_bootstrap_script(
    scope: &mut v8::PinScope<'_, '_>,
    script_source: &WorkerScriptSource,
    script_url: &str,
    script_kind: WorkerScriptKind,
    module_static_import_initiator_url: Option<url::Url>,
    module_credentials_mode: RequestCredentialsMode,
    referrer_policy: Option<String>,
    module_evaluation_tx: mpsc::UnboundedSender<WorkerModuleEvaluationCompletion>,
) -> WorkerBootstrapStart {
    match script_kind {
        WorkerScriptKind::Classic => match script_source.text_source() {
            Some(script_source) => {
                match evaluate_classic_worker_bootstrap_script(scope, script_source, script_url) {
                    Some((error, phase)) => WorkerBootstrapStart::Failed {
                        error: Box::new(error),
                        phase,
                    },
                    None => WorkerBootstrapStart::Complete,
                }
            }
            None => WorkerBootstrapStart::Failed {
                error: Box::new(worker_bootstrap_error(
                    scope,
                    script_url,
                    "Classic worker script source is not text",
                    WorkerParentErrorEventKind::Event,
                )),
                phase: WorkerErrorPhase::Bootstrap,
            },
        },
        WorkerScriptKind::Module => evaluate_module_worker_bootstrap_source(
            scope,
            script_source.module_source(),
            script_url,
            module_static_import_initiator_url,
            module_credentials_mode,
            referrer_policy,
            module_evaluation_tx,
        )
        .into(),
    }
}

pub(super) fn worker_bootstrap_success<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    state: &Rc<RefCell<WorkerGlobalState>>,
) -> WorkerBootstrapSuccess {
    let service_worker_fetch_handler_type =
        if matches!(state.borrow().global_kind, WorkerGlobalKind::Service { .. }) {
            service_worker_fetch_handler_type(scope, global)
        } else {
            WorkerFetchHandlerType::NoHandler
        };
    WorkerBootstrapSuccess {
        service_worker_fetch_handler_type,
    }
}

pub(super) fn worker_bootstrap_error(
    scope: &mut v8::PinScope<'_, '_>,
    script_url: &str,
    summary: &str,
    event_kind: WorkerParentErrorEventKind,
) -> WorkerBootstrapError {
    let exception =
        v8::String::new(scope, summary).map(|message| v8::Exception::syntax_error(scope, message));
    (
        V8ExceptionReport {
            summary: summary.to_owned(),
            source: Some(script_url.to_owned()),
            line: Some(1),
            column: Some(1),
            source_line: None,
            stack: None,
            callback_context: None,
            exception: None,
        },
        exception.map(|value| v8::Global::new(scope, value)),
        event_kind,
    )
}

pub(super) enum WorkerBootstrapStart {
    Complete,
    Pending(Box<WorkerModulePendingBootstrap>),
    Failed {
        error: Box<WorkerBootstrapError>,
        phase: WorkerErrorPhase,
    },
}

pub(super) struct WorkerBootstrapCompletionReporter {
    sender: Option<mpsc::UnboundedSender<WorkerBootstrapCompletion>>,
}

impl WorkerBootstrapCompletionReporter {
    pub(super) fn new(sender: Option<mpsc::UnboundedSender<WorkerBootstrapCompletion>>) -> Self {
        Self { sender }
    }

    pub(super) fn mark_success(&mut self, success: WorkerBootstrapSuccess) {
        self.send(WorkerBootstrapCompletion::success(success));
    }

    pub(super) fn mark_failure(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        report: &V8ExceptionReport,
        script_url: &str,
        event_kind: WorkerParentErrorEventKind,
        phase: WorkerErrorPhase,
        source: WorkerErrorSource,
    ) {
        // 宿主主动终止后结束启动，不把中断发布成启动失败。
        if crate::worker::worker_termination_requested(scope) {
            return;
        }
        self.send(WorkerBootstrapCompletion::failure(
            WorkerBootstrapFailure::from_exception_report(
                report, script_url, event_kind, phase, source,
            ),
        ));
    }

    pub(super) fn mark_install_global_failure(&mut self, script_url: &str, message: String) {
        let failure = WorkerBootstrapFailure {
            message,
            filename: script_url.to_owned(),
            lineno: 0,
            colno: 0,
            event_kind: WorkerParentErrorEventKind::Event,
            phase: WorkerErrorPhase::Bootstrap,
            source: WorkerErrorSource::Runtime,
        };
        self.send(WorkerBootstrapCompletion::failure(failure));
    }

    fn send(&mut self, completion: WorkerBootstrapCompletion) {
        if let Some(sender) = self.sender.take() {
            let _ = sender.send(completion);
        }
    }
}

impl From<WorkerModuleBootstrapStart> for WorkerBootstrapStart {
    fn from(start: WorkerModuleBootstrapStart) -> Self {
        match start {
            WorkerModuleBootstrapStart::Complete => Self::Complete,
            WorkerModuleBootstrapStart::Pending(pending) => Self::Pending(pending),
            WorkerModuleBootstrapStart::Failed(error) => Self::Failed {
                error,
                phase: WorkerErrorPhase::Bootstrap,
            },
        }
    }
}

pub(super) fn evaluate_classic_worker_bootstrap_script(
    scope: &mut v8::PinScope<'_, '_>,
    script_source: &str,
    script_url: &str,
) -> Option<(
    (
        V8ExceptionReport,
        Option<v8::Global<v8::Value>>,
        WorkerParentErrorEventKind,
    ),
    WorkerErrorPhase,
)> {
    let try_catch = pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let source_str = v8::String::new(&scope, script_source).expect("v8 string allocation");
    let origin = create_script_origin(&mut scope, script_url);
    let compiled = v8::Script::compile(&scope, source_str, Some(&origin));
    match compiled {
        Some(script) => {
            let _result = crate::script_execution::execute_compiled_script(&mut scope, script);
            if scope.has_caught() {
                let exception = scope.exception();
                let message = scope.message();
                let stack_trace = scope.stack_trace();
                let report = build_event_handler_exception_report(
                    &mut scope,
                    exception,
                    message,
                    stack_trace,
                );
                Some((
                    (
                        report,
                        exception.map(|value| v8::Global::new(&scope, value)),
                        WorkerParentErrorEventKind::ErrorEvent,
                    ),
                    WorkerErrorPhase::Runtime,
                ))
            } else {
                None
            }
        }
        None => {
            let exception = scope.exception();
            let message = scope.message();
            let stack_trace = scope.stack_trace();
            let report =
                build_event_handler_exception_report(&mut scope, exception, message, stack_trace);
            Some((
                (
                    report,
                    exception.map(|value| v8::Global::new(&scope, value)),
                    // 经典脚本的语法错误与运行错误一样，以带位置的 ErrorEvent 通知父级。
                    WorkerParentErrorEventKind::ErrorEvent,
                ),
                WorkerErrorPhase::Bootstrap,
            ))
        }
    }
}
