use super::*;

#[tokio::test]
async fn worker_compression_streams_roundtrip_all_formats() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        (async () => {
            const result = [];
            for (const format of ['deflate-raw', 'deflate', 'gzip', 'brotli']) {
                const source = new ReadableStream({start(c) {
                    c.enqueue(new TextEncoder().encode('worker 压缩流'));
                    c.close();
                }});
                const stream = source.pipeThrough(new CompressionStream(format))
                    .pipeThrough(new DecompressionStream(format));
                result.push(await new Response(stream).text());
            }
            postMessage(result);
        })().catch(e => postMessage([e.name,e.message]));
        "#
        .into(),
        "https://compression-worker.test/worker.js".into(),
    );
    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("worker compression must settle")
        .expect("worker must return roundtrip result");
    let result: serde_json::Value = serde_json::from_str(&expect_post_json(msg)).unwrap();
    assert_eq!(
        result,
        serde_json::json!([
            "worker 压缩流",
            "worker 压缩流",
            "worker 压缩流",
            "worker 压缩流"
        ])
    );
}

#[tokio::test]
async fn worker_console_capture_does_not_serialize_or_coerce_page_objects() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"
        let hits = 0;
        const object = {
            get property() { hits++; return 1; },
            toJSON() { hits++; return {}; },
            [Symbol.toPrimitive]() { hits++; return 'object'; }
        };
        const proxy = new Proxy({}, {
            get() { hits++; }, ownKeys() { hits++; return []; }
        });
        console.log(object, proxy);
        postMessage(hits);
    "#
        .into(),
        "https://console-worker.test/worker.js".into(),
    );
    loop {
        let message = timeout(TIMEOUT, handle.recv())
            .await
            .expect("worker console probe")
            .expect("worker result");
        if matches!(message, WorkerToParentMessage::Console(_)) {
            continue;
        }
        assert_eq!(expect_post_json(message), "0");
        break;
    }
}

#[tokio::test]
async fn worker_does_not_expose_window_only_webrtc_event_interfaces() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"postMessage([typeof RTCPeerConnectionIceEvent, typeof RTCDataChannelEvent]); close();"#
            .into(),
        "test://webrtc-event-exposure".into(),
    );
    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out waiting for worker WebRTC event exposure")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#"["undefined","undefined"]"#);
}

#[tokio::test]
async fn worker_postmessage_to_parent() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"postMessage("hello from worker");"#.into(),
        "test://postmessage".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), r#""hello from worker""#);
}

