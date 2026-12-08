use super::*;

#[test]
fn response_completion_rejects_error_response() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(26);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        306,
        completion_queue.sender(),
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: None,
            response_type: "error".to_owned(),
            redirected: false,
            status: 0,
            status_text: String::new(),
            headers: Vec::new(),
            body: Vec::new(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 306);
    assert_eq!(completion.response_status_text, None);
    assert!(!completion.skip_fetch_security_validation);
    assert_eq!(
        completion.result.err().as_deref(),
        Some("FetchEvent.respondWith rejected an error Response")
    );
    assert_eq!(
        completion.network_error_text.as_deref(),
        Some(crate::network_host::FAILED_ERROR_TEXT)
    );
}

#[test]
fn response_completion_rejects_cors_response_for_same_origin_request() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(27);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        307,
        completion_queue.sender(),
        moli_fetch::RequestMode::SameOrigin,
        moli_fetch::RequestRedirectMode::Follow,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cross-origin.test/data.txt")),
            response_type: "cors".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: Vec::new(),
            body: Vec::new(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 307);
    assert_eq!(
        completion.result.err().as_deref(),
        Some("FetchEvent.respondWith rejected a cors Response for a same-origin request")
    );
    assert_eq!(
        completion.network_error_text.as_deref(),
        Some(crate::network_host::FAILED_ERROR_TEXT)
    );
    assert!(!completion.skip_fetch_security_validation);
}

#[test]
fn response_completion_rejects_opaque_response_for_non_no_cors_request() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(28);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        308,
        completion_queue.sender(),
        moli_fetch::RequestMode::Cors,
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
    assert_eq!(completion.internal_id, 308);
    assert_eq!(
        completion.result.err().as_deref(),
        Some(
            "FetchEvent.respondWith rejected an opaque Response for a request whose mode is not no-cors"
        )
    );
    assert_eq!(
        completion.network_error_text.as_deref(),
        Some(crate::network_host::FAILED_ERROR_TEXT)
    );
    assert!(!completion.skip_fetch_security_validation);
}

#[test]
fn response_completion_rejects_opaque_response_for_client_request() {
    let service = new_service_worker_runtime_service();
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();

    for (index, destination) in [
        ServiceWorkerRequestDestination::Document,
        ServiceWorkerRequestDestination::Iframe,
        ServiceWorkerRequestDestination::Worker,
        ServiceWorkerRequestDestination::SharedWorker,
    ]
    .into_iter()
    .enumerate()
    {
        let event_id = ServiceWorkerEventId(40 + index as u64);
        let mut completion_queue =
            crate::page_task_queue::RendererResourceCompletionTestHarness::new();
        insert_active_fetch_job_with_modes_and_destination(
            &service,
            event_id,
            version_id,
            &run,
            320 + index as u64,
            completion_queue.sender(),
            moli_fetch::RequestMode::NoCors,
            moli_fetch::RequestRedirectMode::Follow,
            destination,
        );

        service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
                version_id,
                run.clone(),
            ),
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
        assert_eq!(completion.internal_id, 320 + index as u64);
        assert_eq!(
            completion.result.err().as_deref(),
            Some("FetchEvent.respondWith rejected an opaque Response for a client request")
        );
        assert_eq!(
            completion.network_error_text.as_deref(),
            Some(crate::network_host::FAILED_ERROR_TEXT)
        );
        assert!(!completion.skip_fetch_security_validation);
    }
}

#[test]
fn response_completion_rejects_no_cors_service_worker_response_blocked_by_corp() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(50);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        330,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/image.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![
                ("content-type".to_owned(), b"image/png".to_vec()),
                (
                    "cross-origin-resource-policy".to_owned(),
                    b"same-origin".to_vec(),
                ),
            ],
            body: b"blocked".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 330);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    assert!(
        completion
            .result
            .expect_err("CORP should reject")
            .contains("Cross-Origin-Resource-Policy")
    );
}

#[test]
fn response_completion_rejects_no_cors_image_service_worker_response_blocked_by_corp() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(58);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        338,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/image.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![
                ("content-type".to_owned(), b"image/png".to_vec()),
                (
                    "cross-origin-resource-policy".to_owned(),
                    b"same-origin".to_vec(),
                ),
            ],
            body: b"blocked".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 338);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    assert!(
        completion
            .result
            .expect_err("image CORP should reject")
            .contains("Cross-Origin-Resource-Policy")
    );
}

#[test]
fn response_completion_rejects_no_cors_service_worker_response_blocked_by_coep_require_corp() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(53);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        333,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
    );
    {
        let mut state = service.inner.state.lock();
        state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist")
            .network_context
            .policy_context
            .cross_origin_embedder_policy =
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::RequireCorp;
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
            body: b"png".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 333);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    assert!(
        completion
            .result
            .expect_err("COEP require-corp should reject")
            .contains("Cross-Origin-Embedder-Policy")
    );
}

