#[test]
fn crypto_subtle_algorithm_names_are_case_insensitive_but_not_trimmed() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoAlgorithmWhitespaceProbe = [];
          (async () => {
            const subtle = crypto.subtle;
            const data = new Uint8Array([1, 2, 3, 4]);
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            const hmac = await subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              true,
              ["sign", "verify"]
            );
            const hkdf = await subtle.importKey(
              "raw",
              data,
              "HKDF",
              false,
              ["deriveBits"]
            );
            const digestLength = new Uint8Array(
              await subtle.digest("sHa-256", data)
            ).byteLength;

            // Chromium's WebCrypto algorithm lookup is length-exact after
            // ASCII-case folding, so surrounding whitespace is not accepted.
            // Reference: third_party/blink/renderer/modules/crypto/
            // normalize_algorithm.cc LookupAlgorithmIdByName().
            globalThis.__cryptoAlgorithmWhitespaceProbe = [
              String(digestLength),
              await rejectionName(subtle.digest(" SHA-256", data)),
              await rejectionName(subtle.digest("SHA-256 ", data)),
              await rejectionName(subtle.generateKey(
                { name: " HMAC", hash: "SHA-256" },
                true,
                ["sign"]
              )),
              await rejectionName(subtle.generateKey(
                { name: "HMAC", hash: " SHA-256" },
                true,
                ["sign"]
              )),
              await rejectionName(subtle.importKey(
                "raw",
                new Uint8Array(16),
                { name: "AES-CBC " },
                true,
                ["encrypt"]
              )),
              await rejectionName(subtle.sign({ name: " HMAC " }, hmac, data)),
              await rejectionName(subtle.deriveBits(
                { name: " HKDF", salt: new Uint8Array(), info: new Uint8Array(), hash: "SHA-256" },
                hkdf,
                128
              )),
              await rejectionName(subtle.deriveBits(
                { name: "HKDF", salt: new Uint8Array(), info: new Uint8Array(), hash: " SHA-256 " },
                hkdf,
                128
              ))
            ];
          })();
        })()
        "#,
    )
    .expect("crypto subtle algorithm whitespace probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoAlgorithmWhitespaceProbe)")
        .expect("crypto subtle algorithm whitespace promise chain should settle");

    assert_eq!(
        result,
        r#"["32","NotSupportedError","NotSupportedError","NotSupportedError","NotSupportedError","NotSupportedError","NotSupportedError","NotSupportedError","NotSupportedError"]"#
    );
}
#[test]
fn crypto_subtle_algorithm_identifier_strings_match_chromium_legacy() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoAlgorithmStringProbe = [];
          (async () => {
            const subtle = crypto.subtle;
            const hex = (buffer) => Array.from(new Uint8Array(buffer))
              .map((byte) => byte.toString(16).padStart(2, "0"))
              .join("");

            // Chromium legacy test:
            // crypto/subtle/algorithm-identifier-as-string.html.
            const aesKey = await subtle.importKey(
              "raw",
              new Uint8Array(16),
              "aes-cbc",
              true,
              ["encrypt"]
            );
            const digest = await subtle.digest("sha-1", new Uint8Array());
            const hmacKey = await subtle.importKey(
              "raw",
              new Uint8Array(15),
              { name: "hmac", hash: "sha-256" },
              false,
              ["sign"]
            );
            globalThis.__cryptoAlgorithmStringProbe = [
              [aesKey.type, aesKey.algorithm.name, aesKey.algorithm.length].join(":"),
              hex(digest),
              [
                hmacKey.type,
                hmacKey.algorithm.name,
                hmacKey.algorithm.hash.name,
                hmacKey.algorithm.length
              ].join(":")
            ];
          })();
        })()
        "#,
    )
    .expect("crypto subtle algorithm string probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoAlgorithmStringProbe)")
        .expect("crypto subtle algorithm string promise chain should settle");

    assert_eq!(
        result,
        r#"["secret:AES-CBC:128","da39a3ee5e6b4b0d3255bfef95601890afd80709","secret:HMAC:SHA-256:120"]"#
    );
}
#[test]
fn crypto_subtle_key_format_arguments_match_chromium_errors() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoKeyFormatArgumentProbe = [];
          (async () => {
            const subtle = crypto.subtle;
            const keyData = new Uint8Array(16);
            const rejectionName = promise => promise.then(
              () => "resolved",
              error => error.name
            );
            const key = await subtle.importKey(
              "raw",
              keyData,
              "AES-CBC",
              true,
              ["encrypt", "decrypt"]
            );

            // Chromium legacy tests:
            // crypto/subtle/importKey-badParameters.html,
            // crypto/subtle/exportKey-badParameters.html, and
            // crypto/subtle/aes-export-key.html.
            // KeyFormat is enum-like at the API boundary: unsupported format
            // values reject with TypeError before later usage validation.
            globalThis.__cryptoKeyFormatArgumentProbe = await Promise.all([
              rejectionName(subtle.importKey(
                "invalid format",
                keyData,
                "AES-CBC",
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.importKey(
                "invalid format",
                keyData,
                "AES-CBC",
                true,
                ["ENCRYPT"]
              )),
              rejectionName(subtle.importKey(
                "raw",
                new Uint8Array(20),
                { name: "HMAC" },
                true,
                ["sign"]
              )),
              rejectionName(subtle.importKey(3, keyData, "AES-CBC", true, ["encrypt"])),
              rejectionName(subtle.importKey(null, keyData, "AES-CBC", true, ["encrypt"])),
              rejectionName(subtle.importKey({}, keyData, "AES-CBC", true, ["encrypt"])),
              rejectionName(subtle.importKey("", keyData, "AES-CBC", true, ["encrypt"])),
              rejectionName(subtle.exportKey("raw")),
              rejectionName(subtle.exportKey("raw", null)),
              rejectionName(subtle.exportKey("raw", undefined)),
              rejectionName(subtle.exportKey("raw", {})),
              rejectionName(subtle.exportKey("raw", 1)),
              rejectionName(subtle.exportKey(3, key)),
              rejectionName(subtle.exportKey(null, key)),
              rejectionName(subtle.exportKey({}, key)),
              rejectionName(subtle.exportKey("", key)),
              rejectionName(subtle.exportKey("foobar", key))
            ]);
          })();
        })()
        "#,
    )
    .expect("crypto subtle key format argument probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoKeyFormatArgumentProbe)")
        .expect("crypto subtle key format argument promise chain should settle");

    assert_eq!(
        result,
        r#"["TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError"]"#
    );
}
#[test]
fn crypto_subtle_modern_raw_key_formats_match_chromium_boundaries() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoModernRawKeyFormatProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const sameBytes = (left, right) => {
              const a = new Uint8Array(left);
              const b = new Uint8Array(right);
              return a.length === b.length && a.every((value, index) => value === b[index]);
            };
            const rejectionName = promise => promise.then(
              () => "resolved",
              error => error.name
            );
            const aesBytes = new Uint8Array([
              0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15
            ]);
            const hmacBytes = new Uint8Array([
              16, 17, 18, 19, 20, 21, 22, 23,
              24, 25, 26, 27, 28, 29, 30, 31
            ]);
            const publicRaw = new Uint8Array([
              28, 242, 177, 230, 2, 46, 197, 55, 55, 30, 215, 245, 62, 84, 250, 17,
              84, 216, 62, 152, 235, 100, 234, 81, 250, 229, 179, 48, 124, 254, 151, 6
            ]);

            // Chromium treats modern raw-* KeyFormat values as enum-valid at
            // the binding boundary. Existing secret-key algorithms accept
            // raw-secret as raw key bytes; X25519 accepts raw-public as raw
            // public key bytes.
            const aesRawSecret = await subtle.importKey(
              "raw-secret",
              aesBytes,
              "AES-GCM",
              true,
              ["encrypt"]
            );
            const hmacRawSecret = await subtle.importKey(
              "raw-secret",
              hmacBytes,
              { name: "HMAC", hash: "SHA-256" },
              true,
              ["sign"]
            );
            const hkdfRawSecret = await subtle.importKey(
              "raw-secret",
              new Uint8Array([1, 2, 3]),
              "HKDF",
              false,
              ["deriveBits"]
            );
            const pbkdf2RawSecret = await subtle.importKey(
              "raw-secret",
              new Uint8Array([4, 5, 6]),
              "PBKDF2",
              false,
              ["deriveBits"]
            );
            const x25519RawPublic = await subtle.importKey(
              "raw-public",
              publicRaw,
              "X25519",
              true,
              []
            );
            const ecdsaPair = await subtle.generateKey(
              { name: "ECDSA", namedCurve: "P-256" },
              true,
              ["sign", "verify"]
            );
            const ed25519Pair = await subtle.generateKey(
              "Ed25519",
              true,
              ["sign", "verify"]
            );
            const rsaPair = await subtle.generateKey(
              {
                name: "RSA-PSS",
                modulusLength: 1024,
                publicExponent: new Uint8Array([1, 0, 1]),
                hash: "SHA-256"
              },
              true,
              ["sign", "verify"]
            );

            const aesExport = await subtle.exportKey("raw-secret", aesRawSecret);
            const hmacExport = await subtle.exportKey("raw-secret", hmacRawSecret);
            const x25519Export = await subtle.exportKey("raw-public", x25519RawPublic);
            const unsupported = await Promise.all([
              rejectionName(subtle.importKey("raw-public", aesBytes, "AES-GCM", true, ["encrypt"])),
              rejectionName(subtle.importKey("raw-private", publicRaw, "X25519", true, ["deriveBits"])),
              rejectionName(subtle.importKey("raw-seed", publicRaw, "X25519", true, ["deriveBits"])),
              rejectionName(subtle.importKey("raw-secret", publicRaw, "X25519", true, ["deriveBits"])),
              rejectionName(subtle.importKey("raw-private", publicRaw, { name: "ECDSA", namedCurve: "P-256" }, true, ["sign"])),
              rejectionName(subtle.importKey("raw-seed", publicRaw, { name: "ECDSA", namedCurve: "P-256" }, true, ["sign"])),
              rejectionName(subtle.importKey("raw-private", publicRaw, "Ed25519", true, ["sign"])),
              rejectionName(subtle.importKey("raw-seed", publicRaw, "Ed25519", true, ["sign"])),
              rejectionName(subtle.importKey("raw-private", publicRaw, { name: "RSA-PSS", hash: "SHA-256" }, true, ["sign"])),
              rejectionName(subtle.importKey("raw-seed", publicRaw, { name: "RSA-PSS", hash: "SHA-256" }, true, ["sign"])),
              rejectionName(subtle.exportKey("raw-private", x25519RawPublic)),
              rejectionName(subtle.exportKey("raw-seed", x25519RawPublic)),
              rejectionName(subtle.exportKey("raw-secret", x25519RawPublic)),
              rejectionName(subtle.exportKey("raw-private", ecdsaPair.privateKey)),
              rejectionName(subtle.exportKey("raw-seed", ecdsaPair.privateKey)),
              rejectionName(subtle.exportKey("raw-private", ed25519Pair.privateKey)),
              rejectionName(subtle.exportKey("raw-seed", ed25519Pair.privateKey)),
              rejectionName(subtle.exportKey("raw-private", rsaPair.privateKey)),
              rejectionName(subtle.exportKey("raw-seed", rsaPair.privateKey))
            ]);

            globalThis.__cryptoModernRawKeyFormatProbe = [
              `${aesRawSecret.type}:${aesRawSecret.algorithm.name}:${aesRawSecret.algorithm.length}`,
              String(sameBytes(aesBytes, aesExport)),
              `${hmacRawSecret.type}:${hmacRawSecret.algorithm.name}:${hmacRawSecret.algorithm.hash.name}:${hmacRawSecret.algorithm.length}`,
              String(sameBytes(hmacBytes, hmacExport)),
              `${hkdfRawSecret.type}:${hkdfRawSecret.algorithm.name}:${hkdfRawSecret.extractable}:${hkdfRawSecret.usages.join(",")}`,
              `${pbkdf2RawSecret.type}:${pbkdf2RawSecret.algorithm.name}:${pbkdf2RawSecret.extractable}:${pbkdf2RawSecret.usages.join(",")}`,
              `${x25519RawPublic.type}:${x25519RawPublic.algorithm.name}:${sameBytes(publicRaw, x25519Export)}`,
              unsupported.join(",")
            ];
          })();
        })()
        "#,
    )
    .expect("crypto subtle modern raw key format probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoModernRawKeyFormatProbe)")
        .expect("crypto subtle modern raw key format promise chain should settle");

    assert_eq!(
        result,
        r#"["secret:AES-GCM:128","true","secret:HMAC:SHA-256:128","true","secret:HKDF:false:deriveBits","secret:PBKDF2:false:deriveBits","public:X25519:true","NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError,NotSupportedError"]"#
    );
}
#[test]
fn crypto_subtle_export_unextractable_keys_match_chromium() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoExportUnextractableProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );
            const aesImported = await subtle.importKey(
              "raw",
              new Uint8Array(16),
              { name: "aes-cbc" },
              false,
              ["encrypt"]
            );
            const aesGenerated = await subtle.generateKey(
              { name: "AES-GCM", length: 128 },
              false,
              ["encrypt"]
            );
            const hmacImported = await subtle.importKey(
              "raw",
              new Uint8Array(16),
              { name: "HMAC", hash: { name: "sha-1" } },
              false,
              ["sign"]
            );
            const hmacGenerated = await subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              false,
              ["sign"]
            );
            const x25519 = await subtle.generateKey(
              "X25519",
              false,
              ["deriveBits"]
            );

            // Chromium legacy test:
            // crypto/subtle/exportKey-unextractable.html. Chromium's original
            // private-key case is RSA; X25519 exercises the same supported
            // private-key extractability boundary in Moli's current
            // WebCrypto scope.
            globalThis.__cryptoExportUnextractableProbe = await Promise.all([
              rejectionName(subtle.exportKey("raw", aesImported)),
              rejectionName(subtle.exportKey("jwk", aesImported)),
              rejectionName(subtle.exportKey("raw", aesGenerated)),
              rejectionName(subtle.exportKey("jwk", aesGenerated)),
              rejectionName(subtle.exportKey("raw", hmacImported)),
              rejectionName(subtle.exportKey("jwk", hmacImported)),
              rejectionName(subtle.exportKey("raw", hmacGenerated)),
              rejectionName(subtle.exportKey("jwk", hmacGenerated)),
              rejectionName(subtle.exportKey("pkcs8", x25519.privateKey)),
              rejectionName(subtle.exportKey("jwk", x25519.privateKey))
            ]);
          })();
        })()
        "#,
    )
    .expect("crypto subtle unextractable export probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoExportUnextractableProbe)")
        .expect("crypto subtle unextractable export promise chain should settle");

    assert_eq!(
        result,
        r#"["InvalidAccessError","InvalidAccessError","InvalidAccessError","InvalidAccessError","InvalidAccessError","InvalidAccessError","InvalidAccessError","InvalidAccessError","InvalidAccessError","InvalidAccessError"]"#
    );
}
#[test]
fn crypto_subtle_scalar_and_sequence_arguments_use_webidl_conversion() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoScalarProbe = [];
          const rejection = (promise) => promise.then(
            () => "resolved",
            (error) => error.message
          );
          Promise.all([
            crypto.subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              undefined,
              new Set(["sign", "verify"])
            ).then((key) => [
              String(key.extractable),
              key.usages.join(",")
            ].join(":")),
            rejection(crypto.subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" }
            )),
            rejection(crypto.subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              true,
              undefined
            )),
            rejection(crypto.subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              true,
              [Symbol("sign")]
            )),
            crypto.subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              true,
              ["sign"]
            ).then((key) => Promise.all([
              crypto.subtle.exportKey(new String("raw"), key)
                .then((value) => new Uint8Array(value).length),
              rejection(crypto.subtle.exportKey(Symbol("raw"), key)),
              rejection(crypto.subtle.exportKey(undefined, key))
            ]).then((values) => values.join(":")))
          ]).then((values) => {
            globalThis.__cryptoScalarProbe = values;
          });
        })()
        "#,
    )
    .expect("crypto subtle scalar probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoScalarProbe)")
        .expect("crypto subtle scalar promise chain should settle");

    assert_eq!(
        result,
        r#"["false:sign,verify","Failed to execute 'generateKey' on 'SubtleCrypto': 3 arguments required, but only 1 present.","Failed to execute 'generateKey' on 'SubtleCrypto': The provided value cannot be converted to a sequence.","Failed to execute 'generateKey' on 'SubtleCrypto': Cannot convert a Symbol value to a string","64:Failed to execute 'exportKey' on 'SubtleCrypto': Cannot convert a Symbol value to a string:Failed to execute 'exportKey' on 'SubtleCrypto': Invalid keyFormat argument: undefined"]"#
    );
}
#[test]
fn crypto_subtle_generate_key_error_order_matches_wpt_failures() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoGenerateKeyFailureOrder = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            // Chromium WPT: WebCryptoAPI/generateKey/failures.js.
            // Illegal non-empty usages are reported before algorithm
            // properties; empty usages are checked after algorithm properties.
            let invalidUsageGetterObserved = false;
            const invalidUsageBeforeAlgorithm = await rejectionName(subtle.generateKey(
              {
                get name() { invalidUsageGetterObserved = true; return "AES-CBC"; },
                length: 128
              },
              true,
              ["ENCRYPT"]
            ));

            let nonSequenceGetterObserved = false;
            const nonSequenceBeforeAlgorithm = await rejectionName(subtle.generateKey(
              {
                get name() { nonSequenceGetterObserved = true; return "AES-CBC"; },
                length: 128
              },
              true,
              null
            ));

            const results = [
              `${invalidUsageBeforeAlgorithm}:${invalidUsageGetterObserved}`,
              `${nonSequenceBeforeAlgorithm}:${nonSequenceGetterObserved}`,
              ...(await Promise.all([
              rejectionName(subtle.generateKey(
                { name: "AES-CBC", length: 64 },
                true,
                []
              )),
              rejectionName(subtle.generateKey(
                { name: "AES-CBC", length: 64 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.generateKey(
                { name: "AES-CBC", length: 128 },
                true,
                ["ENCRYPT"]
              )),
              rejectionName(subtle.generateKey(
                { name: "AES-CBC", length: 128 },
                true,
                []
              )),
              // Chromium legacy test:
              // crypto/subtle/aes-cbc/generateKey-failures.html.
              rejectionName(subtle.generateKey(
                { name: "AES-CBC" },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.generateKey(
                { name: "AES-CBC", length: undefined },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.generateKey(
                { name: "AES-CBC", length: {} },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.generateKey(
                { name: "AES-CBC", length: 70000 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.generateKey(
                { name: "AES-CBC", length: -3 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.generateKey(
                { name: "AES-CBC", length: -Infinity },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.generateKey(
                { name: "HMAC", hash: "MD5" },
                true,
                []
              )),
              rejectionName(subtle.generateKey(
                { name: "HMAC", hash: "SHA-256", length: 0 },
                true,
                []
              )),
              rejectionName(subtle.generateKey(
                { name: "HMAC", hash: "SHA-256", length: 256 },
                true,
                ["encrypt"]
              )),
              rejectionName(subtle.generateKey(
                { name: "RSA-PSS", hash: "SHA", modulusLength: 2048, publicExponent: new Uint8Array([1, 0, 1]) },
                false,
                ["decrypt"]
              )),
              rejectionName(subtle.generateKey(
                "X25519",
                true,
                []
              )),
              rejectionName(subtle.generateKey(
                "X25519",
                true,
                ["sign"]
              ))
              ]))
            ];
            globalThis.__cryptoGenerateKeyFailureOrder = results;
          })();
        })()
        "#,
    )
    .expect("crypto subtle generateKey failure ordering probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoGenerateKeyFailureOrder)")
        .expect("crypto subtle generateKey failure ordering promise chain should settle");

    assert_eq!(
        result,
        r#"["TypeError:false","TypeError:false","OperationError","SyntaxError","TypeError","SyntaxError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","NotSupportedError","OperationError","SyntaxError","NotSupportedError","SyntaxError","SyntaxError"]"#
    );
}
#[test]
fn crypto_subtle_key_format_errors_follow_webcrypto_boundaries() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoKeyFormatErrorProbe = [];
          (async () => {
            const subtle = crypto.subtle;
            const rejection = (promise) => promise.then(
              () => "resolved",
              (error) => `${error.name}:${error.message}:${error instanceof DOMException}`
            );
            const publicRaw = new Uint8Array([
              28, 242, 177, 230, 2, 46, 197, 55, 55, 30, 215, 245, 62, 84, 250, 17,
              84, 216, 62, 152, 235, 100, 234, 81, 250, 229, 179, 48, 124, 254, 151, 6
            ]);
            const pkcs8 = new Uint8Array([
              48, 46, 2, 1, 0, 48, 5, 6, 3, 43, 101, 110, 4, 34, 4, 32,
              200, 131, 142, 118, 208, 87, 223, 183, 216, 201, 90, 105, 225,
              56, 22, 10, 221, 99, 115, 253, 113, 164, 210, 118, 187, 86,
              227, 168, 27, 100, 255, 97
            ]);
            const missingX = {
              kty: "OKP",
              crv: "X25519",
              d: "yIOOdtBX37fYyVpp4TgWCt1jc_1xpNJ2u1bjqBtk_2E"
            };
            const mismatchedPair = {
              kty: "OKP",
              crv: "X25519",
              x: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
              d: "yIOOdtBX37fYyVpp4TgWCt1jc_1xpNJ2u1bjqBtk_2E"
            };

            const hmac = await subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              false,
              ["sign", "verify"]
            );
            const signOnly = await subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              true,
              ["sign"]
            );
            const aesKey = await subtle.importKey(
              "raw",
              new Uint8Array(16),
              "AES-GCM",
              true,
              ["encrypt"]
            );
            const aesKw = await subtle.importKey(
              "raw",
              new Uint8Array(16),
              "AES-KW",
              true,
              ["wrapKey"]
            );
            const publicKey = await subtle.importKey("raw", publicRaw, "X25519", true, []);
            const privateKey = await subtle.importKey(
              "pkcs8",
              pkcs8,
              "X25519",
              true,
              ["deriveBits"]
            );
            const signature = await subtle.sign("HMAC", signOnly, new Uint8Array([1, 2, 3]));

            globalThis.__cryptoKeyFormatErrorProbe = await Promise.all([
              rejection(subtle.exportKey("raw", hmac)),
              rejection(subtle.exportKey("spki", signOnly)),
              rejection(subtle.exportKey("pkcs8", signOnly)),
              rejection(subtle.exportKey("spki", aesKey)),
              rejection(subtle.exportKey("pkcs8", aesKey)),
              rejection(subtle.exportKey("raw", privateKey)),
              rejection(subtle.exportKey("pkcs8", publicKey)),
              rejection(subtle.exportKey("spki", privateKey)),
              // Chromium's wrapKey front-end checks extractability, then the
              // backend exports the target key before encryption. Unsupported
              // target export formats therefore keep exportKey's
              // NotSupportedError, while X25519 wrong-type exports stay
              // InvalidAccessError.
              rejection(subtle.wrapKey("spki", signOnly, aesKw, "AES-KW")),
              rejection(subtle.wrapKey("pkcs8", aesKey, aesKw, "AES-KW")),
              rejection(subtle.wrapKey("raw-private", publicKey, aesKw, "AES-KW")),
              rejection(subtle.wrapKey("raw-secret", publicKey, aesKw, "AES-KW")),
              rejection(subtle.wrapKey("raw-public", privateKey, aesKw, "AES-KW")),
              rejection(subtle.wrapKey("raw", privateKey, aesKw, "AES-KW")),
              rejection(subtle.wrapKey("spki", privateKey, aesKw, "AES-KW")),
              rejection(subtle.wrapKey("pkcs8", publicKey, aesKw, "AES-KW")),
              rejection(subtle.importKey("raw", publicRaw, "X25519", true, ["deriveBits"])),
              rejection(subtle.importKey("pkcs8", pkcs8, "X25519", true, [])),
              rejection(subtle.importKey("spki", new Uint8Array([1, 2, 3]), "X25519", true, [])),
              rejection(subtle.importKey("jwk", missingX, "X25519", true, ["deriveBits"])),
              rejection(subtle.importKey("jwk", mismatchedPair, "X25519", true, ["deriveBits"])),
              rejection(subtle.verify("HMAC", signOnly, signature, new Uint8Array([1, 2, 3]))),
              rejection(subtle.deriveBits({ name: "X25519", public: publicKey }, publicKey, 128)),
              rejection(subtle.deriveBits({ name: "X25519", public: publicKey }, privateKey, 264))
            ]);
          })();
        })()
        "#,
    )
    .expect("crypto subtle key format error probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoKeyFormatErrorProbe)")
        .expect("crypto subtle key format error promise chain should settle");

    assert_eq!(
        result,
        r#"["InvalidAccessError:Failed to execute 'exportKey' on 'SubtleCrypto': key is not extractable:true","NotSupportedError:Unsupported export key format for algorithm:true","NotSupportedError:Unsupported export key format for algorithm:true","NotSupportedError:Unsupported export key format for algorithm:true","NotSupportedError:Unsupported export key format for algorithm:true","InvalidAccessError:The key is not of the expected type:true","InvalidAccessError:The key is not of the expected type:true","InvalidAccessError:The key is not of the expected type:true","NotSupportedError:Unsupported export key format for algorithm:true","NotSupportedError:Unsupported export key format for algorithm:true","NotSupportedError:Unsupported export key format for algorithm:true","NotSupportedError:Unsupported export key format for algorithm:true","InvalidAccessError:The key is not of the expected type:true","InvalidAccessError:The key is not of the expected type:true","InvalidAccessError:The key is not of the expected type:true","InvalidAccessError:The key is not of the expected type:true","SyntaxError:Cannot create a key using the specified key usages.:true","SyntaxError:Usages cannot be empty when creating a key.:true","DataError::true","DataError:The required JWK member \"x\" was missing:true","DataError::true","InvalidAccessError:key.usages does not permit this operation:true","InvalidAccessError:key.usages does not permit this operation:true","OperationError:The length provided for X25519 is too large.:true"]"#
    );
}
#[test]
fn crypto_subtle_rejects_plain_objects_as_crypto_keys() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoPlainObjectKeyProbe = [];
          (async () => {
            const subtle = crypto.subtle;
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );
            const bytes = new Uint8Array(16);
            bytes.forEach((_, index) => { bytes[index] = index + 1; });
            const data = new Uint8Array([1, 2, 3]);
            const hmac = await subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              true,
              ["sign", "verify"]
            );
            const aesKw = await subtle.importKey(
              "raw",
              bytes,
              "AES-KW",
              true,
              ["wrapKey", "unwrapKey"]
            );
            const hkdf = {
              name: "HKDF",
              hash: "SHA-256",
              salt: new Uint8Array([9]),
              info: new Uint8Array([8])
            };
            const x25519 = await subtle.generateKey(
              "X25519",
              true,
              ["deriveBits", "deriveKey"]
            );

            // WebIDL CryptoKey conversions reject ordinary objects before the
            // operation-specific InvalidAccessError path. These cases are
            // derived from Chromium/WPT typed-key boundaries, including
            // cfrg_curves_bits.js and cfrg_curves_keys.js public-key checks.
            globalThis.__cryptoPlainObjectKeyProbe = await Promise.all([
              rejectionName(subtle.sign("HMAC", {}, data)),
              rejectionName(subtle.verify("HMAC", {}, new Uint8Array(32), data)),
              rejectionName(subtle.getPublicKey({}, [])),
              rejectionName(subtle.exportKey("raw", {})),
              rejectionName(subtle.encrypt({ name: "AES-CBC", iv: new Uint8Array(16) }, {}, data)),
              rejectionName(subtle.wrapKey("raw", {}, aesKw, "AES-KW")),
              rejectionName(subtle.wrapKey("raw", hmac, {}, "AES-KW")),
              rejectionName(subtle.unwrapKey(
                "raw",
                new Uint8Array(16),
                {},
                "AES-KW",
                { name: "HMAC", hash: "SHA-256" },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveBits(hkdf, {}, 128)),
              rejectionName(subtle.deriveKey(
                hkdf,
                {},
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveBits(
                { name: "X25519", public: {} },
                x25519.privateKey,
                128
              )),
              rejectionName(subtle.deriveBits(
                { name: "X25519", public: x25519.publicKey },
                {},
                128
              )),
              rejectionName(subtle.deriveKey(
                { name: "X25519", public: {} },
                x25519.privateKey,
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
              )),
              rejectionName(subtle.deriveKey(
                { name: "X25519", public: x25519.publicKey },
                {},
                { name: "HMAC", hash: "SHA-256", length: 128 },
                true,
                ["sign"]
              ))
            ]);
          })();
        })()
        "#,
    )
    .expect("crypto subtle plain object CryptoKey probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoPlainObjectKeyProbe)")
        .expect("crypto subtle plain object CryptoKey promise chain should settle");

    assert_eq!(
        result,
        r#"["TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError","TypeError"]"#
    );
}
#[test]
fn crypto_subtle_unimplemented_operations_still_normalize_arguments() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoUnsupportedOperationProbe = [];
          (async () => {
            const subtle = crypto.subtle;
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );
            const bytes = new Uint8Array(16);
            bytes.forEach((_, index) => { bytes[index] = index + 1; });
            const data = new Uint8Array([1, 2, 3]);

            const aesCbcEncrypt = await subtle.importKey(
              "raw",
              bytes,
              "AES-CBC",
              true,
              ["encrypt"]
            );
            const aesCbcDecrypt = await subtle.importKey(
              "raw",
              bytes,
              "AES-CBC",
              true,
              ["decrypt"]
            );
            const aesKw = await subtle.importKey(
              "raw",
              bytes,
              "AES-KW",
              true,
              ["wrapKey", "unwrapKey"]
            );
            const aesCbcWrap = await subtle.importKey(
              "raw",
              bytes,
              "AES-CBC",
              true,
              ["wrapKey"]
            );
            const aesCbcUnwrap = await subtle.importKey(
              "raw",
              bytes,
              "AES-CBC",
              true,
              ["unwrapKey"]
            );
            const aesCtrWrap = await subtle.importKey(
              "raw",
              bytes,
              "AES-CTR",
              true,
              ["wrapKey"]
            );
            const aesCtrUnwrap = await subtle.importKey(
              "raw",
              bytes,
              "AES-CTR",
              true,
              ["unwrapKey"]
            );
            const hmacExtractable = await subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              true,
              ["sign"]
            );
            const hmacHidden = await subtle.generateKey(
              { name: "HMAC", hash: "SHA-256" },
              false,
              ["sign"]
            );
            const unwrappedAesCbcAlgorithm = { name: "AES-CBC" };

            globalThis.__cryptoUnsupportedOperationProbe = await Promise.all([
              rejectionName(subtle.encrypt()),
              // Chromium legacy AES-CBC/AES-CTR/AES-GCM failure cases:
              // crypto/subtle/aes-cbc/failures.html,
              // crypto/subtle/aes-ctr/failures.html, and
              // crypto/subtle/aes-gcm/failures.html.
              rejectionName(subtle.encrypt({ name: "AES-CBC", iv: null }, aesCbcEncrypt, data)),
              rejectionName(subtle.encrypt({ name: "AES-CBC" }, aesCbcEncrypt, data)),
              rejectionName(subtle.encrypt({ name: "AES-CBC", iv: new Uint8Array(0) }, aesCbcEncrypt, data)),
              rejectionName(subtle.encrypt({ name: "AES-CTR", counter: new Uint8Array(16), length: 256 }, aesCbcEncrypt, data)),
              rejectionName(subtle.encrypt({ name: "AES-CTR", counter: new Uint8Array(16), length: 0 }, aesCbcEncrypt, data)),
              rejectionName(subtle.encrypt({ name: "AES-GCM", iv: new Uint8Array(12), additionalData: "5" }, aesCbcEncrypt, data)),
              rejectionName(subtle.encrypt({ name: "AES-GCM", iv: new Uint8Array(12), tagLength: 130 }, aesCbcEncrypt, data)),
              rejectionName(subtle.encrypt({ name: "AES-CBC", iv: new Uint8Array(16) }, hmacExtractable, data)),
              rejectionName(subtle.encrypt({ name: "AES-CBC", iv: new Uint8Array(16) }, aesCbcDecrypt, data)),
              rejectionName(subtle.encrypt({ name: "AES-CBC", iv: new Uint8Array(16) }, aesCbcEncrypt, data)),
              rejectionName(subtle.decrypt({ name: "AES-CBC", iv: new Uint8Array(16) }, aesCbcEncrypt, data)),
              // Chromium legacy tests:
              // crypto/subtle/wrapKey-badParameters.html and
              // crypto/subtle/unwrapKey-badParameters.html.
              rejectionName(subtle.wrapKey("raw", 1, aesKw, "AES-KW")),
              rejectionName(subtle.wrapKey("raw", hmacExtractable, "", "AES-KW")),
              // AlgorithmIdentifier scalar values normalize as DOMString
              // names; unsupported names are NotSupportedError, while missing
              // dictionary members stay TypeError.
              rejectionName(subtle.wrapKey("raw", hmacExtractable, aesKw, undefined)),
              rejectionName(subtle.wrapKey("bogus", hmacExtractable, aesKw, "AES-KW")),
              rejectionName(subtle.wrapKey("raw", hmacExtractable, aesKw, { name: "SHA-1" })),
              rejectionName(subtle.wrapKey("raw", hmacExtractable, aesCbcWrap, { name: "AES-CTR", counter: new Uint8Array(16), length: 0 })),
              rejectionName(subtle.wrapKey("raw", hmacExtractable, hmacExtractable, "AES-KW")),
              rejectionName(subtle.wrapKey("raw", hmacExtractable, aesCtrWrap, { name: "AES-CTR", counter: new Uint8Array(16), length: 0 })),
              rejectionName(subtle.wrapKey("raw", hmacHidden, aesKw, "AES-KW")),
              rejectionName(subtle.wrapKey("raw", hmacExtractable, aesKw, "AES-KW")),
              rejectionName(subtle.unwrapKey("raw", null, aesKw, "AES-KW", unwrappedAesCbcAlgorithm, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", {}, aesKw, "AES-KW", unwrappedAesCbcAlgorithm, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), "hi", "AES-KW", unwrappedAesCbcAlgorithm, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesKw, "AES-KW", null, true, 9)),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesKw, null, unwrappedAesCbcAlgorithm, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesKw, "AES-KW", 3, true, ["sign"])),
              rejectionName(subtle.unwrapKey("bad-format", new Uint8Array([1]), aesKw, "AES-KW", unwrappedAesCbcAlgorithm, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesKw, { name: "SHA-1" }, unwrappedAesCbcAlgorithm, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesCbcUnwrap, { name: "AES-CBC" }, unwrappedAesCbcAlgorithm, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesCbcUnwrap, { name: "AES-CTR", counter: new Uint8Array(16), length: 0 }, unwrappedAesCbcAlgorithm, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesCtrUnwrap, { name: "AES-CTR", counter: new Uint8Array(16), length: 0 }, unwrappedAesCbcAlgorithm, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesKw, "AES-KW", unwrappedAesCbcAlgorithm, true)),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesKw, "AES-KW", { name: "NOPE" }, true, ["sign"])),
              rejectionName(subtle.unwrapKey("raw", new Uint8Array([1]), aesKw, "AES-KW", { name: "HMAC", hash: "SHA-256" }, true, ["sign"]))
            ]);
          })();
        })()
        "#,
    )
    .expect("crypto subtle unsupported operation probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoUnsupportedOperationProbe)")
        .expect("crypto subtle unsupported operation promise chain should settle");

    assert_eq!(
        result,
        r#"["TypeError","TypeError","TypeError","OperationError","TypeError","InvalidAccessError","TypeError","InvalidAccessError","InvalidAccessError","InvalidAccessError","resolved","InvalidAccessError","TypeError","TypeError","NotSupportedError","TypeError","NotSupportedError","InvalidAccessError","InvalidAccessError","OperationError","InvalidAccessError","resolved","TypeError","TypeError","TypeError","TypeError","NotSupportedError","NotSupportedError","TypeError","NotSupportedError","TypeError","InvalidAccessError","OperationError","TypeError","NotSupportedError","OperationError"]"#
    );
}
#[test]
fn crypto_subtle_import_key_product_resource_limits_reject_large_key_data() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoImportResourceLimitProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );
            const tooLargeBytes = new Uint8Array(65537);
            const tooLargeMember = "A".repeat(65537);
            const tooManyKeyOps = Array.from({ length: 65 }, () => "sign");
            let rsaAlgorithmTouched = false;
            let jwkAlgorithmTouched = false;
            const rsaAlgorithm = {
              get name() {
                rsaAlgorithmTouched = true;
                return "RSA-OAEP";
              },
              get hash() {
                return "SHA-256";
              }
            };
            const hmacAlgorithm = {
              get name() {
                jwkAlgorithmTouched = true;
                return "HMAC";
              },
              get hash() {
                return "SHA-256";
              }
            };

            globalThis.__cryptoImportResourceLimitProbe = [
              await rejectionName(subtle.importKey(
                "spki",
                tooLargeBytes,
                rsaAlgorithm,
                true,
                ["encrypt"]
              )),
              String(rsaAlgorithmTouched),
              await rejectionName(subtle.importKey(
                "jwk",
                { kty: "oct", k: tooLargeMember },
                hmacAlgorithm,
                true,
                ["sign"]
              )),
              await rejectionName(subtle.importKey(
                "jwk",
                { kty: "oct", k: "AQ", key_ops: tooManyKeyOps },
                hmacAlgorithm,
                true,
                ["sign"]
              )),
              String(jwkAlgorithmTouched)
            ];
          })();
        })()
        "#,
    )
    .expect("crypto subtle importKey resource-limit probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoImportResourceLimitProbe)")
        .expect("crypto subtle importKey resource-limit promise chain should settle");

    assert_eq!(
        result,
        r#"["OperationError","false","OperationError","OperationError","false"]"#
    );
}
