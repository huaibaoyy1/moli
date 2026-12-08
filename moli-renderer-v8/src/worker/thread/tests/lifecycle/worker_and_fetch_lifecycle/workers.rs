use super::*;

#[tokio::test]
async fn dedicated_worker_agent_allows_blocking_atomics_wait() {
    ensure_v8();
    let mut options = WorkerSpawnOptions::new(
        r#"
        const values = new Int32Array(new SharedArrayBuffer(4));
        postMessage(Atomics.wait(values, 0, 0, 1));
        "#
        .into(),
        "https://dedicated-worker-atomics-wait.test/worker.js".into(),
    );
    options.policy_context.cross_origin_isolated = true;
    let mut handle = spawn_test_worker_with_options(options);

    let message = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out waiting for dedicated Worker Atomics.wait result")
        .expect("worker channel closed before Atomics.wait result");
    match message {
        WorkerToParentMessage::Post(payload) => {
            assert_eq!(stringify_payload(&payload), r#""timed-out""#);
        }
        WorkerToParentMessage::Error { message, .. } => {
            panic!("unexpected worker Atomics.wait error: {message}");
        }
        other => panic!("unexpected worker Atomics.wait message: {other:?}"),
    }
    handle.terminate_and_join();
}

#[tokio::test]
async fn worker_teardown_releases_context_owned_v8_finalizers_before_isolate_drop() {
    ensure_v8();

    for iteration in 0..8 {
        let mut handle = spawn_worker(
            r#"
            globalThis.__finalizerBlobs = [];
            for (let index = 0; index < 256; index += 1) {
                globalThis.__finalizerBlobs.push(
                    new Blob([`payload-${index}`], { type: "text/plain" })
                );
            }
            postMessage(globalThis.__finalizerBlobs.length);
            "#
            .into(),
            format!("test://context-owned-finalizer-teardown-{iteration}"),
        );

        let message = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out waiting for worker finalizer setup")
            .expect("worker channel closed before finalizer setup completed");
        match message {
            WorkerToParentMessage::Post(payload) => {
                assert_eq!(stringify_payload(&payload), "256");
            }
            WorkerToParentMessage::Error { message, .. } => {
                panic!("unexpected worker finalizer setup error: {message}");
            }
            other => panic!("unexpected worker finalizer setup message: {other:?}"),
        }
        handle.terminate_and_join();
    }
}

#[tokio::test]
async fn readable_stream_reader_cancel_notifies_underlying_source() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const stream = new ReadableStream({
            cancel(reason) {
                postMessage("reader-cancelled:" + String(reason));
            }
        });
        const reader = stream.getReader();
        reader.cancel("stop");
        "#
        .into(),
        "test://readable-stream-reader-cancel".into(),
    );

    let message = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out waiting for reader cancel notification")
        .expect("worker channel closed");
    match message {
        WorkerToParentMessage::Post(payload) => {
            assert_eq!(stringify_payload(&payload), r#""reader-cancelled:stop""#);
        }
        WorkerToParentMessage::Error { message, .. } => {
            panic!("unexpected worker error while waiting for reader cancel: {message}");
        }
        other => panic!("unexpected message while waiting for reader cancel: {other:?}"),
    }
    handle.terminate_and_join();
}

#[tokio::test]
async fn readable_stream_controller_error_rejects_pending_read() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        let savedController;
        const stream = new ReadableStream({
            start(controller) {
                savedController = controller;
            }
        });
        const reader = stream.getReader();
        reader.read().then(
            () => postMessage("read-resolved"),
            reason => postMessage("read-rejected:" + reason.message)
        );
        savedController.error(new Error("stream-broken"));
        "#
        .into(),
        "test://readable-stream-controller-error".into(),
    );

    let message = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out waiting for reader error notification")
        .expect("worker channel closed");
    match message {
        WorkerToParentMessage::Post(payload) => {
            assert_eq!(
                stringify_payload(&payload),
                r#""read-rejected:stream-broken""#
            );
        }
        WorkerToParentMessage::Error { message, .. } => {
            panic!("unexpected worker error while waiting for reader error: {message}");
        }
        other => panic!("unexpected message while waiting for reader error: {other:?}"),
    }
    handle.terminate_and_join();
}

