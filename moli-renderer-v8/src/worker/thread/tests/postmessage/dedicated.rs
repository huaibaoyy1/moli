use super::*;

#[tokio::test]
async fn worker_postmessage_arraybuffer_to_parent() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const bytes = new Uint8Array([7, 8, 9]);
        postMessage(bytes.buffer);
        "#
        .into(),
        "test://postmessage_arraybuffer".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    match msg {
        WorkerToParentMessage::Post(payload) => {
            let description = inspect_payload(
                &payload,
                r#"
                (() => [
                    __wire.constructor.name,
                    __wire.byteLength,
                    Array.from(new Uint8Array(__wire)).join(',')
                ].join('|'))()
                "#,
            );
            assert_eq!(description, "ArrayBuffer|3|7,8,9");
        }
        other => panic!("expected Post, got {other:?}"),
    }
}

#[tokio::test]
async fn worker_postmessage_image_data_to_parent_preserves_interface_and_pixels() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const imageData = new ImageData(new Uint8ClampedArray([1, 2, 3, 4]), 1, 1);
        imageData.data[0] = 128;
        postMessage(imageData);
        "#
        .into(),
        "test://postmessage_imagedata".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    match msg {
        WorkerToParentMessage::Post(payload) => {
            let description = inspect_payload_with_image_data(
                &payload,
                r#"
                (() => [
                    '' + __wire,
                    __wire.width,
                    __wire.height,
                    __wire.colorSpace,
                    Array.from(__wire.data).join(',')
                ].join('|'))()
                "#,
            );
            assert_eq!(description, "[object ImageData]|1|1|srgb|128,2,3,4");
        }
        other => panic!("expected Post, got {other:?}"),
    }
}

#[tokio::test]
async fn worker_broadcast_channel_delivers_structured_data() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const receiver = new BroadcastChannel("plain-worker");
        const sender = new BroadcastChannel("plain-worker");
        receiver.onmessage = event => {
            postMessage([
                event.data.marker,
                event.data.nested.text,
                event.data.list.join(','),
                event.origin,
                event.ports.length,
                receiver.name
            ].join('|'));
        };
        sender.postMessage({
            marker: 23,
            nested: { text: "worker" },
            list: [3, 4]
        });
        "#
        .into(),
        "https://worker.example/broadcast".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#""23|worker|3,4|https://worker.example|0|plain-worker""#
    );
}

#[tokio::test]
async fn worker_broadcast_channel_postmessage_preserves_webassembly_module() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const receiver = new BroadcastChannel("wasm-module-worker");
        const sender = new BroadcastChannel("wasm-module-worker");
        const module = new WebAssembly.Module(
            new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0])
        );
        receiver.onmessage = event => {
            const instance = new WebAssembly.Instance(event.data.module, {});
            postMessage([
                event instanceof MessageEvent,
                event.data.module instanceof WebAssembly.Module,
                event.data.module === module,
                Object.keys(instance.exports).length,
                event.data.label,
                event.origin,
                event.ports.length,
                receiver.name
            ].join('|'));
        };
        sender.postMessage({ label: "wasm", module });
        "#
        .into(),
        "https://worker.example/broadcast-wasm-module".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#""true|true|false|0|wasm|https://worker.example|0|wasm-module-worker""#
    );
}

#[tokio::test]
async fn worker_broadcast_channel_postmessage_after_self_close_is_ignored() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const receiver = new BroadcastChannel("closed-worker-postmessage");
        receiver.onmessage = () => postMessage("unexpected");
        const sender = new BroadcastChannel("closed-worker-postmessage");
        close();
        sender.postMessage("leak");
        postMessage("done");
        "#
        .into(),
        "https://worker.example/broadcast-close-after-create".into(),
    );

    assert_eq!(recv_post_json(&mut handle).await, r#""done""#);
    let result = timeout(TIMEOUT, handle.recv()).await.expect("timed out");
    assert!(
        result.is_none(),
        "closed worker BroadcastChannel should not deliver after self.close(): {result:?}"
    );
}

