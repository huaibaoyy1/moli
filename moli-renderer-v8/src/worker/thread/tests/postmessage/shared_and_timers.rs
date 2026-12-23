use super::*;

#[tokio::test]
async fn shared_worker_message_port_handler_can_reply_with_performance_now() {
    ensure_v8();
    let (port_wake_tx, mut port_wake_rx) = tokio::sync::mpsc::unbounded_channel();
    let registry = crate::message_port_runtime::new_message_port_registry();

    let browser_context_runtime =
        crate::runtime::RendererBrowserContextRuntime::new_with_registries_for_test(
            registry.clone(),
            crate::broadcast_channel_runtime::new_broadcast_channel_registry(),
        );
    let storage_key = moli_storage_key::MoliStorageKey::new(
        "https://app.example".to_owned(),
        "https://app.example".to_owned(),
        None,
        moli_storage_key::StoragePartitionRelation::FirstParty,
    );
    let mut handle = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(
            r#"
            addEventListener("connect", event => {
                const port = event.ports[0];
                port.onmessage = () => {
                    port.postMessage([
                        typeof workerStart,
                        typeof performance,
                        typeof performance.now,
                        performance.now()
                    ]);
                    port.close();
                };
            });
            "#
            .into(),
            "https://app.example/shared-worker-performance-now.js".into(),
        )
        .with_worker_context_runtime(browser_context_runtime.worker_context_runtime())
        .with_global_kind(crate::worker::WorkerGlobalKind::Shared {
            name: "shared".to_owned(),
            storage_key,
        }),
    );

    let first = connect_shared_worker_test_port_and_read_now(
        &mut handle,
        &registry,
        &port_wake_tx,
        &mut port_wake_rx,
    )
    .await;
    let second = connect_shared_worker_test_port_and_read_now(
        &mut handle,
        &registry,
        &port_wake_tx,
        &mut port_wake_rx,
    )
    .await;
    assert!(
        second >= first,
        "reused SharedWorker connection should compute a fresh performance.now() value"
    );
}

#[tokio::test]
async fn shared_worker_navigator_exposes_canonical_user_agent_data() {
    ensure_v8();
    const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.1.2.3 Safari/537.36";
    let (port_wake_tx, mut port_wake_rx) = tokio::sync::mpsc::unbounded_channel();
    let registry = crate::message_port_runtime::new_message_port_registry();
    let browser_context_runtime =
        crate::runtime::RendererBrowserContextRuntime::new_with_registries_for_test(
            registry.clone(),
            crate::broadcast_channel_runtime::new_broadcast_channel_registry(),
        );
    let storage_key = moli_storage_key::MoliStorageKey::new(
        "https://app.example".to_owned(),
        "https://app.example".to_owned(),
        None,
        moli_storage_key::StoragePartitionRelation::FirstParty,
    );
    let mut config = FetchConfig::default();
    config.set_user_agent(USER_AGENT);
    config.push_default_request_header("Accept-Language", "de-DE,de;q=0.8");
    let loader = ResourceRequestClient::new(&config).expect("shared worker loader");
    let mut handle = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(
            r#"
            addEventListener("connect", event => {
                const port = event.ports[0];
                const uaData = navigator.userAgentData;
                Promise.all([
                    uaData.getHighEntropyValues([]),
                    uaData.getHighEntropyValues(["architecture"])
                ]).then(([empty, selected]) => {
                    port.postMessage({
                        constructorType: typeof NavigatorUAData,
                        dataType: typeof uaData,
                        instance: uaData instanceof NavigatorUAData,
                        sameObject: uaData === navigator.userAgentData,
                        userAgent: navigator.userAgent,
                        languages: Array.from(navigator.languages),
                        languagesFrozen: Object.isFrozen(navigator.languages),
                        brands: uaData.brands,
                        emptyKeys: Object.keys(empty),
                        selectedKeys: Object.keys(selected),
                        architecture: selected.architecture
                    });
                    port.close();
                });
                port.start();
            });
            "#
            .into(),
            "https://app.example/shared-worker-navigator.js".into(),
        )
        .with_request_client(loader)
        .with_worker_context_runtime(browser_context_runtime.worker_context_runtime())
        .with_global_kind(crate::worker::WorkerGlobalKind::Shared {
            name: "shared".to_owned(),
            storage_key,
        }),
    );

    let (client_port_id, _) =
        connect_shared_worker_test_port(&mut handle, &registry, &port_wake_tx);
    assert_eq!(
        read_message_port_value(
            &registry,
            &mut port_wake_rx,
            client_port_id,
            "JSON.stringify(__wire)",
        )
        .await,
        r#"{"constructorType":"function","dataType":"object","instance":true,"sameObject":false,"userAgent":"Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.1.2.3 Safari/537.36","languages":["de-DE","de"],"languagesFrozen":true,"brands":[{"brand":"Chromium","version":"146"},{"brand":"Not-A.Brand","version":"24"},{"brand":"Google Chrome","version":"146"}],"emptyKeys":["brands","mobile","platform"],"selectedKeys":["architecture","brands","mobile","platform"],"architecture":"x86"}"#
    );
}

