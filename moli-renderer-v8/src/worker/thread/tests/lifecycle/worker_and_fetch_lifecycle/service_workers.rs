use super::*;

#[tokio::test]
async fn service_worker_install_wait_until_resolution_completes_lifecycle_event() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("install", event => {
            event.waitUntil(Promise.resolve().then(() => "ok"));
        });
        "#,
    );

    let completion = dispatch_service_worker_lifecycle_event_for_test(
        &mut handle,
        ServiceWorkerLifecycleEventKind::Install,
        1,
    )
    .await;

    assert_eq!(
        completion.event_id,
        ServiceWorkerEventId::from_u64_for_worker(1)
    );
    assert_eq!(
        completion.owner.version_id(),
        ServiceWorkerVersionId::from_u64_for_test(1)
    );
    assert_eq!(completion.kind, ServiceWorkerLifecycleEventKind::Install);
    assert_eq!(completion.result, Ok(()));
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_event_preload_response_resolves_undefined_without_preload() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.respondWith((async () => {
                const promise = event.preloadResponse;
                const value = await promise;
                return new Response(JSON.stringify({
                    hasPromise: promise instanceof Promise,
                    samePromise: promise === event.preloadResponse,
                    valueType: typeof value,
                    isUndefined: value === undefined
                }), { status: 209 });
            })());
        });
        "#,
    );

    let completion = dispatch_service_worker_fetch_event_for_test(&mut handle, 137).await;
    let ServiceWorkerFetchResult::Response(response) = completion.result else {
        panic!("expected preloadResponse probe response, got {completion:?}");
    };
    assert_eq!(response.status, 209);
    assert_eq!(
        String::from_utf8(response.body).expect("preloadResponse body should be UTF-8"),
        r#"{"hasPromise":true,"samePromise":true,"valueType":"undefined","isUndefined":true}"#
    );
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_event_preload_response_resolves_network_response() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.respondWith((async () => {
                const response = await event.preloadResponse;
                return new Response(JSON.stringify({
                    hasResponse: response instanceof Response,
                    status: response.status,
                    type: response.type,
                    url: response.url,
                    header: response.headers.get("x-preload"),
                    body: await response.text()
                }), { status: 210 });
            })());
        });
        "#,
    );

    let event_id = ServiceWorkerEventId::from_u64_for_worker(138);
    let run = crate::runtime::RendererServiceWorkerRunIdentity::fresh();
    let request_url = url::Url::parse("https://example.test/app/navigation.html")
        .expect("navigation preload request URL");
    let mut request = service_worker_fetch_request_for_test();
    request.url = request_url.clone();
    request.destination = ServiceWorkerRequestDestination::Document;
    request.request_mode = moli_fetch::RequestMode::Navigate;
    handle.dispatch_service_worker_fetch_event(ServiceWorkerFetchEvent {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
            ServiceWorkerVersionId::from_u64_for_test(1),
            run.clone(),
        ),
        request,
        navigation_preload_sent: true,
    });
    let body_source_id = 901;
    handle.start_service_worker_navigation_preload_response(
        ServiceWorkerNavigationPreloadResponseStarted {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
                ServiceWorkerVersionId::from_u64_for_test(1),
                run.clone(),
            ),
            request_url,
            request_method: "GET".to_owned(),
            request_mode: moli_fetch::RequestMode::Navigate,
            body_source_id,
            response_head: MaterializedServiceWorkerFetchResponseHead {
                final_url: Some(
                    url::Url::parse("https://example.test/app/navigation.html")
                        .expect("navigation preload response URL"),
                ),
                response_type: "default".to_owned(),
                redirected: false,
                status: 202,
                headers: vec![("x-preload".to_owned(), b"yes".to_vec())],
            },
        },
    );
    handle.enqueue_service_worker_navigation_preload_chunk(
        ServiceWorkerNavigationPreloadStreamChunk {
            event_id,
            body_source_id,
            bytes: b"preloaded-".to_vec(),
        },
    );
    handle.enqueue_service_worker_navigation_preload_chunk(
        ServiceWorkerNavigationPreloadStreamChunk {
            event_id,
            body_source_id,
            bytes: b"body".to_vec(),
        },
    );
    handle.finish_service_worker_navigation_preload_stream(
        ServiceWorkerNavigationPreloadStreamFinished {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
                ServiceWorkerVersionId::from_u64_for_test(1),
                run.clone(),
            ),
            body_source_id,
            result: Ok(()),
        },
    );

    let completion = loop {
        let message = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out waiting for preloadResponse network response")
            .expect("service worker channel closed");
        match message {
            WorkerToParentMessage::ServiceWorkerFetchCompleted(completion) => break completion,
            WorkerToParentMessage::Error { message, .. } => {
                panic!("unexpected service worker error: {message}");
            }
            _ => {}
        }
    };
    let ServiceWorkerFetchResult::Response(response) = completion.result else {
        panic!("expected preloadResponse network probe response, got {completion:?}");
    };
    assert_eq!(response.status, 210);
    assert_eq!(
        String::from_utf8(response.body).expect("preloadResponse probe body should be UTF-8"),
        r#"{"hasResponse":true,"status":202,"type":"basic","url":"https://example.test/app/navigation.html","header":"yes","body":"preloaded-body"}"#
    );
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_event_preload_response_opaqueredirect_exposes_request_url() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.respondWith((async () => {
                const response = await event.preloadResponse;
                return new Response(JSON.stringify({
                    hasResponse: response instanceof Response,
                    status: response.status,
                    type: response.type,
                    url: response.url,
                    ok: response.ok,
                    statusText: response.statusText,
                    redirected: response.redirected,
                    bodyIsNull: response.body === null,
                    headers: Array.from(response.headers)
                }), { status: 214 });
            })());
        });
        "#,
    );

    let event_id = ServiceWorkerEventId::from_u64_for_worker(142);
    let run = crate::runtime::RendererServiceWorkerRunIdentity::fresh();
    let request_url = url::Url::parse("https://example.test/app/preload-redirect.html")
        .expect("navigation preload redirect request URL");
    let mut request = service_worker_fetch_request_for_test();
    request.url = request_url.clone();
    request.destination = ServiceWorkerRequestDestination::Document;
    request.request_mode = moli_fetch::RequestMode::Navigate;
    handle.dispatch_service_worker_fetch_event(ServiceWorkerFetchEvent {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
            ServiceWorkerVersionId::from_u64_for_test(1),
            run.clone(),
        ),
        request,
        navigation_preload_sent: true,
    });
    let body_source_id = 904;
    handle.start_service_worker_navigation_preload_response(
        ServiceWorkerNavigationPreloadResponseStarted {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
                ServiceWorkerVersionId::from_u64_for_test(1),
                run.clone(),
            ),
            request_url: request_url.clone(),
            request_method: "GET".to_owned(),
            request_mode: moli_fetch::RequestMode::Navigate,
            body_source_id,
            response_head: MaterializedServiceWorkerFetchResponseHead {
                final_url: Some(request_url),
                response_type: "default".to_owned(),
                redirected: false,
                status: 302,
                headers: vec![("location".to_owned(), b"/app/final.html".to_vec())],
            },
        },
    );
    handle.finish_service_worker_navigation_preload_stream(
        ServiceWorkerNavigationPreloadStreamFinished {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
                ServiceWorkerVersionId::from_u64_for_test(1),
                run.clone(),
            ),
            body_source_id,
            result: Ok(()),
        },
    );

    let completion = loop {
        let message = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out waiting for preloadResponse opaqueredirect probe")
            .expect("service worker channel closed");
        match message {
            WorkerToParentMessage::ServiceWorkerFetchCompleted(completion) => break completion,
            WorkerToParentMessage::Error { message, .. } => {
                panic!("unexpected service worker error: {message}");
            }
            _ => {}
        }
    };
    let ServiceWorkerFetchResult::Response(response) = completion.result else {
        panic!("expected preloadResponse opaqueredirect probe response, got {completion:?}");
    };
    assert_eq!(response.status, 214);
    assert_eq!(
        String::from_utf8(response.body).expect("preloadResponse probe body should be UTF-8"),
        r#"{"hasResponse":true,"status":0,"type":"opaqueredirect","url":"https://example.test/app/preload-redirect.html","ok":false,"statusText":"","redirected":false,"bodyIsNull":true,"headers":[]}"#
    );
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_event_preload_response_rejects_before_response() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.respondWith((async () => {
                let rejection = null;
                try {
                    await event.preloadResponse;
                } catch (error) {
                    rejection = {
                        name: error && error.name,
                        isDomException: error instanceof DOMException
                    };
                }
                return new Response(JSON.stringify(rejection), { status: 211 });
            })());
        });
        "#,
    );

    let event_id = ServiceWorkerEventId::from_u64_for_worker(139);
    let run = crate::runtime::RendererServiceWorkerRunIdentity::fresh();
    let mut request = service_worker_fetch_request_for_test();
    request.destination = ServiceWorkerRequestDestination::Document;
    request.request_mode = moli_fetch::RequestMode::Navigate;
    handle.dispatch_service_worker_fetch_event(ServiceWorkerFetchEvent {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
            ServiceWorkerVersionId::from_u64_for_test(1),
            run.clone(),
        ),
        request,
        navigation_preload_sent: true,
    });
    handle.fail_service_worker_navigation_preload(ServiceWorkerNavigationPreloadFailure {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
            ServiceWorkerVersionId::from_u64_for_test(1),
            run.clone(),
        ),
        message: "navigation preload failed".to_owned(),
    });

    let completion = loop {
        let message = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out waiting for preloadResponse rejection response")
            .expect("service worker channel closed");
        match message {
            WorkerToParentMessage::ServiceWorkerFetchCompleted(completion) => break completion,
            WorkerToParentMessage::Error { message, .. } => {
                panic!("unexpected service worker error: {message}");
            }
            _ => {}
        }
    };
    let ServiceWorkerFetchResult::Response(response) = completion.result else {
        panic!("expected preloadResponse rejection probe response, got {completion:?}");
    };
    assert_eq!(response.status, 211);
    assert_eq!(
        String::from_utf8(response.body).expect("preloadResponse probe body should be UTF-8"),
        r#"{"name":"NetworkError","isDomException":true}"#
    );
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_event_preload_response_body_errors_after_response() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.respondWith((async () => {
                const response = await event.preloadResponse;
                let bodyError = null;
                try {
                    await response.text();
                } catch (error) {
                    bodyError = {
                        name: error && error.name,
                        message: error && error.message,
                        isTypeError: error instanceof TypeError
                    };
                }
                return new Response(JSON.stringify({
                    hasResponse: response instanceof Response,
                    status: response.status,
                    bodyError
                }), { status: 212 });
            })());
        });
        "#,
    );

    let event_id = ServiceWorkerEventId::from_u64_for_worker(140);
    let run = crate::runtime::RendererServiceWorkerRunIdentity::fresh();
    let request_url = url::Url::parse("https://example.test/app/navigation.html")
        .expect("navigation preload request URL");
    let mut request = service_worker_fetch_request_for_test();
    request.url = request_url.clone();
    request.destination = ServiceWorkerRequestDestination::Document;
    request.request_mode = moli_fetch::RequestMode::Navigate;
    handle.dispatch_service_worker_fetch_event(ServiceWorkerFetchEvent {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
            ServiceWorkerVersionId::from_u64_for_test(1),
            run.clone(),
        ),
        request,
        navigation_preload_sent: true,
    });
    let body_source_id = 902;
    handle.start_service_worker_navigation_preload_response(
        ServiceWorkerNavigationPreloadResponseStarted {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
                ServiceWorkerVersionId::from_u64_for_test(1),
                run.clone(),
            ),
            request_url,
            request_method: "GET".to_owned(),
            request_mode: moli_fetch::RequestMode::Navigate,
            body_source_id,
            response_head: MaterializedServiceWorkerFetchResponseHead {
                final_url: Some(
                    url::Url::parse("https://example.test/app/navigation.html")
                        .expect("navigation preload response URL"),
                ),
                response_type: "default".to_owned(),
                redirected: false,
                status: 202,
                headers: vec![("x-preload".to_owned(), b"yes".to_vec())],
            },
        },
    );
    handle.enqueue_service_worker_navigation_preload_chunk(
        ServiceWorkerNavigationPreloadStreamChunk {
            event_id,
            body_source_id,
            bytes: b"partial".to_vec(),
        },
    );
    handle.finish_service_worker_navigation_preload_stream(
        ServiceWorkerNavigationPreloadStreamFinished {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
                ServiceWorkerVersionId::from_u64_for_test(1),
                run.clone(),
            ),
            body_source_id,
            result: Err("navigation preload stream failed".to_owned()),
        },
    );

    let completion = loop {
        let message = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out waiting for preloadResponse body error response")
            .expect("service worker channel closed");
        match message {
            WorkerToParentMessage::ServiceWorkerFetchCompleted(completion) => break completion,
            WorkerToParentMessage::Error { message, .. } => {
                panic!("unexpected service worker error: {message}");
            }
            _ => {}
        }
    };
    let ServiceWorkerFetchResult::Response(response) = completion.result else {
        panic!("expected preloadResponse body error probe response, got {completion:?}");
    };
    assert_eq!(response.status, 212);
    assert_eq!(
        String::from_utf8(response.body).expect("preloadResponse probe body should be UTF-8"),
        r#"{"hasResponse":true,"status":202,"bodyError":{"name":"TypeError","message":"navigation preload stream failed","isTypeError":true}}"#
    );
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_event_preload_response_body_completes_after_fetch_event() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.preloadResponse
                .then(response => {
                    console.log(JSON.stringify({
                        phase: "got-response",
                        status: response.status
                    }));
                    return response.text();
                })
                .then(
                    text => console.log(JSON.stringify({
                        phase: "body",
                        text
                    })),
                    error => console.log(JSON.stringify({
                        phase: "body-error",
                        errorName: error && error.name,
                        errorMessage: error && error.message
                    }))
                );
            event.respondWith(new Response("immediate", { status: 213 }));
        });
        "#,
    );

    let event_id = ServiceWorkerEventId::from_u64_for_worker(141);
    let run = crate::runtime::RendererServiceWorkerRunIdentity::fresh();
    let request_url = url::Url::parse("https://example.test/app/navigation.html")
        .expect("navigation preload request URL");
    let mut request = service_worker_fetch_request_for_test();
    request.url = request_url.clone();
    request.destination = ServiceWorkerRequestDestination::Document;
    request.request_mode = moli_fetch::RequestMode::Navigate;
    handle.dispatch_service_worker_fetch_event(ServiceWorkerFetchEvent {
        event_id,
        owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
            ServiceWorkerVersionId::from_u64_for_test(1),
            run.clone(),
        ),
        request,
        navigation_preload_sent: true,
    });
    let body_source_id = 903;
    handle.start_service_worker_navigation_preload_response(
        ServiceWorkerNavigationPreloadResponseStarted {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
                ServiceWorkerVersionId::from_u64_for_test(1),
                run.clone(),
            ),
            request_url,
            request_method: "GET".to_owned(),
            request_mode: moli_fetch::RequestMode::Navigate,
            body_source_id,
            response_head: MaterializedServiceWorkerFetchResponseHead {
                final_url: Some(
                    url::Url::parse("https://example.test/app/navigation.html")
                        .expect("navigation preload response URL"),
                ),
                response_type: "default".to_owned(),
                redirected: false,
                status: 200,
                headers: vec![("content-type".to_owned(), b"text/plain".to_vec())],
            },
        },
    );

    let mut posts = Vec::new();
    let completion = loop {
        let message = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out waiting for immediate fetch response")
            .expect("service worker channel closed");
        match message {
            WorkerToParentMessage::ServiceWorkerFetchCompleted(completion) => break completion,
            WorkerToParentMessage::Console(message) => posts.push(message.message),
            WorkerToParentMessage::Error { message, .. } => {
                panic!("unexpected service worker error: {message}");
            }
            _ => {}
        }
    };
    let ServiceWorkerFetchResult::Response(response) = completion.result else {
        panic!("expected immediate fetch response, got {completion:?}");
    };
    assert_eq!(response.status, 213);
    assert_eq!(
        String::from_utf8(response.body).expect("immediate fetch body should be UTF-8"),
        "immediate"
    );

    handle.enqueue_service_worker_navigation_preload_chunk(
        ServiceWorkerNavigationPreloadStreamChunk {
            event_id,
            body_source_id,
            bytes: b"late-".to_vec(),
        },
    );
    handle.enqueue_service_worker_navigation_preload_chunk(
        ServiceWorkerNavigationPreloadStreamChunk {
            event_id,
            body_source_id,
            bytes: b"body".to_vec(),
        },
    );
    handle.finish_service_worker_navigation_preload_stream(
        ServiceWorkerNavigationPreloadStreamFinished {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(
                ServiceWorkerVersionId::from_u64_for_test(1),
                run.clone(),
            ),
            body_source_id,
            result: Ok(()),
        },
    );
    let body_post = loop {
        if let Some(post) = posts.iter().find(|post| post.contains(r#""phase":"body""#)) {
            break post.clone();
        }
        let message = timeout(TIMEOUT, handle.recv())
            .await
            .unwrap_or_else(|_| {
                panic!("timed out waiting for late preload body console message; posts={posts:?}")
            })
            .expect("service worker channel closed");
        match message {
            WorkerToParentMessage::Console(message) => posts.push(message.message),
            WorkerToParentMessage::Error { message, .. } => {
                panic!("unexpected service worker error: {message}");
            }
            _ => {}
        }
    };
    assert!(
        posts
            .iter()
            .any(|post| post == r#"log: {"phase":"got-response","status":200}"#),
        "preloadResponse should resolve before body completion; posts={posts:?}"
    );
    assert_eq!(body_post, r#"log: {"phase":"body","text":"late-body"}"#);
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_install_wait_until_rejection_rejects_lifecycle_event() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("install", event => {
            event.waitUntil(Promise.reject(new Error("install-boom")));
        });
        "#,
    );

    let completion = dispatch_service_worker_lifecycle_event_for_test(
        &mut handle,
        ServiceWorkerLifecycleEventKind::Install,
        2,
    )
    .await;

    assert_eq!(
        completion.event_id,
        ServiceWorkerEventId::from_u64_for_worker(2)
    );
    assert_eq!(completion.kind, ServiceWorkerLifecycleEventKind::Install);
    assert_eq!(
        completion.result,
        Err("service worker waitUntil promise rejected".to_owned())
    );
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_wait_until_after_event_completion_throws_invalid_state() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        let captured;
        self.addEventListener("install", event => {
            captured = event;
        });
        self.addEventListener("activate", event => {
            try {
                captured.waitUntil(Promise.resolve());
                throw new Error("late waitUntil unexpectedly succeeded");
            } catch (error) {
                if (error.name !== "InvalidStateError" || !(error instanceof DOMException)) {
                    throw error;
                }
            }
        });
        "#,
    );

    let install_completion = dispatch_service_worker_lifecycle_event_for_test(
        &mut handle,
        ServiceWorkerLifecycleEventKind::Install,
        3,
    )
    .await;
    assert_eq!(install_completion.result, Ok(()));

    let activate_completion = dispatch_service_worker_lifecycle_event_for_test(
        &mut handle,
        ServiceWorkerLifecycleEventKind::Activate,
        4,
    )
    .await;
    assert_eq!(activate_completion.result, Ok(()));
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_wait_until_in_microtask_extends_lifecycle_event() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("install", event => {
            Promise.resolve().then(() => {
                let result = "unset";
                try {
                    event.waitUntil(Promise.resolve());
                    result = "OK";
                } catch (error) {
                    result = (error && error.name) + ":" + (error instanceof DOMException);
                }
                console.log("microtask:" + result);
            });
        });
        "#,
    );

    let (completion, console) = dispatch_service_worker_lifecycle_event_and_console_for_test(
        &mut handle,
        ServiceWorkerLifecycleEventKind::Install,
        64,
    )
    .await;

    assert_eq!(completion.kind, ServiceWorkerLifecycleEventKind::Install);
    assert_eq!(completion.result, Ok(()));
    assert_eq!(console, "log: microtask:OK");
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_wait_until_in_task_after_lifecycle_dispatch_throws_invalid_state() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("install", event => {
            setTimeout(() => {
                let result = "unset";
                try {
                    event.waitUntil(Promise.resolve());
                    result = "OK";
                } catch (error) {
                    result = (error && error.name) + ":" + (error instanceof DOMException);
                }
                console.log("task:" + result);
            }, 0);
        });
        "#,
    );

    let (completion, console) = dispatch_service_worker_lifecycle_event_and_console_for_test(
        &mut handle,
        ServiceWorkerLifecycleEventKind::Install,
        65,
    )
    .await;

    assert_eq!(completion.kind, ServiceWorkerLifecycleEventKind::Install);
    assert_eq!(completion.result, Ok(()));
    assert_eq!(console, "log: task:InvalidStateError:true");
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_message_wait_until_in_microtask_extends_event() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("message", event => {
            Promise.resolve().then(() => {
                let result = "unset";
                try {
                    event.waitUntil(Promise.resolve());
                    result = "OK";
                } catch (error) {
                    result = (error && error.name) + ":" + (error instanceof DOMException);
                }
                console.log("message-microtask:" + result);
            });
        });
        "#,
    );

    let (completion, console) = dispatch_service_worker_message_event_and_console_for_test(
        &mut handle,
        66,
        serialize_test_string("ping"),
    )
    .await;

    assert_eq!(
        completion.event_id,
        ServiceWorkerEventId::from_u64_for_worker(66)
    );
    assert_eq!(completion.result, Ok(()));
    assert_eq!(console, "log: message-microtask:OK");
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_message_wait_until_same_turn_after_pending_promise_settles_succeeds() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("message", event => {
            let resolveFirst;
            const first = new Promise(resolve => {
                resolveFirst = resolve;
            });
            event.waitUntil(first);
            first.then(() => {
                let result = "unset";
                try {
                    event.waitUntil(Promise.resolve());
                    result = "OK";
                } catch (error) {
                    result = (error && error.name) + ":" + (error instanceof DOMException);
                }
                console.log("same-turn:" + result);
            });
            setTimeout(resolveFirst, 0);
        });
        "#,
    );

    let (completion, console) = dispatch_service_worker_message_event_and_console_for_test(
        &mut handle,
        67,
        serialize_test_string("ping"),
    )
    .await;

    assert_eq!(
        completion.event_id,
        ServiceWorkerEventId::from_u64_for_worker(67)
    );
    assert_eq!(completion.result, Ok(()));
    assert_eq!(console, "log: same-turn:OK");
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_message_wait_until_extra_microtask_after_pending_promise_settles_throws() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("message", event => {
            let resolveFirst;
            const first = new Promise(resolve => {
                resolveFirst = resolve;
            });
            event.waitUntil(first);
            first.then(() => Promise.resolve().then(() => {
                let result = "unset";
                try {
                    event.waitUntil(Promise.resolve());
                    result = "OK";
                } catch (error) {
                    result = (error && error.name) + ":" + (error instanceof DOMException);
                }
                console.log("extra-turn:" + result);
            }));
            setTimeout(resolveFirst, 0);
        });
        "#,
    );

    let (completion, console) = dispatch_service_worker_message_event_and_console_for_test(
        &mut handle,
        68,
        serialize_test_string("ping"),
    )
    .await;

    assert_eq!(
        completion.event_id,
        ServiceWorkerEventId::from_u64_for_worker(68)
    );
    assert_eq!(completion.result, Ok(()));
    assert_eq!(console, "log: extra-turn:InvalidStateError:true");
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_respond_with_keeps_event_active_for_async_wait_until_matrix() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        function waitUntilResult(event) {
            try {
                event.waitUntil(Promise.resolve());
                return "OK";
            } catch (error) {
                return (error && error.name) + ":" + (error instanceof DOMException);
            }
        }

        function newTaskResponse(body) {
            return new Promise(resolve => {
                setTimeout(() => resolve(new Response(body)), 0);
            });
        }

        self.addEventListener("fetch", event => {
            const step = new URL(event.request.url).pathname.split("/").pop();
            let response;
            if (step === "pending-respondwith-async-waituntil") {
                let resolveResponse;
                response = new Promise(resolve => {
                    resolveResponse = resolve;
                });
                event.respondWith(response);
                setTimeout(() => {
                    console.log(step + ":" + waitUntilResult(event));
                    resolveResponse(new Response(step));
                }, 0);
                return;
            }
            if (step === "during-event-dispatch-respondwith-microtask-sync-waituntil") {
                response = Promise.resolve(new Response(step));
                event.respondWith(response);
                response.then(() => {
                    console.log(step + ":" + waitUntilResult(event));
                });
                return;
            }
            if (step === "during-event-dispatch-respondwith-microtask-async-waituntil") {
                response = Promise.resolve(new Response(step));
                event.respondWith(response);
                response.then(() => Promise.resolve().then(() => {
                    console.log(step + ":" + waitUntilResult(event));
                }));
                return;
            }
            if (step === "after-event-dispatch-respondwith-microtask-sync-waituntil") {
                response = newTaskResponse(step);
                event.respondWith(response);
                response.then(() => {
                    console.log(step + ":" + waitUntilResult(event));
                });
                return;
            }
            if (step === "after-event-dispatch-respondwith-microtask-async-waituntil") {
                response = newTaskResponse(step);
                event.respondWith(response);
                response.then(() => Promise.resolve().then(() => {
                    console.log(step + ":" + waitUntilResult(event));
                }));
            }
        });
        "#,
    );

    async fn dispatch_case(
        handle: &mut crate::worker::WorkerHandle,
        event_id: u64,
        step: &str,
        expected_wait_until: &str,
    ) {
        let mut request = service_worker_fetch_request_for_test();
        request.url =
            url::Url::parse(&format!("https://example.test/app/{step}")).expect("case URL");

        let (completion, console) =
            dispatch_service_worker_fetch_event_and_handled_console_for_test(
                handle, event_id, request,
            )
            .await;

        let ServiceWorkerFetchResult::Response(response) = completion.result else {
            panic!("expected respondWith response for {step}");
        };
        assert_eq!(response.status, 200);
        assert_eq!(response.body, step.as_bytes().to_vec());
        assert_eq!(console, format!("log: {step}:{expected_wait_until}"));
    }

    dispatch_case(&mut handle, 69, "pending-respondwith-async-waituntil", "OK").await;
    dispatch_case(
        &mut handle,
        70,
        "during-event-dispatch-respondwith-microtask-sync-waituntil",
        "OK",
    )
    .await;
    dispatch_case(
        &mut handle,
        71,
        "during-event-dispatch-respondwith-microtask-async-waituntil",
        "OK",
    )
    .await;
    dispatch_case(
        &mut handle,
        72,
        "after-event-dispatch-respondwith-microtask-sync-waituntil",
        "OK",
    )
    .await;
    dispatch_case(
        &mut handle,
        73,
        "after-event-dispatch-respondwith-microtask-async-waituntil",
        "InvalidStateError:true",
    )
    .await;

    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_wait_until_uses_native_promise_adoption() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("install", event => {
            Promise.resolve = () => {
                throw new Error("patched Promise.resolve should not run");
            };
            event.waitUntil("ok");
        });
        "#,
    );

    let completion = dispatch_service_worker_lifecycle_event_for_test(
        &mut handle,
        ServiceWorkerLifecycleEventKind::Install,
        10,
    )
    .await;

    assert_eq!(
        completion.event_id,
        ServiceWorkerEventId::from_u64_for_worker(10)
    );
    assert_eq!(completion.result, Ok(()));
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_wait_until_uses_native_promise_reactions() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("install", event => {
            const promise = new Promise(resolve => resolve("ok"));
            promise.then = () => {
                throw new Error("patched promise.then should not run");
            };
            event.waitUntil(promise);
        });
        "#,
    );

    let completion = dispatch_service_worker_lifecycle_event_for_test(
        &mut handle,
        ServiceWorkerLifecycleEventKind::Install,
        11,
    )
    .await;

    assert_eq!(
        completion.event_id,
        ServiceWorkerEventId::from_u64_for_worker(11)
    );
    assert_eq!(completion.result, Ok(()));
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_without_respond_with_falls_back() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.waitUntil(Promise.resolve());
        });
        "#,
    );

    let completion = dispatch_service_worker_fetch_event_for_test(&mut handle, 7).await;

    assert_eq!(
        completion.event_id,
        ServiceWorkerEventId::from_u64_for_worker(7)
    );
    assert_eq!(
        completion.owner.version_id(),
        ServiceWorkerVersionId::from_u64_for_test(1)
    );
    assert!(matches!(
        completion.result,
        ServiceWorkerFetchResult::Fallback
    ));
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_prevent_default_without_respond_with_fails_fetch() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.preventDefault();
        });
        "#,
    );

    let completion = dispatch_service_worker_fetch_event_for_test(&mut handle, 57).await;

    let ServiceWorkerFetchResult::Failure(message) = completion.result else {
        panic!("expected preventDefault without respondWith to fail fetch");
    };
    assert_eq!(message, "FetchEvent was canceled without respondWith().");
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_prevent_default_then_respond_with_uses_response() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.preventDefault();
            event.respondWith(new Response("prevented-response", {status: 201}));
        });
        "#,
    );

    let completion = dispatch_service_worker_fetch_event_for_test(&mut handle, 58).await;

    let ServiceWorkerFetchResult::Response(response) = completion.result else {
        panic!("expected preventDefault with respondWith to use response");
    };
    assert_eq!(response.status, 201);
    assert_eq!(response.body, b"prevented-response".to_vec());
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_event_handled_resolves_for_fallback() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.handled.then(
                () => console.log("handled:RESOLVED"),
                () => console.log("handled:REJECTED")
            );
        });
        "#,
    );

    let (completion, message) = dispatch_service_worker_fetch_event_and_handled_console_for_test(
        &mut handle,
        59,
        service_worker_fetch_request_for_test(),
    )
    .await;

    assert!(matches!(
        completion.result,
        ServiceWorkerFetchResult::Fallback
    ));
    assert_eq!(message, "log: handled:RESOLVED");
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_event_handled_rejects_for_canceled_fallback() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            event.handled.then(
                () => console.log("handled:RESOLVED"),
                error => console.log(
                    "handled:REJECTED:" +
                    (error && error.name) + ":" +
                    (error instanceof DOMException) + ":" +
                    (error && error.message)
                )
            );
            event.preventDefault();
        });
        "#,
    );

    let (completion, handled_message) =
        dispatch_service_worker_fetch_event_and_handled_console_for_test(
            &mut handle,
            60,
            service_worker_fetch_request_for_test(),
        )
        .await;

    let ServiceWorkerFetchResult::Failure(failure_message) = completion.result else {
        panic!("expected canceled fallback to fail");
    };
    assert_eq!(
        failure_message,
        "FetchEvent was canceled without respondWith()."
    );
    assert_eq!(
        handled_message,
        "log: handled:REJECTED:NetworkError:true:The FetchEvent for \"https://example.test/app/data.txt\" resulted in a network error response: preventDefault() was called without calling respondWith()."
    );
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_fetch_event_handled_follows_respond_with_result() {
    ensure_v8();
    let mut handle = spawn_service_worker_for_test(
        r#"
        self.addEventListener("fetch", event => {
            const search = new URL(event.request.url).search;
            event.handled.then(
                () => console.log(search + ":RESOLVED"),
                error => console.log(
                    search + ":REJECTED:" +
                    (error && error.name) + ":" +
                    (error instanceof DOMException)
                )
            );
            if (search === "?resolved") {
                event.respondWith(Promise.resolve(new Response("body")));
            } else if (search === "?invalid") {
                event.respondWith(Promise.resolve("invalid response"));
            } else if (search === "?rejected") {
                event.respondWith(Promise.reject(new Error("respondWith rejected")));
            }
        });
        "#,
    );

    async fn dispatch_and_console(
        handle: &mut crate::worker::WorkerHandle,
        event_id: u64,
        request_url: &str,
    ) -> (ServiceWorkerFetchCompletion, String) {
        let mut request = service_worker_fetch_request_for_test();
        request.url = url::Url::parse(request_url).expect("test service worker request URL");
        dispatch_service_worker_fetch_event_and_handled_console_for_test(handle, event_id, request)
            .await
    }

    let (completion, message) = dispatch_and_console(
        &mut handle,
        61,
        "https://example.test/app/data.txt?resolved",
    )
    .await;
    assert_eq!(message, "log: ?resolved:RESOLVED");
    assert!(matches!(
        completion.result,
        ServiceWorkerFetchResult::Response(_)
    ));

    let (completion, message) =
        dispatch_and_console(&mut handle, 62, "https://example.test/app/data.txt?invalid").await;
    assert_eq!(message, "log: ?invalid:REJECTED:NetworkError:true");
    assert!(matches!(
        completion.result,
        ServiceWorkerFetchResult::Failure(_)
    ));

    let (completion, message) = dispatch_and_console(
        &mut handle,
        63,
        "https://example.test/app/data.txt?rejected",
    )
    .await;
    assert_eq!(message, "log: ?rejected:REJECTED:NetworkError:true");
    assert!(matches!(
        completion.result,
        ServiceWorkerFetchResult::Failure(_)
    ));
    handle.terminate_and_join();
}