#[tokio::test]
async fn worker_broadcast_channel_created_after_self_close_is_detached() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        close();
        const receiver = new BroadcastChannel("closed-worker-create");
        receiver.onmessage = () => postMessage("unexpected");
        const sender = new BroadcastChannel("closed-worker-create");
        sender.postMessage("leak");
        postMessage("done:" + receiver.name + ":" + sender.name);
        "#
        .into(),
        "https://worker.example/broadcast-close-before-create".into(),
    );

    assert_eq!(
        recv_post_json(&mut handle).await,
        r#""done:closed-worker-create:closed-worker-create""#
    );
    let result = timeout(TIMEOUT, handle.recv()).await.expect("timed out");
    assert!(
        result.is_none(),
        "BroadcastChannel created after self.close() should stay detached: {result:?}"
    );
}

#[tokio::test]
async fn data_url_workers_do_not_share_broadcast_channel_by_null_origin() {
    ensure_v8();
    let registry = crate::broadcast_channel_runtime::new_broadcast_channel_registry();
    let top_level_site = Some("https://app.example".to_owned());

    let receiver_source = r#"
        const channel = new BroadcastChannel("opaque-worker");
        let sawMessage = false;
        channel.onmessage = event => {
            sawMessage = true;
            postMessage("unexpected:" + event.data + ":" + event.origin);
        };
        onmessage = event => {
            if (event.data === "report") {
                postMessage(sawMessage ? "receiver-received" : "receiver-silent");
            }
        };
        postMessage("receiver-ready");
    "#;
    let mut receiver =
        crate::worker::thread::spawn_worker_with_request_client_and_kind_network_policy_and_broadcast_channel_registry(
            receiver_source.into(),
            worker_data_url(receiver_source),
            worker_test_request_client(),
            WorkerScriptKind::Classic,
            crate::worker::handle::WorkerNetworkPolicy::default(),
            registry.clone(),
            top_level_site.clone(),
            None,
        );

    let sender_source = r#"
        const channel = new BroadcastChannel("opaque-worker");
        onmessage = event => {
            if (event.data === "go") {
                channel.postMessage("leak");
                postMessage("sender-sent");
            }
        };
        postMessage("sender-ready");
    "#;
    let mut sender =
        crate::worker::thread::spawn_worker_with_request_client_and_kind_network_policy_and_broadcast_channel_registry(
            sender_source.into(),
            worker_data_url(sender_source),
            worker_test_request_client(),
            WorkerScriptKind::Classic,
            crate::worker::handle::WorkerNetworkPolicy::default(),
            registry,
            top_level_site,
            None,
        );

    assert_eq!(recv_post_json(&mut receiver).await, r#""receiver-ready""#);
    assert_eq!(recv_post_json(&mut sender).await, r#""sender-ready""#);

    sender.post_message(serialize_test_string("go"));
    assert_eq!(recv_post_json(&mut sender).await, r#""sender-sent""#);

    receiver.post_message(serialize_test_string("report"));
    assert_eq!(recv_post_json(&mut receiver).await, r#""receiver-silent""#);

    sender.terminate();
    receiver.terminate();
}

#[tokio::test]
async fn nested_worker_broadcast_channel_inherits_parent_storage_key() {
    ensure_v8();
    let registry = crate::broadcast_channel_runtime::new_broadcast_channel_registry();
    let browser_context_runtime =
        crate::runtime::RendererBrowserContextRuntime::new_with_registries_for_test(
            crate::message_port_runtime::new_message_port_registry(),
            registry,
        );
    let creator_storage_key = moli_storage_key::MoliStorageKey::new(
        "null".to_owned(),
        "https://top.example".to_owned(),
        Some(moli_storage_key::OpaqueOriginNonce::new(19)),
        moli_storage_key::StoragePartitionRelation::Unknown,
    );

    let source = r#"
        const parentChannel = new BroadcastChannel("nested-worker-owner-key");
        parentChannel.onmessage = event => {
            postMessage("parent:" + event.data + ":" + event.origin);
            close();
        };
        const childSource = `
            const childChannel = new BroadcastChannel("nested-worker-owner-key");
            childChannel.onmessage = event => {
                childChannel.postMessage("child-saw:" + event.origin);
            };
            postMessage("ready");
        `;
        const childUrl = URL.createObjectURL(
            new Blob([childSource], { type: "text/javascript" })
        );
        const child = new Worker(childUrl);
        child.onmessage = event => {
            if (event.data === "ready") {
                parentChannel.postMessage("ping");
            }
        };
        child.onerror = event => {
            postMessage("child-error:" + event.message);
            close();
        };
    "#;
    let mut handle = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(source.into(), "blob:null/parent-worker".into())
            .with_worker_context_runtime(browser_context_runtime.worker_context_runtime())
            .with_storage_key_top_level_site(Some("https://ignored.example".to_owned()))
            .with_creator_storage_key(creator_storage_key),
    );

    assert_eq!(
        recv_post_json(&mut handle).await,
        r#""parent:child-saw:null:null""#
    );
    handle.terminate();
}

#[tokio::test]
async fn worker_postmessage_wasm_module_to_parent_preserves_module() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const bytes = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
        postMessage(new WebAssembly.Module(bytes));
        "#
        .into(),
        "test://postmessage_wasm_module".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    match msg {
        WorkerToParentMessage::Post(payload) => {
            assert!(payload.metadata.contains_wasm_module);
            assert!(payload.metadata.origin_check_required);
            assert!(payload.metadata.locked_to_sender_agent_cluster);
            let description = inspect_payload(
                &payload,
                r#"
                (() => {
                    const instance = new WebAssembly.Instance(__wire, {});
                    return [
                        __wire instanceof WebAssembly.Module,
                        Object.keys(instance.exports).length
                    ].join('|');
                })()
                "#,
            );
            assert_eq!(description, "true|0");
        }
        other => panic!("expected Post, got {other:?}"),
    }
}

#[tokio::test]
async fn worker_postmessage_wasm_module_from_parent_preserves_module() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        onmessage = function(event) {
            const instance = new WebAssembly.Instance(event.data, {});
            postMessage([
                event.data instanceof WebAssembly.Module,
                Object.keys(instance.exports).length
            ].join('|'));
        };
        "#
        .into(),
        "test://postmessage_wasm_module_from_parent".into(),
    );

    let payload = serialize_test_post_message_value(
        "new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]))",
    );
    assert!(payload.metadata.contains_wasm_module);
    assert!(payload.metadata.origin_check_required);
    assert!(payload.metadata.locked_to_sender_agent_cluster);
    handle.post_message(payload);

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""true|0""#);
}

