use super::*;

#[test]
fn event_source_network_fallback_preserves_long_lived_request_metadata() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(30);
    let completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        ServiceWorkerVersionId(1),
        &RendererServiceWorkerRunIdentity::fresh(),
        310,
        completion_queue.sender(),
        moli_fetch::RequestMode::Cors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::EventSource,
    );
    let job = service
        .inner
        .state
        .lock()
        .pending_fetch_jobs
        .remove(&event_id)
        .expect("EventSource service worker fetch job");

    let request = service_worker_network_fallback_request_for_job(&job);
    assert_eq!(
        request.browser_request_metadata(),
        Some(moli_fetch::BrowserRequestMetadata::EventSource)
    );
    assert_eq!(request.cache_mode(), moli_fetch::RequestCacheMode::NoStore);
}

#[test]
fn response_completion_projects_service_worker_response_to_subresource_queue() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(21);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    let request_url = insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        301,
        completion_queue.sender(),
    );
    let final_url = url("https://example.test/app/final.txt");

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(final_url.clone()),
            response_type: "default".to_owned(),
            redirected: false,
            status: 202,
            status_text: "Accepted".to_owned(),
            headers: vec![("content-type".to_owned(), b"text/plain".to_vec())],
            body: b"service-worker-body".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 301);
    assert_eq!(completion.request_url, request_url);
    assert_eq!(completion.request_method, "GET");
    assert_eq!(completion.response_status_text.as_deref(), Some("Accepted"));
    assert!(completion.skip_fetch_security_validation);
    assert_eq!(completion.response_filter, None);
    let response = completion
        .result
        .expect("service worker response should resolve");
    assert_eq!(response.final_url, final_url);
    assert_eq!(response.status, 202);
    assert!(!response.redirected);
    assert_eq!(
        response.headers,
        vec![("content-type".to_owned(), b"text/plain".to_vec())]
    );
    assert_eq!(response.body_text(), "service-worker-body");
}

#[test]
fn streaming_fetch_events_project_to_subresource_stream_queue() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(211);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let body_source_id = 77;
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    let request_url = insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        301,
        completion_queue.sender(),
    );
    let final_url = url("https://example.test/app/final.txt");

    service.finish_fetch_stream_started(ServiceWorkerFetchStreamStarted {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run.clone()),
        body_source_id,
        response_head: MaterializedServiceWorkerFetchResponseHead {
            final_url: Some(final_url.clone()),
            response_type: "default".to_owned(),
            redirected: false,
            status: 202,
            headers: vec![("content-type".to_owned(), b"text/plain".to_vec())],
        },
    });

    match pop_async_subresource_event(&mut completion_queue) {
        AsyncSubresourceFetchEvent::StreamingStarted(started) => {
            assert_eq!(started.internal_id, 301);
            assert_eq!(started.request_url, request_url);
            assert_eq!(started.body_source_id, body_source_id);
            assert_eq!(started.head.final_url, final_url);
            assert_eq!(started.head.status, 202);
        }
        other => panic!("expected streaming start, got {other:?}"),
    }

    service.finish_fetch_stream_chunk(ServiceWorkerFetchStreamChunk {
        event_id,
        body_source_id,
        bytes: b"AB".to_vec(),
    });

    match pop_async_subresource_event(&mut completion_queue) {
        AsyncSubresourceFetchEvent::StreamingChunk(chunk) => {
            assert_eq!(chunk.body_source_id, body_source_id);
            assert_eq!(chunk.bytes, b"AB".to_vec());
        }
        other => panic!("expected streaming chunk, got {other:?}"),
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(final_url),
            response_type: "default".to_owned(),
            redirected: false,
            status: 202,
            status_text: "Accepted".to_owned(),
            headers: vec![("content-type".to_owned(), b"text/plain".to_vec())],
            body: b"AB".to_vec(),
        }),
    });

    match pop_async_subresource_event(&mut completion_queue) {
        AsyncSubresourceFetchEvent::StreamingFinished(finished) => {
            assert_eq!(finished.internal_id, 301);
            assert_eq!(finished.body_source_id, body_source_id);
            assert_eq!(finished.result, Ok(()));
        }
        other => panic!("expected streaming finish, got {other:?}"),
    }
}