#[test]
fn response_completion_rejects_no_cors_image_service_worker_response_blocked_by_coep_require_corp()
{
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(55);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        335,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist")
            .network_context
            .policy_context
            .cross_origin_embedder_policy =
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::RequireCorp;
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
            body: b"png".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 335);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    assert!(
        completion
            .result
            .expect_err("COEP require-corp should reject image responses")
            .contains("Cross-Origin-Embedder-Policy")
    );
}

#[test]
fn response_completion_allows_no_cors_service_worker_response_with_coep_require_corp_and_corp_cross_origin()
 {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(54);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        334,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
    );
    {
        let mut state = service.inner.state.lock();
        state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist")
            .network_context
            .policy_context
            .cross_origin_embedder_policy =
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::RequireCorp;
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![
                ("content-type".to_owned(), b"image/png".to_vec()),
                (
                    "cross-origin-resource-policy".to_owned(),
                    b"cross-origin".to_vec(),
                ),
            ],
            body: b"png".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 334);
    assert!(completion.skip_fetch_security_validation);
    assert!(completion.result.is_ok());
}

#[test]
fn response_completion_allows_no_cors_image_service_worker_response_with_coep_require_corp_and_corp_cross_origin()
 {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(56);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        336,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist")
            .network_context
            .policy_context
            .cross_origin_embedder_policy =
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::RequireCorp;
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![
                ("content-type".to_owned(), b"image/png".to_vec()),
                (
                    "cross-origin-resource-policy".to_owned(),
                    b"cross-origin".to_vec(),
                ),
            ],
            body: b"png".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 336);
    assert!(completion.skip_fetch_security_validation);
    assert!(completion.result.is_ok());
}

#[test]
fn response_completion_allows_no_cors_service_worker_response_with_coep_credentialless_without_credentials()
 {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(59);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        339,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        let job = state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist");
        job.network_context
            .policy_context
            .cross_origin_embedder_policy =
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::Credentialless;
        job.request.credentials_mode = moli_fetch::RequestCredentialsMode::SameOrigin;
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
            body: b"png".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 339);
    assert!(completion.skip_fetch_security_validation);
    assert!(completion.result.is_ok());
}

#[test]
fn response_completion_rejects_no_cors_service_worker_response_with_coep_credentialless_and_credentials()
 {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(60);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        340,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        let job = state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist");
        job.network_context
            .policy_context
            .cross_origin_embedder_policy =
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::Credentialless;
        job.request.credentials_mode = moli_fetch::RequestCredentialsMode::Include;
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
            body: b"png".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 340);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    let error = completion
        .result
        .expect_err("COEP credentialless should reject credentialed no-cors responses");
    assert!(error.contains("Cross-Origin-Embedder-Policy"));
    assert!(error.contains("credentialless"));
}

#[test]
fn response_completion_rejects_no_cors_image_service_worker_response_blocked_by_dip_require_corp() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(70);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        370,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist")
            .network_context
            .policy_context
            .document_isolation_policy =
            crate::cross_origin_isolation::DocumentIsolationPolicy::IsolateAndRequireCorp;
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
            body: b"png".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 370);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    let error = completion
        .result
        .expect_err("DIP isolate-and-require-corp should reject image responses");
    assert!(error.contains("Document-Isolation-Policy"));
    assert!(error.contains("isolate-and-require-corp"));
}

#[test]
fn response_completion_allows_no_cors_service_worker_response_with_dip_credentialless_without_credentials()
 {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(71);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        371,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        let job = state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist");
        job.network_context.policy_context.document_isolation_policy =
            crate::cross_origin_isolation::DocumentIsolationPolicy::IsolateAndCredentialless;
        job.request.credentials_mode = moli_fetch::RequestCredentialsMode::SameOrigin;
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
            body: b"png".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 371);
    assert!(completion.skip_fetch_security_validation);
    assert!(completion.result.is_ok());
}

#[test]
fn response_completion_rejects_no_cors_service_worker_response_with_dip_credentialless_and_credentials()
 {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(72);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        372,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        let job = state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist");
        job.network_context.policy_context.document_isolation_policy =
            crate::cross_origin_isolation::DocumentIsolationPolicy::IsolateAndCredentialless;
        job.request.credentials_mode = moli_fetch::RequestCredentialsMode::Include;
    }

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
            body: b"png".to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 372);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    let error = completion
        .result
        .expect_err("DIP isolate-and-credentialless should reject credentialed responses");
    assert!(error.contains("Document-Isolation-Policy"));
    assert!(error.contains("isolate-and-credentialless"));
}

