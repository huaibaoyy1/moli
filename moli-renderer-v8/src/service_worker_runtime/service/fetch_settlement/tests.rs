use super::*;
use crate::page_task_queue::RendererResourceCompletionSender;
use std::collections::{HashMap, HashSet, VecDeque};
use url::Url;

fn test_request_client(service: &ServiceWorkerRuntimeServiceOwner) -> ResourceRequestClient {
    service.request_client()
}

fn test_resource_task_runner() -> crate::network::RendererResourceTaskRunner {
    crate::network::RendererResourceTaskRunner::for_test()
}

fn expect_direct_fetch_fallback(
    receiver: &mut tokio::sync::oneshot::Receiver<ServiceWorkerDirectFetchResult>,
) {
    assert!(matches!(
        receiver.try_recv(),
        Ok(ServiceWorkerDirectFetchResult::Fallback)
    ));
}

fn url(value: &str) -> Url {
    Url::parse(value).unwrap()
}

fn test_launch_config(
    service: &ServiceWorkerRuntimeServiceOwner,
    scope_url: &Url,
) -> ServiceWorkerVersionLaunchConfig {
    let browser_context_runtime = service.browser_context_runtime();
    ServiceWorkerVersionLaunchConfig::restored(
        scope_url.clone(),
        browser_context_runtime.worker_context_runtime(),
        service.inner.browser_resource_runtime.clone(),
    )
}

fn insert_active_fetch_job(
    service: &ServiceWorkerRuntimeServiceOwner,
    event_id: ServiceWorkerEventId,
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
    internal_id: u64,
    completion_tx: RendererResourceCompletionSender,
) -> Url {
    insert_active_fetch_job_with_redirect_mode(
        service,
        event_id,
        version_id,
        run,
        internal_id,
        completion_tx,
        moli_fetch::RequestRedirectMode::Follow,
    )
}

fn insert_active_fetch_job_with_redirect_mode(
    service: &ServiceWorkerRuntimeServiceOwner,
    event_id: ServiceWorkerEventId,
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
    internal_id: u64,
    completion_tx: RendererResourceCompletionSender,
    redirect_mode: moli_fetch::RequestRedirectMode,
) -> Url {
    insert_active_fetch_job_with_modes(
        service,
        event_id,
        version_id,
        run,
        internal_id,
        completion_tx,
        moli_fetch::RequestMode::Cors,
        redirect_mode,
    )
}

fn insert_active_fetch_job_with_modes(
    service: &ServiceWorkerRuntimeServiceOwner,
    event_id: ServiceWorkerEventId,
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
    internal_id: u64,
    completion_tx: RendererResourceCompletionSender,
    request_mode: moli_fetch::RequestMode,
    redirect_mode: moli_fetch::RequestRedirectMode,
) -> Url {
    insert_active_fetch_job_with_modes_and_destination(
        service,
        event_id,
        version_id,
        run,
        internal_id,
        completion_tx,
        request_mode,
        redirect_mode,
        ServiceWorkerRequestDestination::Empty,
    )
}

fn insert_active_fetch_job_with_modes_and_resource_type(
    service: &ServiceWorkerRuntimeServiceOwner,
    event_id: ServiceWorkerEventId,
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
    internal_id: u64,
    completion_tx: RendererResourceCompletionSender,
    request_mode: moli_fetch::RequestMode,
    redirect_mode: moli_fetch::RequestRedirectMode,
    resource_type: crate::types::SubresourceResourceType,
) -> Url {
    insert_active_fetch_job_with_modes_destination_and_resource_type(
        service,
        event_id,
        version_id,
        run,
        internal_id,
        completion_tx,
        request_mode,
        redirect_mode,
        ServiceWorkerRequestDestination::Empty,
        resource_type,
    )
}

fn insert_active_fetch_job_with_modes_and_destination(
    service: &ServiceWorkerRuntimeServiceOwner,
    event_id: ServiceWorkerEventId,
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
    internal_id: u64,
    completion_tx: RendererResourceCompletionSender,
    request_mode: moli_fetch::RequestMode,
    redirect_mode: moli_fetch::RequestRedirectMode,
    destination: ServiceWorkerRequestDestination,
) -> Url {
    insert_active_fetch_job_with_modes_destination_and_resource_type(
        service,
        event_id,
        version_id,
        run,
        internal_id,
        completion_tx,
        request_mode,
        redirect_mode,
        destination,
        crate::types::SubresourceResourceType::Fetch,
    )
}