#[test]
fn streaming_fetch_failure_projects_to_subresource_stream_error() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(212);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let body_source_id = 78;
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        302,
        completion_queue.sender(),
    );
    let final_url = url("https://example.test/app/stream.txt");

    service.finish_fetch_stream_started(ServiceWorkerFetchStreamStarted {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run.clone()),
        body_source_id,
        response_head: MaterializedServiceWorkerFetchResponseHead {
            final_url: Some(final_url),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            headers: vec![("content-type".to_owned(), b"text/plain".to_vec())],
        },
    });
    match pop_async_subresource_event(&mut completion_queue) {
        AsyncSubresourceFetchEvent::StreamingStarted(started) => {
            assert_eq!(started.internal_id, 302);
            assert_eq!(started.body_source_id, body_source_id);
        }
        other => panic!("expected streaming start, got {other:?}"),
    }

    service.finish_fetch_stream_chunk(ServiceWorkerFetchStreamChunk {
        event_id,
        body_source_id,
        bytes: b"partial".to_vec(),
    });
    match pop_async_subresource_event(&mut completion_queue) {
        AsyncSubresourceFetchEvent::StreamingChunk(chunk) => {
            assert_eq!(chunk.body_source_id, body_source_id);
            assert_eq!(chunk.bytes, b"partial".to_vec());
        }
        other => panic!("expected streaming chunk, got {other:?}"),
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Failure(
            "FetchEvent.respondWith stream aborted".to_owned(),
        ),
    });

    match pop_async_subresource_event(&mut completion_queue) {
        AsyncSubresourceFetchEvent::StreamingFinished(finished) => {
            assert_eq!(finished.internal_id, 302);
            assert_eq!(finished.body_source_id, body_source_id);
            assert_eq!(
                finished.result,
                Err("FetchEvent.respondWith stream aborted".to_owned())
            );
        }
        other => panic!("expected streaming finish error, got {other:?}"),
    }
}

#[test]
fn response_completion_projects_opaque_response_filter_to_subresource_queue() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(35);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        315,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: None,
            response_type: "opaque".to_owned(),
            redirected: false,
            status: 0,
            status_text: String::new(),
            headers: Vec::new(),
            body: Vec::new(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 315);
    assert_eq!(
        completion.response_filter,
        Some(AsyncSubresourceFetchResponseFilter::Opaque)
    );
    let response = completion
        .result
        .expect("no-cors opaque response should resolve");
    assert_eq!(response.status, 0);
}

#[test]
fn response_completion_projects_opaqueredirect_response_filter_to_subresource_queue() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(36);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        316,
        completion_queue.sender(),
        moli_fetch::RequestMode::Cors,
        moli_fetch::RequestRedirectMode::Manual,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: None,
            response_type: "opaqueredirect".to_owned(),
            redirected: false,
            status: 0,
            status_text: String::new(),
            headers: Vec::new(),
            body: Vec::new(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 316);
    assert_eq!(
        completion.response_filter,
        Some(AsyncSubresourceFetchResponseFilter::OpaqueRedirect)
    );
    let response = completion
        .result
        .expect("manual opaqueredirect response should resolve");
    assert_eq!(response.status, 0);
}

#[test]
fn response_completion_projects_redirected_service_worker_response() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(24);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        304,
        completion_queue.sender(),
    );
    let final_url = url("https://example.test/app/redirect-final.txt");

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(final_url.clone()),
            response_type: "default".to_owned(),
            redirected: true,
            status: 200,
            status_text: "OK".to_owned(),
            headers: Vec::new(),
            body: b"redirected-body".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 304);
    let response = completion
        .result
        .expect("follow redirect mode should accept redirected response");
    assert_eq!(response.final_url, final_url);
    assert!(response.redirected);
    assert!(response.redirect_chain.is_empty());
    assert_eq!(response.body_text(), "redirected-body");
}

#[test]
fn response_completion_rejects_redirected_response_for_non_follow_request() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(25);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_redirect_mode(
        &service,
        event_id,
        version_id,
        &run,
        305,
        completion_queue.sender(),
        moli_fetch::RequestRedirectMode::Manual,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://example.test/app/manual-final.txt")),
            response_type: "default".to_owned(),
            redirected: true,
            status: 200,
            status_text: "OK".to_owned(),
            headers: Vec::new(),
            body: b"manual-redirected-body".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 305);
    assert_eq!(completion.response_status_text, None);
    assert!(!completion.skip_fetch_security_validation);
    assert_eq!(
        completion.result.err().as_deref(),
        Some(
            "FetchEvent.respondWith rejected a redirected Response for a request whose redirect mode is not follow"
        )
    );
    assert_eq!(
        completion.network_error_text.as_deref(),
        Some(crate::network_host::FAILED_ERROR_TEXT)
    );
}

