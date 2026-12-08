#[test]
fn crypto_subtle_derive_checks_base_key_before_algorithm_getters() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoDeriveBaseKeyOrderProbe = ["pending"];
          (async () => {
            const failures = [];
            const subtle = crypto.subtle;
            const rejectionName = (promise) => promise.then(
              () => "resolved",
              (error) => error.name
            );

            let deriveBitsSourceGetter = false;
            const deriveBitsError = await rejectionName(subtle.deriveBits(
              {
                get name() { deriveBitsSourceGetter = true; return "PBKDF2"; },
                salt: new Uint8Array([1]),
                iterations: 1,
                hash: "SHA-256"
              },
              {},
              8
            ));
            if (deriveBitsError !== "TypeError" || deriveBitsSourceGetter) {
              failures.push(`deriveBits:${deriveBitsError}:${deriveBitsSourceGetter}`);
            }

            let deriveKeySourceGetter = false;
            let deriveKeyTargetGetter = false;
            const deriveKeyError = await rejectionName(subtle.deriveKey(
              {
                get name() { deriveKeySourceGetter = true; return "PBKDF2"; },
                salt: new Uint8Array([1]),
                iterations: 1,
                hash: "SHA-256"
              },
              {},
              {
                get name() { deriveKeyTargetGetter = true; return "AES-CBC"; },
                length: 128
              },
              true,
              ["encrypt"]
            ));
            if (deriveKeyError !== "TypeError" || deriveKeySourceGetter || deriveKeyTargetGetter) {
              failures.push(
                `deriveKey:${deriveKeyError}:${deriveKeySourceGetter}:${deriveKeyTargetGetter}`
              );
            }

            let invalidUsageSourceGetter = false;
            const invalidUsageError = await rejectionName(subtle.deriveKey(
              {
                get name() { invalidUsageSourceGetter = true; return "PBKDF2"; },
                salt: new Uint8Array([1]),
                iterations: 1,
                hash: "SHA-256"
              },
              {},
              { name: "AES-CBC", length: 128 },
              true,
              ["ENCRYPT"]
            ));
            if (invalidUsageError !== "TypeError" || invalidUsageSourceGetter) {
              failures.push(`invalid-usage:${invalidUsageError}:${invalidUsageSourceGetter}`);
            }

            globalThis.__cryptoDeriveBaseKeyOrderProbe = failures;
          })();
        })()
        "#,
    )
    .expect("crypto subtle derive baseKey ordering probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoDeriveBaseKeyOrderProbe)")
        .expect("crypto subtle derive baseKey ordering promise chain should settle");

    assert_eq!(result, "[]");
}
#[test]
fn crypto_subtle_derive_bits_converts_length_before_algorithm_getter() {
    let mut vm = new_storage_test_vm("https://example.com/");

    vm.eval(
        r#"
        (() => {
          globalThis.__cryptoDeriveBitsLengthOrderProbe = ["pending"];
          (async () => {
            const subtle = crypto.subtle;
            const baseKey = await subtle.importKey(
              "raw",
              new Uint8Array([1]),
              "HKDF",
              false,
              ["deriveBits"]
            );
            const events = [];
            const algorithm = {
              get name() {
                events.push("name");
                return "HKDF";
              },
              salt: new Uint8Array([1]),
              info: new Uint8Array([2]),
              hash: "SHA-256"
            };
            const length = {
              valueOf() {
                events.push("length");
                return 8;
              }
            };
            try {
              await subtle.deriveBits(algorithm, baseKey, length);
              events.push("resolved");
            } catch (error) {
              events.push(error.name);
            }
            globalThis.__cryptoDeriveBitsLengthOrderProbe = events;
          })();
        })()
        "#,
    )
    .expect("crypto subtle deriveBits length-order probe should evaluate");

    let result = vm
        .eval("JSON.stringify(globalThis.__cryptoDeriveBitsLengthOrderProbe)")
        .expect("crypto subtle deriveBits length-order promise chain should settle");

    assert_eq!(result, r#"["length","name","resolved"]"#);
}