#[tokio::test]
async fn data_url_shared_workers_do_not_share_broadcast_channel_by_constructor_key() {
    ensure_v8();
    let (port_wake_tx, mut port_wake_rx) = tokio::sync::mpsc::unbounded_channel();
    let message_port_registry = crate::message_port_runtime::new_message_port_registry();
    let broadcast_channel_registry =
        crate::broadcast_channel_runtime::new_broadcast_channel_registry();
    let browser_context_runtime =
        crate::runtime::RendererBrowserContextRuntime::new_with_registries_for_test(
            message_port_registry.clone(),
            broadcast_channel_registry,
        );
    let constructor_storage_key = moli_storage_key::MoliStorageKey::new(
        "https://app.example".to_owned(),
        "https://app.example".to_owned(),
        None,
        moli_storage_key::StoragePartitionRelation::FirstParty,
    );
    let worker_source = r#"
        addEventListener("connect", event => {
            const port = event.ports[0];
            const channel = new BroadcastChannel("data-url-shared-worker-opaque-bc");
            const seen = [];
            channel.onmessage = event => {
                seen.push(event.data + ":" + event.origin);
            };
            port.onmessage = event => {
                if (event.data === "send") {
                    channel.postMessage("leak");
                    port.postMessage("sent");
                } else if (event.data === "report") {
                    port.postMessage(seen.length === 0 ? "silent" : "received:" + seen.join("|"));
                }
            };
            port.start();
        });
    "#;

    let mut first = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(worker_source.into(), worker_data_url(worker_source))
            .with_worker_context_runtime(browser_context_runtime.worker_context_runtime())
            .with_storage_key_top_level_site(Some("https://app.example".to_owned()))
            .with_global_kind(crate::worker::WorkerGlobalKind::Shared {
                name: "first".to_owned(),
                storage_key: constructor_storage_key.clone(),
            }),
    );
    let mut second = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(worker_source.into(), worker_data_url(worker_source))
            .with_worker_context_runtime(browser_context_runtime.worker_context_runtime())
            .with_storage_key_top_level_site(Some("https://app.example".to_owned()))
            .with_global_kind(crate::worker::WorkerGlobalKind::Shared {
                name: "second".to_owned(),
                storage_key: constructor_storage_key,
            }),
    );

    let (first_client_port, first_worker_port) =
        connect_shared_worker_test_port(&mut first, &message_port_registry, &port_wake_tx);
    let (second_client_port, second_worker_port) =
        connect_shared_worker_test_port(&mut second, &message_port_registry, &port_wake_tx);

    message_port_registry.enqueue_message_to_message_port(
        first_client_port,
        serialize_test_post_message_value("'send'"),
    );
    message_port_registry.wake_message_port_if_pending(first_worker_port);
    assert_eq!(
        read_message_port_string(&message_port_registry, &mut port_wake_rx, first_client_port,)
            .await,
        "sent"
    );

    message_port_registry.enqueue_message_to_message_port(
        second_client_port,
        serialize_test_post_message_value("'report'"),
    );
    message_port_registry.wake_message_port_if_pending(second_worker_port);
    assert_eq!(
        read_message_port_string(
            &message_port_registry,
            &mut port_wake_rx,
            second_client_port,
        )
        .await,
        "silent"
    );

    first.terminate();
    second.terminate();
}