#[test]
fn response_completion_rejects_redirect_response_for_error_request() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(30);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_redirect_mode(
        &service,
        event_id,
        version_id,
        &run,
        310,
        completion_queue.sender(),
        moli_fetch::RequestRedirectMode::Error,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: None,
            response_type: "default".to_owned(),
            redirected: false,
            status: 302,
            status_text: "Found".to_owned(),
            headers: vec![(
                "location".to_owned(),
                b"https://example.test/redirected.txt".to_vec(),
            )],
            body: Vec::new(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 310);
    assert_eq!(
        completion.result.err().as_deref(),
        Some(
            "FetchEvent.respondWith rejected a redirect Response for a request whose redirect mode is error: https://example.test/redirected.txt"
        )
    );
    assert_eq!(
        completion.network_error_text.as_deref(),
        Some(crate::network_host::FAILED_ERROR_TEXT)
    );
    assert!(!completion.skip_fetch_security_validation);
}

#[test]
fn response_completion_maps_respond_with_promise_rejection_to_failed_network_error() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(33);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        313,
        completion_queue.sender(),
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Failure(
            "FetchEvent.respondWith promise rejected: Error: fetch-boom".to_owned(),
        ),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 313);
    assert_eq!(
        completion.result.err().as_deref(),
        Some("FetchEvent.respondWith promise rejected: Error: fetch-boom")
    );
    assert_eq!(
        completion.network_error_text.as_deref(),
        Some(crate::network_host::FAILED_ERROR_TEXT)
    );
    assert!(!completion.skip_fetch_security_validation);
}

#[test]
fn response_completion_leaves_generic_fetch_failure_network_error_unspecified() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(34);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        314,
        completion_queue.sender(),
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Failure(
            "service worker fetch dispatch failed: worker is not running".to_owned(),
        ),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 314);
    assert_eq!(
        completion.result.err().as_deref(),
        Some("service worker fetch dispatch failed: worker is not running")
    );
    assert_eq!(completion.network_error_text, None);
    assert!(!completion.skip_fetch_security_validation);
}

#[test]
fn response_completion_preserves_redirect_response_for_manual_request() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(31);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    let request_url = insert_active_fetch_job_with_redirect_mode(
        &service,
        event_id,
        version_id,
        &run,
        311,
        completion_queue.sender(),
        moli_fetch::RequestRedirectMode::Manual,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: None,
            response_type: "default".to_owned(),
            redirected: false,
            status: 302,
            status_text: "Found".to_owned(),
            headers: vec![("location".to_owned(), b"/manual-target.txt".to_vec())],
            body: Vec::new(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 311);
    assert!(completion.skip_fetch_security_validation);
    assert_eq!(
        completion.response_filter,
        Some(AsyncSubresourceFetchResponseFilter::OpaqueRedirect)
    );
    let response = completion
        .result
        .expect("manual redirect response should be delivered");
    assert_eq!(response.final_url, request_url);
    assert_eq!(response.status, 302);
    assert!(!response.redirected);
    assert!(response.redirect_chain.is_empty());
    assert_eq!(
        response.headers,
        vec![("location".to_owned(), b"/manual-target.txt".to_vec())]
    );
}