#[tokio::test]
async fn service_worker_bootstrap_reports_fetch_handler_presence() {
    ensure_v8();

    async fn fetch_handler_type(script_source: &str) -> WorkerFetchHandlerType {
        let (bootstrap_tx, mut bootstrap_rx) =
            tokio::sync::mpsc::unbounded_channel::<crate::worker::WorkerBootstrapCompletion>();
        let handle = spawn_test_worker_with_options(
            WorkerSpawnOptions::new(
                script_source.to_owned(),
                "https://example.test/app/sw.js".to_owned(),
            )
            .with_global_kind(crate::worker::WorkerGlobalKind::Service {
                registration_id: ServiceWorkerRegistrationId::from_u64_for_test(1),
                version_id: ServiceWorkerVersionId::from_u64_for_test(1),
                scope_url: url::Url::parse("https://example.test/app/").unwrap(),
            })
            .with_bootstrap_completion_sender(bootstrap_tx),
        );
        let bootstrap = timeout(TIMEOUT, bootstrap_rx.recv())
            .await
            .expect("timed out waiting for service worker bootstrap")
            .expect("service worker bootstrap channel closed");
        let success = bootstrap
            .result
            .expect("service worker bootstrap should pass");
        handle.terminate_and_join();
        success.service_worker_fetch_handler_type
    }

    assert_eq!(
        fetch_handler_type("self.addEventListener('install', () => {});").await,
        WorkerFetchHandlerType::NoHandler,
        "non-fetch listeners must not mark the version as having a fetch handler"
    );
    assert_eq!(
        fetch_handler_type("self.addEventListener('fetch', () => {});").await,
        WorkerFetchHandlerType::EmptyFetchHandler,
        "empty addEventListener('fetch') should be skippable"
    );
    assert_eq!(
        fetch_handler_type("self.onfetch = () => {};").await,
        WorkerFetchHandlerType::EmptyFetchHandler,
        "empty onfetch should be skippable"
    );
    assert_eq!(
        fetch_handler_type("self.addEventListener('fetch', event => undefined);").await,
        WorkerFetchHandlerType::NotSkippable,
        "expression-body fetch listeners stay conservative without a V8 nop-function binding"
    );
    assert_eq!(
        fetch_handler_type(
            "self.addEventListener('fetch', event => { event.respondWith(fetch(event.request)); });"
        )
        .await,
        WorkerFetchHandlerType::NotSkippable,
        "non-empty fetch listeners must dispatch FetchEvent"
    );
}

#[tokio::test]
async fn service_worker_global_scope_does_not_expose_close() {
    ensure_v8();
    let (bootstrap_tx, mut bootstrap_rx) =
        tokio::sync::mpsc::unbounded_channel::<crate::worker::WorkerBootstrapCompletion>();
    let handle = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(
            r#"
            if ("close" in self) {
                throw new Error("ServiceWorkerGlobalScope must not expose close");
            }
            if (Object.hasOwn(ServiceWorkerGlobalScope.prototype, "close")) {
                throw new Error("ServiceWorkerGlobalScope.prototype must not own close");
            }
            "#
            .to_owned(),
            "https://example.test/app/no-close-sw.js".to_owned(),
        )
        .with_global_kind(crate::worker::WorkerGlobalKind::Service {
            registration_id: ServiceWorkerRegistrationId::from_u64_for_test(1),
            version_id: ServiceWorkerVersionId::from_u64_for_test(1),
            scope_url: url::Url::parse("https://example.test/app/").unwrap(),
        })
        .with_bootstrap_completion_sender(bootstrap_tx),
    );

    let bootstrap = timeout(TIMEOUT, bootstrap_rx.recv())
        .await
        .expect("timed out waiting for service worker bootstrap")
        .expect("service worker bootstrap channel closed");
    bootstrap
        .result
        .expect("service worker bootstrap should not expose close");
    handle.terminate_and_join();
}