#[tokio::test]
async fn worker_notification_data_rejects_webassembly_module_for_storage() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const createModule = () => new WebAssembly.Module(
            new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0])
        );
        const probe = (value) => {
            try {
                new Notification("title", { data: value });
                return "ok";
            } catch (error) {
                return error && error.name;
            }
        };

        let before = false;
        let after = false;
        const interleaved = probe([
            { get x() { before = true; return 1; } },
            createModule(),
            { get x() { after = true; return 2; } }
        ]);
        const plain = new Notification("plain", { data: { answer: 42 } });
        const missing = new Notification("missing");
        const explicitUndefined = new Notification(
            "explicit",
            { data: undefined }
        );
        const constructorActions = (() => {
            try {
                new Notification("actions", {
                    actions: [{ action: "reply", title: "Reply" }]
                });
                return "ok";
            } catch (error) {
                return error && error.name;
            }
        })();

        postMessage([
            typeof Notification,
            Notification.permission,
            Notification.maxActions,
            typeof Notification.requestPermission,
            plain.title,
            plain.actions.length,
            plain.data.answer,
            missing.data === null,
            explicitUndefined.data === null,
            constructorActions,
            probe(createModule()),
            interleaved,
            before,
            after
        ].join("|"));
        "#
        .into(),
        "https://example.test/worker_notification_storage_clone.js".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#""function|default|2|function|plain|0|42|true|true|TypeError|DataCloneError|DataCloneError|true|false""#
    );
}

#[tokio::test]
async fn worker_notification_permission_tracks_permission_overrides() {
    ensure_v8();
    let mut handle = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(
            r#"
            (async () => {
              const requested = await Notification.requestPermission();
              postMessage([Notification.permission, requested].join("|"));
            })().catch(error => {
              postMessage("error:" + error.name);
            });
            "#
            .into(),
            "https://example.test/worker-notification-permission.js".into(),
        )
        .with_network_policy(WorkerNetworkPolicy {
            permission_overrides: vec![crate::protocol_types::PermissionOverrideRegistration {
                permission: serde_json::Value::String("notifications".to_owned()),
                setting: "granted".to_owned(),
                origin: None,
                embedded_origin: None,
            }],
            ..WorkerNetworkPolicy::default()
        }),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""granted|granted""#);
}