#[test]
fn stream_start_rejects_no_cors_service_worker_response_blocked_by_coep_require_corp() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(57);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let body_source_id = 107;
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        337,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist")
            .network_context
            .policy_context
            .cross_origin_embedder_policy =
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::RequireCorp;
    }

    service.finish_fetch_stream_started(ServiceWorkerFetchStreamStarted {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        body_source_id,
        response_head: MaterializedServiceWorkerFetchResponseHead {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
        },
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 337);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    assert!(
        completion
            .result
            .expect_err("COEP require-corp should reject before stream chunks")
            .contains("Cross-Origin-Embedder-Policy")
    );

    service.finish_fetch_stream_chunk(ServiceWorkerFetchStreamChunk {
        event_id,
        body_source_id,
        bytes: b"late".to_vec(),
    });
    assert!(!completion_queue.has_ready_completion());
}

#[test]
fn stream_start_rejects_no_cors_service_worker_response_blocked_by_coep_credentialless_credentials()
{
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(61);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let body_source_id = 108;
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        341,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        let job = state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist");
        job.network_context
            .policy_context
            .cross_origin_embedder_policy =
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::Credentialless;
        job.request.credentials_mode = moli_fetch::RequestCredentialsMode::Include;
    }

    service.finish_fetch_stream_started(ServiceWorkerFetchStreamStarted {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        body_source_id,
        response_head: MaterializedServiceWorkerFetchResponseHead {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
        },
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 341);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    let error = completion
        .result
        .expect_err("COEP credentialless should reject before stream chunks");
    assert!(error.contains("Cross-Origin-Embedder-Policy"));
    assert!(error.contains("credentialless"));

    service.finish_fetch_stream_chunk(ServiceWorkerFetchStreamChunk {
        event_id,
        body_source_id,
        bytes: b"late".to_vec(),
    });
    assert!(!completion_queue.has_ready_completion());
}

#[test]
fn stream_start_rejects_no_cors_service_worker_response_blocked_by_dip_credentialless_credentials()
{
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(73);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let body_source_id = 109;
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes_and_resource_type(
        &service,
        event_id,
        version_id,
        &run,
        373,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
        crate::types::SubresourceResourceType::Image,
    );
    {
        let mut state = service.inner.state.lock();
        let job = state
            .pending_fetch_jobs
            .get_mut(&event_id)
            .expect("pending fetch job should exist");
        job.network_context.policy_context.document_isolation_policy =
            crate::cross_origin_isolation::DocumentIsolationPolicy::IsolateAndCredentialless;
        job.request.credentials_mode = moli_fetch::RequestCredentialsMode::Include;
    }

    service.finish_fetch_stream_started(ServiceWorkerFetchStreamStarted {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        body_source_id,
        response_head: MaterializedServiceWorkerFetchResponseHead {
            final_url: Some(url("https://cdn.example.test/app/pixel.png")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            headers: vec![("content-type".to_owned(), b"image/png".to_vec())],
        },
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 373);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    let error = completion
        .result
        .expect_err("DIP isolate-and-credentialless should reject before stream chunks");
    assert!(error.contains("Document-Isolation-Policy"));
    assert!(error.contains("isolate-and-credentialless"));

    service.finish_fetch_stream_chunk(ServiceWorkerFetchStreamChunk {
        event_id,
        body_source_id,
        bytes: b"late".to_vec(),
    });
    assert!(!completion_queue.has_ready_completion());
}

#[test]
fn response_completion_rejects_no_cors_service_worker_response_blocked_by_orb() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(51);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        331,
        completion_queue.sender(),
        moli_fetch::RequestMode::NoCors,
        moli_fetch::RequestRedirectMode::Follow,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/data.json")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![("content-type".to_owned(), b"application/json".to_vec())],
            body: br#"{"secret":true}"#.to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 331);
    assert_eq!(completion.response_status_text, None);
    assert_eq!(completion.response_filter, None);
    assert!(!completion.skip_fetch_security_validation);
    assert!(
        completion
            .result
            .expect_err("ORB should reject")
            .contains("OpaqueResponseBlocking")
    );
}

#[test]
fn response_completion_does_not_reapply_cors_to_service_worker_response() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(52);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        332,
        completion_queue.sender(),
        moli_fetch::RequestMode::Cors,
        moli_fetch::RequestRedirectMode::Follow,
    );

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Response(ServiceWorkerFetchResponse {
            final_url: Some(url("https://cdn.example.test/app/data.json")),
            response_type: "default".to_owned(),
            redirected: false,
            status: 200,
            status_text: "OK".to_owned(),
            headers: vec![("content-type".to_owned(), b"application/json".to_vec())],
            body: br#"{"visible":true}"#.to_vec(),
        }),
    });

    let completion = pop_async_subresource_completion(&mut completion_queue);
    assert_eq!(completion.internal_id, 332);
    assert!(completion.skip_fetch_security_validation);
    assert_eq!(completion.response_filter, None);
    let response = completion
        .result
        .expect("Service Worker response should not need ACAO");
    assert_eq!(response.status, 200);
    assert_eq!(response.body_text(), r#"{"visible":true}"#);
}