#[tokio::test]
async fn blob_url_shared_worker_broadcast_channel_uses_constructor_storage_key() {
    ensure_v8();
    let (port_wake_tx, mut port_wake_rx) = tokio::sync::mpsc::unbounded_channel();
    let message_port_registry = crate::message_port_runtime::new_message_port_registry();
    let broadcast_channel_registry =
        crate::broadcast_channel_runtime::new_broadcast_channel_registry();
    let browser_context_runtime =
        crate::runtime::RendererBrowserContextRuntime::new_with_registries_for_test(
            message_port_registry.clone(),
            broadcast_channel_registry.clone(),
        );
    let constructor_storage_key = moli_storage_key::MoliStorageKey::new(
        "https://app.example".to_owned(),
        "https://app.example".to_owned(),
        None,
        moli_storage_key::StoragePartitionRelation::FirstParty,
    );
    let (broadcast_wake_tx, mut broadcast_wake_rx) = tokio::sync::mpsc::unbounded_channel();
    let page_channel_id = broadcast_channel_registry.create_broadcast_channel(
        constructor_storage_key.clone(),
        "blob-shared-worker-constructor-bc".to_owned(),
        crate::broadcast_channel_runtime::BroadcastChannelOwner::Worker(broadcast_wake_tx),
    );
    let worker_source = r#"
        addEventListener("connect", event => {
            const port = event.ports[0];
            const channel = new BroadcastChannel("blob-shared-worker-constructor-bc");
            port.onmessage = event => {
                if (event.data === "send") {
                    channel.postMessage("from-worker");
                    port.postMessage("posted");
                }
            };
            port.start();
        });
    "#;

    let mut worker = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(
            worker_source.into(),
            "blob:https://app.example/blob-shared-worker.js".into(),
        )
        .with_worker_context_runtime(browser_context_runtime.worker_context_runtime())
        .with_storage_key_top_level_site(Some("https://app.example".to_owned()))
        .with_creator_storage_key(constructor_storage_key.clone())
        .with_global_kind(crate::worker::WorkerGlobalKind::Shared {
            name: "blob-shared".to_owned(),
            storage_key: constructor_storage_key,
        }),
    );

    let (client_port_id, worker_port_id) =
        connect_shared_worker_test_port(&mut worker, &message_port_registry, &port_wake_tx);
    message_port_registry.enqueue_message_to_message_port(
        client_port_id,
        serialize_test_post_message_value("'send'"),
    );
    message_port_registry.wake_message_port_if_pending(worker_port_id);

    let mut saw_ack = false;
    let mut broadcast_message = None;
    let message = loop {
        match broadcast_wake_rx.try_recv() {
            Ok(crate::worker::WorkerMessage::BroadcastChannelWake(channel_id)) => {
                assert_eq!(channel_id, page_channel_id);
                match broadcast_channel_registry.take_pending_broadcast_channel_event(channel_id) {
                    Some(crate::broadcast_channel_runtime::BroadcastChannelEvent::Message(
                        payload,
                    )) => {
                        broadcast_message = Some(inspect_payload(&payload, "String(__wire)"));
                    }
                    None => panic!("BroadcastChannel woke without a pending event"),
                }
            }
            Ok(other) => panic!("unexpected BroadcastChannel owner wake: {other:?}"),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty) => {}
            Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                panic!("BroadcastChannel owner wake channel closed")
            }
        }
        match port_wake_rx.try_recv() {
            Ok(crate::worker::WorkerMessage::MessagePortWake(port_id, _))
                if port_id == client_port_id =>
            {
                let payload = message_port_registry
                    .take_pending_message_port_message(client_port_id)
                    .expect("client port should have an ack message");
                saw_ack |= inspect_payload(&payload, "String(__wire)") == "posted";
            }
            Ok(crate::worker::WorkerMessage::MessagePortWake(..)) => {}
            Ok(other) => {
                panic!("unexpected owner wake while waiting for BroadcastChannel: {other:?}")
            }
            Err(tokio::sync::mpsc::error::TryRecvError::Empty) => {}
            Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                panic!("MessagePort owner wake channel closed")
            }
        }
        if saw_ack && let Some(message) = broadcast_message.take() {
            break message;
        }
        timeout(TIMEOUT, async {
            tokio::select! {
                biased;
                wake = broadcast_wake_rx.recv() => {
                    let wake = wake.expect("BroadcastChannel owner wake channel should remain open");
                    let crate::worker::WorkerMessage::BroadcastChannelWake(channel_id) = wake else {
                        panic!("unexpected BroadcastChannel owner wake: {wake:?}");
                    };
                    assert_eq!(channel_id, page_channel_id);
                    match broadcast_channel_registry.take_pending_broadcast_channel_event(channel_id) {
                        Some(crate::broadcast_channel_runtime::BroadcastChannelEvent::Message(payload)) => {
                            broadcast_message = Some(inspect_payload(&payload, "String(__wire)"));
                        }
                        None => panic!("BroadcastChannel woke without a pending event"),
                    }
                }
                wake = port_wake_rx.recv() => {
                    let wake = wake.expect("MessagePort owner wake channel should remain open");
                    let crate::worker::WorkerMessage::MessagePortWake(port_id, _) = wake else {
                        panic!("unexpected MessagePort owner wake: {wake:?}");
                    };
                    if port_id == client_port_id {
                        let payload = message_port_registry
                            .take_pending_message_port_message(client_port_id)
                            .expect("client port should have an ack message");
                        saw_ack |= inspect_payload(&payload, "String(__wire)") == "posted";
                    }
                }
            }
        })
        .await
        .expect("timed out waiting for BroadcastChannel or MessagePort completion");
    };
    assert_eq!(message, "from-worker");
    assert!(
        saw_ack,
        "worker should acknowledge after posting to BroadcastChannel"
    );

    worker.terminate();
}

