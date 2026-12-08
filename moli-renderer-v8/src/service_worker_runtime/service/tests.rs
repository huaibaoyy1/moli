use super::*;
use crate::ensure_v8_for_test;
use crate::service_worker_runtime::jobs::{
    ServiceWorkerQueuedUnregisterJob, ServiceWorkerRegisterJobPhase, ServiceWorkerRegistrationKey,
    ServiceWorkerUnregisterJobPhase,
};
use crate::service_worker_runtime::{ServiceWorkerFetchRequest, ServiceWorkerRequestDestination};

fn url(value: &str) -> Url {
    Url::parse(value).unwrap()
}

fn test_request_client(service: &ServiceWorkerRuntimeServiceOwner) -> ResourceRequestClient {
    service.request_client()
}

fn test_resource_task_runner() -> crate::network::RendererResourceTaskRunner {
    crate::network::RendererResourceTaskRunner::for_test()
}

fn test_run_owner(
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
) -> ServiceWorkerRunOwner {
    ServiceWorkerRunOwner::new(version_id, run.clone())
}

fn new_loading_test_host(
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
) -> SharedRendererServiceWorkerHost {
    RendererServiceWorkerHost::new_loading(&test_run_owner(version_id, run))
}

fn new_running_test_host(
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
) -> SharedRendererServiceWorkerHost {
    RendererServiceWorkerHost::new_running_without_handle_for_test(&test_run_owner(version_id, run))
}

fn new_running_test_host_with_handle(
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
    handle: crate::worker::WorkerHandle,
) -> SharedRendererServiceWorkerHost {
    RendererServiceWorkerHost::new_running_with_handle_for_test(
        &test_run_owner(version_id, run),
        handle,
    )
}

fn async_subresource_completion_queue()
-> crate::page_task_queue::RendererResourceCompletionTestHarness {
    crate::page_task_queue::RendererResourceCompletionTestHarness::new()
}

fn pop_async_subresource_completion(
    queue: &mut crate::page_task_queue::RendererResourceCompletionTestHarness,
) -> AsyncSubresourceFetchCompletion {
    match queue.pop_next_async_subresource_event() {
        Some(crate::types::AsyncSubresourceFetchEvent::Completion(completion)) => *completion,
        other => panic!("expected async-subresource completion, got {other:?}"),
    }
}

fn expect_direct_fetch_fallback(
    receiver: &mut tokio::sync::oneshot::Receiver<ServiceWorkerDirectFetchResult>,
) {
    assert!(matches!(
        receiver.try_recv(),
        Ok(ServiceWorkerDirectFetchResult::Fallback)
    ));
}