#[test]
fn response_completion_rejects_opaqueredirect_response_for_non_manual_request() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(29);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job_with_modes(
        &service,
        event_id,
        version_id,
        &run,
        309,
        completion_queue.sender(),
        moli_fetch::RequestMode::Cors,
        moli_fetch::RequestRedirectMode::Follow,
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
    assert_eq!(completion.internal_id, 309);
    assert_eq!(
        completion.result.err().as_deref(),
        Some(
            "FetchEvent.respondWith rejected an opaqueredirect Response for a request whose redirect mode is not manual"
        )
    );
    assert_eq!(
        completion.network_error_text.as_deref(),
        Some(crate::network_host::FAILED_ERROR_TEXT)
    );
    assert!(!completion.skip_fetch_security_validation);
}

#[test]
fn direct_fallback_does_not_start_a_second_resource_dispatch() {
    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(22);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let mut completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        302,
        completion_queue.sender(),
    );
    let (direct_completion_tx, mut direct_completion_rx) = tokio::sync::oneshot::channel();
    service
        .inner
        .state
        .lock()
        .pending_fetch_jobs
        .get_mut(&event_id)
        .expect("active fetch job")
        .direct_completion_tx = Some(direct_completion_tx);

    service.finish_fetch_event_completed(ServiceWorkerFetchCompletion {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
        result: ServiceWorkerFetchResult::Fallback,
    });

    expect_direct_fetch_fallback(&mut direct_completion_rx);
    assert!(!completion_queue.has_ready_completion());
}

#[test]
fn network_fallback_uses_the_captured_runner_without_an_ambient_runtime() {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind fallback server");
    let address = listener.local_addr().expect("fallback server address");
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept fallback request");
        let mut request = [0_u8; 4096];
        let _ = stream.read(&mut request).expect("read fallback request");
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nfallback")
            .expect("write fallback response");
    });

    let service = new_service_worker_runtime_service();
    let event_id = ServiceWorkerEventId(22);
    let version_id = ServiceWorkerVersionId(1);
    let run = RendererServiceWorkerRunIdentity::fresh();
    let completion_queue = crate::page_task_queue::RendererResourceCompletionTestHarness::new();
    insert_active_fetch_job(
        &service,
        event_id,
        version_id,
        &run,
        302,
        completion_queue.sender(),
    );
    let (direct_completion_tx, direct_completion_rx) = tokio::sync::oneshot::channel();
    let mut job = service
        .inner
        .state
        .lock()
        .pending_fetch_jobs
        .remove(&event_id)
        .expect("active fetch job");
    job.request.url =
        Url::parse(&format!("http://{address}/fallback")).expect("fallback request URL");
    job.network_context.document_url =
        Url::parse(&format!("http://{address}/page")).expect("fallback document URL");
    job.network_context.request_origin = (&job.network_context.document_url).into();
    job.request = job
        .request
        .with_initiator_url(&job.network_context.document_url)
        .with_request_origin(job.network_context.request_origin.clone());
    job.request.record_redirect(moli_fetch::RedirectInfo {
        source: moli_fetch::RedirectSource::ServiceWorker,
        from_url: job.network_context.document_url.clone(),
        to_url: job.request.url.clone(),
        status: 302,
        headers: Vec::new(),
        network_extra_info_available: false,
        request_extra_info: None,
        response_extra_info: None,
        redirect_has_extra_info: false,
        request_cookie_report: None,
        cookie_set_reports: Vec::new(),
        from_cache: false,
        negotiated_http_version: None,
    });
    job.direct_completion_tx = Some(direct_completion_tx);

    // This test intentionally calls from a plain test thread. The
    // fallback must use the runner captured by the original resource
    // authority rather than trying to discover an ambient Tokio runtime.
    service.dispatch_fetch_fallback(job);

    let result = direct_completion_rx
        .blocking_recv()
        .expect("network fallback completion");
    let ServiceWorkerDirectFetchResult::Response(response) = result else {
        panic!("expected network fallback response, got {result:?}");
    };
    assert_eq!(response.response.status, 200);
    assert_eq!(response.response.body_text(), "fallback");
    server.join().expect("fallback server should finish");
}
