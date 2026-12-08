#[test]
fn crypto_subtle_non_container_resource_limits_reject_large_inputs() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoNonContainerResourceLimitProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );
            const tooLargeRaw = new Uint8Array(1048577);
            const tooLargeOperation = new Uint8Array(16777217);
            const tooLargeLabel = new Uint8Array(65537);
            const rawAlgorithmTouched = [];
            let digestAlgorithmTouched = false;
            let signAlgorithmTouched = false;
            let verifyAlgorithmTouched = false;
            const rawAlgorithm = (format) => ({
              get name() {
                rawAlgorithmTouched.push(format);
                return "HMAC";
              },
              get hash() {
                return "SHA-256";
              }
            });
            const digestAlgorithm = {
              get name() {
                digestAlgorithmTouched = true;
                return "SHA-256";
              }
            };
            const signAlgorithm = {
              get name() {
                signAlgorithmTouched = true;
                return "HMAC";
              }
            };
            const verifyAlgorithm = {
              get name() {
                verifyAlgorithmTouched = true;
                return "HMAC";
              }
            };
            const hmacKey = await subtle.importKey(
              "raw",
              new Uint8Array([1]),
              { name: "HMAC", hash: "SHA-256" },
              false,
              ["sign", "verify"]
            );
            const hkdfKey = await subtle.importKey(
              "raw",
              new Uint8Array([2]),
              "HKDF",
              false,
              ["deriveBits"]
            );

            globalThis.__cryptoNonContainerResourceLimitProbe = [
              await rejectionName(subtle.importKey(
                "raw",
                tooLargeRaw,
                rawAlgorithm("raw"),
                false,
                ["sign"]
              )),
              await rejectionName(subtle.importKey(
                "raw-public",
                tooLargeRaw,
                rawAlgorithm("raw-public"),
                false,
                ["sign"]
              )),
              await rejectionName(subtle.importKey(
                "raw-private",
                tooLargeRaw,
                rawAlgorithm("raw-private"),
                false,
                ["sign"]
              )),
              await rejectionName(subtle.importKey(
                "raw-seed",
                tooLargeRaw,
                rawAlgorithm("raw-seed"),
                false,
                ["sign"]
              )),
              await rejectionName(subtle.importKey(
                "raw-secret",
                tooLargeRaw,
                rawAlgorithm("raw-secret"),
                false,
                ["sign"]
              )),
              rawAlgorithmTouched.join(","),
              await rejectionName(subtle.digest(
                digestAlgorithm,
                tooLargeOperation
              )),
              String(digestAlgorithmTouched),
              await rejectionName(subtle.sign(
                signAlgorithm,
                hmacKey,
                tooLargeOperation
              )),
              String(signAlgorithmTouched),
              await rejectionName(subtle.verify(
                verifyAlgorithm,
                hmacKey,
                tooLargeOperation,
                new Uint8Array()
              )),
              String(verifyAlgorithmTouched),
              await rejectionName(subtle.deriveBits(
                { name: "HKDF", hash: "SHA-256", salt: tooLargeRaw, info: new Uint8Array() },
                hkdfKey,
                128
              )),
              await rejectionName(subtle.encrypt(
                { name: "RSA-OAEP", label: tooLargeLabel },
                hmacKey,
                new Uint8Array()
              )),
              String(SubtleCrypto.supports(
                "deriveBits",
                { name: "HKDF", hash: "SHA-256", salt: tooLargeRaw, info: new Uint8Array() },
                128
              )),
              String(SubtleCrypto.supports(
                "encrypt",
                { name: "RSA-OAEP", label: tooLargeLabel }
              ))
            ];
          })();
        })()
        "#,
    )
    .expect("crypto subtle non-container resource-limit probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoNonContainerResourceLimitProbe)")
        .expect("crypto subtle non-container resource-limit promise chain should settle");

    assert_eq!(
        result,
        r#"["OperationError","OperationError","OperationError","OperationError","OperationError","","OperationError","true","OperationError","true","OperationError","true","OperationError","OperationError","false","false"]"#
    );
}
#[test]
fn crypto_subtle_backend_failures_use_stable_domexception_messages() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoBackendFailureMessageProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const rejectionShape = (promise) => promise.then(
              () => "resolved",
              (error) => `${error.name}:${error.message}:${error instanceof DOMException}`
            );

            const aesKey = await subtle.generateKey(
              { name: "AES-GCM", length: 128 },
              false,
              ["encrypt", "decrypt"]
            );
            const iv = new Uint8Array(12);
            const ciphertext = new Uint8Array(
              await subtle.encrypt({ name: "AES-GCM", iv }, aesKey, new Uint8Array([1, 2, 3]))
            );
            ciphertext[ciphertext.length - 1] ^= 1;

            const rsaPair = await subtle.generateKey(
              {
                name: "RSA-OAEP",
                modulusLength: 1024,
                publicExponent: new Uint8Array([1, 0, 1]),
                hash: "SHA-256"
              },
              true,
              ["encrypt", "decrypt"]
            );
            const malformedRsaCiphertext = new Uint8Array(128);

            const aesKwKey = await subtle.generateKey(
              { name: "AES-KW", length: 128 },
              true,
              ["wrapKey", "unwrapKey"]
            );
            const malformedWrappedKey = new Uint8Array([1, 2, 3]);

            const pkcs8 = new Uint8Array([
              48, 46, 2, 1, 0, 48, 5, 6, 3, 43, 101, 110, 4, 34, 4, 32,
              200, 131, 142, 118, 208, 87, 223, 183, 216, 201, 90, 105, 225,
              56, 22, 10, 221, 99, 115, 253, 113, 164, 210, 118, 187, 86,
              227, 168, 27, 100, 255, 97
            ]);
            const smallOrderSpki = new Uint8Array([
              48, 42, 48, 5, 6, 3, 43, 101, 110, 3, 33, 0, 0, 0, 0, 0, 0, 0,
              0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
              0, 0, 0, 0, 0
            ]);
            const x25519Private = await subtle.importKey(
              "pkcs8",
              pkcs8,
              "X25519",
              false,
              ["deriveBits"]
            );
            const smallOrderPublic = await subtle.importKey("spki", smallOrderSpki, "X25519", true, []);

            globalThis.__cryptoBackendFailureMessageProbe = await Promise.all([
              rejectionShape(subtle.decrypt({ name: "AES-GCM", iv }, aesKey, ciphertext)),
              rejectionShape(subtle.decrypt("RSA-OAEP", rsaPair.privateKey, malformedRsaCiphertext)),
              rejectionShape(subtle.unwrapKey(
                "raw",
                malformedWrappedKey,
                aesKwKey,
                "AES-KW",
                "AES-GCM",
                true,
                ["encrypt"]
              )),
              rejectionShape(subtle.deriveBits(
                { name: "X25519", public: smallOrderPublic },
                x25519Private,
                256
              ))
            ]);
          })();
        })()
        "#,
    )
    .expect("crypto subtle backend failure message probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoBackendFailureMessageProbe)")
        .expect("crypto subtle backend failure message promise chain should settle");

    assert_eq!(
        result,
        r#"["OperationError:OperationError:true","OperationError:OperationError:true","OperationError:OperationError:true","OperationError:OperationError:true"]"#
    );
}
#[test]
fn crypto_subtle_unwrap_key_normalizes_target_import_algorithm_first() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoUnwrapTargetAlgorithmProbe = [];
          (async () => {
            const subtle = crypto.subtle;
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );
            const bytes = new Uint8Array(16);
            bytes.forEach((_, index) => { bytes[index] = index + 1; });
            const wrapped = new Uint8Array(16);
            const unwrapAlgorithm = { name: "AES-CBC", iv: new Uint8Array(16) };
            const aesCbcUnwrap = await subtle.importKey(
              "raw",
              bytes,
              "AES-CBC",
              true,
              ["unwrapKey"]
            );
            const aesCbcDecryptOnly = await subtle.importKey(
              "raw",
              bytes,
              "AES-CBC",
              true,
              ["decrypt"]
            );
            const orderingEvents = [];
            const usageIterable = {
              [Symbol.iterator]() {
                orderingEvents.push("keyUsages");
                return ["sign"][Symbol.iterator]();
              }
            };
            const orderingResult = await rejectionName(subtle.unwrapKey(
              "raw",
              wrapped,
              aesCbcUnwrap,
              {
                get name() {
                  orderingEvents.push("unwrap-name");
                  return "AES-CBC";
                },
                iv: new Uint8Array(16)
              },
              {
                get name() {
                  orderingEvents.push("target-name");
                  return "HMAC";
                },
                get hash() {
                  orderingEvents.push("target-hash");
                  return "SHA-256";
                }
              },
              true,
              usageIterable
            ));
            const invalidWrappedEvents = [];
            const invalidWrappedResult = await rejectionName(subtle.unwrapKey(
              "raw",
              null,
              aesCbcUnwrap,
              unwrapAlgorithm,
              { name: "HMAC", hash: "SHA-256" },
              true,
              {
                [Symbol.iterator]() {
                  invalidWrappedEvents.push("keyUsages");
                  return ["sign"][Symbol.iterator]();
                }
              }
            ));

            globalThis.__cryptoUnwrapTargetAlgorithmProbe = await Promise.all([
              // Chromium parses keyUsages before normalizing either algorithm.
              rejectionName(subtle.unwrapKey(
                "raw",
                wrapped,
                aesCbcUnwrap,
                { name: "SHA-1" },
                { name: "HMAC" },
                true,
                9
              )),
              // The target algorithm is normalized as an importKey algorithm
              // before unwrapping-key capability checks.
              rejectionName(subtle.unwrapKey(
                "raw",
                wrapped,
                aesCbcDecryptOnly,
                unwrapAlgorithm,
                { name: "HMAC" },
                true,
                ["sign"]
              )),
              rejectionName(subtle.unwrapKey(
                "raw",
                wrapped,
                aesCbcDecryptOnly,
                unwrapAlgorithm,
                { name: "NOPE" },
                true,
                ["sign"]
              )),
              rejectionName(subtle.unwrapKey(
                "raw",
                wrapped,
                aesCbcDecryptOnly,
                unwrapAlgorithm,
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign"]
              )),
              rejectionName(subtle.unwrapKey(
                "raw",
                wrapped,
                aesCbcUnwrap,
                unwrapAlgorithm,
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign"]
              )),
              Promise.resolve(orderingResult + ":" + orderingEvents.join(",")),
              Promise.resolve(invalidWrappedResult + ":" + invalidWrappedEvents.join(","))
            ]);
          })();
        })()
        "#,
    )
    .expect("crypto subtle unwrap target algorithm probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoUnwrapTargetAlgorithmProbe)")
        .expect("crypto subtle unwrap target algorithm promise chain should settle");

    assert_eq!(
        result,
        r#"["TypeError","TypeError","NotSupportedError","InvalidAccessError","OperationError","OperationError:keyUsages,unwrap-name,target-name,target-hash","TypeError:"]"#
    );
}
#[test]
fn crypto_subtle_legacy_no_backend_error_edges_match_chromium() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoLegacyNoBackendErrorFailures = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const failures = [];
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            // Chromium legacy tests:
            // crypto/subtle/aes-ctr/generateKey-failures.html and the
            // keyUsages cases from crypto/subtle/aes-cbc/generateKey-failures.html.
            // These are front-end parameter errors and do not require an AES
            // implementation behind the generated-key path.
            const generateErrors = await Promise.all([
              rejectionName(subtle.generateKey({ name: "aes-ctr" }, true, ["encrypt", "decrypt"])),
              rejectionName(subtle.generateKey({ name: "aes-ctr", length: 70000 }, true, ["encrypt", "decrypt"])),
              rejectionName(subtle.generateKey({ name: "aes-ctr", length: -3 }, true, ["encrypt", "decrypt"])),
              rejectionName(subtle.generateKey({ name: "aes-ctr", length: -Infinity }, true, ["encrypt", "decrypt"])),
              rejectionName(subtle.generateKey({ name: "aes-cbc", length: 1024 }, true, -1)),
              rejectionName(subtle.generateKey({ name: "aes-cbc", length: 1024 }, true, null)),
              rejectionName(subtle.generateKey({ name: "aes-cbc", length: 1024 }, true, ["boo"]))
            ]);
            if (generateErrors.join(",") !== "TypeError,TypeError,TypeError,TypeError,TypeError,TypeError,TypeError") {
              failures.push("generate-errors:" + generateErrors.join(","));
            }

            // Chromium legacy test: crypto/subtle/aes-cbc/invalid-length.html.
            // The 176-bit raw key is rejected during AES key import, before any
            // encrypt/decrypt backend could be involved.
            const invalidLength = await rejectionName(subtle.importKey(
              "raw",
              new Uint8Array([
                0x8e, 0x73, 0xb0, 0xf7, 0xda, 0x0e, 0x64, 0x52,
                0xc8, 0x10, 0xf3, 0x2b, 0x80, 0x90, 0x79, 0xe5,
                0x62, 0xf8, 0xea, 0xd2, 0x52, 0x2c
              ]),
              { name: "aes-cbc" },
              true,
              ["encrypt", "decrypt"]
            ));
            if (invalidLength !== "DataError") {
              failures.push("aes-cbc-invalid-length:" + invalidLength);
            }

            // Chromium legacy test: crypto/subtle/aes-cbc/wrong-key-class.html.
            // A key-algorithm mismatch is observable before the local AES-CBC
            // encrypt backend is reached.
            const hmacKey = await subtle.importKey(
              "raw",
              new Uint8Array([0x61]),
              { name: "HMAC", hash: { name: "sha-1" } },
              true,
              ["sign", "verify"]
            );
            const wrongKeyClass = await rejectionName(subtle.encrypt(
              { name: "aes-cbc", iv: new Uint8Array(16) },
              hmacKey,
              new Uint8Array(64)
            ));
            if (wrongKeyClass !== "InvalidAccessError") {
              failures.push("aes-cbc-wrong-key-class:" + wrongKeyClass);
            }

            // Chromium legacy test: crypto/subtle/hkdf/exportKey.html.
            // HKDF keys are intentionally non-extractable; exportKey fails at
            // the common extractability gate, not at algorithm dispatch.
            const hkdfKey = await subtle.importKey(
              "raw",
              new Uint8Array([
                0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b,
                0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b,
                0x0b, 0x0b, 0x0b, 0x0b, 0x0b, 0x0b
              ]),
              { name: "HKDF" },
              false,
              ["deriveKey", "deriveBits"]
            );
            const hkdfExport = await rejectionName(subtle.exportKey("raw", hkdfKey));
            if (hkdfExport !== "InvalidAccessError") {
              failures.push("hkdf-export:" + hkdfExport);
            }

            globalThis.__cryptoLegacyNoBackendErrorFailures = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle legacy no-backend error probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoLegacyNoBackendErrorFailures)")
        .expect("crypto subtle legacy no-backend error promise chain should settle");

    assert_eq!(result, "[]");
}
#[test]
fn crypto_subtle_usage_reflection_matches_chromium_legacy() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoUsageReflectionFailures = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const failures = [];
            const aesBytes = new Uint8Array([
              0x8e, 0x73, 0xb0, 0xf7, 0xda, 0x0e, 0x64, 0x52,
              0xc8, 0x10, 0xf3, 0x2b, 0x80, 0x90, 0x79, 0xe5
            ]);
            const hmacBytes = new Uint8Array([
              0x6a, 0x18, 0xe4, 0x9f, 0xef, 0xf7, 0xf3, 0xb7,
              0xe0, 0x9e, 0xc8, 0x9b, 0x7f, 0x6d, 0xea, 0xb2,
              0xf6, 0xa1, 0x8e, 0x49, 0xfe, 0xff, 0x7f, 0x3b,
              0x7e, 0x09, 0xec, 0x89, 0xb7, 0xf6, 0xde, 0xab
            ]);

            // Chromium legacy tests:
            // crypto/subtle/cryptokey-interface-is-visible.html and
            // crypto/subtle/importKey-normalize-usages.html.
            const duplicateUsageKey = await subtle.importKey(
              "raw",
              aesBytes,
              { name: "aes-cbc" },
              true,
              ["decrypt", "decrypt", "encrypt", "wrapKey", "encrypt", "encrypt"]
            );
            if (!(duplicateUsageKey instanceof CryptoKey)) {
              failures.push("crypto-key-interface");
            }
            if (duplicateUsageKey.usages.join(",") !== "encrypt,decrypt,wrapKey") {
              failures.push("normalized-usages:" + duplicateUsageKey.usages.join(","));
            }

            // Chromium legacy test: crypto/subtle/jwk-export-use-values.html.
            const aesUsageCases = [
              [["encrypt"], "encrypt"],
              [["decrypt"], "decrypt"],
              [["encrypt", "decrypt"], "encrypt,decrypt"],
              [["wrapKey"], "wrapKey"],
              [["unwrapKey"], "unwrapKey"],
              [["wrapKey", "unwrapKey"], "wrapKey,unwrapKey"],
              [["encrypt", "decrypt", "wrapKey"], "encrypt,decrypt,wrapKey"],
              [["encrypt", "decrypt", "wrapKey", "unwrapKey"], "encrypt,decrypt,wrapKey,unwrapKey"]
            ];
            for (const [usages, expectedKeyOps] of aesUsageCases) {
              const key = await subtle.importKey(
                "raw",
                aesBytes,
                { name: "AES-CBC" },
                true,
                usages
              );
              const jwk = await subtle.exportKey("jwk", key);
              if (
                jwk.use !== undefined ||
                jwk.key_ops.join(",") !== expectedKeyOps ||
                jwk.alg !== "A128CBC" ||
                jwk.ext !== true
              ) {
                failures.push(`aes:${usages.join("+")}:${jwk.use}:${jwk.key_ops.join(",")}:${jwk.alg}:${jwk.ext}`);
              }
            }

            const hmacUsageCases = [
              [["sign"], "sign"],
              [["verify"], "verify"],
              [["sign", "verify"], "sign,verify"]
            ];
            for (const [usages, expectedKeyOps] of hmacUsageCases) {
              const key = await subtle.importKey(
                "raw",
                hmacBytes,
                { name: "hmac", hash: { name: "sha-256" } },
                true,
                usages
              );
              const jwk = await subtle.exportKey("jwk", key);
              if (
                jwk.use !== undefined ||
                jwk.key_ops.join(",") !== expectedKeyOps ||
                jwk.alg !== "HS256" ||
                jwk.ext !== true
              ) {
                failures.push(`hmac:${usages.join("+")}:${jwk.use}:${jwk.key_ops.join(",")}:${jwk.alg}:${jwk.ext}`);
              }
            }

            globalThis.__cryptoUsageReflectionFailures = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle usage reflection probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoUsageReflectionFailures)")
        .expect("crypto subtle usage reflection promise chain should settle");

    assert_eq!(result, "[]");
}
#[test]
fn crypto_subtle_legacy_vectors_and_usage_edges_match_chromium() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoLegacyVectorFailures = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const failures = [];
            const sameBytes = (left, right) => {
              const a = new Uint8Array(left);
              const b = new Uint8Array(right);
              return a.length === b.length && a.every((value, index) => value === b[index]);
            };
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            // Chromium legacy test: crypto/subtle/digest-arraybuffer.html.
            const digest = await subtle.digest(
              { name: "sha-256" },
              new Uint8Array([0]).buffer
            );
            if (!sameBytes(digest, [
              0x6e, 0x34, 0x0b, 0x9c, 0xff, 0xb3, 0x7a, 0x98,
              0x9c, 0xa5, 0x44, 0xe6, 0xbb, 0x78, 0x0a, 0x2c,
              0x78, 0x90, 0x1d, 0x3f, 0xb3, 0x37, 0x38, 0x76,
              0x85, 0x11, 0xa3, 0x06, 0x17, 0xaf, 0xa0, 0x1d
            ])) {
              failures.push("digest-arraybuffer");
            }

            // Chromium legacy test: crypto/subtle/hmac/import-jwk.html.
            const hmacKey = await subtle.importKey(
              "jwk",
              {
                kty: "oct",
                alg: "HS256",
                use: "sig",
                ext: false,
                k: "ahjkn-_387fgnsibf23qsvahjkn-_387fgnsibf23qs"
              },
              { name: "HMAC", hash: { name: "SHA-256" } },
              false,
              ["sign", "verify"]
            );
            const signature = await subtle.sign(
              hmacKey.algorithm,
              hmacKey,
              new Uint8Array([0x66, 0x6f, 0x6f])
            );
            const hmacVerified = await subtle.verify(
              hmacKey.algorithm,
              hmacKey,
              signature,
              new Uint8Array([0x66, 0x6f, 0x6f])
            );
            if (
              hmacKey.type !== "secret" ||
              hmacKey.extractable !== false ||
              hmacKey.algorithm.name !== "HMAC" ||
              hmacKey.algorithm.length !== 256 ||
              hmacKey.usages.join(",") !== "sign,verify" ||
              !hmacVerified ||
              !sameBytes(signature, [
                0xe0, 0x37, 0x36, 0xfe, 0x09, 0x88, 0x92, 0xb2,
                0xa2, 0xda, 0x77, 0x81, 0x24, 0x31, 0xf7, 0xc0,
                0x14, 0xd3, 0x2e, 0x2f, 0xd6, 0x9f, 0x3b, 0xcf,
                0xf8, 0x83, 0xac, 0x92, 0x3a, 0x8f, 0xa2, 0xda
              ])
            ) {
              failures.push("hmac-import-jwk");
            }
            // Chromium legacy test: crypto/subtle/hmac/export-key.html.
            // This keeps the exact historical HMAC JWK fixture covered for
            // key-format validation, raw/JWK export shape, and extractability.
            const hmacExportJwk = {
              kty: "oct",
              k: "ahjkn-_387fgnsibf23qsvahjkn-_387fgnsibf23qs"
            };
            const extractableHmacKey = await subtle.importKey(
              "jwk",
              hmacExportJwk,
              { name: "HMAC", hash: { name: "SHA-256" } },
              true,
              ["sign", "verify"]
            );
            const hmacExportFormatErrors = await Promise.all([
              rejectionName(subtle.exportKey(null, extractableHmacKey)),
              rejectionName(subtle.exportKey(undefined, extractableHmacKey)),
              rejectionName(subtle.exportKey({}, extractableHmacKey)),
              rejectionName(subtle.exportKey("", extractableHmacKey)),
              rejectionName(subtle.exportKey("foobar", extractableHmacKey))
            ]);
            if (hmacExportFormatErrors.join(",") !== "TypeError,TypeError,TypeError,TypeError,TypeError") {
              failures.push("hmac-export-key:formats:" + hmacExportFormatErrors.join(","));
            }
            const exportedHmacRaw = await subtle.exportKey("raw", extractableHmacKey);
            const exportedHmacJwk = await subtle.exportKey("jwk", extractableHmacKey);
            if (
              !sameBytes(exportedHmacRaw, [
                0x6a, 0x18, 0xe4, 0x9f, 0xef, 0xf7, 0xf3, 0xb7,
                0xe0, 0x9e, 0xc8, 0x9b, 0x7f, 0x6d, 0xea, 0xb2,
                0xf6, 0xa1, 0x8e, 0x49, 0xfe, 0xff, 0x7f, 0x3b,
                0x7e, 0x09, 0xec, 0x89, 0xb7, 0xf6, 0xde, 0xab
              ]) ||
              exportedHmacJwk.kty !== "oct" ||
              exportedHmacJwk.k !== hmacExportJwk.k ||
              exportedHmacJwk.alg !== "HS256" ||
              exportedHmacJwk.ext !== true ||
              exportedHmacJwk.use !== undefined ||
              exportedHmacJwk.key_ops.join(",") !== "sign,verify"
            ) {
              failures.push("hmac-export-key:shape");
            }
            const unextractableHmacKey = await subtle.importKey(
              "jwk",
              hmacExportJwk,
              { name: "HMAC", hash: { name: "SHA-256" } },
              false,
              ["sign", "verify"]
            );
            const hmacUnextractableErrors = await Promise.all([
              rejectionName(subtle.exportKey("raw", unextractableHmacKey)),
              rejectionName(subtle.exportKey("jwk", unextractableHmacKey))
            ]);
            if (hmacUnextractableErrors.join(",") !== "InvalidAccessError,InvalidAccessError") {
              failures.push("hmac-export-key:unextractable:" + hmacUnextractableErrors.join(","));
            }

            // Chromium legacy test: crypto/subtle/aes-key-usages.html.
            const aesBytes = new Uint8Array([
              0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6,
              0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c
            ]);
            const missingEncrypt = await subtle.importKey(
              "raw",
              aesBytes,
              "AES-CBC",
              false,
              ["decrypt", "wrapKey", "unwrapKey"]
            );
            const missingDecrypt = await subtle.importKey(
              "raw",
              aesBytes,
              "AES-CBC",
              false,
              ["encrypt", "wrapKey", "unwrapKey"]
            );
            const aesErrors = await Promise.all([
              rejectionName(subtle.encrypt(
                { name: "AES-CBC", iv: new Uint8Array(16) },
                missingEncrypt,
                new Uint8Array([0x68, 0x65, 0x6c, 0x6c, 0x6f])
              )),
              rejectionName(subtle.decrypt(
                { name: "AES-CBC", iv: new Uint8Array(16) },
                missingDecrypt,
                new Uint8Array([0x68, 0x65, 0x6c, 0x6c, 0x6f])
              ))
            ]);
            if (aesErrors.join(",") !== "InvalidAccessError,InvalidAccessError") {
              failures.push("aes-key-usages:" + aesErrors.join(","));
            }

            globalThis.__cryptoLegacyVectorFailures = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle legacy vector probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoLegacyVectorFailures)")
        .expect("crypto subtle legacy vector promise chain should settle");

    assert_eq!(result, "[]");
}
#[test]
fn crypto_subtle_kdf_derive_key_failures_match_chromium_boundaries() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoKdfDeriveKeyFailureProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const source = new Uint8Array([112, 97, 115, 115, 119, 111, 114, 100]);
            const salt = new Uint8Array([115, 97, 108, 116]);
            const info = new Uint8Array([105, 110, 102, 111]);
            const pbkdf2 = await subtle.importKey(
              "raw",
              source,
              "PBKDF2",
              false,
              ["deriveKey"]
            );
            const hkdf = await subtle.importKey(
              "raw",
              source,
              "HKDF",
              false,
              ["deriveKey"]
            );
            const hkdfDeriveBitsOnly = await subtle.importKey(
              "raw",
              source,
              "HKDF",
              false,
              ["deriveBits"]
            );
            const hmac = await subtle.importKey(
              "raw",
              source,
              { name: "HMAC", hash: "SHA-256" },
              false,
              ["sign"]
            );
            const pbkdf2Params = {
              name: "PBKDF2",
              salt,
              iterations: 1,
              hash: "SHA-1"
            };
            const hkdfParams = {
              name: "HKDF",
              salt,
              info,
              hash: "SHA-256"
            };
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            // Chromium legacy test:
            // crypto/subtle/pbkdf2/deriveKey-failures.html.
            globalThis.__cryptoKdfDeriveKeyFailureProbe = await Promise.all([
              rejectionName(subtle.deriveKey(
                pbkdf2Params,
                pbkdf2,
                { name: "AES-CBC" },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.deriveKey(
                pbkdf2Params,
                pbkdf2,
                { name: "AES-CBC", length: 120 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.deriveKey(
                pbkdf2Params,
                pbkdf2,
                { name: "AES-CBC", length: 192 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.deriveKey(
                pbkdf2Params,
                pbkdf2,
                { name: "AES-CBC", length: 128 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveKey(
                pbkdf2Params,
                pbkdf2,
                { name: "HMAC", hash: "SHA-1", length: 0 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveKey(
                pbkdf2Params,
                pbkdf2,
                { name: "HMAC", hash: "SHA-1", length: 65537 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveKey(
                pbkdf2Params,
                pbkdf2,
                { name: "ECDH", namedCurve: "P-256" },
                true,
                ["deriveBits"]
              )),
              rejectionName(subtle.deriveKey(
                pbkdf2Params,
                pbkdf2,
                { name: "RSA-OAEP", hash: "SHA-1" },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.deriveKey(
                { name: "PBKDF2", iterations: 1, hash: "SHA-1" },
                pbkdf2,
                { name: "AES-CBC", length: 128 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.deriveKey(
                { name: "PBKDF2", salt, hash: "SHA-1" },
                pbkdf2,
                { name: "AES-CBC", length: 128 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.deriveKey(
                { name: "PBKDF2", salt, iterations: 1, hash: "SHA256" },
                pbkdf2,
                { name: "AES-CBC", length: 128 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.deriveKey(
                { name: "PBKDF2", salt, iterations: 0, hash: "SHA-1" },
                pbkdf2,
                { name: "AES-CBC", length: 128 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.deriveKey(
                pbkdf2Params,
                hmac,
                { name: "AES-CBC", length: 128 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.deriveKey(
                hkdfParams,
                hkdfDeriveBitsOnly,
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveKey(
                { name: "HKDF", info, hash: "SHA-256" },
                hkdf,
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveKey(
                { name: "HKDF", salt, hash: "SHA-256" },
                hkdf,
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveKey(
                { name: "HKDF", salt, info, hash: "SHA256" },
                hkdf,
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveKey(
                hkdfParams,
                hkdf,
                { name: "HMAC", hash: "SHA-256", length: 0 },
                true,
                ["sign"]
              ))
            ]);
          })();
        })()
        "#,
    )
    .expect("crypto subtle KDF deriveKey failure probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoKdfDeriveKeyFailureProbe)")
        .expect("crypto subtle KDF deriveKey failure promise chain should settle");

    assert_eq!(
        result,
        r#"["TypeError","OperationError","resolved","SyntaxError","TypeError","TypeError","NotSupportedError","NotSupportedError","TypeError","TypeError","NotSupportedError","OperationError","InvalidAccessError","InvalidAccessError","TypeError","TypeError","NotSupportedError","TypeError"]"#
    );
}
#[test]
fn crypto_subtle_derive_key_normalizes_source_before_target() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoDeriveKeyOrderProbe = ["pending"];
          (async () => {
            const failures = [];
            const subtle = crypto.subtle;
            const source = new Uint8Array([112, 97, 115, 115, 119, 111, 114, 100]);
            const salt = new Uint8Array([115, 97, 108, 116]);
            const pbkdf2 = await subtle.importKey(
              "raw",
              source,
              "PBKDF2",
              false,
              ["deriveKey"]
            );
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            let sourceGetterForUsage = false;
            let targetGetterForUsage = false;
            const invalidUsage = await rejectionName(subtle.deriveKey(
              {
                get name() { sourceGetterForUsage = true; return "PBKDF2"; },
                salt,
                iterations: 1,
                hash: "SHA-1"
              },
              pbkdf2,
              {
                get name() { targetGetterForUsage = true; return "AES-CBC"; },
                length: 128
              },
              true,
              ["ENCRYPT"]
            ));
            if (invalidUsage !== "TypeError" || sourceGetterForUsage || targetGetterForUsage) {
              failures.push("usage-order:" + invalidUsage + ":" + sourceGetterForUsage + ":" + targetGetterForUsage);
            }

            let targetGetterForSourceName = false;
            const invalidSourceName = await rejectionName(subtle.deriveKey(
              { name: "NOPE" },
              pbkdf2,
              {
                get name() { targetGetterForSourceName = true; return "AES-CBC"; },
                length: 128
              },
              true,
              ["encrypt"]
            ));
            if (invalidSourceName !== "NotSupportedError" || targetGetterForSourceName) {
              failures.push("source-name-order:" + invalidSourceName + ":" + targetGetterForSourceName);
            }

            let targetGetterForSourceParams = false;
            const missingSourceSalt = await rejectionName(subtle.deriveKey(
              { name: "PBKDF2", iterations: 1, hash: "SHA-1" },
              pbkdf2,
              {
                get name() { targetGetterForSourceParams = true; return "AES-CBC"; },
                length: 128
              },
              true,
              ["encrypt"]
            ));
            if (missingSourceSalt !== "TypeError" || targetGetterForSourceParams) {
              failures.push("source-params-order:" + missingSourceSalt + ":" + targetGetterForSourceParams);
            }

            globalThis.__cryptoDeriveKeyOrderProbe = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle deriveKey ordering probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoDeriveKeyOrderProbe)")
        .expect("crypto subtle deriveKey ordering promise chain should settle");

    assert_eq!(result, "[]");
}
#[test]
fn crypto_subtle_kdf_hash_member_errors_match_chromium() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoKdfHashMemberProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const source = new Uint8Array([112, 97, 115, 115]);
            const salt = new Uint8Array([115, 97, 108, 116]);
            const info = new Uint8Array([105, 110, 102, 111]);
            const hkdf = await subtle.importKey("raw", source, "HKDF", false, ["deriveBits"]);
            const pbkdf2 = await subtle.importKey("raw", source, "PBKDF2", false, ["deriveBits"]);
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );
            const events = [];
            const hkdfMissingHash = {
              get name() {
                events.push("hkdf:name");
                return "HKDF";
              },
              get salt() {
                events.push("hkdf:salt");
                return salt;
              },
              get info() {
                events.push("hkdf:info");
                return info;
              }
            };
            const pbkdf2MissingHash = {
              get name() {
                events.push("pbkdf2:name");
                return "PBKDF2";
              },
              get salt() {
                events.push("pbkdf2:salt");
                return salt;
              },
              get iterations() {
                events.push("pbkdf2:iterations");
                return 1;
              }
            };

            // Blink treats the required HashAlgorithmIdentifier member shape as
            // WebIDL input: missing/undefined/object-without-name is TypeError.
            // A syntactically valid but unsupported digest name is
            // NotSupportedError.
            globalThis.__cryptoKdfHashMemberProbe = [
              await rejectionName(subtle.deriveBits(hkdfMissingHash, hkdf, 128)),
              events.join(","),
              await rejectionName(subtle.deriveBits(
                { name: "HKDF", hash: undefined, salt, info },
                hkdf,
                128
              )),
              await rejectionName(subtle.deriveBits(
                { name: "HKDF", hash: {}, salt, info },
                hkdf,
                128
              )),
              await rejectionName(subtle.deriveBits(
                { name: "HKDF", hash: "HMAC", salt, info },
                hkdf,
                128
              )),
              await rejectionName(subtle.deriveBits(pbkdf2MissingHash, pbkdf2, 128)),
              events.join(","),
              await rejectionName(subtle.deriveBits(
                { name: "PBKDF2", salt, iterations: 1, hash: undefined },
                pbkdf2,
                128
              )),
              await rejectionName(subtle.deriveBits(
                { name: "PBKDF2", salt, iterations: 1, hash: {} },
                pbkdf2,
                128
              )),
              await rejectionName(subtle.deriveBits(
                { name: "PBKDF2", salt, iterations: 1, hash: "SHA256" },
                pbkdf2,
                128
              ))
            ];
          })();
        })()
        "#,
    )
    .expect("crypto subtle KDF hash-member probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoKdfHashMemberProbe)")
        .expect("crypto subtle KDF hash-member promise chain should settle");

    assert_eq!(
        result,
        r#"["TypeError","hkdf:name","TypeError","TypeError","NotSupportedError","TypeError","hkdf:name,pbkdf2:name,pbkdf2:salt,pbkdf2:iterations","TypeError","TypeError","NotSupportedError"]"#
    );
}
#[test]
fn crypto_subtle_derive_key_normalizes_target_before_usage_compatibility() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoDeriveKeyTargetUsageOrderProbe = ["pending"];
          (async () => {
            const failures = [];
            const subtle = crypto.subtle;
            const source = new Uint8Array([112, 97, 115, 115, 119, 111, 114, 100]);
            const salt = new Uint8Array([115, 97, 108, 116]);
            const baseKey = await subtle.importKey(
              "raw",
              source,
              "PBKDF2",
              false,
              ["deriveKey"]
            );
            const sourceAlgorithm = {
              name: "PBKDF2",
              salt,
              iterations: 1,
              hash: "SHA-256"
            };
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            const aesEvents = [];
            const aesError = await rejectionName(subtle.deriveKey(
              sourceAlgorithm,
              baseKey,
              {
                get name() {
                  aesEvents.push("name");
                  return "AES-CBC";
                },
                get length() {
                  aesEvents.push("length");
                  return 128;
                }
              },
              true,
              ["sign"]
            ));
            if (
              aesError !== "SyntaxError" ||
              !aesEvents.includes("name") ||
              !aesEvents.includes("length") ||
              aesEvents.indexOf("length") < aesEvents.indexOf("name")
            ) {
              failures.push("aes:" + aesError + ":" + aesEvents.join(","));
            }

            const missingLengthError = await rejectionName(subtle.deriveKey(
              sourceAlgorithm,
              baseKey,
              { name: "AES-CBC" },
              true,
              ["sign"]
            ));
            if (missingLengthError !== "TypeError") {
              failures.push("aes-missing-length:" + missingLengthError);
            }

            const hmacEvents = [];
            const hmacError = await rejectionName(subtle.deriveKey(
              sourceAlgorithm,
              baseKey,
              {
                get name() {
                  hmacEvents.push("name");
                  return "HMAC";
                },
                get hash() {
                  hmacEvents.push("hash");
                  return "SHA-256";
                },
                get length() {
                  hmacEvents.push("length");
                  return 128;
                }
              },
              true,
              ["encrypt"]
            ));
            if (
              hmacError !== "SyntaxError" ||
              !hmacEvents.includes("name") ||
              !hmacEvents.includes("hash") ||
              !hmacEvents.includes("length") ||
              hmacEvents.indexOf("hash") < hmacEvents.indexOf("name") ||
              hmacEvents.indexOf("length") < hmacEvents.indexOf("name")
            ) {
              failures.push("hmac:" + hmacError + ":" + hmacEvents.join(","));
            }

            globalThis.__cryptoDeriveKeyTargetUsageOrderProbe = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle deriveKey target usage-order probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoDeriveKeyTargetUsageOrderProbe)")
        .expect("crypto subtle deriveKey target usage-order promise chain should settle");

    assert_eq!(result, "[]");
}