#[test]
fn response_completion_follows_redirect_response_by_dispatching_next_fetch_event() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(32);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        312,
        completion_queue.sender(),
    );
    {
        let mut state = service.inner.state.lock();
        let version = state.versions.get_mut(&version_id).unwrap();
        version.running_state = ServiceWorkerVersionRunningState::Starting {
            host: RendererServiceWorkerHost::new_loading(&ServiceWorkerRunOwner::new(
                version_id,
                run.clone(),
            )),
        };
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: None,
            response_type: "default".to_owned(),
            redirected: false,
            status: 302,
            status_text: "Found".to_owned(),
            headers: vec![(
                "Location".to_owned(),
                b"https://example.test/app/next.txt".to_vec(),
            )],
            body: Vec::new(),
        }),
    });

    assert!(
        !completion_queue.has_ready_completion(),
        "follow redirect should not complete the original fetch yet"
    );
    let state = service.inner.state.lock();
    let version = state.versions.get(&version_id).unwrap();
    assert_eq!(version.pending_start_events.len(), 1);
    let ServiceWorkerPendingStartEvent::Fetch(event) = &version.pending_start_events[0] else {
        panic!("expected redirected fetch event");
    };
    assert_eq!(event.request.url, url("https://example.test/app/next.txt"));
    let redirected_job = state
        .pending_fetch_jobs
        .get(&event.event_id)
        .expect("redirected fetch job should be pending");
    assert_eq!(redirected_job.internal_id, 312);
    assert_eq!(
        redirected_job.request.url,
        url("https://example.test/app/next.txt")
    );
    assert_eq!(redirected_job.request.redirect_count(), 1);
    assert_eq!(redirected_job.request.redirect_chain().len(), 1);
    assert_eq!(
        redirected_job.request.redirect_chain()[0].source,
        moli_fetch::RedirectSource::ServiceWorker
    );
    assert_eq!(
        redirected_job.request.redirect_chain()[0].from_url,
        url("https://example.test/app/data.txt")
    );
    assert_eq!(
        redirected_job.request.redirect_chain()[0].to_url,
        url("https://example.test/app/next.txt")
    );
}

#[test]
fn synthetic_redirect_follow_rewrites_job_and_records_redirect_chain() {
    let service = new_service_worker_runtime_service();
    let completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    let request_url = url("https://example.test/app/post");
    let mut job = ServiceWorkerFetchJob {
        request: {
            let origin = moli_url::WebOrigin::from_url(&request_url);
            let initiator = request_url.clone();
            moli_fetch::Request::new_browser(
                "POST",
                request_url.clone(),
                Some(b"payload".to_vec()),
                vec![
                    ("content-type".to_owned(), "text/plain".to_owned()),
                    ("x-keep".to_owned(), "yes".to_owned()),
                ],
                origin,
            )
            .with_initiator_url(&initiator)
            .with_request_mode(moli_fetch::RequestMode::Cors)
            .with_credentials_mode(moli_fetch::RequestCredentialsMode::SameOrigin)
            .with_redirect_mode(moli_fetch::RequestRedirectMode::Follow)
            .with_fetch_priority_hint(None)
        },
        internal_id: 312,
        owner: Some(ServiceWorkerRunOwner::fresh(ServiceWorkerVersionId(1))),
        cors_preflight_request_headers: Vec::new(),
        client_id: ServiceWorkerClientId::from_u64_for_test(0),
        resulting_client_id: None,
        destination: ServiceWorkerRequestDestination::Empty,
        is_reload: false,
        metadata: Default::default(),
        request_cookie_report: None,
        network_context: AsyncSubresourceNetworkContext {
            frame_id: None,
            request_origin: moli_url::WebOrigin::from_url(&request_url),
            document_url: request_url.clone(),
            resource_type: crate::types::SubresourceResourceType::Fetch,
            policy_context: Default::default(),
        },
        completion_tx: completion_queue.sender(),
        request_client: test_request_client(&service),
        resource_task_runner: test_resource_task_runner(),
        cancel_handle: moli_fetch::FetchCancelHandle::new(),
        navigation_preload_cancel_handle: None,
        streaming_body_source_id: None,
        direct_completion_tx: None,
    };
    let origin = moli_url::WebOrigin::from_url(&url("https://initiator.test/"));
    job.request = job
        .request
        .with_request_origin(origin.clone())
        .with_cache_mode(moli_fetch::RequestCacheMode::Validate)
        .with_network_partition_key(Some("partition".to_owned()))
        .without_inferred_referrer()
        .with_fetch_priority_hint(Some(moli_fetch::FetchPriorityHint::High));
    let response = ServiceWorkerFetchResponse {
        final_url: Some(request_url.clone()),
        response_type: "default".to_owned(),
        redirected: false,
        status: 303,
        status_text: "See Other".to_owned(),
        headers: vec![("Location".to_owned(), b"next".to_vec())],
        body: Vec::new(),
    };
    let next_url = service_worker_redirect_target(&job, &response)
        .expect("redirect target should resolve")
        .expect("redirect target should be present");

    apply_service_worker_synthetic_redirect(&mut job, response, next_url.clone())
        .expect("synthetic redirect should apply");

    assert_eq!(next_url, url("https://example.test/app/next"));
    assert_eq!(job.request.url, next_url);
    assert_eq!(job.request.method, "GET");
    assert_eq!(request_body_text(&job.request.body), None);
    assert_eq!(job.request.body, None);
    assert_eq!(
        job.request.request_headers.clone(),
        vec![("x-keep".to_owned(), "yes".to_owned())].into()
    );
    assert_eq!(
        job.cors_preflight_request_headers,
        job.request.request_headers.to_byte_strings()
    );
    assert_eq!(job.request.redirect_count(), 1);
    assert_eq!(job.request.redirect_chain().len(), 1);
    assert_eq!(job.request.redirect_chain()[0].from_url, request_url);
    assert_eq!(job.request.redirect_chain()[0].to_url, next_url);
    assert_eq!(job.request.redirect_chain()[0].status, 303);

    let fallback = service_worker_network_fallback_request_for_job(&job);
    assert_eq!(fallback.url, next_url);
    assert_eq!(fallback.method, "GET");
    assert_eq!(fallback.body, None);
    assert_eq!(fallback.request_headers, job.request.request_headers);
    assert!(fallback.browser_origin().unwrap().same_origin(&origin));
    assert_eq!(
        fallback.cache_mode(),
        moli_fetch::RequestCacheMode::Validate
    );
    assert_eq!(fallback.network_partition_key(), Some("partition"));
    assert!(!fallback.infers_referrer_from_initiator());
    assert_eq!(
        fallback.priority_hints.fetch_priority,
        Some(moli_fetch::FetchPriorityHint::High)
    );
    assert_eq!(fallback.redirect_count(), 1);
}