fn serialize_test_string(value: &str) -> V8StructuredClonePayload {
    use std::pin::pin;

    let mut isolate = v8::Isolate::new(Default::default());
    let scope = pin!(v8::HandleScope::new(&mut isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    let value = v8::String::new(scope, value)
        .expect("v8 string allocation")
        .into();
    crate::context_bootstrap::structured_serialize_value_for_post_message(
        scope, value, None, "Worker",
    )
    .expect("test postMessage value should serialize through structured clone")
}

fn test_launch_config(
    service: &ServiceWorkerRuntimeServiceOwner,
    _script_url: &Url,
    scope_url: &Url,
) -> ServiceWorkerVersionLaunchConfig {
    let browser_context_runtime = service.browser_context_runtime();
    ServiceWorkerVersionLaunchConfig::restored(
        scope_url.clone(),
        browser_context_runtime.worker_context_runtime(),
        service.inner.browser_resource_runtime.clone(),
    )
}

fn test_queued_launch(
    service: &ServiceWorkerRuntimeServiceOwner,
    registration_id: ServiceWorkerRegistrationId,
    version_id: ServiceWorkerVersionId,
    script_url: Url,
    scope_url: Url,
) -> ServiceWorkerQueuedLaunch {
    let run = exact_version_run(service, version_id);
    let owner = test_run_owner(version_id, &run);
    let launch_config = test_launch_config(service, &script_url, &scope_url);
    let params = launch_config.to_launch_params(
        registration_id,
        &owner,
        script_url,
        scope_url.clone(),
        ServiceWorkerRegistrationKey::storage_key_for_scope_url(&scope_url),
        WorkerScriptKind::Classic,
    );
    ServiceWorkerQueuedLaunch {
        params,
        host: new_loading_test_host(version_id, &run),
        lifecycle_notifications: Vec::new(),
        preloaded_script: None,
    }
}

fn exact_created_target_run(
    events: &[crate::runtime::RendererServiceWorkerTargetEvent],
    version_id: ServiceWorkerVersionId,
) -> crate::runtime::RendererServiceWorkerRunIdentity {
    events
        .iter()
        .find_map(|event| match event {
            crate::runtime::RendererServiceWorkerTargetEvent::Created {
                info,
                active_run: Some(active_run),
            } if info.version_id == version_id.as_u64() => Some(active_run.clone()),
            _ => None,
        })
        .expect("a target created for a concrete worker host must expose its exact run")
}

fn exact_version_run(
    service: &ServiceWorkerRuntimeServiceOwner,
    version_id: ServiceWorkerVersionId,
) -> RendererServiceWorkerRunIdentity {
    service
        .inner
        .state
        .lock()
        .versions
        .get(&version_id)
        .expect("test version must exist")
        .run
        .clone()
}

fn insert_registered_version(
    service: &ServiceWorkerRuntimeServiceOwner,
    registration_id: ServiceWorkerRegistrationId,
    version_id: ServiceWorkerVersionId,
    script_url: Url,
    scope_url: Url,
    controlled_client_documents: impl IntoIterator<Item = Url>,
) -> ServiceWorkerControlState {
    let mut state = service.inner.state.lock();
    let controlled_client_ids = controlled_client_documents
        .into_iter()
        .map(|document_url| {
            let client_id = service.inner.client_id_allocator.allocate();
            let current_document_url = service_worker_current_url_for_creation_url(&document_url);
            let storage_key =
                ServiceWorkerRegistrationKey::first_party_storage_key_for_url(&document_url);
            state.live_clients.insert(
                client_id,
                ServiceWorkerClient {
                    id: client_id,
                    exposed_id: service_worker_exposed_client_id(client_id),
                    creation_url: document_url.clone(),
                    document_url: current_document_url,
                    client_type: ServiceWorkerClientType::Window,
                    frame_type: ServiceWorkerClientFrameType::TopLevel,
                    visibility_state: ServiceWorkerClientVisibilityState::Visible,
                    storage_key,
                    secure_context: true,
                    execution_ready: true,
                    discarded_or_frozen: false,
                    document_owner: Some(crate::native_bridge::WindowDocumentOwner::for_test(0)),
                    endpoint: ServiceWorkerClientEndpoint::Page(test_completion_sender()),
                    focused: false,
                },
            );
            client_id
        })
        .collect::<HashSet<_>>();
    state.registrations.insert(
        registration_id,
        ServiceWorkerRegistration {
            id: registration_id,
            storage_key: ServiceWorkerRegistrationKey::storage_key_for_scope_url(&scope_url),
            scope_url: scope_url.clone(),
            script_url: script_url.clone(),
            installing_version_id: None,
            waiting_version_id: None,
            active_version_id: Some(version_id),
            pending_unregistration: false,
            update_via_cache: ServiceWorkerUpdateViaCache::Imports,
            navigation_preload_state: ServiceWorkerNavigationPreloadState::default(),
            last_update_check_time_ms: None,
            pending_register_jobs: HashMap::new(),
            controlled_client_ids,
        },
    );
    state.versions.insert(
        version_id,
        ServiceWorkerVersion {
            id: version_id,
            registration_id,
            script_url: script_url.clone(),
            final_script_url: Some(script_url.clone()),
            main_script_resource: None,
            imported_script_resources: Default::default(),
            allow_identical_script_update: true,
            #[cfg(feature = "devtools-protocol")]
            should_pause_on_start_for_devtools: false,
            script_kind: WorkerScriptKind::Classic,
            fetch_handler_existence: ServiceWorkerFetchHandlerExistence::Unknown,
            fetch_handler_type: ServiceWorkerFetchHandlerType::NoHandler,
            launch_config: test_launch_config(service, &script_url, &scope_url),
            lifecycle_state: ServiceWorkerVersionLifecycleState::Activated,
            running_state: ServiceWorkerVersionRunningState::Stopped,
            pending_start_events: VecDeque::new(),
            pending_activation_fetch_events: VecDeque::new(),
            in_flight_event_count: 0,
            run: crate::runtime::RendererServiceWorkerRunIdentity::fresh(),
            idle_timeout_token: None,
            skip_waiting_requested: false,
            clients_claim_requested: false,
            last_start_error: None,
        },
    );
    ServiceWorkerControlState::new(registration_id, Some(version_id), script_url, scope_url)
}

fn test_fetch_request(
    client_id: ServiceWorkerClientId,
    request_url: Url,
) -> ServiceWorkerFetchRequest {
    ServiceWorkerFetchRequest {
        client_id,
        resulting_client_id: None,
        url: request_url,
        method: "GET".to_owned(),
        headers: Vec::new(),
        body: None,
        destination: ServiceWorkerRequestDestination::Empty,
        request_mode: moli_fetch::RequestMode::Cors,
        credentials_mode: moli_fetch::RequestCredentialsMode::SameOrigin,
        redirect_mode: moli_fetch::RequestRedirectMode::Follow,
        priority: None,
        is_reload: false,
        metadata: Default::default(),
    }
}

fn test_fetch_job(
    service: &ServiceWorkerRuntimeServiceOwner,
    internal_id: u64,
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
    client_id: ServiceWorkerClientId,
    document_url: Url,
    request_url: Url,
    completion_tx: crate::page_task_queue::RendererResourceCompletionSender,
    cancel_handle: moli_fetch::FetchCancelHandle,
) -> ServiceWorkerFetchJob {
    ServiceWorkerFetchJob {
        request: {
            let origin = moli_url::WebOrigin::from_url(&document_url);
            let initiator = (document_url).clone();
            moli_fetch::Request::new_browser("GET", request_url, None, Vec::new(), origin)
                .with_initiator_url(&initiator)
                .with_request_mode(moli_fetch::RequestMode::Cors)
                .with_credentials_mode(moli_fetch::RequestCredentialsMode::SameOrigin)
                .with_redirect_mode(moli_fetch::RequestRedirectMode::Follow)
                .with_fetch_priority_hint(None)
        },
        internal_id,
        owner: Some(test_run_owner(version_id, run)),
        cors_preflight_request_headers: Vec::new(),
        client_id,
        resulting_client_id: None,
        destination: ServiceWorkerRequestDestination::Empty,
        is_reload: false,
        metadata: Default::default(),
        request_cookie_report: None,
        network_context: AsyncSubresourceNetworkContext {
            frame_id: None,
            request_origin: moli_url::WebOrigin::from_url(&document_url),
            document_url,
            resource_type: crate::types::SubresourceResourceType::Fetch,
            policy_context: Default::default(),
        },
        completion_tx,
        request_client: test_request_client(service),
        resource_task_runner: test_resource_task_runner(),
        cancel_handle,
        navigation_preload_cancel_handle: None,
        streaming_body_source_id: None,
        direct_completion_tx: None,
    }
}

fn insert_pending_navigation_preload_fetch_job(
    service: &ServiceWorkerRuntimeServiceOwner,
    event_id: ServiceWorkerEventId,
    internal_id: u64,
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
    client_id: ServiceWorkerClientId,
    document_url: Url,
    request_url: Url,
    completion_tx: crate::page_task_queue::RendererResourceCompletionSender,
    cancel_handle: moli_fetch::FetchCancelHandle,
    navigation_preload_cancel_handle: moli_fetch::FetchCancelHandle,
) {
    let mut job = test_fetch_job(
        service,
        internal_id,
        version_id,
        run,
        client_id,
        document_url,
        request_url,
        completion_tx,
        cancel_handle,
    );
    job.navigation_preload_cancel_handle = Some(navigation_preload_cancel_handle);

    let mut state = service.inner.state.lock();
    let version = state.versions.get_mut(&version_id).unwrap();
    version.run = run.clone();
    version.in_flight_event_count = 1;
    state.pending_fetch_jobs.insert(event_id, job);
}

fn insert_inactive_registration(
    service: &ServiceWorkerRuntimeServiceOwner,
    registration_id: ServiceWorkerRegistrationId,
    version_id: ServiceWorkerVersionId,
    script_url: Url,
    scope_url: Url,
) -> ServiceWorkerControlState {
    let mut state = service.inner.state.lock();
    state.registrations.insert(
        registration_id,
        ServiceWorkerRegistration {
            id: registration_id,
            storage_key: ServiceWorkerRegistrationKey::storage_key_for_scope_url(&scope_url),
            scope_url: scope_url.clone(),
            script_url: script_url.clone(),
            installing_version_id: Some(version_id),
            waiting_version_id: None,
            active_version_id: None,
            pending_unregistration: false,
            update_via_cache: ServiceWorkerUpdateViaCache::Imports,
            navigation_preload_state: ServiceWorkerNavigationPreloadState::default(),
            last_update_check_time_ms: None,
            pending_register_jobs: HashMap::new(),
            controlled_client_ids: HashSet::new(),
        },
    );
    state.versions.insert(
        version_id,
        ServiceWorkerVersion {
            id: version_id,
            registration_id,
            script_url: script_url.clone(),
            final_script_url: Some(script_url.clone()),
            main_script_resource: None,
            imported_script_resources: Default::default(),
            allow_identical_script_update: true,
            #[cfg(feature = "devtools-protocol")]
            should_pause_on_start_for_devtools: false,
            script_kind: WorkerScriptKind::Classic,
            fetch_handler_existence: ServiceWorkerFetchHandlerExistence::Unknown,
            fetch_handler_type: ServiceWorkerFetchHandlerType::NoHandler,
            launch_config: test_launch_config(service, &script_url, &scope_url),
            lifecycle_state: ServiceWorkerVersionLifecycleState::Installing,
            running_state: ServiceWorkerVersionRunningState::Stopped,
            pending_start_events: VecDeque::new(),
            pending_activation_fetch_events: VecDeque::new(),
            in_flight_event_count: 0,
            run: crate::runtime::RendererServiceWorkerRunIdentity::fresh(),
            idle_timeout_token: None,
            skip_waiting_requested: false,
            clients_claim_requested: false,
            last_start_error: None,
        },
    );
    ServiceWorkerControlState::new(registration_id, None, script_url, scope_url)
}

fn snapshot_for_registration(
    service: &ServiceWorkerRuntimeServiceOwner,
    registration_id: ServiceWorkerRegistrationId,
) -> ServiceWorkerRegistrationSnapshot {
    let state = service.inner.state.lock();
    let registration = state
        .registrations
        .get(&registration_id)
        .expect("registration should exist");
    service_worker_registration_snapshot(&state, registration)
}

fn make_version_persistable(
    service: &ServiceWorkerRuntimeServiceOwner,
    version_id: ServiceWorkerVersionId,
) {
    let mut state = service.inner.state.lock();
    let script_url = state
        .versions
        .get(&version_id)
        .expect("version should exist")
        .script_url
        .clone();
    state
        .versions
        .get_mut(&version_id)
        .expect("version should exist")
        .main_script_resource = Some(test_script_resource(&script_url));
}

fn client_id_for_document(
    service: &ServiceWorkerRuntimeServiceOwner,
    document_url: &Url,
) -> ServiceWorkerClientId {
    let current_document_url = service_worker_current_url_for_creation_url(document_url);
    service
        .inner
        .state
        .lock()
        .live_clients
        .values()
        .find(|client| client.document_url == current_document_url)
        .expect("client should exist")
        .id
}

fn register_client_for_test(
    service: &ServiceWorkerRuntimeServiceOwner,
    document_url: Url,
) -> ServiceWorkerClientId {
    register_window_client_for_test(
        service,
        document_url,
        ServiceWorkerClientFrameType::TopLevel,
    )
}

fn register_window_client_for_test(
    service: &ServiceWorkerRuntimeServiceOwner,
    document_url: Url,
    frame_type: ServiceWorkerClientFrameType,
) -> ServiceWorkerClientId {
    let storage_key = ServiceWorkerRegistrationKey::first_party_storage_key_for_url(&document_url);
    service.register_client_with_storage_key(
        document_url,
        storage_key,
        frame_type,
        Some(crate::native_bridge::WindowDocumentOwner::for_test(0)),
        test_completion_sender(),
    )
}

fn register_reserved_window_client_for_test(
    service: &ServiceWorkerRuntimeServiceOwner,
    document_url: Url,
    frame_type: ServiceWorkerClientFrameType,
) -> ServiceWorkerClientId {
    let storage_key = ServiceWorkerRegistrationKey::first_party_storage_key_for_url(&document_url);
    service.register_reserved_client_with_storage_key(
        document_url,
        storage_key,
        frame_type,
        Some(crate::native_bridge::WindowDocumentOwner::for_test(0)),
    )
}

fn insert_live_client_record_for_test(
    service: &ServiceWorkerRuntimeServiceOwner,
    creation_url: Url,
    client_type: ServiceWorkerClientType,
) -> ServiceWorkerClientId {
    if client_type != ServiceWorkerClientType::Window {
        let storage_key =
            ServiceWorkerRegistrationKey::first_party_storage_key_for_url(&creation_url);
        let (worker_tx, _worker_rx) = tokio::sync::mpsc::unbounded_channel();
        return service.register_worker_client_with_storage_key(
            creation_url,
            storage_key,
            client_type,
            true,
            worker_tx,
        );
    }
    let client_id = service.inner.client_id_allocator.allocate();
    let document_url = service_worker_current_url_for_creation_url(&creation_url);
    let storage_key = ServiceWorkerRegistrationKey::first_party_storage_key_for_url(&document_url);
    let (frame_type, visibility_state) = match client_type {
        ServiceWorkerClientType::Window => (
            ServiceWorkerClientFrameType::TopLevel,
            ServiceWorkerClientVisibilityState::Visible,
        ),
        ServiceWorkerClientType::DedicatedWorker | ServiceWorkerClientType::SharedWorker => (
            ServiceWorkerClientFrameType::None,
            ServiceWorkerClientVisibilityState::Hidden,
        ),
    };
    service.inner.state.lock().live_clients.insert(
        client_id,
        ServiceWorkerClient {
            id: client_id,
            exposed_id: service_worker_exposed_client_id(client_id),
            creation_url,
            document_url,
            client_type,
            frame_type,
            visibility_state,
            storage_key,
            secure_context: true,
            execution_ready: true,
            discarded_or_frozen: false,
            document_owner: Some(crate::native_bridge::WindowDocumentOwner::for_test(0)),
            endpoint: ServiceWorkerClientEndpoint::Page(test_completion_sender()),
            focused: false,
        },
    );
    client_id
}

fn test_completion_sender() -> RendererPageServiceWorkerTaskSender {
    crate::page_task_queue::RendererPageServiceWorkerTestHarness::new().sender()
}

fn test_worker_context_runtime() -> RendererWorkerContextRuntime {
    RendererWorkerContextRuntime::new(
        crate::message_port_runtime::new_message_port_registry(),
        crate::broadcast_channel_runtime::new_broadcast_channel_registry(),
    )
}

struct FailingJsonStorePath {
    parent_file: std::path::PathBuf,
}

impl FailingJsonStorePath {
    fn new(name: &str) -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock should be after epoch")
            .as_nanos();
        let parent_file = std::env::temp_dir().join(format!(
            "moli-service-worker-failing-store-{name}-{}-{nonce}",
            std::process::id()
        ));
        std::fs::write(&parent_file, b"not a directory")
            .expect("failing store parent file should be written");
        Self { parent_file }
    }

    fn store_path(&self) -> std::path::PathBuf {
        self.parent_file.join("service-worker-resources.json")
    }
}

impl Drop for FailingJsonStorePath {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.parent_file);
    }
}