#[tokio::test]
async fn worker_postmessage_arraybuffer_transfer_to_parent_detaches_sender() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const buffer = new Uint8Array([7, 8, 9]).buffer;
        postMessage(buffer, [buffer]);
        postMessage(buffer.byteLength);
        "#
        .into(),
        "test://postmessage_arraybuffer_transfer".into(),
    );

    let first = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    match first {
        WorkerToParentMessage::Post(payload) => {
            let description = inspect_payload(
                &payload,
                r#"
                (() => [
                    __wire.constructor.name,
                    __wire.byteLength,
                    Array.from(new Uint8Array(__wire)).join(',')
                ].join('|'))()
                "#,
            );
            assert_eq!(description, "ArrayBuffer|3|7,8,9");
        }
        other => panic!("expected Post, got {other:?}"),
    }

    let second = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(second), "0");
}

#[tokio::test]
async fn worker_postmessage_transfer_rejects_invalid_entry() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        try {
            postMessage("nope", [new Uint8Array([1])]);
            postMessage("unexpected");
        } catch (error) {
            postMessage(error.name);
        }
        "#
        .into(),
        "test://postmessage_transfer_invalid".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""DataCloneError""#);
}

#[tokio::test]
async fn worker_postmessage_rejects_wasm_memory_buffer_transfer_with_type_error() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        try {
            const buffer = new WebAssembly.Memory({ initial: 1 }).buffer;
            postMessage("nope", [buffer]);
            postMessage("unexpected");
        } catch (error) {
            postMessage({
                name: error && error.name,
                dataClone: error instanceof DOMException && error.name === "DataCloneError",
            });
        }
        "#
        .into(),
        "test://postmessage_wasm_memory_buffer_transfer".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#"{"name":"TypeError","dataClone":false}"#
    );
}

// ─── Ping-pong ──────────────────────────────────────────────────────

#[tokio::test]
async fn worker_pingpong() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        onmessage = function(e) {
            postMessage("pong:" + e.data);
        };
        "#
        .into(),
        "test://pingpong".into(),
    );

    handle.post_message(serialize_test_string("ping"));

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""pong:ping""#);
}

#[tokio::test]
async fn worker_onmessage_receives_messageevent_instance() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        onmessage = function(event) {
            postMessage({
                isMessageEvent: event instanceof MessageEvent,
                typeString: Object.prototype.toString.call(event),
                type: event.type,
                data: event.data
            });
        };
        "#
        .into(),
        "test://onmessage_event_instance".into(),
    );

    handle.post_message(serialize_test_string("ping"));

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#"{"isMessageEvent":true,"typeString":"[object MessageEvent]","type":"message","data":"ping"}"#
    );
}

#[tokio::test]
async fn worker_pingpong_object_payload() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        onmessage = function(e) {
            postMessage({
                nestedValue: e.data && e.data.nested && e.data.nested.value,
                listLength: Array.isArray(e.data && e.data.list) ? e.data.list.length : -1
            });
        };
        "#
        .into(),
        "test://pingpong_object".into(),
    );

    handle.post_message(serialize_test_value(
        r#"({ nested: { value: "ok" }, list: [1, 2, 3] })"#,
    ));

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#"{"nestedValue":"ok","listLength":3}"#
    );
}

#[tokio::test]
async fn worker_arraybuffer_round_trip_supports_dataview() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        onmessage = function(event) {
            const view = new DataView(event.data);
            postMessage(new Uint8Array([view.getUint8(0) + 1, view.getUint8(1) + 1]));
        };
        "#
        .into(),
        "test://arraybuffer_round_trip".into(),
    );

    handle.post_message(serialize_test_value("new Uint8Array([40, 41]).buffer"));

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    match msg {
        WorkerToParentMessage::Post(payload) => {
            let description = inspect_payload(
                &payload,
                r#"
                (() => [
                    __wire.constructor.name,
                    __wire.length,
                    Array.from(__wire).join(','),
                    String(__wire.buffer instanceof ArrayBuffer)
                ].join('|'))()
                "#,
            );
            assert_eq!(description, "Uint8Array|2|41,42|true");
        }
        other => panic!("expected Post, got {other:?}"),
    }
}