fn connect_shared_worker_test_port(
    handle: &mut WorkerHandle,
    registry: &crate::message_port_runtime::SharedMessagePortRegistry,
    owner_wake: &tokio::sync::mpsc::UnboundedSender<crate::worker::WorkerMessage>,
) -> (crate::types::MessagePortId, crate::types::MessagePortId) {
    let (client_port_id, worker_port_id) = registry.create_entangled_message_port_pair(
        crate::message_port_runtime::MessagePortOwner::Worker(owner_wake.clone()),
    );
    registry.detach_message_port_owner_for_transfer(worker_port_id);
    handle
        .tx
        .send(crate::worker::WorkerMessage::SharedWorkerConnect(
            worker_port_id,
        ))
        .expect("connect shared worker");
    (client_port_id, worker_port_id)
}

async fn read_message_port_string(
    registry: &crate::message_port_runtime::SharedMessagePortRegistry,
    owner_wake: &mut tokio::sync::mpsc::UnboundedReceiver<crate::worker::WorkerMessage>,
    target_port_id: crate::types::MessagePortId,
) -> String {
    read_message_port_value(registry, owner_wake, target_port_id, "String(__wire)").await
}

async fn read_message_port_value(
    registry: &crate::message_port_runtime::SharedMessagePortRegistry,
    owner_wake: &mut tokio::sync::mpsc::UnboundedReceiver<crate::worker::WorkerMessage>,
    target_port_id: crate::types::MessagePortId,
    expression: &str,
) -> String {
    loop {
        let wake = timeout(TIMEOUT, owner_wake.recv())
            .await
            .expect("timed out waiting for MessagePort wake")
            .expect("MessagePort owner wake channel closed");
        match wake {
            crate::worker::WorkerMessage::MessagePortWake(port_id, _) if port_id == target_port_id => {
                if let Some(payload) = registry.take_pending_message_port_message(target_port_id) {
                    return inspect_payload(&payload, expression);
                }
                if registry.take_pending_message_port_close(target_port_id) {
                    continue;
                }
                panic!("MessagePort woke without message or close");
            }
            crate::worker::WorkerMessage::MessagePortWake(..) => continue,
            other => panic!("expected MessagePort wake, got {other:?}"),
        }
    }
}