struct TempJsonStorePath {
    path: std::path::PathBuf,
}

impl TempJsonStorePath {
    fn new(name: &str) -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock should be after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "moli-service-worker-store-{name}-{}-{nonce}.json",
            std::process::id()
        ));
        Self { path }
    }

    fn store_path(&self) -> std::path::PathBuf {
        self.path.clone()
    }
}

impl Drop for TempJsonStorePath {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn test_script_resource(script_url: &Url) -> ServiceWorkerScriptResource {
    ServiceWorkerScriptResource {
        request_url: script_url.clone(),
        final_url: script_url.clone(),
        kind: crate::worker::WorkerScriptResourceKind::JavaScript,
        status: 200,
        headers: vec![("Content-Type".to_owned(), b"text/javascript".to_vec())],
        body_len: 3,
        body_sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned(),
        response_time_ms: 7,
        mime_type: Some("text/javascript".to_owned()),
    }
}

fn test_worker_script_resource(script_url: &Url) -> WorkerScriptResource {
    WorkerScriptResource {
        request_url: script_url.clone(),
        final_url: script_url.clone(),
        kind: crate::worker::WorkerScriptResourceKind::JavaScript,
        status: 200,
        headers: vec![("Content-Type".to_owned(), b"text/javascript".to_vec())],
        body_len: 3,
        body_sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned(),
        response_time_ms: 7,
        mime_type: Some("text/javascript".to_owned()),
    }
}

fn test_loaded_script(script_url: &Url, source: &str) -> LoadedServiceWorkerScript {
    LoadedServiceWorkerScript {
        resource: test_script_resource(script_url),
        source: source.to_owned(),
        response_referrer_policy: None,
        response_content_security_policies: Vec::new(),
        response_content_security_report_only_policies: Vec::new(),
        response_content_security_reporting_endpoints: Default::default(),
    }
}

fn test_update_check_result(
    script_url: &Url,
    source: &str,
    imported_script_changed: bool,
) -> ServiceWorkerScriptUpdateCheckResult {
    ServiceWorkerScriptUpdateCheckResult {
        main_script: test_loaded_script(script_url, source),
        change: if imported_script_changed {
            ServiceWorkerScriptUpdateCheckChange::ImportedScriptDifferent {
                script_url: script_url.join("dep.js").expect("imported script url"),
            }
        } else {
            ServiceWorkerScriptUpdateCheckChange::Identical
        },
    }
}

fn test_queued_register_job(
    service: &ServiceWorkerRuntimeServiceOwner,
    script_url: Url,
    scope_url: Url,
) -> ServiceWorkerQueuedRegisterJob {
    ServiceWorkerQueuedRegisterJob {
        script_url,
        document_url: scope_url.join("page.html").expect("document url"),
        storage_key: ServiceWorkerRegistrationKey::storage_key_for_scope_url(&scope_url),
        scope_url,
        script_kind: WorkerScriptKind::Classic,
        update_via_cache: ServiceWorkerUpdateViaCache::Imports,
        force_bypass_cache: false,
        skip_script_comparison: false,
        skip_waiting_after_install: false,
        #[cfg(feature = "devtools-protocol")]
        force_update_page_load_waiter_ids: Vec::new(),
        request_client: test_request_client(service),
        network_policy: WorkerNetworkPolicy::default(),
        browser_context_runtime: service.browser_context_runtime(),
        broadcast_channel_top_level_site: None,
        indexed_db_manager: None,
        storage_bucket_store: None,
        callbacks: vec![ServiceWorkerRegisterJob {
            request_id: 1,
            document_owner: crate::native_bridge::WindowDocumentOwner::for_test(1),
            completion_tx: test_completion_sender(),
        }],
    }
}

fn insert_pending_main_script_update_check(
    service: &ServiceWorkerRuntimeServiceOwner,
    registration_id: ServiceWorkerRegistrationId,
    newest_version_id: ServiceWorkerVersionId,
    script_url: Url,
    scope_url: Url,
    request_id: u64,
    completion_tx: RendererPageServiceWorkerTaskSender,
) -> ServiceWorkerVersionId {
    let document_url = scope_url.join("page.html").expect("document url");
    let browser_context_runtime = service.browser_context_runtime();
    let queued_job = ServiceWorkerQueuedRegisterJob {
        script_url: script_url.clone(),
        scope_url: scope_url.clone(),
        document_url,
        storage_key: ServiceWorkerRegistrationKey::storage_key_for_scope_url(&scope_url),
        script_kind: WorkerScriptKind::Classic,
        update_via_cache: ServiceWorkerUpdateViaCache::Imports,
        force_bypass_cache: false,
        skip_script_comparison: false,
        skip_waiting_after_install: false,
        #[cfg(feature = "devtools-protocol")]
        force_update_page_load_waiter_ids: Vec::new(),
        request_client: test_request_client(service),
        network_policy: WorkerNetworkPolicy::default(),
        browser_context_runtime,
        broadcast_channel_top_level_site: None,
        indexed_db_manager: None,
        storage_bucket_store: None,
        callbacks: vec![ServiceWorkerRegisterJob {
            request_id,
            document_owner: crate::native_bridge::WindowDocumentOwner::for_test(1),
            completion_tx,
        }],
    };
    let mut state = service.inner.state.lock();
    let (new_version_id, _, _, _) = service
        .create_installing_version_locked(&mut state, registration_id, &queued_job, false)
        .expect("pending update check should create installing version");
    state.pending_main_script_update_checks.insert(
        registration_id,
        ServiceWorkerPendingMainScriptUpdateCheck::new(
            queued_job,
            newest_version_id,
            test_script_resource(&script_url).body_sha256,
            new_version_id,
        ),
    );
    new_version_id
}

fn insert_starting_version(
    service: &ServiceWorkerRuntimeServiceOwner,
) -> (
    Url,
    Url,
    ServiceWorkerRegistrationId,
    ServiceWorkerVersionId,
) {
    let script_url = Url::parse("https://example.test/app/sw.js").expect("script url");
    let scope_url = Url::parse("https://example.test/app/").expect("scope url");
    let registration_id = ServiceWorkerRegistrationId(1);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let host = new_running_test_host(version_id, &run);
    let mut state = service.inner.state.lock();
    state.registrations.insert(
        registration_id,
        ServiceWorkerRegistration {
            id: registration_id,
            storage_key: ServiceWorkerRegistrationKey::storage_key_for_scope_url(&scope_url),
            scope_url: scope_url.clone(),
            script_url: script_url.clone(),
            installing_version_id: Some(version_id),
            waiting_version_id: None,
            active_version_id: None,
            pending_unregistration: false,
            update_via_cache: ServiceWorkerUpdateViaCache::Imports,
            navigation_preload_state: ServiceWorkerNavigationPreloadState::default(),
            last_update_check_time_ms: None,
            pending_register_jobs: HashMap::new(),
            controlled_client_ids: HashSet::new(),
        },
    );
    state.versions.insert(
        version_id,
        ServiceWorkerVersion {
            id: version_id,
            registration_id,
            script_url: script_url.clone(),
            final_script_url: None,
            main_script_resource: None,
            imported_script_resources: Default::default(),
            allow_identical_script_update: true,
            #[cfg(feature = "devtools-protocol")]
            should_pause_on_start_for_devtools: false,
            script_kind: WorkerScriptKind::Module,
            fetch_handler_existence: ServiceWorkerFetchHandlerExistence::Unknown,
            fetch_handler_type: ServiceWorkerFetchHandlerType::NoHandler,
            launch_config: test_launch_config(service, &script_url, &scope_url),
            lifecycle_state: ServiceWorkerVersionLifecycleState::Installing,
            running_state: ServiceWorkerVersionRunningState::Starting { host },
            pending_start_events: VecDeque::new(),
            pending_activation_fetch_events: VecDeque::new(),
            in_flight_event_count: 0,
            run: run.clone(),
            idle_timeout_token: None,
            skip_waiting_requested: false,
            clients_claim_requested: false,
            last_start_error: None,
        },
    );
    (script_url, scope_url, registration_id, version_id)
}

fn insert_running_installing_version(
    service: &ServiceWorkerRuntimeServiceOwner,
) -> (ServiceWorkerRegistrationId, ServiceWorkerVersionId) {
    let script_url = Url::parse("https://example.test/app/sw.js").expect("script url");
    let scope_url = Url::parse("https://example.test/app/").expect("scope url");
    let registration_id = ServiceWorkerRegistrationId(1);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let host = new_loading_test_host(version_id, &run);
    let mut state = service.inner.state.lock();
    state.registrations.insert(
        registration_id,
        ServiceWorkerRegistration {
            id: registration_id,
            storage_key: ServiceWorkerRegistrationKey::storage_key_for_scope_url(&scope_url),
            scope_url: scope_url.clone(),
            script_url: script_url.clone(),
            installing_version_id: Some(version_id),
            waiting_version_id: None,
            active_version_id: None,
            pending_unregistration: false,
            update_via_cache: ServiceWorkerUpdateViaCache::Imports,
            navigation_preload_state: ServiceWorkerNavigationPreloadState::default(),
            last_update_check_time_ms: None,
            pending_register_jobs: HashMap::new(),
            controlled_client_ids: HashSet::new(),
        },
    );
    state.versions.insert(
        version_id,
        ServiceWorkerVersion {
            id: version_id,
            registration_id,
            script_url: script_url.clone(),
            final_script_url: Some(script_url.clone()),
            main_script_resource: None,
            imported_script_resources: Default::default(),
            allow_identical_script_update: true,
            #[cfg(feature = "devtools-protocol")]
            should_pause_on_start_for_devtools: false,
            script_kind: WorkerScriptKind::Classic,
            fetch_handler_existence: ServiceWorkerFetchHandlerExistence::Unknown,
            fetch_handler_type: ServiceWorkerFetchHandlerType::NoHandler,
            launch_config: test_launch_config(service, &script_url, &scope_url),
            lifecycle_state: ServiceWorkerVersionLifecycleState::Installing,
            running_state: ServiceWorkerVersionRunningState::Running { host },
            pending_start_events: VecDeque::new(),
            pending_activation_fetch_events: VecDeque::new(),
            in_flight_event_count: 1,
            run: run.clone(),
            idle_timeout_token: None,
            skip_waiting_requested: false,
            clients_claim_requested: false,
            last_start_error: None,
        },
    );
    (registration_id, version_id)
}

fn insert_starting_version_with_register_job(
    service: &ServiceWorkerRuntimeServiceOwner,
    registration_id: ServiceWorkerRegistrationId,
    version_id: ServiceWorkerVersionId,
    script_url: Url,
    scope_url: Url,
    request_id: u64,
    completion_tx: RendererPageServiceWorkerTaskSender,
) {
    let run = RendererServiceWorkerRunIdentity::fresh();
    let host = new_loading_test_host(version_id, &run);
    let mut state = service.inner.state.lock();
    let registration = state
        .registrations
        .entry(registration_id)
        .or_insert_with(|| ServiceWorkerRegistration {
            id: registration_id,
            storage_key: ServiceWorkerRegistrationKey::storage_key_for_scope_url(&scope_url),
            scope_url: scope_url.clone(),
            script_url: script_url.clone(),
            installing_version_id: None,
            waiting_version_id: None,
            active_version_id: None,
            pending_unregistration: false,
            update_via_cache: ServiceWorkerUpdateViaCache::Imports,
            navigation_preload_state: ServiceWorkerNavigationPreloadState::default(),
            last_update_check_time_ms: None,
            pending_register_jobs: HashMap::new(),
            controlled_client_ids: HashSet::new(),
        });
    registration.script_url = script_url.clone();
    registration.scope_url = scope_url.clone();
    registration.installing_version_id = Some(version_id);
    let mut pending_register_job =
        ServiceWorkerPendingRegisterJob::new(vec![ServiceWorkerRegisterJob {
            request_id,
            document_owner: crate::native_bridge::WindowDocumentOwner::for_test(1),
            completion_tx,
        }]);
    pending_register_job.start_current_moli_job();
    registration
        .pending_register_jobs
        .insert(version_id, pending_register_job);
    state.versions.insert(
        version_id,
        ServiceWorkerVersion {
            id: version_id,
            registration_id,
            script_url: script_url.clone(),
            final_script_url: None,
            main_script_resource: None,
            imported_script_resources: Default::default(),
            allow_identical_script_update: true,
            #[cfg(feature = "devtools-protocol")]
            should_pause_on_start_for_devtools: false,
            script_kind: WorkerScriptKind::Classic,
            fetch_handler_existence: ServiceWorkerFetchHandlerExistence::Unknown,
            fetch_handler_type: ServiceWorkerFetchHandlerType::NoHandler,
            launch_config: test_launch_config(service, &script_url, &scope_url),
            lifecycle_state: ServiceWorkerVersionLifecycleState::Installing,
            running_state: ServiceWorkerVersionRunningState::Starting { host },
            pending_start_events: VecDeque::new(),
            pending_activation_fetch_events: VecDeque::new(),
            in_flight_event_count: 0,
            run: run.clone(),
            idle_timeout_token: None,
            skip_waiting_requested: false,
            clients_claim_requested: false,
            last_start_error: None,
        },
    );
}

fn push_queued_register_job(
    service: &ServiceWorkerRuntimeServiceOwner,
    registration_id: ServiceWorkerRegistrationId,
    script_url: Url,
    scope_url: Url,
    request_id: u64,
    completion_tx: RendererPageServiceWorkerTaskSender,
) {
    let mut state = service.inner.state.lock();
    let registration_key = state
        .registrations
        .get(&registration_id)
        .map(|registration| registration.key())
        .expect("registration should exist");
    state.job_coordinator.enqueue_register(
        registration_key.clone(),
        ServiceWorkerQueuedRegisterJob {
            script_url,
            scope_url: scope_url.clone(),
            document_url: scope_url.join("page.html").expect("document url"),
            storage_key: registration_key.storage_key.clone(),
            script_kind: WorkerScriptKind::Classic,
            update_via_cache: ServiceWorkerUpdateViaCache::Imports,
            force_bypass_cache: false,
            skip_script_comparison: false,
            skip_waiting_after_install: false,
            #[cfg(feature = "devtools-protocol")]
            force_update_page_load_waiter_ids: Vec::new(),
            request_client: test_request_client(service),
            network_policy: WorkerNetworkPolicy::default(),
            browser_context_runtime: service.browser_context_runtime(),
            broadcast_channel_top_level_site: None,
            indexed_db_manager: None,
            storage_bucket_store: None,
            callbacks: vec![ServiceWorkerRegisterJob {
                request_id,
                document_owner: crate::native_bridge::WindowDocumentOwner::for_test(1),
                completion_tx,
            }],
        },
    );
}

fn pop_unregister_completion(
    queue: &mut crate::page_task_queue::RendererPageServiceWorkerTestHarness,
) -> crate::types::ServiceWorkerUnregisterCompletion {
    match queue.pop_internal() {
        Some(crate::page_task_queue::RendererServiceWorkerInternalTask::Unregister(completion)) => {
            completion
        }
        other => panic!("expected unregister completion, got {other:?}"),
    }
}

fn pop_register_completion(
    queue: &mut crate::page_task_queue::RendererPageServiceWorkerTestHarness,
) -> crate::types::ServiceWorkerRegisterCompletion {
    match queue.pop_internal() {
        Some(crate::page_task_queue::RendererServiceWorkerInternalTask::Register(completion)) => {
            completion
        }
        other => panic!("expected register completion, got {other:?}"),
    }
}

mod extracted;