// ─── Multiple messages ──────────────────────────────────────────────

#[tokio::test]
async fn worker_multiple_messages() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        let count = 0;
        onmessage = function(e) {
            count++;
            postMessage(count);
        };
        "#
        .into(),
        "test://multi_msg".into(),
    );

    for expected in 1..=3 {
        handle.post_message(serialize_test_string("go"));
        let msg = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out")
            .expect("channel closed");
        assert_eq!(expect_post_json(msg), expected.to_string());
    }
}

// ─── Terminate ──────────────────────────────────────────────────────

#[tokio::test]
async fn worker_terminate() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        onmessage = function(e) {
            postMessage("alive");
        };
        "#
        .into(),
        "test://terminate".into(),
    );

    handle.post_message(serialize_test_string("check"));
    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert!(matches!(msg, WorkerToParentMessage::Post(_)));

    handle.terminate();

    let result = timeout(TIMEOUT, handle.recv()).await.expect("timed out");
    assert!(
        result.is_none(),
        "expected channel to close after terminate"
    );
}

#[tokio::test]
async fn nested_worker_terminate_drops_pending_messages() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const child = new Worker('data:text/javascript,postMessage(%22queued%22);');
        setTimeout(() => {
            child.terminate();
            child.onmessage = () => postMessage("bad");
            setTimeout(() => postMessage("done"), 0);
        }, 20);
        "#
        .into(),
        "https://nested-worker-terminate.test/parent.js".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""done""#);

    handle.terminate();
}

// ─── self.close() ───────────────────────────────────────────────────

#[tokio::test]
async fn worker_self_close() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        postMessage("before_close");
        close();
        "#
        .into(),
        "test://self_close".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert!(matches!(msg, WorkerToParentMessage::Post(_)));

    let result = timeout(TIMEOUT, handle.recv()).await.expect("timed out");
    assert!(
        result.is_none(),
        "expected channel to close after self.close()"
    );
}

// ─── Error propagation ──────────────────────────────────────────────

#[tokio::test]
async fn worker_does_not_expose_window_worklet_interfaces() {
    ensure_v8();
    let mut handle = spawn_worker(
        "postMessage({Worklet: 'Worklet' in self, AudioWorklet: 'AudioWorklet' in self}); close();"
            .to_owned(),
        "https://worklet-worker.test/worker.js".into(),
    );
    let message = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(message),
        r#"{"Worklet":false,"AudioWorklet":false}"#
    );
}

#[tokio::test]
async fn worker_error_propagation() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        throw new Error("worker error");
        "#
        .into(),
        "test://error".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    match msg {
        WorkerToParentMessage::Error {
            message, filename, ..
        } => {
            assert!(message.contains("worker error"), "got: {message}");
            assert_eq!(filename, "test://error");
        }
        other => panic!("expected Error, got {other:?}"),
    }
}