async fn connect_shared_worker_test_port_and_read_now(
    handle: &mut WorkerHandle,
    registry: &crate::message_port_runtime::SharedMessagePortRegistry,
    owner_wake_tx: &tokio::sync::mpsc::UnboundedSender<crate::worker::WorkerMessage>,
    owner_wake_rx: &mut tokio::sync::mpsc::UnboundedReceiver<crate::worker::WorkerMessage>,
) -> f64 {
    let (client_port_id, worker_port_id) = registry.create_entangled_message_port_pair(
        crate::message_port_runtime::MessagePortOwner::Worker(owner_wake_tx.clone()),
    );
    registry.detach_message_port_owner_for_transfer(worker_port_id);
    handle
        .tx
        .send(crate::worker::WorkerMessage::SharedWorkerConnect(
            worker_port_id,
        ))
        .expect("connect shared worker");
    registry
        .enqueue_message_to_message_port(client_port_id, serialize_test_post_message_value("''"));
    registry.wake_message_port_if_pending(worker_port_id);

    loop {
        let wake = match timeout(TIMEOUT, owner_wake_rx.recv()).await {
            Ok(Some(wake)) => wake,
            Ok(None) => panic!("MessagePort owner wake channel closed before reply"),
            Err(error) => {
                let mut worker_events = Vec::new();
                while let Ok(message) = handle.try_recv() {
                    worker_events.push(match message {
                        WorkerToParentMessage::Post(payload) => stringify_payload(&payload),
                        other => format!("{other:?}"),
                    });
                }
                panic!(
                    "timed out waiting for SharedWorker MessagePort reply: {error:?}; worker_events={worker_events:?}"
                );
            }
        };
        match wake {
            crate::worker::WorkerMessage::MessagePortWake(port_id, _) if port_id == client_port_id => {
                if let Some(payload) = registry.take_pending_message_port_message(client_port_id) {
                    assert_eq!(inspect_payload(&payload, "__wire.length"), "4");
                    assert_eq!(inspect_payload(&payload, "__wire[0]"), "undefined");
                    assert_eq!(inspect_payload(&payload, "__wire[1]"), "object");
                    assert_eq!(inspect_payload(&payload, "__wire[2]"), "function");
                    assert_eq!(inspect_payload(&payload, "__wire[3] >= 0"), "true");
                    return inspect_payload(&payload, "__wire[3]")
                        .parse()
                        .expect("performance.now payload should be numeric");
                }
                if registry.take_pending_message_port_close(client_port_id) {
                    continue;
                }
                panic!("SharedWorker client port woke without message or close");
            }
            crate::worker::WorkerMessage::MessagePortWake(..) => continue,
            other => panic!("expected MessagePort wake, got {other:?}"),
        }
    }
}

// ─── setTimeout ─────────────────────────────────────────────────────

#[tokio::test]
async fn worker_settimeout() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        setTimeout(function() {
            postMessage("delayed");
        }, 50);
        "#
        .into(),
        "test://settimeout".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""delayed""#);
}

#[tokio::test]
async fn worker_settimeout_with_args() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        setTimeout(function(a, b) {
            postMessage(a + b);
        }, 10, 3, 4);
        "#
        .into(),
        "test://settimeout_args".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), "7");
}

#[tokio::test]
async fn worker_settimeout_accepts_callable_proxy_with_worker_global_receiver() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const callback = new Proxy(function() {}, {
            apply(_target, receiver, args) {
                postMessage(`${receiver === self}:${args[0] + args[1]}`);
                close();
            }
        });
        setTimeout(callback, 0, 3, 4);
        "#
        .into(),
        "test://settimeout_callable_proxy".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""true:7""#);
}