fn insert_active_fetch_job_with_modes_destination_and_resource_type(
    service: &ServiceWorkerRuntimeServiceOwner,
    event_id: ServiceWorkerEventId,
    version_id: ServiceWorkerVersionId,
    run: &RendererServiceWorkerRunIdentity,
    internal_id: u64,
    completion_tx: RendererResourceCompletionSender,
    request_mode: moli_fetch::RequestMode,
    redirect_mode: moli_fetch::RequestRedirectMode,
    destination: ServiceWorkerRequestDestination,
    resource_type: crate::types::SubresourceResourceType,
) -> Url {
    let registration_id = ServiceWorkerRegistrationId(1);
    let scope_url = url("https://example.test/app/");
    let script_url = url("https://example.test/app/sw.js");
    let document_url = url("https://example.test/app/page.html");
    let request_url = url("https://example.test/app/data.txt");
    let client_id = ServiceWorkerClientId::from_u64_for_test(7);
    let mut state = service.inner.state.lock();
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
            controlled_client_ids: HashSet::from([client_id]),
        },
    );
    state.live_clients.insert(
        client_id,
        ServiceWorkerClient {
            id: client_id,
            exposed_id: service_worker_exposed_client_id(client_id),
            creation_url: document_url.clone(),
            document_url: document_url.clone(),
            client_type: ServiceWorkerClientType::Window,
            frame_type: ServiceWorkerClientFrameType::TopLevel,
            visibility_state: ServiceWorkerClientVisibilityState::Visible,
            storage_key: ServiceWorkerRegistrationKey::storage_key_for_scope_url(&scope_url),
            secure_context: true,
            execution_ready: true,
            discarded_or_frozen: false,
            document_owner: Some(crate::native_bridge::WindowDocumentOwner::for_test(0)),
            endpoint: ServiceWorkerClientEndpoint::Page(
                crate::page_task_queue::RendererPageServiceWorkerTestHarness::new().sender(),
            ),
            focused: false,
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
            launch_config: test_launch_config(service, &scope_url),
            lifecycle_state: ServiceWorkerVersionLifecycleState::Activated,
            running_state: ServiceWorkerVersionRunningState::Stopped,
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
    state.pending_fetch_jobs.insert(
        event_id,
        ServiceWorkerFetchJob {
            request: {
                let origin = moli_url::WebOrigin::from_url(&document_url);
                let initiator = (document_url).clone();
                moli_fetch::Request::new_browser(
                    "GET",
                    request_url.clone(),
                    None,
                    vec![("accept".to_owned(), "text/plain".to_owned())],
                    origin,
                )
                .with_initiator_url(&initiator)
                .with_request_mode(request_mode)
                .with_credentials_mode(moli_fetch::RequestCredentialsMode::SameOrigin)
                .with_redirect_mode(redirect_mode)
                .with_fetch_priority_hint(None)
            },
            internal_id,
            owner: Some(ServiceWorkerRunOwner::new(version_id, run.clone())),
            cors_preflight_request_headers: Vec::new(),
            client_id,
            resulting_client_id: None,
            destination,
            is_reload: false,
            metadata: Default::default(),
            request_cookie_report: None,
            network_context: AsyncSubresourceNetworkContext {
                frame_id: None,
                request_origin: moli_url::WebOrigin::from_url(&document_url),
                document_url,
                resource_type,
                policy_context: Default::default(),
            },
            completion_tx,
            request_client: test_request_client(service),
            resource_task_runner: test_resource_task_runner(),
            cancel_handle: moli_fetch::FetchCancelHandle::new(),
            navigation_preload_cancel_handle: None,
            streaming_body_source_id: None,
            direct_completion_tx: None,
        },
    );
    request_url
}

fn pop_async_subresource_completion(
    queue: &mut crate::page_task_queue::RendererResourceCompletionTestHarness,
) -> AsyncSubresourceFetchCompletion {
    match queue.pop_next_async_subresource_event() {
        Some(crate::types::AsyncSubresourceFetchEvent::Completion(completion)) => *completion,
        other => panic!("expected async subresource completion, got {other:?}"),
    }
}

fn pop_async_subresource_event(
    queue: &mut crate::page_task_queue::RendererResourceCompletionTestHarness,
) -> AsyncSubresourceFetchEvent {
    match queue.pop_next_async_subresource_event() {
        Some(event) => event,
        other => panic!("expected async subresource event, got {other:?}"),
    }
}

mod responses;
mod security;