#[tokio::test]
async fn worker_origin_is_replaceable_across_worker_global_kinds() {
    ensure_v8();
    let storage_key = moli_storage_key::MoliStorageKey::new(
        "https://origin.test".to_owned(),
        "https://origin.test".to_owned(),
        None,
        moli_storage_key::StoragePartitionRelation::FirstParty,
    );
    let dedicated = crate::worker::WorkerGlobalKind::Dedicated {
        name: String::new(),
    };
    let cases = [
        (
            dedicated.clone(),
            "https://origin.test/worker.js",
            "https://origin.test",
        ),
        (dedicated.clone(), "data:text/javascript,", "null"),
        (
            dedicated,
            "blob:https://origin.test/worker-script",
            "https://origin.test",
        ),
        (
            crate::worker::WorkerGlobalKind::Shared {
                name: "origin".to_owned(),
                storage_key,
            },
            "https://origin.test/shared.js",
            "https://origin.test",
        ),
        (
            crate::worker::WorkerGlobalKind::Service {
                registration_id: ServiceWorkerRegistrationId::from_u64_for_test(1),
                version_id: ServiceWorkerVersionId::from_u64_for_test(1),
                scope_url: url::Url::parse("https://origin.test/").unwrap(),
            },
            "https://origin.test/sw.js",
            "https://origin.test",
        ),
    ];
    let probe = r#"
        function check(value, message) {
            if (!value) throw new Error(message);
        }
        function throwsTypeError(callback) {
            try { callback(); } catch (error) { return error instanceof TypeError; }
            return false;
        }
        function checkRequestReferrer() {
            const allowed = 'https://origin.test/referrer';
            const expected = expectedOrigin === 'null' ? 'about:client' : allowed;
            check(new Request('https://origin.test/resource', {referrer: allowed}).referrer === expected,
                  'Request referrer uses the internal worker origin');
            check(new Request('https://origin.test/resource', {referrer: 'https://other.test/referrer'}).referrer === 'about:client',
                  'Request rejects a cross-origin referrer');
        }
        const descriptor = Object.getOwnPropertyDescriptor(WorkerGlobalScope.prototype, 'origin');
        check(typeof descriptor?.get === 'function' && typeof descriptor.set === 'function', 'prototype accessor');
        check(descriptor.enumerable && descriptor.configurable, 'accessor flags');
        check(descriptor.get.length === 0 && descriptor.set.length === 1, 'accessor lengths');
        check(descriptor.get.name === 'get origin' && descriptor.set.name === 'set origin', 'accessor names');
        check(!Object.hasOwn(self, 'origin'), 'no initial own origin');
        check(self.origin === expectedOrigin && location.origin === expectedOrigin, 'initial origin');
        checkRequestReferrer();
        check(descriptor.get.call(null) === expectedOrigin && descriptor.get.call(undefined) === expectedOrigin, 'default getter receiver');

        const replacement = { [Symbol.toPrimitive]() { throw new Error('must not convert'); } };
        check(Reflect.set(WorkerGlobalScope.prototype, 'origin', replacement, self), 'replace through prototype');
        const own = Object.getOwnPropertyDescriptor(self, 'origin');
        check(own.value === replacement && own.writable && own.enumerable && own.configurable, 'replacement descriptor');
        check(descriptor.get.call(self) === expectedOrigin && location.origin === expectedOrigin, 'internal origin survives replacement');
        checkRequestReferrer();
        self.origin = 'https://other.test';
        check(self.origin === 'https://other.test', 'replace with a different origin');
        checkRequestReferrer();
        const symbol = Symbol('replacement');
        (() => { 'use strict'; self.origin = symbol; })();
        check(self.origin === symbol, 'strict assignment preserves value');
        check(delete self.origin, 'delete replacement');
        check(self.origin === expectedOrigin, 'deletion restores internal origin');

        for (const receiver of [{}, Object.create(self), WorkerGlobalScope.prototype, new Proxy(self, {})]) {
            const before = Object.getOwnPropertyDescriptor(receiver, 'origin');
            check(throwsTypeError(() => descriptor.get.call(receiver)), 'getter receiver check');
            check(throwsTypeError(() => descriptor.set.call(receiver, replacement)), 'setter receiver check');
            const after = Object.getOwnPropertyDescriptor(receiver, 'origin');
            check(after?.get === before?.get && after?.set === before?.set && after?.value === before?.value, 'invalid receiver not mutated');
            check(Object.hasOwn(receiver, 'origin') === (before !== undefined), 'invalid receiver own property unchanged');
        }
        descriptor.set.call(null, replacement);
        check(self.origin === replacement, 'default setter receiver');
        delete self.origin;
        descriptor.set.call(self);
        check(Object.hasOwn(self, 'origin') && self.origin === undefined, 'missing setter value');
        delete self.origin;

        const observed = (0, eval)("var origin; var originValues = []; for (origin of ['same-origin', 'cross-origin']) originValues.push(origin); originValues;");
        check(observed.join('|') === 'same-origin|cross-origin', 'global var assignments');
        delete self.origin;
        check(self.origin === expectedOrigin, 'origin survives global var assignments');

        Object.defineProperty(self, 'origin', {value: 'locked', writable: false, enumerable: true, configurable: false});
        check(throwsTypeError(() => descriptor.set.call(self, 'new')), 'failed replacement throws');
        check(self.origin === 'locked' && descriptor.get.call(self) === expectedOrigin, 'failed replacement preserves values');
        checkRequestReferrer();
    "#;
    for (kind, script_url, expected_origin) in cases {
        let (bootstrap_tx, mut bootstrap_rx) = tokio::sync::mpsc::unbounded_channel();
        let source = format!(
            "const expectedOrigin = {};\n{probe}",
            serde_json::to_string(expected_origin).unwrap(),
        );
        let handle = spawn_test_worker_with_options(
            WorkerSpawnOptions::new(source, script_url.to_owned())
                .with_global_kind(kind)
                .with_bootstrap_completion_sender(bootstrap_tx),
        );
        let bootstrap = timeout(TIMEOUT, bootstrap_rx.recv())
            .await
            .expect("origin probe should finish")
            .expect("origin probe should report completion");
        handle.terminate_and_join();
        bootstrap.result.unwrap_or_else(|error| {
            panic!("Worker origin probe failed for {script_url}: {error:?}")
        });
    }
}