#[tokio::test]
async fn worker_global_prototype_chains_inherit_event_target_and_are_immutable() {
    ensure_v8();
    let script_url = url::Url::parse("https://example.test/app/worker-prototypes.js").unwrap();
    let fixture = include_str!("../../../../../../tests/fixtures/worker-global-prototypes.js");
    for (interface, kind) in [
        (
            "DedicatedWorkerGlobalScope",
            WorkerGlobalKind::Dedicated {
                name: String::new(),
            },
        ),
        (
            "SharedWorkerGlobalScope",
            WorkerGlobalKind::Shared {
                name: String::new(),
                storage_key: moli_storage_key::MoliStorageKey::first_party_from_url(
                    &script_url,
                    None,
                ),
            },
        ),
        (
            "ServiceWorkerGlobalScope",
            WorkerGlobalKind::Service {
                registration_id: ServiceWorkerRegistrationId::from_u64_for_test(1),
                version_id: ServiceWorkerVersionId::from_u64_for_test(1),
                scope_url: url::Url::parse("https://example.test/app/").unwrap(),
            },
        ),
    ] {
        let (bootstrap_tx, mut bootstrap_rx) =
            tokio::sync::mpsc::unbounded_channel::<crate::worker::WorkerBootstrapCompletion>();
        let handle = spawn_test_worker_with_options(
            WorkerSpawnOptions::new(
                format!(
                    r#"
                    const result = ({fixture})({interface:?});
                    if (result.checks !== 46 || result.failures.length) {{
                        throw new Error(JSON.stringify(result));
                    }}
                    "#
                ),
                script_url.to_string(),
            )
            .with_global_kind(kind)
            .with_bootstrap_completion_sender(bootstrap_tx),
        );
        let bootstrap = timeout(TIMEOUT, bootstrap_rx.recv()).await;
        handle.terminate_and_join();
        bootstrap
            .expect("timed out waiting for worker prototype checks")
            .expect("worker bootstrap channel closed")
            .result
            .unwrap_or_else(|error| panic!("{interface} prototype checks failed: {error:?}"));
    }
}

#[cfg(feature = "devtools-protocol")]
#[tokio::test]
async fn worker_pause_evaluation_until_debugger_exposes_context_before_bootstrap() {
    ensure_v8();
    let (bootstrap_tx, mut bootstrap_rx) =
        tokio::sync::mpsc::unbounded_channel::<crate::worker::WorkerBootstrapCompletion>();
    let mut handle = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(
            r#"postMessage("bootstrapped");"#.to_owned(),
            "https://example.test/app/paused-worker.js".to_owned(),
        )
        .with_bootstrap_completion_sender(bootstrap_tx)
        .with_pause_evaluation_until_debugger(true),
    );

    async fn dispatch_runtime(
        handle: &WorkerHandle,
        id: i64,
        method: &str,
    ) -> Vec<serde_json::Value> {
        let (response_tx, response_rx) = oneshot::channel();
        let raw_json = serde_json::json!({
            "id": id,
            "method": method,
        })
        .to_string();
        assert!(
            handle.dispatch_runtime_protocol_message(
                Some("SID-worker-pause".to_owned()),
                raw_json,
                None,
                response_tx,
            ),
            "worker should accept Runtime protocol command while paused before bootstrap"
        );
        timeout(TIMEOUT, response_rx)
            .await
            .expect("timed out waiting for worker Runtime command response")
            .expect("worker Runtime response channel closed")
            .expect("worker Runtime command failed")
            .into_iter()
            .map(crate::runtime::RendererRuntimeInspectorMessage::into_v8_inspector_message)
            .collect()
    }

    let enable_messages = dispatch_runtime(&handle, 1, "Runtime.enable").await;
    let created_context = enable_messages
        .iter()
        .find(|message| message["method"] == "Runtime.executionContextCreated")
        .unwrap_or_else(|| {
            panic!(
                "paused worker should expose its execution context before top-level script evaluation: {enable_messages:?}"
            )
        });
    assert_eq!(
        created_context["params"]["context"]["origin"],
        "https://example.test/app/paused-worker.js"
    );
    assert!(
        matches!(
            bootstrap_rx.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty)
        ),
        "top-level worker script must not bootstrap before Runtime.runIfWaitingForDebugger"
    );

    let run_if_messages = dispatch_runtime(&handle, 2, "Runtime.runIfWaitingForDebugger").await;
    assert!(
        run_if_messages
            .iter()
            .any(|message| message["id"] == 2 && message.get("result").is_some()),
        "Runtime.runIfWaitingForDebugger should complete through the worker inspector: {run_if_messages:?}"
    );

    let bootstrap = timeout(TIMEOUT, bootstrap_rx.recv())
        .await
        .expect("timed out waiting for worker bootstrap after debugger release")
        .expect("worker bootstrap channel closed after debugger release");
    bootstrap
        .result
        .expect("worker bootstrap should pass after debugger release");

    let mut saw_worker_script_loaded = false;
    let mut saw_bootstrapped_message = false;
    while !saw_worker_script_loaded || !saw_bootstrapped_message {
        let message = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out waiting for worker postMessage after debugger release")
            .expect("worker channel closed after debugger release");
        match message {
            WorkerToParentMessage::Post(payload) => {
                assert_eq!(stringify_payload(&payload), r#""bootstrapped""#);
                saw_bootstrapped_message = true;
            }
            WorkerToParentMessage::RuntimeInspectorMessages(batches) => {
                saw_worker_script_loaded |= batches.iter().any(|batch| {
                    batch.inspector_session_id.as_deref() == Some("SID-worker-pause")
                        && batch.messages.iter().any(|message| {
                            message.clone().into_v8_inspector_message()
                                == serde_json::json!({
                                    "method": "Inspector.workerScriptLoaded",
                                    "params": {}
                                })
                        })
                });
            }
            other => panic!("unexpected worker message after debugger release: {other:?}"),
        }
    }
    handle.terminate_and_join();
}