#[test]
fn response_completion_rejects_generated_relative_redirect_for_follow_request() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(33);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        333,
        completion_queue.sender(),
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: None,
            response_type: "default".to_owned(),
            redirected: false,
            status: 302,
            status_text: "Found".to_owned(),
            headers: vec![("Location".to_owned(), b"relative-target.txt".to_vec())],
            body: Vec::new(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 333);
    assert_eq!(
        completion.result.err().as_deref(),
        Some(
            "failed to resolve redirect location `relative-target.txt` for a generated response without a response URL"
        )
    );
    assert_eq!(
        completion.network_error_text.as_deref(),
        Some(crate::network_host::FAILED_ERROR_TEXT)
    );
    assert!(!completion.skip_fetch_security_validation);
}

#[test]
fn response_completion_resolves_relative_redirect_against_fetched_response_url() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(37);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    let request_url = insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        337,
        completion_queue.sender(),
    );
    let response_url = url("https://redirect-source.test/resources/redirect.py");

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(response_url.clone()),
            response_type: "default".to_owned(),
            redirected: false,
            status: 302,
            status_text: "Found".to_owned(),
            headers: vec![("Location".to_owned(), b"blank.html".to_vec())],
            body: Vec::new(),
        }),
    });

    assert_eq!(request_url.as_str(), "https://example.test/app/data.txt");
    assert!(
        !completion_queue.has_ready_completion(),
        "follow redirect should not complete the original fetch yet"
    );
    let state = service.inner.state.lock();
    let version = state.versions.get(&version_id).unwrap();
    assert_eq!(version.pending_start_events.len(), 1);
    let ServiceWorkerPendingStartEvent::Fetch(event) = &version.pending_start_events[0] else {
        panic!("expected redirected fetch event");
    };
    assert_eq!(
        event.request.url,
        url("https://redirect-source.test/resources/blank.html")
    );
    let redirected_job = state
        .pending_fetch_jobs
        .get(&event.event_id)
        .expect("redirected fetch job should be pending");
    assert_eq!(redirected_job.internal_id, 337);
    assert_eq!(
        redirected_job.request.url,
        url("https://redirect-source.test/resources/blank.html")
    );
    assert_eq!(redirected_job.request.redirect_count(), 1);
    assert_eq!(redirected_job.request.redirect_chain().len(), 1);
    assert_eq!(
        redirected_job.request.redirect_chain()[0].from_url,
        response_url
    );
    assert_eq!(
        redirected_job.request.redirect_chain()[0].to_url,
        url("https://redirect-source.test/resources/blank.html")
    );
}