#[tokio::test]
async fn worker_performance_now_uses_readonly_monotonic_time_origin() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const descriptor = Object.getOwnPropertyDescriptor(Performance.prototype, "timeOrigin");
        const before = performance.timeOrigin;
        try { performance.timeOrigin = before + 1000000; } catch (_) {}
        const after = performance.timeOrigin;
        const first = performance.now();
        const second = performance.now();
        postMessage({
            readonly: typeof descriptor.get === "function" && descriptor.set === undefined,
            unchanged: after === before,
            numeric: typeof first === "number" && typeof second === "number",
            monotonic: second >= first,
            noLegacyMemory: !("memory" in performance) && !("MemoryInfo" in self)
        });
        close();
        "#
        .into(),
        "test://worker_performance_now".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#"{"readonly":true,"unchanged":true,"numeric":true,"monotonic":true,"noLegacyMemory":true}"#
    );
}

#[tokio::test]
async fn worker_webgl_interfaces_share_native_value_and_event_bindings() {
    ensure_v8();
    let source = format!(
        "({}).then(passed => {{ postMessage({{ passed, failures: __nodeReplacementResults.failures }}); close(); }}, error => {{ postMessage({{ passed: false, failures: [String(error)] }}); close(); }});",
        include_str!("../../../../script_vm/tests/webgl_interfaces.js")
    );
    let mut handle = spawn_worker(source, "test://worker-webgl-interfaces".into());
    let message = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(message),
        r#"{"passed":true,"failures":[]}"#
    );
}

#[tokio::test]
async fn worker_offscreen_canvas_exposes_webgl_identity_consistently() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        const canvas = new OffscreenCanvas(1, 1);
        const gl = canvas.getContext("webgl");
        const debugInfo = gl.getExtension("WEBGL_debug_renderer_info");
        const twoDimensional = new OffscreenCanvas(1, 1).getContext("2d");
        postMessage({
            offscreenCanvas: typeof OffscreenCanvas,
            offscreen2d: typeof OffscreenCanvasRenderingContext2D,
            webgl: typeof WebGLRenderingContext,
            webgl2: typeof WebGL2RenderingContext,
            extensionGlobal: typeof WEBGL_debug_renderer_info,
            contextInstance: gl instanceof WebGLRenderingContext,
            twoDimensionalInstance:
                twoDimensional instanceof OffscreenCanvasRenderingContext2D,
            vendor: gl.getParameter(debugInfo.UNMASKED_VENDOR_WEBGL),
            renderer: gl.getParameter(debugInfo.UNMASKED_RENDERER_WEBGL)
        });
        close();
        "#
        .into(),
        "test://worker_offscreen_canvas_webgl".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#"{"offscreenCanvas":"function","offscreen2d":"function","webgl":"function","webgl2":"function","extensionGlobal":"undefined","contextInstance":true,"twoDimensionalInstance":true,"vendor":"Google Inc. (Intel)","renderer":"ANGLE (Intel, Intel(R) UHD Graphics 620 (0x00005917) Direct3D11 vs_5_0 ps_5_0, D3D11)"}"#
    );
}