#[tokio::test]
async fn worker_settimeout_negative_delay_clamps_to_zero() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        setTimeout(function() {
            postMessage("timer");
        }, -1);
        postMessage("scheduled");
        "#
        .into(),
        "test://settimeout_negative_delay".into(),
    );

    let first = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(first), r#""scheduled""#);

    let second = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(second), r#""timer""#);
}

// ─── requestAnimationFrame ─────────────────────────────────────────

#[tokio::test]
async fn worker_request_animation_frame_accepts_callable_proxy_with_webidl_arguments() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const callback = new Proxy(function() {}, {
            apply(_target, receiver, args) {
                postMessage({
                    undefinedReceiver: receiver === undefined,
                    argumentCount: args.length,
                    finiteTimestamp: Number.isFinite(args[0])
                });
                close();
            }
        });
        requestAnimationFrame(callback);
        "#
        .into(),
        "test://request_animation_frame_callable_proxy".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#"{"undefinedReceiver":true,"argumentCount":1,"finiteTimestamp":true}"#
    );
}

#[tokio::test]
async fn worker_request_animation_frame_rejects_non_callable_callback() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        try {
            requestAnimationFrame({});
            postMessage("unexpected");
        } catch (error) {
            postMessage(error.name);
            close();
        }
        "#
        .into(),
        "test://request_animation_frame_non_callable".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""TypeError""#);
}

#[tokio::test]
async fn worker_cancel_animation_frame_cancels_exact_callback() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const animationFrameId = requestAnimationFrame(() => {
            postMessage("unexpected");
        });
        cancelAnimationFrame(animationFrameId);
        setTimeout(() => {
            postMessage("cancelled");
            close();
        }, 30);
        "#
        .into(),
        "test://cancel_animation_frame".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""cancelled""#);
}

#[tokio::test]
async fn worker_request_animation_frame_exception_routes_through_worker_global_onerror() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        onerror = function(message, _filename, _lineno, _colno, error) {
            postMessage(`${String(message).includes("frame-boom")}:${error.message}`);
            close();
            return true;
        };
        requestAnimationFrame(() => {
            throw new Error("frame-boom");
        });
        "#
        .into(),
        "test://request_animation_frame_onerror".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""true:frame-boom""#);
}

// ─── clearTimeout ───────────────────────────────────────────────────

#[tokio::test]
async fn worker_cleartimeout() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        let id = setTimeout(function() {
            postMessage("should not fire");
        }, 50);
        clearTimeout(id);
        setTimeout(function() {
            postMessage("ok");
        }, 100);
        "#
        .into(),
        "test://cleartimeout".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""ok""#);
}

#[tokio::test]
async fn worker_cleartimeout_after_timer_is_active() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        let id = setTimeout(function() {
            postMessage("should not fire");
        }, 100);
        setTimeout(function() {
            clearTimeout(id);
            setTimeout(function() {
                postMessage("ok");
            }, 40);
        }, 10);
        "#
        .into(),
        "test://cleartimeout_active".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""ok""#);
}

#[tokio::test]
async fn worker_postmessage_requires_argument() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        try {
            postMessage();
            postMessage("unexpected");
        } catch (error) {
            postMessage({
                name: error.name,
                required: String(error.message).includes("1 argument required")
            });
        }
        "#
        .into(),
        "test://postmessage_requires_argument".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#"{"name":"TypeError","required":true}"#
    );
}

#[tokio::test]
async fn worker_postmessage_function_throws_datacloneerror() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        try {
            postMessage(function nope() {});
            postMessage("unexpected");
        } catch (error) {
            postMessage(error.name);
        }
        "#
        .into(),
        "test://postmessage_datacloneerror".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""DataCloneError""#);
}

#[tokio::test]
async fn worker_postmessage_formdata_throws_datacloneerror() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        try {
            postMessage(new FormData());
            postMessage("unexpected");
        } catch (error) {
            postMessage(error.name);
        }
        "#
        .into(),
        "test://postmessage_formdata_datacloneerror".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""DataCloneError""#);
}

