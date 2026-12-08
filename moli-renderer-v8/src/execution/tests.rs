use super::*;

#[test]
fn array_serialization_capacity_overflow_is_an_error() {
    let error = value::reserve_array(usize::MAX)
        .expect_err("capacity overflow must stay a recoverable evaluation error");
    assert!(
        error
            .to_string()
            .contains("evaluation array result cannot be allocated")
    );
}

#[test]
fn fulfilled_promise_snapshot_follows_the_microtask_boundary() {
    crate::ensure_v8_for_test();
    let isolate = &mut v8::Isolate::new(Default::default());
    isolate.set_microtasks_policy(v8::MicrotasksPolicy::Explicit);
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    let source = "(()=>{const result={value:1};Promise.resolve().then(()=>result.value=2);return Promise.resolve(result)})()";
    let ExecutionOutcome::Pending(pending) = begin(scope, source, true, true).unwrap() else {
        panic!("an awaited Promise must retain its value until the caller checkpoint");
    };
    scope.perform_microtask_checkpoint();
    assert_eq!(
        poll(scope, &pending).unwrap(),
        Some(json!({"type":"object","value":{"value":2}}))
    );
}

#[test]
fn pending_cancellation_releases_global_handles_without_gc() {
    crate::ensure_v8_for_test();
    let isolate = &mut v8::Isolate::new(Default::default());
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    let baseline = scope.get_heap_statistics().used_global_handles_size();
    for _ in 0..32 {
        let ExecutionOutcome::Pending(pending) =
            begin(scope, "new Promise(() => {})", true, true).unwrap()
        else {
            panic!("promise must remain pending");
        };
        assert!(scope.get_heap_statistics().used_global_handles_size() > baseline);
        drop(pending);
        assert_eq!(
            scope.get_heap_statistics().used_global_handles_size(),
            baseline
        );
    }
}

#[test]
fn direct_evaluation_serializes_and_keeps_promise_continuations() {
    crate::ensure_v8_for_test();
    let isolate = &mut v8::Isolate::new(Default::default());
    isolate.set_microtasks_policy(v8::MicrotasksPolicy::Explicit);
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    for (source, expected) in [
        ("undefined", json!({"type":"undefined"})),
        ("NaN", json!({"type":"number","unserializableValue":"NaN"})),
        (
            "Infinity",
            json!({"type":"number","unserializableValue":"Infinity"}),
        ),
        (
            "-Infinity",
            json!({"type":"number","unserializableValue":"-Infinity"}),
        ),
        ("-0", json!({"type":"number","unserializableValue":"-0"})),
        (
            "123n",
            json!({"type":"bigint","unserializableValue":"123n"}),
        ),
        (
            "({hello:'world'})",
            json!({"type":"object","value":{"hello":"world"}}),
        ),
        (
            "({a:undefined,b:function(){},n:NaN})",
            json!({"type":"object","value":{"b":{},"n":null}}),
        ),
        (
            "[undefined,()=>{}]",
            json!({"type":"object","subtype":"array","value":[null,{}]}),
        ),
        (
            "(()=>{const f=()=>{};f.value=4;return {f}})()",
            json!({"type":"object","value":{"f":{"value":4}}}),
        ),
    ] {
        let ExecutionOutcome::Complete(value) = begin(scope, source, true, true).unwrap() else {
            panic!("expected immediate result: {source}");
        };
        assert_eq!(value, expected);
    }
    let ExecutionOutcome::Pending(pending) =
        begin(scope, "Promise.resolve().then(() => 'done')", true, true).unwrap()
    else {
        panic!("promise must be pending before its checkpoint");
    };
    assert!(poll(scope, &pending).unwrap().is_none());
    scope.perform_microtask_checkpoint();
    assert_eq!(
        poll(scope, &pending).unwrap(),
        Some(json!({"type":"string","value":"done"}))
    );
    let ExecutionOutcome::Pending(rejected) =
        begin(scope, "Promise.reject(new Error('rejected'))", true, true).unwrap()
    else {
        panic!("rejected Promise must follow the caller checkpoint");
    };
    scope.perform_microtask_checkpoint();
    assert!(
        poll(scope, &rejected).unwrap().unwrap()["exception"]
            .as_str()
            .unwrap()
            .contains("rejected")
    );
    let ExecutionOutcome::Pending(native_promise) = begin(scope, "(()=>{const p=Promise.resolve(7);p.then=()=>{throw new Error('must not run')};return p})()", true, true).unwrap() else {
        panic!("Promise continuation must use native state");
    };
    scope.perform_microtask_checkpoint();
    assert_eq!(
        poll(scope, &native_promise).unwrap(),
        Some(json!({"type":"number","value":7}))
    );
    let ExecutionOutcome::Complete(value) =
        begin(scope, "throw new Error('boom')", true, true).unwrap()
    else {
        panic!("exception cannot remain pending");
    };
    assert!(value["exception"].as_str().unwrap().contains("boom"));
    assert!(!allows_host_code_generation());
    for source in [
        "(()=>{const value={};value.self=value;return value})()",
        "({value:1n})",
        "({value:Symbol('x')})",
        "[Symbol('x')]",
        "({get value(){throw new Error('getter')}})",
    ] {
        assert!(
            begin(scope, source, true, true).is_err(),
            "serialization must reject {source}"
        );
        let ExecutionOutcome::Complete(value) = begin(scope, "'recovered'", true, true).unwrap()
        else {
            panic!("a serialization failure must clear its pending exception");
        };
        assert_eq!(value, json!({"type":"string","value":"recovered"}));
        assert!(!allows_host_code_generation());
    }
    let ExecutionOutcome::Complete(value) = begin(
        scope,
        "({toJSON(){throw new Error('must not run')}, value:1})",
        true,
        true,
    )
    .unwrap() else {
        panic!("ordinary object is immediate");
    };
    assert_eq!(
        value,
        json!({"type":"object","value":{"toJSON":{},"value":1}})
    );
}