#[cfg(feature = "devtools-protocol")]
#[tokio::test]
async fn worker_attach_before_runtime_enable_preserves_script_loaded_after_resume() {
    ensure_v8();
    let (bootstrap_tx, mut bootstrap_rx) =
        tokio::sync::mpsc::unbounded_channel::<crate::worker::WorkerBootstrapCompletion>();
    let mut handle = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(
            r#"postMessage("bootstrapped");"#.to_owned(),
            "https://example.test/app/attached-worker.js".to_owned(),
        )
        .with_bootstrap_completion_sender(bootstrap_tx)
        .with_pause_evaluation_until_debugger(true),
    );

    assert!(
        handle.attach_runtime_inspector_session(Some("SID-worker-attached".to_owned())),
        "worker should accept its Inspector session before the first command"
    );
    assert!(
        handle.run_if_waiting_for_debugger_for_devtools(),
        "worker should accept debugger resume after the Inspector session is attached"
    );

    let bootstrap = timeout(TIMEOUT, bootstrap_rx.recv())
        .await
        .expect("timed out waiting for worker bootstrap after debugger release")
        .expect("worker bootstrap channel closed after debugger release");
    bootstrap
        .result
        .expect("worker bootstrap should pass after debugger release");

    let mut saw_worker_script_loaded = false;
    let mut saw_bootstrapped_message = false;
    while !saw_worker_script_loaded || !saw_bootstrapped_message {
        let message = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out waiting for attached worker output")
            .expect("worker channel closed before attached worker output");
        match message {
            WorkerToParentMessage::Post(payload) => {
                assert_eq!(stringify_payload(&payload), r#""bootstrapped""#);
                saw_bootstrapped_message = true;
            }
            WorkerToParentMessage::RuntimeInspectorMessages(batches) => {
                saw_worker_script_loaded |= batches.iter().any(|batch| {
                    batch.inspector_session_id.as_deref() == Some("SID-worker-attached")
                        && batch.messages.iter().any(|message| {
                            message.clone().into_v8_inspector_message()
                                == serde_json::json!({
                                    "method": "Inspector.workerScriptLoaded",
                                    "params": {}
                                })
                        })
                });
            }
            other => panic!("unexpected attached worker message: {other:?}"),
        }
    }
    handle.terminate_and_join();
}