#[tokio::test]
async fn worker_postmessage_workernavigator_throws_datacloneerror() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        try {
            postMessage(navigator);
            postMessage("unexpected");
        } catch (error) {
            postMessage(error.name);
        }
        "#
        .into(),
        "test://postmessage_workernavigator_datacloneerror".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""DataCloneError""#);
}

#[tokio::test]
async fn worker_fallback_message_events_are_native_platform_objects() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        MessageEvent = undefined;
        onmessage = event => {
          let cloneResult = 'accepted';
          try { structuredClone({event}); }
          catch (error) { cloneResult = error.name; }
          postMessage({data: event.data, cloneResult});
          close();
        };
        postMessage('ready');
        "#
        .into(),
        "https://worker-fallback-identity.test/worker.js".into(),
    );
    let ready = timeout(TIMEOUT, handle.recv()).await.unwrap().unwrap();
    assert_eq!(expect_post_json(ready), r#""ready""#);
    handle.post_message(serialize_test_string("ping"));
    let result = timeout(TIMEOUT, handle.recv()).await.unwrap().unwrap();
    assert_eq!(
        expect_post_json(result),
        r#"{"data":"ping","cloneResult":"DataCloneError"}"#
    );
}

#[tokio::test]
async fn worker_does_not_expose_window_media_device_interfaces() {
    ensure_v8();
    let mut handle = spawn_worker("postMessage({MediaDeviceInfo:'MediaDeviceInfo' in self,InputDeviceInfo:'InputDeviceInfo' in self});close();".to_owned(), "https://media-device-worker.test/worker.js".into());
    let message = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(message),
        r#"{"MediaDeviceInfo":false,"InputDeviceInfo":false}"#
    );
}

#[tokio::test]
async fn worker_navigator_languages_are_frozen() {
    ensure_v8();
    let mut handle = spawn_worker(
        format!(
            "try {{ postMessage({}); }} catch (error) {{ postMessage(String(error)); }} close();",
            include_str!("../../../../../tests/fixtures/navigator-languages.js")
        ),
        "https://navigator-languages.test/worker.js".into(),
    );
    let message = timeout(TIMEOUT, handle.recv())
        .await
        .expect("worker language contract must settle")
        .expect("worker must return a language contract result");
    assert_eq!(expect_post_json(message), r#""ok""#);
}

#[tokio::test]
async fn worker_rectangle_clones_use_native_prototypes_and_message_channel_delivery() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        (async () => {
            const check = (ok, label) => { if (!ok) throw Error(label); };
            for (const name of ['DOMRect', 'DOMRectReadOnly']) {
                const C = self[name];
                const prototype = C.prototype;
                const rect = new C(-0, NaN, Infinity, -Infinity);
                Object.defineProperty(rect, 'x', {get() { throw Error('must read native state'); }});
                self[name] = () => { throw Error('must not call public constructor'); };
                try {
                    const clone = structuredClone({rect, again: rect});
                    check(clone.rect === clone.again, name + ' graph alias');
                    check(Object.getPrototypeOf(clone.rect) === prototype, name + ' intrinsic prototype');
                    check(Object.is(clone.rect.x, -0) && Number.isNaN(clone.rect.y) &&
                        clone.rect.width === Infinity && clone.rect.height === -Infinity, name + ' values');
                    const channel = new MessageChannel();
                    const received = new Promise(resolve => { channel.port2.onmessage = event => resolve(event.data); });
                    channel.port1.postMessage({rect, again: rect});
                    const message = await received;
                    check(message.rect === message.again && message.rect !== rect, name + ' message graph');
                    check(Object.getPrototypeOf(message.rect) === prototype, name + ' message receiver prototype');
                    check(Object.is(message.rect.x, -0) && Number.isNaN(message.rect.y) &&
                        message.rect.width === Infinity && message.rect.height === -Infinity, name + ' message values');
                    channel.port1.close();
                    channel.port2.close();
                } finally { self[name] = C; }
            }
            postMessage('passed');
            close();
        })().catch(error => { postMessage(String(error)); close(); });
        "#
        .into(),
        "https://worker-rectangle.test/clone.js".into(),
    );
    assert_eq!(recv_post_json(&mut handle).await, r#""passed""#);
}