#[tokio::test]
async fn worker_postmessage_object() {
    ensure_v8();
    let mut handle = spawn_worker(
        r#"postMessage({ x: 1, y: "two" });"#.into(),
        "test://postmessage_obj".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    let json = expect_post_json(msg);
    assert!(
        json.contains(r#""x":1"#) || json.contains(r#""x": 1"#),
        "json: {json}"
    );
    assert!(
        json.contains(r#""y":"two""#) || json.contains(r#""y": "two""#),
        "json: {json}"
    );
}

#[tokio::test]
async fn worker_resource_owner_uses_context_slot_not_isolate_slot() {
    ensure_v8();
    let handle = spawn_worker(
        r#"postMessage("ready");"#.into(),
        "test://owner-slot".into(),
    );

    let diagnostics = timeout(TIMEOUT, handle.resource_owner_slot_diagnostics())
        .await
        .expect("timed out waiting for worker resource-owner slot diagnostics")
        .expect("worker resource-owner slot diagnostics should complete");

    assert!(
        diagnostics.context_slot_has_owner,
        "worker ResourceOwnerId must be installed on the worker global context"
    );
    assert!(
        diagnostics.current_owner_matches_context,
        "current_resource_owner_id must read the worker owner from the current context slot"
    );
    assert!(
        !diagnostics.isolate_slot_has_owner,
        "worker ResourceOwnerId must not be written to the V8 isolate slot"
    );
    assert!(
        !diagnostics.opfs_owner_state_materialized,
        "an unrelated worker must not eagerly allocate OPFS owner state"
    );
    assert_eq!(
        diagnostics.storage_constructor_materializations, 0,
        "an unrelated worker must not materialize storage constructors"
    );
    assert!(
        !diagnostics.storage_manager_materialized,
        "an unrelated worker must not eagerly create navigator.storage"
    );
    assert!(
        !diagnostics.storage_bucket_manager_materialized,
        "an unrelated worker must not eagerly create navigator.storageBuckets"
    );
}

#[tokio::test]
async fn worker_crypto_subtle_hmac_surface_matches_webcrypto_any_tests() {
    ensure_v8();
    // Chromium's WebCrypto WPT coverage is mostly `any.js`; keep a worker
    // smoke test so future runtime-state changes do not accidentally make the
    // worker global diverge from the window WebCrypto surface.
    let mut handle = spawn_worker(
        r#"
        (async () => {
            const failures = [];
            const typeErrorName = (fn) => {
                try {
                    fn();
                    return "resolved";
                } catch (error) {
                    return error.name;
                }
            };
            if (!(crypto instanceof Crypto)) {
                failures.push("crypto-instance");
            }
            if (!(crypto.subtle instanceof SubtleCrypto)) {
                failures.push("subtle-instance");
            }
            if (typeof CryptoKey !== "function") {
                failures.push("cryptokey-interface");
            }
            if (typeof SubtleCrypto.supports !== "function") {
                failures.push("supports-static");
            }
            const workerCryptoDescriptor = Object.getOwnPropertyDescriptor(
                WorkerGlobalScope.prototype,
                "crypto"
            );
            if (Object.prototype.hasOwnProperty.call(self, "crypto")) {
                failures.push("crypto-own-property");
            }
            if (typeof workerCryptoDescriptor?.get !== "function" || workerCryptoDescriptor.enumerable !== true) {
                failures.push("worker-crypto-descriptor");
            }
            if (crypto !== self.crypto || crypto !== workerCryptoDescriptor.get.call(self)) {
                failures.push("crypto-sameobject");
            }
            if (typeErrorName(() => workerCryptoDescriptor.get.call(WorkerGlobalScope.prototype)) !== "TypeError") {
                failures.push("worker-crypto-prototype-brand");
            }
            if (typeErrorName(() => Crypto.prototype.randomUUID.call({})) !== "TypeError") {
                failures.push("randomUUID-brand");
            }
            const key = await crypto.subtle.generateKey(
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign", "verify"]
            );
            const algorithmA = key.algorithm;
            const algorithmB = key.algorithm;
            const usagesA = key.usages;
            const usagesB = key.usages;
            if (algorithmA !== algorithmB || algorithmA.hash !== algorithmB.hash) {
                failures.push("algorithm-cached-wrapper");
            }
            if (usagesA !== usagesB) {
                failures.push("usages-cached-wrapper");
            }
            if (algorithmA.name !== "HMAC" || algorithmA.hash.name !== "SHA-256") {
                failures.push("algorithm-shape");
            }
            if (usagesA.join(",") !== "sign,verify") {
                failures.push("usages-shape");
            }
            const data = new TextEncoder().encode("worker hmac");
            const signature = await crypto.subtle.sign("HMAC", key, data);
            if (!await crypto.subtle.verify("HMAC", key, signature, data)) {
                failures.push("hmac-verify");
            }
            const uuid = crypto.randomUUID();
            const namespaceFormat = /^[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}$/;
            const version = parseInt(uuid.split("-")[2].slice(0, 2), 16) & 0b11110000;
            const variant = parseInt(uuid.split("-")[3].slice(0, 2), 16) & 0b11000000;
            if (!namespaceFormat.test(uuid) || version !== 0b01000000 || variant !== 0b10000000) {
                failures.push("randomUUID-shape");
            }
            postMessage(failures);
        })().catch((error) => {
            postMessage(["error:" + error.name + ":" + error.message]);
        });
        "#
        .into(),
        "https://worker-crypto.test/subtle-hmac-surface.js".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    let payload = expect_post_json(msg);
    handle.terminate_and_join();
    assert_eq!(payload, "[]");
}

#[tokio::test]
async fn worker_crypto_subtle_derive_bits_pbkdf2_uses_async_lane_and_matches_vector() {
    ensure_v8();
    // Worker WebCrypto deriveBits routes heavy KDF work through the worker-owned
    // async completion lane (spawn_blocking + completion channel) instead of the
    // synchronous callback fallback. Assert the lane resolves the well-known
    // RFC-style PBKDF2-HMAC-SHA256 vector so the off-loop path stays correct.
    let mut handle = spawn_worker(
        r#"
        (async () => {
            const enc = new TextEncoder();
            const baseKey = await crypto.subtle.importKey(
                "raw",
                enc.encode("password"),
                { name: "PBKDF2" },
                false,
                ["deriveBits"]
            );
            const bits = await crypto.subtle.deriveBits(
                {
                    name: "PBKDF2",
                    salt: enc.encode("salt"),
                    iterations: 1,
                    hash: "SHA-256"
                },
                baseKey,
                256
            );
            const hex = Array.from(new Uint8Array(bits))
                .map((b) => b.toString(16).padStart(2, "0"))
                .join("");
            postMessage(hex);
        })().catch((error) => {
            postMessage("error:" + error.name + ":" + error.message);
        });
        "#
        .into(),
        "https://worker-crypto.test/subtle-derive-bits-pbkdf2.js".into(),
    );

    let payload = recv_post_json(&mut handle).await;
    assert_eq!(
        payload,
        r#""120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b""#,
    );
}

#[tokio::test]
async fn worker_crypto_subtle_derive_bits_does_not_block_event_loop() {
    ensure_v8();
    // The point of the worker async lane is that heavy crypto runs on the
    // blocking pool, so the worker event loop keeps servicing other tasks while
    // a deriveBits is in flight. A concurrently scheduled timer must be able to
    // fire before the (intentionally expensive) derivation resolves.
    let mut handle = spawn_worker(
        r#"
        let timerFiredBeforeDerive = false;
        let deriveResolved = false;
        setTimeout(() => {
            timerFiredBeforeDerive = !deriveResolved;
        }, 0);
        (async () => {
            const enc = new TextEncoder();
            const baseKey = await crypto.subtle.importKey(
                "raw",
                enc.encode("password"),
                { name: "PBKDF2" },
                false,
                ["deriveBits"]
            );
            await crypto.subtle.deriveBits(
                {
                    name: "PBKDF2",
                    salt: enc.encode("salt"),
                    iterations: 1000000,
                    hash: "SHA-256"
                },
                baseKey,
                256
            );
            deriveResolved = true;
            postMessage(timerFiredBeforeDerive ? "timer-first" : "derive-first");
        })().catch((error) => {
            postMessage("error:" + error.name + ":" + error.message);
        });
        "#
        .into(),
        "https://worker-crypto.test/subtle-derive-bits-nonblocking.js".into(),
    );

    let payload = recv_post_json(&mut handle).await;
    assert_eq!(payload, r#""timer-first""#);
}

#[tokio::test]
async fn worker_crypto_subtle_derive_bits_processes_incoming_message_while_pending() {
    ensure_v8();
    // Beyond timers, the worker must keep handling parent postMessage traffic
    // while a heavy derivation is in flight. Start a 1,000,000-iteration
    // deriveBits, then post a message from the parent; the worker should
    // respond to that message before the derivation resolves.
    let mut handle = spawn_worker(
        r#"
        let deriveResolved = false;
        let pingHandledBeforeDerive = null;
        onmessage = (event) => {
            if (event.data === "ping") {
                pingHandledBeforeDerive = !deriveResolved;
                postMessage(pingHandledBeforeDerive ? "ping-first" : "ping-after-derive");
            }
        };
        (async () => {
            const enc = new TextEncoder();
            const baseKey = await crypto.subtle.importKey(
                "raw", enc.encode("password"), { name: "PBKDF2" }, false, ["deriveBits"]
            );
            await crypto.subtle.deriveBits(
                { name: "PBKDF2", salt: enc.encode("salt"), iterations: 1000000, hash: "SHA-256" },
                baseKey, 256
            );
            deriveResolved = true;
        })().catch((error) => {
            postMessage("error:" + error.name + ":" + error.message);
        });
        "#
        .into(),
        "https://worker-crypto.test/subtle-derive-bits-message-responsive.js".into(),
    );

    // Give the worker a moment to install onmessage and start the derivation,
    // then send the ping. The derivation is intentionally long enough that the
    // message must be serviced off the critical path.
    handle.post_message(serialize_test_string("ping"));
    let payload = recv_post_json(&mut handle).await;
    // The responsiveness contract ends while PBKDF2 is still in flight.
    // Terminate and join that live worker explicitly so this test also proves
    // teardown drops a late WebCrypto completion without racing process-wide
    // V8 shutdown.
    handle.terminate_and_join();
    assert_eq!(payload, r#""ping-first""#);
}

#[tokio::test]
async fn worker_crypto_get_random_values_quota_exceeded_error_matches_wpt_any() {
    ensure_v8();
    // WPT's getRandomValues.any.js uses assert_throws_quotaexceedederror(),
    // which checks the modern QuotaExceededError constructor/prototype shape
    // in the worker realm, not just DOMException.name/code.
    let mut handle = spawn_worker(
        r#"
        try {
            crypto.getRandomValues(new Uint8Array(65537));
            postMessage("no-throw");
        } catch (error) {
            postMessage([
                error.name,
                error.code,
                error.constructor === QuotaExceededError,
                error instanceof QuotaExceededError,
                error instanceof DOMException,
                Object.getPrototypeOf(QuotaExceededError.prototype) === DOMException.prototype
            ].join("|"));
        }
        close();
        "#
        .into(),
        "https://worker-crypto.test/get-random-values-quota.js".into(),
    );

    let payload = recv_post_json(&mut handle).await;
    assert_eq!(payload, r#""QuotaExceededError|22|true|true|true|true""#);
}

#[tokio::test]
async fn worker_structured_clone_global_clones_plain_data_for_wpt_vectors() {
    ensure_v8();
    // WebCrypto's ECDSA WPT vector helper uses structuredClone() while running
    // in both window and worker globals. Keep the worker surface wired to the
    // same structured-clone backend as postMessage/history state.
    let mut handle = spawn_worker(
        r#"
        const source = {
            nested: { value: 7 },
            bytes: new Uint8Array([1, 2, 3]).buffer
        };
        const clone = structuredClone(source);
        source.nested.value = 9;
        new Uint8Array(source.bytes)[0] = 99;
        postMessage([
            typeof structuredClone,
            clone !== source,
            clone.nested !== source.nested,
            clone.nested.value,
            Array.from(new Uint8Array(clone.bytes)).join(",")
        ].join("|"));
        close();
        "#
        .into(),
        "https://worker-crypto.test/structured-clone-global.js".into(),
    );

    let payload = recv_post_json(&mut handle).await;
    assert_eq!(payload, r#""function|true|true|7|1,2,3""#);
}

#[tokio::test]
async fn worker_crypto_subtle_hmac_parallel_operations_match_chromium_worker_intent() {
    ensure_v8();
    // Chromium legacy test: crypto/subtle/worker-subtle-crypto-concurrent.html.
    // Chromium's original worker stress case mixes HMAC, RSA, and AES-GCM. In
    // this no-new-deps branch Moli only has vetted HMAC primitives, so
    // keep the same concurrency shape but scope it to supported HMAC work.
    const WORKER_SOURCE: &str = r#"
        const hexBytes = (value) => value.length === 0
            ? new Uint8Array([])
            : new Uint8Array(value.match(/../g).map((byte) => parseInt(byte, 16)));
        const sameBytes = (left, right) => {
            const a = new Uint8Array(left);
            const b = new Uint8Array(right);
            return a.length === b.length && a.every((value, index) => value === b[index]);
        };
        const vector = {
            hash: "SHA-256",
            key: "9779d9120642797f1747025d5b22b7ac607cab08e1758f2f3a46c8be1e25c53b8c6a8f58ffefa176",
            message: "b1689c2591eaf3c9e66070f8a77954ffb81749f1b00346f9dfe0b2ee905dcc288baf4a92de3f4001dd9f44c468c3d07d6c6ee82faceafc97c2fc0fc0601719d2dcd0aa2aec92d1b0ae933c65eb06a03c9c935c2bad0459810241347ab87e9f11adb30415424c6c7f5f22a003b8ab8de54f6ded0e3ab9245fa79568451dfa258e",
            mac: "769f00d3e6a6cc1fb426a14a4f76c6462e6149726e0dee0ec0cf97a16605ac8b"
        };
        async function runHmacRound(index) {
            const failures = [];
            const keyBytes = hexBytes(vector.key);
            const messageBytes = hexBytes(vector.message);
            const macBytes = hexBytes(vector.mac);
            const key = await crypto.subtle.importKey(
                "raw",
                keyBytes,
                { name: "HMAC", hash: { name: vector.hash } },
                true,
                ["verify", "sign"]
            );
            if (
                key.type !== "secret" ||
                key.extractable !== true ||
                key.algorithm.name !== "HMAC" ||
                key.algorithm.hash.name !== vector.hash ||
                key.algorithm.length !== keyBytes.byteLength * 8 ||
                key.usages.join(",") !== "sign,verify"
            ) {
                failures.push(`shape:${index}`);
            }
            const [signature, verified, truncatedVerified, raw, jwk, generated] = await Promise.all([
                crypto.subtle.sign("HMAC", key, messageBytes),
                crypto.subtle.verify("HMAC", key, macBytes, messageBytes),
                crypto.subtle.verify("HMAC", key, macBytes.slice(0, macBytes.byteLength - 1), messageBytes),
                crypto.subtle.exportKey("raw", key),
                crypto.subtle.exportKey("jwk", key),
                crypto.subtle.generateKey({ name: "HMAC", hash: "SHA-1", length: 40 }, true, ["sign"])
            ]);
            if (!sameBytes(signature, macBytes)) failures.push(`sign:${index}`);
            if (verified !== true) failures.push(`verify:${index}`);
            if (truncatedVerified !== false) failures.push(`truncated:${index}`);
            if (!sameBytes(raw, keyBytes)) failures.push(`raw:${index}`);
            if (
                jwk.kty !== "oct" ||
                jwk.alg !== "HS256" ||
                jwk.ext !== true ||
                jwk.key_ops.join(",") !== "sign,verify" ||
                typeof jwk.k !== "string"
            ) {
                failures.push(`jwk:${index}`);
            }
            if (
                generated.type !== "secret" ||
                generated.algorithm.name !== "HMAC" ||
                generated.algorithm.hash.name !== "SHA-1" ||
                generated.algorithm.length !== 40 ||
                generated.usages.join(",") !== "sign"
            ) {
                failures.push(`generated:${index}`);
            }
            return failures;
        }
        (async () => {
            const results = await Promise.all(Array.from({ length: 8 }, (_, index) => runHmacRound(index)));
            postMessage([].concat(...results));
        })().catch((error) => {
            postMessage(["error:" + error.name + ":" + error.message]);
        });
    "#;
    let handles = (0..4)
        .map(|index| {
            spawn_worker(
                WORKER_SOURCE.into(),
                format!("https://worker-crypto.test/subtle-hmac-parallel-{index}.js"),
            )
        })
        .collect::<Vec<_>>();

    for mut handle in handles {
        let msg = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out")
            .expect("channel closed");
        assert_eq!(expect_post_json(msg), "[]");
        handle.terminate_and_join();
    }
}

#[tokio::test]
async fn worker_crypto_subtle_chacha20_poly1305_matches_tentative_any_intent() {
    ensure_v8();
    // The current ChaCha20-Poly1305 WebCrypto surface is still based on
    // tentative WPT, but it is exposed in both window and worker globals. Keep
    // a compact worker smoke for key import/export, AEAD, and wrapping.
    let mut handle = spawn_worker(
        r#"
        const sameBytes = (left, right) => {
            const a = new Uint8Array(left);
            const b = new Uint8Array(right);
            return a.length === b.length && a.every((value, index) => value === b[index]);
        };
        (async () => {
            const failures = [];
            const subtle = crypto.subtle;
            const keyBytes = new Uint8Array([
                0x60, 0x3d, 0xeb, 0x10, 0x15, 0xca, 0x71, 0xbe,
                0x2b, 0x73, 0xae, 0xf0, 0x85, 0x7d, 0x77, 0x81,
                0x1f, 0x35, 0x2c, 0x07, 0x3b, 0x61, 0x08, 0xd7,
                0x2d, 0x98, 0x10, 0xa3, 0x09, 0x14, 0xdf, 0xf4
            ]);
            const iv = new Uint8Array([
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x4a, 0x00, 0x00, 0x00, 0x00
            ]);
            const additionalData = new TextEncoder().encode("worker chacha aad");
            const data = new TextEncoder().encode("worker chacha plaintext");
            const key = await subtle.importKey(
                "raw-secret",
                keyBytes,
                "ChaCha20-Poly1305",
                true,
                ["encrypt", "decrypt", "wrapKey", "unwrapKey"]
            );
            if (
                key.type !== "secret" ||
                key.extractable !== true ||
                key.algorithm.name !== "ChaCha20-Poly1305" ||
                "length" in key.algorithm ||
                key.usages.join(",") !== "encrypt,decrypt,wrapKey,unwrapKey"
            ) {
                failures.push("shape");
            }
            if (!sameBytes(await subtle.exportKey("raw-secret", key), keyBytes)) {
                failures.push("raw-secret-export");
            }
            const algorithm = {
                name: "ChaCha20-Poly1305",
                iv,
                additionalData,
                tagLength: 128
            };
            const ciphertext = await subtle.encrypt(algorithm, key, data);
            if (!sameBytes(await subtle.decrypt(algorithm, key, ciphertext), data)) {
                failures.push("roundtrip");
            }

            const hmac = await subtle.importKey(
                "raw",
                new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8]),
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign"]
            );
            const wrapped = await subtle.wrapKey("raw", hmac, key, algorithm);
            const unwrapped = await subtle.unwrapKey(
                "raw",
                wrapped,
                key,
                algorithm,
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign"]
            );
            if (!sameBytes(await subtle.exportKey("raw", hmac), await subtle.exportKey("raw", unwrapped))) {
                failures.push("wrap-unwrap");
            }

            postMessage(failures);
        })().catch((error) => {
            postMessage(["error:" + error.name + ":" + error.message]);
        });
        "#
        .into(),
        "https://worker-crypto.test/subtle-chacha20-poly1305.js".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), "[]");
}

#[tokio::test]
async fn worker_postmessage_accepts_cryptokey_from_secure_parent() {
    ensure_v8();
    // Chromium WPT: webmessaging/resources/post-cryptokey-to-opener.html uses
    // CryptoKey as a postMessage host object. This test exercises the same
    // structured-clone boundary in the parent -> dedicated-worker direction and
    // verifies that the deserialized key still drives SubtleCrypto operations.
    let mut handle = spawn_worker(
        r#"
        onmessage = async event => {
            const failures = [];
            const key = event.data && event.data.key;
            const data = new Uint8Array([1, 2, 3, 4]);
            if (!(key instanceof CryptoKey)) failures.push("instance");
            if (key.extraProperty !== undefined) failures.push("expando");
            if (
                key.type !== "secret" ||
                key.extractable !== true ||
                key.algorithm.name !== "HMAC" ||
                key.algorithm.hash.name !== "SHA-256" ||
                key.algorithm.length !== 32 ||
                key.usages.join(",") !== "sign,verify"
            ) {
                failures.push("shape");
            }
            const signature = await crypto.subtle.sign("HMAC", key, data);
            if (!await crypto.subtle.verify("HMAC", key, signature, data)) {
                failures.push("verify");
            }
            postMessage([
                ...failures,
                new Uint8Array(signature).byteLength
            ]);
        };
        "#
        .into(),
        "https://worker-crypto.test/receive-cryptokey.js".into(),
    );

    let payload = serialize_test_crypto_value(
        r#"
        (async () => {
            const key = await crypto.subtle.importKey(
                "raw",
                new Uint8Array([0x30, 0x11, 0x22, 0x33]),
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign", "verify"]
            );
            key.extraProperty = "source-only";
            key.algorithm.name = "AES-GCM";
            key.usages.push("encrypt");
            return { key };
        })()
        "#,
    );
    handle.post_message(payload);

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(expect_post_json(msg), "[32]");
}

#[tokio::test]
async fn worker_postmessage_cryptokey_to_nonsecure_worker_fires_messageerror() {
    ensure_v8();
    // Chromium WPT: webmessaging/postMessage_CryptoKey_insecure.sub.html.
    // A receiver that does not expose secure-context-only `CryptoKey` cannot
    // deserialize the host object; the observable delivery result is
    // `messageerror`, not a successful `message` with missing data.
    let mut handle = spawn_worker(
        r#"
        onmessage = event => {
            postMessage(["message", event.type, event.data === undefined]);
        };
        onmessageerror = event => {
            postMessage([
                "messageerror",
                event.type,
                event.data === null,
                String("CryptoKey" in globalThis),
                typeof crypto.subtle
            ]);
        };
        "#
        .into(),
        "http://example.test/receive-cryptokey-insecure.js".into(),
    );

    let payload = serialize_test_crypto_value(
        r#"
        (async () => ({
            key: await crypto.subtle.importKey(
                "raw",
                new Uint8Array([0x30, 0x11, 0x22, 0x33]),
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign"]
            )
        }))()
        "#,
    );
    handle.post_message(payload);

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#"["messageerror","messageerror",true,"false","undefined"]"#
    );
}

#[tokio::test]
async fn worker_postmessage_cryptokey_exposure_ignores_public_constructor_overrides() {
    ensure_v8();
    for (url, setup, expected) in [
        (
            "https://worker-crypto.test/receive-cryptokey-override.js",
            "Object.defineProperty(globalThis, 'CryptoKey', {get() {throw new Error('public constructor read');}, configurable: true});",
            r#"["message","[object CryptoKey]"]"#,
        ),
        (
            "http://worker-crypto.test/receive-cryptokey-override.js",
            "globalThis.CryptoKey = function FakeCryptoKey() {};",
            r#"["messageerror",true]"#,
        ),
    ] {
        let callbacks = r#"
            onmessage = event => {
                postMessage([event.type, Object.prototype.toString.call(event.data.key)]);
            };
            onmessageerror = event => {
                postMessage([event.type, event.data === null]);
            };
        "#;
        let mut handle = spawn_worker(format!("{setup}\n{callbacks}"), url.into());
        let payload = serialize_test_crypto_value(
            r#"
            (async () => ({key: await crypto.subtle.importKey(
                "raw", new Uint8Array([1, 2, 3, 4]),
                {name: "HMAC", hash: "SHA-256"}, true, ["sign"]
            )}))()
            "#,
        );
        handle.post_message(payload);

        let msg = timeout(TIMEOUT, handle.recv())
            .await
            .expect("timed out")
            .expect("channel closed");
        assert_eq!(expect_post_json(msg), expected, "receiver {url}");
    }
}

#[tokio::test]
async fn worker_crypto_subtle_kdf_and_x25519_derivation_match_wpt_any_tests() {
    ensure_v8();
    // Chromium WPT marks WebCrypto derivation tests as `any.js`, so supported
    // derivation paths must work from dedicated workers as well as window
    // globals. Keep this worker test compact and vector-driven to cover the
    // same backend paths without duplicating the full window matrix.
    let mut handle = spawn_worker(
        r#"
        const sameBytes = (left, right) => {
            const a = new Uint8Array(left);
            const b = new Uint8Array(right);
            return a.length === b.length && a.every((value, index) => value === b[index]);
        };
        (async () => {
            const failures = [];
            const subtle = crypto.subtle;

            // Chromium legacy test:
            // crypto/subtle/hkdf/deriveBits-rfc5869-test-vectors.html.
            const hkdfInput = new Uint8Array([
                0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b,
                0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b,
                0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b
            ]);
            const hkdfSalt = new Uint8Array([
                0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06,
                0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c
            ]);
            const hkdfInfo = new Uint8Array([
                0xf0, 0xf1, 0xf2, 0xf3, 0xf4,
                0xf5, 0xf6, 0xf7, 0xf8, 0xf9
            ]);
            const hkdfExpected = new Uint8Array([
                0x3c, 0xb2, 0x5f, 0x25, 0xfa, 0xac, 0xd5, 0x7a,
                0x90, 0x43, 0x4f, 0x64, 0xd0, 0x36, 0x2f, 0x2a,
                0x2d, 0x2d, 0x0a, 0x90, 0xcf, 0x1a, 0x5a, 0x4c,
                0x5d, 0xb0, 0x2d, 0x56, 0xec, 0xc4, 0xc5, 0xbf,
                0x34, 0x00, 0x72, 0x08, 0xd5, 0xb8, 0x87, 0x18,
                0x58, 0x65
            ]);
            const hkdfKey = await subtle.importKey("raw", hkdfInput, "HKDF", false, ["deriveBits", "deriveKey"]);
            const hkdfParams = { name: "HKDF", hash: "SHA-256", salt: hkdfSalt, info: hkdfInfo };
            const hkdfBits = await subtle.deriveBits(hkdfParams, hkdfKey, hkdfExpected.byteLength * 8);
            if (!sameBytes(hkdfBits, hkdfExpected)) {
                failures.push("hkdf:deriveBits");
            }
            const hkdfHmac = await subtle.deriveKey(
                hkdfParams,
                hkdfKey,
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
            );
            if (!sameBytes(await subtle.exportKey("raw", hkdfHmac), hkdfExpected.slice(0, 16))) {
                failures.push("hkdf:deriveKey:hmac");
            }

            // Chromium legacy test:
            // crypto/subtle/pbkdf2/deriveBits-rfc6070-test-vectors.html.
            const pbkdf2Password = new Uint8Array([112, 97, 115, 115, 119, 111, 114, 100]);
            const pbkdf2Salt = new Uint8Array([115, 97, 108, 116]);
            const pbkdf2Expected = new Uint8Array([
                0x0c, 0x60, 0xc8, 0x0f, 0x96, 0x1f, 0x0e, 0x71,
                0xf3, 0xa9, 0xb5, 0x24, 0xaf, 0x60, 0x12, 0x06,
                0x2f, 0xe0, 0x37, 0xa6
            ]);
            const pbkdf2Key = await subtle.importKey("raw", pbkdf2Password, "PBKDF2", false, ["deriveBits", "deriveKey"]);
            const pbkdf2Params = { name: "PBKDF2", hash: "SHA-1", salt: pbkdf2Salt, iterations: 1 };
            const pbkdf2Bits = await subtle.deriveBits(pbkdf2Params, pbkdf2Key, pbkdf2Expected.byteLength * 8);
            if (!sameBytes(pbkdf2Bits, pbkdf2Expected)) {
                failures.push("pbkdf2:deriveBits");
            }
            const pbkdf2Aes = await subtle.deriveKey(
                pbkdf2Params,
                pbkdf2Key,
                { name: "AES-CBC", length: 128 },
                true,
                ["encrypt"]
            );
            if (!sameBytes(await subtle.exportKey("raw", pbkdf2Aes), pbkdf2Expected.slice(0, 16))) {
                failures.push("pbkdf2:deriveKey:aes");
            }

            // Chromium WPT:
            // WebCryptoAPI/derive_bits_keys/cfrg_curves_bits_fixtures.js.
            const x25519Private = new Uint8Array([
                48, 46, 2, 1, 0, 48, 5, 6, 3, 43, 101, 110, 4, 34, 4, 32,
                200, 131, 142, 118, 208, 87, 223, 183, 216, 201, 90, 105,
                225, 56, 22, 10, 221, 99, 115, 253, 113, 164, 210, 118,
                187, 86, 227, 168, 27, 100, 255, 97
            ]);
            const x25519Public = new Uint8Array([
                48, 42, 48, 5, 6, 3, 43, 101, 110, 3, 33, 0, 28, 242,
                177, 230, 2, 46, 197, 55, 55, 30, 215, 245, 62, 84, 250,
                17, 84, 216, 62, 152, 235, 100, 234, 81, 250, 229, 179,
                48, 124, 254, 151, 6
            ]);
            const x25519Expected = new Uint8Array([
                39, 104, 64, 157, 250, 185, 158, 194, 59, 140, 137, 185,
                63, 245, 136, 2, 149, 247, 97, 118, 8, 143, 137, 228,
                61, 254, 190, 126, 161, 149, 0, 8
            ]);
            const x25519PrivateKey = await subtle.importKey("pkcs8", x25519Private, "X25519", false, ["deriveBits"]);
            const x25519PublicKey = await subtle.importKey("spki", x25519Public, "X25519", false, []);
            const x25519Bits = await subtle.deriveBits(
                { name: "X25519", public: x25519PublicKey },
                x25519PrivateKey,
                256
            );
            if (!sameBytes(x25519Bits, x25519Expected)) {
                failures.push("x25519:deriveBits");
            }

            postMessage(failures);
        })().catch((error) => {
            postMessage(["error:" + error.name + ":" + error.message]);
        });
        "#
        .into(),
        "https://worker-crypto.test/subtle-kdf-x25519-derivation.js".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    let payload = expect_post_json(msg);
    handle.terminate_and_join();
    assert_eq!(payload, "[]");
}

#[tokio::test]
async fn worker_crypto_subtle_asymmetric_and_wrap_operations_match_any_global_intent() {
    ensure_v8();
    // The upstream WebCrypto suites exercise RSA, EC, EdDSA, and wrap/unwrap
    // as `any.js` tests. Keep a compact worker-global smoke so worker runtime
    // wiring cannot regress to only the HMAC/KDF subset while window coverage
    // stays green.
    let mut handle = spawn_worker(
        r#"
        const sameBytes = (left, right) => {
            const a = new Uint8Array(left);
            const b = new Uint8Array(right);
            return a.length === b.length && a.every((value, index) => value === b[index]);
        };
        (async () => {
            const failures = [];
            const subtle = crypto.subtle;
            const data = new TextEncoder().encode("worker asymmetric webcrypto");
            const raw128 = new Uint8Array([
                0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6,
                0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c
            ]);

            const aesKw = await subtle.importKey(
                "raw",
                raw128,
                "AES-KW",
                false,
                ["wrapKey", "unwrapKey"]
            );
            const hmac = await subtle.importKey(
                "raw",
                new Uint8Array([
                    1, 2, 3, 4, 5, 6, 7, 8,
                    9, 10, 11, 12, 13, 14, 15, 16
                ]),
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign"]
            );
            const wrapped = await subtle.wrapKey("raw", hmac, aesKw, "AES-KW");
            const unwrapped = await subtle.unwrapKey(
                "raw",
                wrapped,
                aesKw,
                "AES-KW",
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign"]
            );
            if (!sameBytes(await subtle.exportKey("raw", hmac), await subtle.exportKey("raw", unwrapped))) {
                failures.push("aes-kw-wrap-unwrap");
            }

            const rsaOaep = await subtle.generateKey(
                {
                    name: "RSA-OAEP",
                    modulusLength: 1024,
                    publicExponent: new Uint8Array([1, 0, 1]),
                    hash: "SHA-256"
                },
                true,
                ["encrypt", "decrypt"]
            );
            const rsaCiphertext = await subtle.encrypt("RSA-OAEP", rsaOaep.publicKey, data);
            if (!sameBytes(await subtle.decrypt("RSA-OAEP", rsaOaep.privateKey, rsaCiphertext), data)) {
                failures.push("rsa-oaep");
            }

            const ecdsa = await subtle.generateKey(
                { name: "ECDSA", namedCurve: "P-256" },
                true,
                ["sign", "verify"]
            );
            const ecdsaSignature = await subtle.sign(
                { name: "ECDSA", hash: "SHA-256" },
                ecdsa.privateKey,
                data
            );
            if (!await subtle.verify({ name: "ECDSA", hash: "SHA-256" }, ecdsa.publicKey, ecdsaSignature, data)) {
                failures.push("ecdsa");
            }

            const ed25519 = await subtle.generateKey("Ed25519", true, ["sign", "verify"]);
            const ed25519Signature = await subtle.sign("Ed25519", ed25519.privateKey, data);
            if (!await subtle.verify("Ed25519", ed25519.publicKey, ed25519Signature, data)) {
                failures.push("ed25519");
            }

            postMessage(failures);
        })().catch((error) => {
            postMessage(["error:" + error.name + ":" + error.message]);
        });
        "#
        .into(),
        "https://worker-crypto.test/subtle-asymmetric-and-wrap.js".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    let payload = expect_post_json(msg);
    handle.terminate_and_join();
    assert_eq!(payload, "[]");
}

#[tokio::test]
async fn worker_crypto_subtle_hidden_in_nonsecure_context_matches_wpt_historical() {
    ensure_v8();
    // Chromium WPT: WebCryptoAPI/historical.any.js plus webcrypto.idl.
    // Dedicated workers created from non-secure origins keep `crypto` and
    // getRandomValues(), but must not expose the secure-context-only
    // randomUUID/SubtleCrypto/CryptoKey surface.
    let mut handle = spawn_worker(
        r#"
        postMessage([
            String(crypto instanceof Crypto),
            typeof crypto.getRandomValues,
            String("randomUUID" in crypto),
            typeof crypto.randomUUID,
            String("randomUUID" in Crypto.prototype),
            String("subtle" in crypto),
            typeof crypto.subtle,
            String("SubtleCrypto" in globalThis),
            typeof globalThis.SubtleCrypto,
            String("CryptoKey" in globalThis),
            typeof globalThis.CryptoKey
        ]);
        "#
        .into(),
        "http://example.test/non-secure-worker.js".into(),
    );

    let msg = timeout(TIMEOUT, handle.recv())
        .await
        .expect("timed out")
        .expect("channel closed");
    assert_eq!(
        expect_post_json(msg),
        r#"["true","function","false","undefined","false","false","undefined","false","undefined","false","undefined"]"#
    );
}