#[cfg(feature = "devtools-protocol")]
#[tokio::test]
async fn worker_inspector_interrupt_overtakes_js_running_command_during_active_javascript() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        let deliveries = 0;
        self.onmessage = () => {
            deliveries += 1;
            postMessage(deliveries === 1 ? "entered" : "recovered");
            if (deliveries === 1) {
                while (true) {}
            }
        };
        postMessage("ready");
        "#
        .to_owned(),
        "https://example.test/app/interruptible-worker.js".to_owned(),
    );

    fn dispatch_runtime(
        handle: &WorkerHandle,
        id: i64,
        method: &str,
        params: Option<serde_json::Value>,
    ) -> oneshot::Receiver<Result<Vec<crate::runtime::RendererRuntimeInspectorMessage>, String>>
    {
        let (response_tx, response_rx) = oneshot::channel();
        let mut message = serde_json::json!({
            "id": id,
            "method": method,
        });
        if let Some(params) = params {
            message["params"] = params;
        }
        assert!(
            handle.dispatch_runtime_protocol_message(
                Some("SID-worker-interrupt".to_owned()),
                message.to_string(),
                None,
                response_tx,
            ),
            "worker should accept {method}"
        );
        response_rx
    }

    let ready = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out waiting for worker readiness")
        .expect("worker closed before readiness");
    assert!(matches!(
        ready,
        WorkerToParentMessage::Post(ref payload) if stringify_payload(payload) == r#""ready""#
    ));

    let enable = dispatch_runtime(&handle, 1, "Runtime.enable", None);
    timeout(TIMEOUT, enable)
        .await
        .expect("timed out enabling worker Runtime")
        .expect("worker Runtime enable response channel closed")
        .expect("worker Runtime.enable failed");

    handle.post_message(serialize_test_string("start"));
    let entered = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out waiting for active worker JavaScript")
        .expect("worker closed before entering active JavaScript");
    assert!(matches!(
        entered,
        WorkerToParentMessage::Post(ref payload) if stringify_payload(payload) == r#""entered""#
    ));

    let mut evaluate = dispatch_runtime(
        &handle,
        2,
        "Runtime.evaluate",
        Some(serde_json::json!({
            "expression": "40 + 2",
            "returnByValue": true,
        })),
    );
    assert!(
        timeout(Duration::from_millis(100), &mut evaluate)
            .await
            .is_err(),
        "Runtime.evaluate must not interrupt active worker JavaScript"
    );

    let terminate = dispatch_runtime(&handle, 3, "Runtime.terminateExecution", None);
    timeout(TIMEOUT, terminate)
        .await
        .expect("Runtime.terminateExecution did not interrupt active worker JavaScript")
        .expect("worker Runtime termination response channel closed")
        .expect("worker Runtime.terminateExecution failed");

    let evaluate_messages = timeout(TIMEOUT, &mut evaluate)
        .await
        .expect("queued Runtime.evaluate did not run after termination")
        .expect("queued Runtime.evaluate response channel closed")
        .expect("queued Runtime.evaluate failed after termination");
    let evaluate_response = evaluate_messages
        .into_iter()
        .map(crate::runtime::RendererRuntimeInspectorMessage::into_v8_inspector_message)
        .find(|message| message["id"] == 2)
        .expect("queued Runtime.evaluate response");
    assert_eq!(evaluate_response["result"]["result"]["value"], 42);

    handle.post_message(serialize_test_string("again"));
    loop {
        let recovered = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out waiting for worker recovery")
            .expect("worker closed instead of recovering");
        match recovered {
            WorkerToParentMessage::Post(payload) => {
                assert_eq!(stringify_payload(&payload), r#""recovered""#);
                break;
            }
            WorkerToParentMessage::RuntimeInspectorMessages(_) => {}
            WorkerToParentMessage::Error { message, .. } => {
                assert_eq!(
                    message, "null",
                    "worker emitted an unexpected error while recovering"
                );
            }
            other => panic!("unexpected worker output while checking recovery: {other:?}"),
        }
    }
    handle.terminate_and_join();
}

