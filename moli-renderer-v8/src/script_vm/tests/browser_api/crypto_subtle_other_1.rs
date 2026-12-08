use super::*;

#[test]
fn crypto_subtle_same_object_does_not_leak_internal_slot() {
    let mut vm = new_storage_test_vm("https://example.com/");

    let result = vm
        .eval(
            r#"
            (() => {
              const cryptoOwnNames = Object.getOwnPropertyNames(crypto);
              const subtleOwnNames = Object.getOwnPropertyNames(crypto.subtle);
              return [
                crypto.subtle === crypto.subtle,
                crypto.subtle instanceof SubtleCrypto,
                Object.getPrototypeOf(crypto) === Crypto.prototype,
                Object.getPrototypeOf(crypto.subtle) === SubtleCrypto.prototype,
                cryptoOwnNames.some((name) => name.startsWith("__moli")),
                subtleOwnNames.some((name) => name.startsWith("__moli")),
                Object.keys(crypto).join(","),
                Object.keys(crypto.subtle).join(",")
              ].join("|");
            })()
            "#,
        )
        .expect("crypto subtle surface probe should evaluate");

    assert_eq!(result, "true|true|true|true|false|false||");
}
#[test]
fn crypto_subtle_prototype_methods_reject_wrong_receiver() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoSubtleReceiverProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const prototype = SubtleCrypto.prototype;
            const bytes = new Uint8Array(16);
            bytes.forEach((_, index) => { bytes[index] = index + 1; });
            const data = new Uint8Array([1, 2, 3]);
            const hmac = await subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              true,
              ["sign", "verify"]
            );
            const signature = await subtle.sign("HMAC", hmac, data);
            const aesCbc = await subtle.importKey(
              "raw",
              bytes,
              "AES-CBC",
              true,
              ["encrypt", "decrypt", "wrapKey", "unwrapKey"]
            );
            const aesKw = await subtle.importKey(
              "raw",
              bytes,
              "AES-KW",
              true,
              ["wrapKey", "unwrapKey"]
            );
            const hkdf = await subtle.importKey(
              "raw",
              bytes,
              "HKDF",
              false,
              ["deriveBits", "deriveKey"]
            );
            const x25519 = await subtle.generateKey(
              "X25519",
              true,
              ["deriveBits", "deriveKey"]
            );
            const hkdfParams = {
              name: "HKDF",
              hash: "SHA-256",
              salt: new Uint8Array([9]),
              info: new Uint8Array([8])
            };
            const callName = (method, ...args) => {
              try {
                return Promise.resolve(prototype[method].call({}, ...args)).then(
                  () => "resolved",
                  (error) => error.name
                );
              } catch (error) {
                return Promise.resolve(error.name);
              }
            };

            // WebIDL instance operations require a SubtleCrypto receiver before
            // argument conversion or operation-specific DOMException checks.
            globalThis.__cryptoSubtleReceiverProbe = await Promise.all([
              callName("digest", "SHA-256", data),
              callName("generateKey", { name: "HMAC", hash: "SHA-256" }, true, ["sign"]),
              callName("sign", "HMAC", hmac, data),
              callName("verify", "HMAC", hmac, signature, data),
              callName("encrypt", { name: "AES-CBC", iv: new Uint8Array(16) }, aesCbc, data),
              callName("decrypt", { name: "AES-CBC", iv: new Uint8Array(16) }, aesCbc, data),
              callName("deriveBits", hkdfParams, hkdf, 128),
              callName(
                "deriveKey",
                hkdfParams,
                hkdf,
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
              ),
              callName("getPublicKey", x25519.privateKey, []),
              callName("importKey", "raw", bytes, "AES-CBC", true, ["encrypt"]),
              callName("exportKey", "raw", hmac),
              callName("wrapKey", "raw", hmac, aesKw, "AES-KW"),
              callName(
                "unwrapKey",
                "raw",
                new Uint8Array(16),
                aesKw,
                "AES-KW",
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign"]
              )
            ]);
          })();
        })()
        "#,
    )
    .expect("crypto subtle receiver brand probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoSubtleReceiverProbe)")
        .expect("crypto subtle receiver brand promise chain should settle");

    assert_eq!(
        result,
        r#"["TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError"]"#
    );
}
#[test]
fn crypto_subtle_operation_lengths_match_webcrypto_idl() {
    let mut vm = new_storage_test_vm("https://example.com/");

    let result = vm
        .eval(
            r#"
            (() => {
              const prototype = SubtleCrypto.prototype;
              return [
                prototype.digest.length,
                prototype.generateKey.length,
                prototype.encrypt.length,
                prototype.decrypt.length,
                prototype.sign.length,
                prototype.verify.length,
                // WebCrypto defines deriveBits length as optional nullable, so
                // Function.length stops before that third argument.
                prototype.deriveBits.length,
                prototype.deriveKey.length,
                prototype.importKey.length,
                prototype.exportKey.length,
                prototype.wrapKey.length,
                prototype.unwrapKey.length,
                SubtleCrypto.supports.length
              ].join(",");
            })()
            "#,
        )
        .expect("crypto subtle operation length probe should evaluate");

    assert_eq!(result, "2,3,3,3,3,4,2,5,5,2,4,7,2");
}
#[test]
fn crypto_subtle_generated_key_algorithm_objects_keep_expected_shape() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoKeyAlgorithmProbe = ["pending"];
          (async () => {
            const hmac = await crypto.subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              true,
              ["sign", "verify"]
            );
            const aes = await crypto.subtle.generateKey(
              { name: "AES-GCM", length: 128 },
              true,
              ["encrypt", "decrypt"]
            );
            const rsa = await crypto.subtle.generateKey(
              {
                name: "RSA-OAEP",
                modulusLength: 1024,
                publicExponent: new Uint8Array([1, 0, 1]),
                hash: "SHA-256"
              },
              true,
              ["encrypt", "decrypt"]
            );
            const ecdsa = await crypto.subtle.generateKey(
              { name: "ECDSA", namedCurve: "P-256" },
              true,
              ["sign", "verify"]
            );
            globalThis.__cryptoKeyAlgorithmProbe = [
              Object.keys(hmac.algorithm).join(","),
              hmac.algorithm.name,
              Object.keys(hmac.algorithm.hash).join(","),
              hmac.algorithm.hash.name,
              String(hmac.algorithm.length),
              hmac.extractable,
              hmac.usages.join(","),
              Object.keys(aes.algorithm).join(","),
              aes.algorithm.name,
              String(aes.algorithm.length),
              Object.keys(rsa.publicKey.algorithm).join(","),
              rsa.publicKey.algorithm.name,
              Object.keys(rsa.publicKey.algorithm.hash).join(","),
              rsa.publicKey.algorithm.hash.name,
              String(rsa.publicKey.algorithm.modulusLength),
              Array.from(rsa.publicKey.algorithm.publicExponent).join("."),
              Object.keys(ecdsa.publicKey.algorithm).join(","),
              ecdsa.publicKey.algorithm.name,
              ecdsa.publicKey.algorithm.namedCurve
            ];
          })();
        })()
        "#,
    )
    .expect("crypto.subtle generateKey probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoKeyAlgorithmProbe)")
        .expect("crypto.subtle generateKey promise should settle");

    assert_eq!(
        result,
        r#"["name,hash,length","HMAC","name","SHA-256","512",true,"sign,verify","name,length","AES-GCM","128","name,hash,modulusLength,publicExponent","RSA-OAEP","name","SHA-256","1024","1.0.1","name,namedCurve","ECDSA","P-256"]"#
    );
}
#[test]
fn crypto_subtle_openssl_asymmetric_algorithms_are_reachable() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoOpenSslAsymmetricFailures = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const failures = [];
            const data = new TextEncoder().encode("openssl asymmetric webcrypto");
            const sameBytes = (left, right) => {
              const a = new Uint8Array(left);
              const b = new Uint8Array(right);
              return a.length === b.length && a.every((value, index) => value === b[index]);
            };
            const expect = (condition, label) => {
              if (!condition) failures.push(label);
            };

            try {
              const rsaOaep = await subtle.generateKey(
                {
                  name: "RSA-OAEP",
                  modulusLength: 1024,
                  publicExponent: new Uint8Array([1, 0, 1]),
                  hash: "SHA-256"
                },
                true,
                ["encrypt", "decrypt", "wrapKey", "unwrapKey"]
              );
              const label = new Uint8Array([7, 8, 9]);
              const ciphertext = await subtle.encrypt(
                { name: "RSA-OAEP", label },
                rsaOaep.publicKey,
                data
              );
              const plaintext = await subtle.decrypt(
                { name: "RSA-OAEP", label },
                rsaOaep.privateKey,
                ciphertext
              );
              expect(sameBytes(plaintext, data), "rsa-oaep-roundtrip");
              const aes = await subtle.generateKey(
                { name: "AES-GCM", length: 128 },
                true,
                ["encrypt", "decrypt"]
              );
              const wrapped = await subtle.wrapKey(
                "raw",
                aes,
                rsaOaep.publicKey,
                "RSA-OAEP"
              );
              const unwrapped = await subtle.unwrapKey(
                "raw",
                wrapped,
                rsaOaep.privateKey,
                "RSA-OAEP",
                "AES-GCM",
                true,
                ["encrypt", "decrypt"]
              );
              expect(
                sameBytes(await subtle.exportKey("raw", aes), await subtle.exportKey("raw", unwrapped)),
                "rsa-oaep-wrap"
              );

              const rsaPss = await subtle.generateKey(
                {
                  name: "RSA-PSS",
                  modulusLength: 1024,
                  publicExponent: new Uint8Array([1, 0, 1]),
                  hash: "SHA-256"
                },
                true,
                ["sign", "verify"]
              );
              const pssSignature = await subtle.sign(
                { name: "RSA-PSS", saltLength: 32 },
                rsaPss.privateKey,
                data
              );
              expect(
                await subtle.verify(
                  { name: "RSA-PSS", saltLength: 32 },
                  rsaPss.publicKey,
                  pssSignature,
                  data
                ),
                "rsa-pss"
              );

              const rsassa = await subtle.generateKey(
                {
                  name: "RSASSA-PKCS1-v1_5",
                  modulusLength: 1024,
                  publicExponent: new Uint8Array([1, 0, 1]),
                  hash: "SHA-256"
                },
                true,
                ["sign", "verify"]
              );
              const rsassaSignature = await subtle.sign("RSASSA-PKCS1-v1_5", rsassa.privateKey, data);
              expect(
                await subtle.verify("RSASSA-PKCS1-v1_5", rsassa.publicKey, rsassaSignature, data),
                "rsassa"
              );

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
              const ecdsaRawPublic = await subtle.exportKey("raw", ecdsa.publicKey);
              const importedEcdsaPublic = await subtle.importKey(
                "raw",
                ecdsaRawPublic,
                { name: "ECDSA", namedCurve: "P-256" },
                true,
                ["verify"]
              );
              expect(
                await subtle.verify(
                  { name: "ECDSA", hash: "SHA-256" },
                  importedEcdsaPublic,
                  ecdsaSignature,
                  data
                ),
                "ecdsa"
              );

              const ecdhA = await subtle.generateKey(
                { name: "ECDH", namedCurve: "P-256" },
                true,
                ["deriveBits", "deriveKey"]
              );
              const ecdhB = await subtle.generateKey(
                { name: "ECDH", namedCurve: "P-256" },
                true,
                ["deriveBits", "deriveKey"]
              );
              const ecdhBitsA = await subtle.deriveBits(
                { name: "ECDH", public: ecdhB.publicKey },
                ecdhA.privateKey,
                256
              );
              const ecdhBitsB = await subtle.deriveBits(
                { name: "ECDH", public: ecdhA.publicKey },
                ecdhB.privateKey,
                256
              );
              expect(sameBytes(ecdhBitsA, ecdhBitsB), "ecdh-bits");
              const ecdhHmac = await subtle.deriveKey(
                { name: "ECDH", public: ecdhB.publicKey },
                ecdhA.privateKey,
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
              );
              expect((await subtle.exportKey("raw", ecdhHmac)).byteLength === 16, "ecdh-derive-key");

              const ed25519 = await subtle.generateKey("Ed25519", true, ["sign", "verify"]);
              const ed25519Signature = await subtle.sign("Ed25519", ed25519.privateKey, data);
              expect(
                await subtle.verify("Ed25519", ed25519.publicKey, ed25519Signature, data),
                "ed25519"
              );
              const ed448 = await subtle.generateKey("Ed448", true, ["sign", "verify"]);
              const ed448Signature = await subtle.sign("Ed448", ed448.privateKey, data);
              expect(
                await subtle.verify("Ed448", ed448.publicKey, ed448Signature, data),
                "ed448"
              );

              const x448A = await subtle.generateKey("X448", true, ["deriveBits", "deriveKey"]);
              const x448B = await subtle.generateKey("X448", true, ["deriveBits", "deriveKey"]);
              const x448APublic = await subtle.getPublicKey(x448A.privateKey, []);
              const x448RawA = await subtle.exportKey("raw", x448A.publicKey);
              expect(
                sameBytes(await subtle.exportKey("raw", x448APublic), x448RawA),
                "x448-get-public"
              );
              const x448BitsA = await subtle.deriveBits(
                { name: "X448", public: x448B.publicKey },
                x448A.privateKey,
                448
              );
              const x448BitsB = await subtle.deriveBits(
                { name: "X448", public: x448A.publicKey },
                x448B.privateKey,
                448
              );
              expect(sameBytes(x448BitsA, x448BitsB), "x448-bits");
            } catch (error) {
              failures.push(`throw:${error && error.name}:${error && error.message}`);
            }

            globalThis.__cryptoOpenSslAsymmetricFailures = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle OpenSSL asymmetric probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoOpenSslAsymmetricFailures)")
        .expect("crypto subtle OpenSSL asymmetric promise chain should settle");

    assert_eq!(result, "[]");
}
#[test]
fn crypto_subtle_buffer_source_arguments_use_webidl_conversion() {
    let mut vm = new_storage_test_vm("https://example.com/");
    vm.enable_shared_buffers_for_test().expect("SAB consumer fixture should initialize");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoBufferSourceProbe = [];
          const bytes = new Uint8Array([97, 98, 99]);
          const view = new Uint8Array(bytes.buffer, 1, 1);
          const dataView = new DataView(new Uint8Array([100]).buffer);
          const shared = typeof SharedArrayBuffer === "function"
            ? new SharedArrayBuffer(16)
            : null;
          const rejection = (promise) => promise.then(
            () => "resolved",
            (error) => error.name
          );
          Promise.all([
            crypto.subtle.digest("SHA-256", bytes.buffer)
              .then((value) => new Uint8Array(value).length),
            crypto.subtle.digest("SHA-1", view)
              .then((value) => new Uint8Array(value).length),
            crypto.subtle.digest("SHA-384", dataView)
              .then((value) => new Uint8Array(value).length),
            rejection(crypto.subtle.digest("SHA-256")),
            rejection(crypto.subtle.digest("SHA-256", null)),
            rejection(crypto.subtle.digest("SHA-256", {})),
            crypto.subtle.generateKey(
              { name: "HMAC", hash: "SHA-512" },
              true,
              ["sign", "verify"]
            ).then((key) => crypto.subtle.sign("HMAC", key, view)
              .then((signature) => crypto.subtle.verify("HMAC", key, signature, view)
                .then((verified) => [
                  new Uint8Array(signature).length,
                  String(verified)
                ].join(":")))),
            shared
              ? crypto.subtle.importKey("raw", bytes, "HKDF", false, ["deriveBits"])
                  .then((key) => rejection(crypto.subtle.deriveBits(
                    { name: "HKDF", hash: "SHA-256", salt: new Uint8Array(shared), info: new Uint8Array(0) },
                    key,
                    128
                  )))
              : Promise.resolve("unsupported"),
            shared
              ? crypto.subtle.importKey("raw", bytes, "HKDF", false, ["deriveBits"])
                  .then((key) => rejection(crypto.subtle.deriveBits(
                    { name: "HKDF", hash: "SHA-256", salt: new Uint8Array(0), info: new Uint8Array(shared) },
                    key,
                    128
                  )))
              : Promise.resolve("unsupported"),
            shared
              ? crypto.subtle.importKey("raw", new Uint8Array(16), "AES-CBC", true, ["encrypt"])
                  .then((key) => rejection(crypto.subtle.encrypt(
                    { name: "AES-CBC", iv: new Uint8Array(shared) },
                    key,
                    bytes
                  )))
              : Promise.resolve("unsupported"),
            shared
              ? rejection(crypto.subtle.digest("SHA-256", shared))
              : Promise.resolve("unsupported"),
            shared
              ? rejection(crypto.subtle.digest("SHA-256", new Uint8Array(shared)))
              : Promise.resolve("unsupported"),
            shared
              ? rejection(crypto.subtle.importKey(
                  "raw",
                  new Uint8Array(shared),
                  "AES-CBC",
                  true,
                  ["encrypt"]
                ))
              : Promise.resolve("unsupported")
          ]).then((values) => {
            globalThis.__cryptoBufferSourceProbe = values;
          });
        })()
        "#,
    )
    .expect("crypto subtle BufferSource probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoBufferSourceProbe)")
        .expect("crypto subtle BufferSource promise chain should settle");

    assert_eq!(
        result,
        r#"[32,20,48,"TypeError","TypeError","TypeError","64:true","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError"]"#
    );
}
#[test]
fn crypto_subtle_shared_array_buffer_operation_parameters_reject() {
    let mut vm = new_storage_test_vm("https://example.com/");
    vm.enable_shared_buffers_for_test().expect("SAB consumer fixture should initialize");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoSharedArrayBufferOperationProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const shared = new SharedArrayBuffer(32);
            const sharedView = () => new Uint8Array(shared);
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );
            const data = new Uint8Array([1, 2, 3]);
            const raw128 = new Uint8Array([
              0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6,
              0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c
            ]);
            const raw256 = new Uint8Array([
              0x60, 0x3d, 0xeb, 0x10, 0x15, 0xca, 0x71, 0xbe,
              0x2b, 0x73, 0xae, 0xf0, 0x85, 0x7d, 0x77, 0x81,
              0x1f, 0x35, 0x2c, 0x07, 0x3b, 0x61, 0x08, 0xd7,
              0x2d, 0x98, 0x10, 0xa3, 0x09, 0x14, 0xdf, 0xf4
            ]);
            const hmac = await subtle.importKey(
              "raw",
              new Uint8Array([1, 2, 3, 4]),
              { name: "HMAC", hash: "SHA-256" },
              false,
              ["sign", "verify"]
            );
            const signature = await subtle.sign("HMAC", hmac, data);
            const aesGcm = await subtle.importKey(
              "raw",
              raw128,
              "AES-GCM",
              true,
              ["encrypt", "decrypt"]
            );
            const aesKw = await subtle.importKey(
              "raw",
              raw128,
              "AES-KW",
              false,
              ["unwrapKey"]
            );
            const chacha = await subtle.importKey(
              "raw-secret",
              raw256,
              "ChaCha20-Poly1305",
              true,
              ["encrypt", "decrypt"]
            );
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

            globalThis.__cryptoSharedArrayBufferOperationProbe = [
              await rejectionName(subtle.sign("HMAC", hmac, sharedView())),
              await rejectionName(subtle.verify("HMAC", hmac, sharedView(), data)),
              await rejectionName(subtle.verify("HMAC", hmac, signature, sharedView())),
              await rejectionName(subtle.encrypt(
                { name: "AES-GCM", iv: new Uint8Array(shared, 0, 12) },
                aesGcm,
                data
              )),
              await rejectionName(subtle.encrypt(
                { name: "AES-GCM", iv: new Uint8Array(12), additionalData: sharedView() },
                aesGcm,
                data
              )),
              await rejectionName(subtle.encrypt(
                { name: "AES-GCM", iv: new Uint8Array(12) },
                aesGcm,
                sharedView()
              )),
              await rejectionName(subtle.encrypt(
                { name: "ChaCha20-Poly1305", iv: new Uint8Array(shared, 0, 12) },
                chacha,
                data
              )),
              await rejectionName(subtle.encrypt(
                { name: "ChaCha20-Poly1305", iv: new Uint8Array(12), additionalData: sharedView() },
                chacha,
                data
              )),
              await rejectionName(subtle.encrypt(
                { name: "ChaCha20-Poly1305", iv: new Uint8Array(12) },
                chacha,
                sharedView()
              )),
              await rejectionName(subtle.unwrapKey(
                "raw",
                sharedView(),
                aesKw,
                "AES-KW",
                { name: "AES-GCM", length: 128 },
                true,
                ["encrypt"]
              )),
              await rejectionName(subtle.encrypt(
                { name: "RSA-OAEP", label: sharedView() },
                rsaOaep.publicKey,
                data
              ))
            ];
          })();
        })()
        "#,
    )
    .expect("crypto subtle SharedArrayBuffer operation parameter probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoSharedArrayBufferOperationProbe)")
        .expect("crypto subtle SharedArrayBuffer operation parameter promise chain should settle");

    assert_eq!(
        result,
        r#"["TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError"]"#
    );
}
#[test]
fn crypto_subtle_import_key_copies_key_data_before_algorithm_normalization() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoImportKeyOrderFailures = ["pending"];
          (async () => {
            const failures = [];
            const subtle = crypto.subtle;
            const sameBytes = (left, right) => {
              const a = new Uint8Array(left);
              return a.length === right.length && a.every((value, index) => value === right[index]);
            };
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            // Chromium: crypto/subtle/modify-importKey-data-during-normalization.html.
            // BufferSource keyData is copied before algorithm normalization, so
            // side effects from algorithm.name must not alter the imported key.
            const original = new Uint8Array([
              0x30, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
              0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff
            ]);
            const keyData = new Uint8Array(original);
            const mutatingAlgorithm = {
              get name() {
                keyData[0] = 0;
                keyData[1] = 0;
                return "aes-cbc";
              }
            };
            const imported = await subtle.importKey(
              "raw",
              keyData,
              mutatingAlgorithm,
              true,
              ["encrypt", "decrypt"]
            );
            if (!sameBytes(await subtle.exportKey("raw", imported), original)) {
              failures.push("raw-bytes-mutated-during-normalization");
            }

            const mutated = new Uint8Array(original);
            mutated[0] = 0;
            mutated[1] = 0;
            const importedAfterMutation = await subtle.importKey(
              "raw",
              keyData,
              "AES-CBC",
              true,
              ["encrypt", "decrypt"]
            );
            if (!sameBytes(await subtle.exportKey("raw", importedAfterMutation), mutated)) {
              failures.push("raw-bytes-not-read-on-second-import");
            }

            // Chromium importKey parses JsonWebKey dictionary members before
            // algorithm normalization. Getter side effects from algorithm.name
            // must not change the already-copied JWK key material.
            const jwkEvents = [];
            let jwkKeyMaterial = "MBEiM0RVZneImaq7zN3u_w";
            const jwkKeyData = {
              get kty() {
                jwkEvents.push("jwk-kty");
                return "oct";
              },
              get k() {
                jwkEvents.push("jwk-k");
                return jwkKeyMaterial;
              }
            };
            const jwkAlgorithm = {
              get name() {
                jwkEvents.push("alg-name");
                jwkKeyMaterial = "AAAAAAAAAAAAAAAAAAAAAA";
                return "AES-CBC";
              }
            };
            const importedJwk = await subtle.importKey(
              "jwk",
              jwkKeyData,
              jwkAlgorithm,
              true,
              ["encrypt", "decrypt"]
            );
            if (
              !sameBytes(await subtle.exportKey("raw", importedJwk), original) ||
              jwkEvents.indexOf("alg-name") < jwkEvents.indexOf("jwk-k") ||
              jwkEvents.indexOf("alg-name") < jwkEvents.indexOf("jwk-kty")
            ) {
              failures.push("jwk-not-copied-before-normalization:" + jwkEvents.join(","));
            }

            // Chromium: crypto/subtle/importKey-badParameters.html. The format
            // gate happens before usage validation, and invalid raw keyData is
            // rejected before algorithm.name is observed.
            const invalidFormat = await rejectionName(subtle.importKey(
              "invalid format",
              new Uint8Array(16),
              { name: "AES-CBC" },
              true,
              ["ENCRYPT"]
            ));
            if (invalidFormat !== "TypeError") {
              failures.push("invalid-format-order:" + invalidFormat);
            }

            const invalidUsage = await rejectionName(subtle.importKey(
              "raw",
              new Uint8Array(16),
              { name: "AES-CBC" },
              true,
              ["ENCRYPT"]
            ));
            if (invalidUsage !== "TypeError") {
              failures.push("invalid-key-usage:" + invalidUsage);
            }

            let invalidUsageAlgorithmGetterObserved = false;
            const invalidUsageBeforeAlgorithm = await rejectionName(subtle.importKey(
              "raw",
              new Uint8Array(16),
              { get name() { invalidUsageAlgorithmGetterObserved = true; return "AES-CBC"; } },
              true,
              ["ENCRYPT"]
            ));
            if (invalidUsageBeforeAlgorithm !== "TypeError" || invalidUsageAlgorithmGetterObserved) {
              failures.push("invalid-usage-order:" + invalidUsageBeforeAlgorithm + ":" + invalidUsageAlgorithmGetterObserved);
            }

            let algorithmGetterObserved = false;
            const invalidData = await rejectionName(subtle.importKey(
              "raw",
              [],
              { get name() { algorithmGetterObserved = true; return "AES-CBC"; } },
              true,
              ["encrypt"]
            ));
            if (invalidData !== "TypeError" || algorithmGetterObserved) {
              failures.push("invalid-key-data-order:" + invalidData + ":" + algorithmGetterObserved);
            }

            globalThis.__cryptoImportKeyOrderFailures = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle importKey ordering probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoImportKeyOrderFailures)")
        .expect("crypto subtle importKey ordering promise chain should settle");

    assert_eq!(result, "[]");
}
#[test]
fn crypto_subtle_import_key_format_errors_match_chromium_backend_order() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoImportKeyFormatOrderFailures = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const failures = [];
            const keyBytes = new Uint8Array(16);
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            // Chromium's AES/HMAC/KDF ImportKey backends switch on KeyFormat
            // before entering key-creation usage checks. Unsupported formats
            // must therefore remain NotSupportedError even when usages or KDF
            // extractability would also be invalid.
            const errors = await Promise.all([
              rejectionName(subtle.importKey("spki", keyBytes, "AES-GCM", true, ["sign"])),
              rejectionName(subtle.importKey("pkcs8", keyBytes, "AES-KW", true, ["encrypt"])),
              rejectionName(subtle.importKey(
                "spki",
                keyBytes,
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.importKey(
                "pkcs8",
                keyBytes,
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.importKey("jwk", { kty: "HKDF" }, "HKDF", true, ["encrypt"])),
              rejectionName(subtle.importKey("spki", keyBytes, "HKDF", true, ["encrypt"])),
              rejectionName(subtle.importKey("pkcs8", keyBytes, "PBKDF2", true, ["encrypt"])),
              rejectionName(subtle.importKey("raw", keyBytes, "HKDF", true, ["deriveBits"])),
              rejectionName(subtle.importKey("raw", keyBytes, "PBKDF2", false, ["encrypt"]))
            ]);
            const expected = [
              "NotSupportedError",
              "NotSupportedError",
              "NotSupportedError",
              "NotSupportedError",
              "NotSupportedError",
              "NotSupportedError",
              "NotSupportedError",
              "SyntaxError",
              "SyntaxError"
            ];
            if (errors.join(",") !== expected.join(",")) {
              failures.push("format-order:" + errors.join(","));
            }
            globalThis.__cryptoImportKeyFormatOrderFailures = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle importKey format ordering probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoImportKeyFormatOrderFailures)")
        .expect("crypto subtle importKey format ordering promise chain should settle");

    assert_eq!(result, "[]");
}
#[test]
fn crypto_subtle_algorithm_normalization_survives_child_context_detach() {
    let mut vm = new_parsed_test_vm(
        "https://webcrypto-context-detach.test/",
        "<!doctype html><html><body></body></html>",
    );

    vm.eval(
        r#"
            (() => {
              const makeFrame = (label, body) => {
                const frame = document.createElement("iframe");
                frame.srcdoc = `<!doctype html><script>
                  function closeOnAccess(object, key) {
                    const value = object[key];
                    Object.defineProperty(object, key, {
                      get() {
                        parent.document.body.removeChild(parent.__cryptoDetachFrame);
                        return value;
                      }
                    });
                  }
                  async function run() {
                    ${body}
                  }
                <\/script>`;
                document.body.appendChild(frame);
                return { label, frame };
              };

              globalThis.__cryptoDetachFrames = [
                makeFrame("digest", `
                  const algorithm = { name: "SHA-256" };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.digest(algorithm, new Uint8Array());
                `),
                makeFrame("generateKey", `
                  const algorithm = { name: "AES-GCM", length: 128 };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.generateKey(algorithm, true, ["encrypt"]);
                `),
                makeFrame("importKey", `
                  const algorithm = { name: "AES-GCM" };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.importKey(
                    "raw",
                    new Uint8Array(16),
                    algorithm,
                    true,
                    ["encrypt"]
                  );
                `),
                makeFrame("sign", `
                  const key = await crypto.subtle.importKey(
                    "raw",
                    new Uint8Array([1, 2, 3, 4]),
                    { name: "HMAC", hash: "SHA-256" },
                    true,
                    ["sign"]
                  );
                  const algorithm = { name: "HMAC" };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.sign(algorithm, key, new Uint8Array([5]));
                `),
                makeFrame("verify", `
                  const key = await crypto.subtle.importKey(
                    "raw",
                    new Uint8Array([1, 2, 3, 4]),
                    { name: "HMAC", hash: "SHA-256" },
                    true,
                    ["sign", "verify"]
                  );
                  const data = new Uint8Array([5]);
                  const signature = await crypto.subtle.sign("HMAC", key, data);
                  const algorithm = { name: "HMAC" };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.verify(algorithm, key, signature, data);
                `),
                makeFrame("deriveBits", `
                  const baseKey = await crypto.subtle.importKey(
                    "raw",
                    new Uint8Array([1, 2, 3, 4]),
                    "HKDF",
                    false,
                    ["deriveBits"]
                  );
                  const algorithm = {
                    name: "HKDF",
                    hash: "SHA-256",
                    salt: new Uint8Array([9]),
                    info: new Uint8Array([10])
                  };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.deriveBits(algorithm, baseKey, 128);
                `),
                makeFrame("deriveKey", `
                  const baseKey = await crypto.subtle.importKey(
                    "raw",
                    new Uint8Array([1, 2, 3, 4]),
                    "HKDF",
                    false,
                    ["deriveKey"]
                  );
                  const algorithm = {
                    name: "HKDF",
                    hash: "SHA-256",
                    salt: new Uint8Array([9]),
                    info: new Uint8Array([10])
                  };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.deriveKey(
                    algorithm,
                    baseKey,
                    { name: "AES-GCM", length: 128 },
                    true,
                    ["encrypt"]
                  );
                `),
                makeFrame("deriveKeyTarget", `
                  const baseKey = await crypto.subtle.importKey(
                    "raw",
                    new Uint8Array([1, 2, 3, 4]),
                    "HKDF",
                    false,
                    ["deriveKey"]
                  );
                  const derivedAlgorithm = { name: "AES-GCM", length: 128 };
                  closeOnAccess(derivedAlgorithm, "name");
                  return crypto.subtle.deriveKey(
                    {
                      name: "HKDF",
                      hash: "SHA-256",
                      salt: new Uint8Array([9]),
                      info: new Uint8Array([10])
                    },
                    baseKey,
                    derivedAlgorithm,
                    true,
                    ["encrypt"]
                  );
                `),
                makeFrame("encrypt", `
                  const key = await crypto.subtle.generateKey(
                    { name: "AES-GCM", length: 128 },
                    true,
                    ["encrypt"]
                  );
                  const algorithm = { name: "AES-GCM", iv: new Uint8Array(12) };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.encrypt(algorithm, key, new Uint8Array());
                `),
                makeFrame("decrypt", `
                  const key = await crypto.subtle.generateKey(
                    { name: "AES-GCM", length: 128 },
                    true,
                    ["decrypt"]
                  );
                  const algorithm = { name: "AES-GCM", iv: new Uint8Array(12) };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.decrypt(algorithm, key, new Uint8Array());
                `),
                makeFrame("wrapKey", `
                  const key = await crypto.subtle.importKey(
                    "raw",
                    new Uint8Array([1, 2, 3, 4]),
                    { name: "HMAC", hash: "SHA-256" },
                    true,
                    ["sign"]
                  );
                  const wrappingKey = await crypto.subtle.generateKey(
                    { name: "AES-GCM", length: 128 },
                    true,
                    ["wrapKey"]
                  );
                  const algorithm = { name: "AES-GCM", iv: new Uint8Array(12) };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.wrapKey("raw", key, wrappingKey, algorithm);
                `),
                makeFrame("unwrapKey", `
                  const unwrappingKey = await crypto.subtle.generateKey(
                    { name: "AES-GCM", length: 128 },
                    true,
                    ["unwrapKey"]
                  );
                  const algorithm = { name: "AES-GCM", iv: new Uint8Array(12) };
                  closeOnAccess(algorithm, "name");
                  return crypto.subtle.unwrapKey(
                    "raw",
                    new Uint8Array(),
                    unwrappingKey,
                    algorithm,
                    { name: "AES-GCM", length: 128 },
                    true,
                    ["encrypt"]
                  );
                `),
                makeFrame("unwrapKeyTarget", `
                  const unwrappingKey = await crypto.subtle.generateKey(
                    { name: "AES-GCM", length: 128 },
                    true,
                    ["unwrapKey"]
                  );
                  const keyAlgorithm = { name: "AES-GCM", length: 128 };
                  closeOnAccess(keyAlgorithm, "name");
                  return crypto.subtle.unwrapKey(
                    "raw",
                    new Uint8Array(),
                    unwrappingKey,
                    { name: "AES-GCM", iv: new Uint8Array(12) },
                    keyAlgorithm,
                    true,
                    ["encrypt"]
                  );
                `)
              ];
            })()
            "#,
    )
    .expect("crypto subtle detached context normalization setup should evaluate");
    let ready_count_expression = "String(globalThis.__cryptoDetachFrames.filter(({ frame }) => typeof frame.contentWindow.run === 'function').length)";
    for _ in 0..128 {
        if vm
            .eval(ready_count_expression)
            .expect("WebCrypto child-realm readiness should evaluate")
            == "13"
        {
            break;
        }
        let progressed = crate::script_vm::expect_ready_child_frame_owner_source_future_for_test(
            vm.run_next_child_frame_semantic_turn_for_test(),
        )
        .is_some();
        assert!(
            progressed,
            "WebCrypto child realms should have a runnable production owner source"
        );
    }
    assert_eq!(
        vm.eval(ready_count_expression)
            .expect("final WebCrypto child-realm readiness should evaluate"),
        "13",
        "all WebCrypto context-detach child realms should materialize"
    );

    vm.eval(
        r#"
            (() => {
              globalThis.__cryptoDetachResults = ["pending"];
              const runFrame = async ({ label, frame }) => {
                globalThis.__cryptoDetachFrame = frame;
                const child = frame.contentWindow;
                let outcome = "not-called";
                try {
                  const value = child.run();
                  if (value && typeof value.then === "function") {
                    outcome = "promise";
                    await value.catch(() => {});
                  } else {
                    outcome = String(value);
                  }
                } catch (error) {
                  outcome = error.name;
                }
                const detached = frame.contentWindow === null;
                delete globalThis.__cryptoDetachFrame;
                if (frame.parentNode) {
                  frame.remove();
                }
                return `${label}:${detached}:${outcome}`;
              };

              // Chromium WPT: WebCryptoAPI/algorithm-discards-context. The
              // algorithm.name getter can detach its originating child context;
              // operations must keep using the already converted values rather
              // than synchronously throwing while normalization continues.
              (async () => {
                const results = [];
                for (const frame of globalThis.__cryptoDetachFrames) {
                  results.push(await runFrame(frame));
                }
                globalThis.__cryptoDetachResults = results;
              })();
            })()
            "#,
    )
    .expect("crypto subtle detached context normalization probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoDetachResults)")
        .expect("crypto subtle detached context normalization promise chain should settle");

    assert_eq!(
        result,
        r#"["digest:true:promise","generateKey:true:promise","importKey:true:promise","sign:true:promise","verify:true:promise","deriveBits:true:promise","deriveKey:true:promise","deriveKeyTarget:true:promise","encrypt:true:promise","decrypt:true:promise","wrapKey:true:promise","unwrapKey:true:promise","unwrapKeyTarget:true:promise"]"#
    );
}
#[test]
fn crypto_subtle_import_key_unsupported_algorithm_promise_settles() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoImportKeyUnsupportedPromiseFailures = ["pending"];
          (async () => {
            const failures = [];
            const outcomes = [];
            let settled = false;

            // Chromium WPT crashtest:
            // WebCryptoAPI/import_export/crashtests/importKey-unsettled-promise.https.any.js.
            // The upstream test guards against an unsettled rejected promise
            // after unsupported JWK algorithm normalization. Locally we assert
            // the promise reaches the NotSupportedError rejection path after
            // microtasks run.
            crypto.subtle.importKey(
              "jwk",
              {},
              { name: "UNSUPPORTED", hash: "SHA-224" },
              true,
              []
            ).then(
              () => {
                settled = true;
                outcomes.push("resolved");
              },
              (error) => {
                settled = true;
                outcomes.push(error.name);
              }
            );

            await Promise.resolve();
            await Promise.resolve();
            if (!settled || outcomes.join(",") !== "NotSupportedError") {
              failures.push(`unsupported-importKey:${settled}:${outcomes.join(",")}`);
            }

            globalThis.__cryptoImportKeyUnsupportedPromiseFailures = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle unsupported importKey promise probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoImportKeyUnsupportedPromiseFailures)")
        .expect("crypto subtle unsupported importKey promise probe should settle");

    assert_eq!(result, "[]");
}