#[tokio::test]
async fn real_workers_register_service_worker_clients_until_thread_exit() {
    ensure_v8();

    async fn assert_worker_client_lifetime(global_kind: WorkerGlobalKind, script_url: &str) {
        let browser_context_runtime = RendererBrowserContextRuntime::new();
        let service = browser_context_runtime.service_worker_runtime();
        let (bootstrap_tx, mut bootstrap_rx) =
            tokio::sync::mpsc::unbounded_channel::<crate::worker::WorkerBootstrapCompletion>();
        let handle = spawn_test_worker_with_options(
            WorkerSpawnOptions::new(
                "self.addEventListener('message', () => {});".to_owned(),
                script_url.to_owned(),
            )
            .with_worker_context_runtime(browser_context_runtime.worker_context_runtime())
            .with_service_worker_runtime(service.clone())
            .with_global_kind(global_kind)
            .with_bootstrap_completion_sender(bootstrap_tx),
        );
        let bootstrap = timeout(TIMEOUT, bootstrap_rx.recv())
            .await
            .expect("timed out waiting for worker bootstrap")
            .expect("worker bootstrap channel closed");
        bootstrap.result.expect("worker bootstrap should pass");
        assert_eq!(service.diagnostics_snapshot().live_client_count, 1);
        handle.terminate_and_join();
        assert_eq!(service.diagnostics_snapshot().live_client_count, 0);
    }

    assert_worker_client_lifetime(
        WorkerGlobalKind::Dedicated {
            name: "dedicated".to_owned(),
        },
        "https://example.test/app/dedicated-worker.js",
    )
    .await;

    let shared_script_url = url::Url::parse("https://example.test/app/shared-worker.js").unwrap();
    let shared_storage_key =
        moli_storage_key::MoliStorageKey::first_party_from_url(&shared_script_url, None);
    assert_worker_client_lifetime(
        WorkerGlobalKind::Shared {
            name: "shared".to_owned(),
            storage_key: shared_storage_key,
        },
        shared_script_url.as_str(),
    )
    .await;
}

#[tokio::test]
async fn worker_internal_execution_preserves_values_promises_errors_and_close() {
    ensure_v8();
    let handle = spawn_worker(
        "self.addEventListener('message', () => {});".to_owned(),
        "https://execution.test/worker.js".to_owned(),
    );
    let runtime = handle.devtools_handle();
    let value = timeout(
        TIMEOUT,
        runtime.evaluate("({kind: 'worker', value: 42})", true),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(
        value["value"],
        serde_json::json!({"kind":"worker", "value":42})
    );
    let value = timeout(
        TIMEOUT,
        runtime.evaluate(
            "new Promise(resolve => setTimeout(() => resolve(73), 1))",
            true,
        ),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(value["value"], serde_json::json!(73));
    let value = timeout(
        TIMEOUT,
        runtime.evaluate("throw new TypeError('worker failure')", true),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(
        value["exception"]
            .as_str()
            .unwrap()
            .contains("worker failure")
    );
    let value = timeout(
        TIMEOUT,
        runtime.evaluate("Promise.reject(new Error('rejected'))", true),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(value["exception"].as_str().unwrap().contains("rejected"));
    let pending_runtime = runtime.clone();
    let pending = tokio::spawn(async move {
        pending_runtime
            .evaluate(
                "globalThis.pendingStarted = true; new Promise(() => {})",
                true,
            )
            .await
    });
    // 观察表达式已进入所属线程再关闭，避免测试依赖任务启动顺序。
    timeout(TIMEOUT, async {
        loop {
            let value = runtime
                .evaluate("globalThis.pendingStarted === true", true)
                .await
                .unwrap();
            if value["value"] == serde_json::json!(true) {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    let canceled_runtime = runtime.clone();
    let canceled = tokio::spawn(async move {
        canceled_runtime
            .evaluate(
                "globalThis.cancelStarted = true; new Promise(() => {})",
                true,
            )
            .await
    });
    timeout(TIMEOUT, async {
        loop {
            let value = runtime
                .evaluate("globalThis.cancelStarted === true", true)
                .await
                .unwrap();
            if value["value"] == serde_json::json!(true) {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert_eq!(
        timeout(TIMEOUT, runtime.execution_queue_length())
            .await
            .unwrap(),
        2
    );
    canceled.abort();
    timeout(TIMEOUT, canceled)
        .await
        .unwrap()
        .expect_err("canceled invocation task");
    assert_eq!(
        timeout(TIMEOUT, runtime.execution_queue_length())
            .await
            .unwrap(),
        1,
        "canceling one idle call must release its Globals without dropping its peer"
    );
    handle.terminate_and_join();
    assert!(timeout(TIMEOUT, pending).await.unwrap().unwrap().is_err());
    assert!(runtime.evaluate("1", true).await.is_err());
}
