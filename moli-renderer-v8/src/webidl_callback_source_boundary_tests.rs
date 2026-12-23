//! Source-level closure guards for the Web IDL callback migration.
//!
//! These inventories are deliberately strict. A new raw V8 function root or
//! low-level V8 `Function::call` at a renderer boundary must fail here first,
//! then be classified by semantic owner. Updating a count merely to make the
//! test pass would defeat the guard; page-supplied Web IDL callbacks belong in
//! `moli-webidl-callback`.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug)]
enum DirectCallOwner {
    /// Shared renderer adapter for a typed Web IDL callback.
    TypedWebIdlAdapter,
    /// Shared renderer entry point that owns native JavaScript nesting.
    JavaScriptEntryPoint,
    /// Promise capability or browser-created algorithm function.
    BrowserAlgorithm,
    /// Captured native intrinsic, DOM forwarding method, or compiled script.
    NativeForwardingOrScript,
}

#[derive(Clone, Copy, Debug)]
struct AllowedDirectCallFile {
    path: &'static str,
    matches: usize,
    owner: DirectCallOwner,
}

const RAW_GLOBAL_FUNCTION_ALLOWLIST: &[(&str, usize)] = &[
    // WebMCP retains native registration/invocation abort algorithms here.
    // Page-supplied execute functions use WindowWebIdlCallbackFunction instead.
    ("context_bootstrap/web_mcp/state.rs", 1),
    // navigator.locks holds one page callback per queued or held lock, plus the
    // native signal abort algorithm; both retire with the request.
    ("context_bootstrap/window_members/locks.rs", 2),
    // scheduler.postTask holds one page callback per queued task, plus the native
    // signal abort algorithm; both retire with the Realm queue.
    ("context_bootstrap/window_members/scheduler.rs", 2),
    ("custom_elements/construction.rs", 1),
    ("custom_elements/definition.rs", 10),
    ("custom_elements/definition_callbacks.rs", 1),
    ("host/timers.rs", 1),
    // AbortSignal listeners and onabort now use the shared typed EventTarget
    // registry. These remaining roots own browser-created abort algorithms.
    // Native abort algorithms reside in the store or its extracted dispatch
    // batch. Dispatch moves the roots; it does not add a Web IDL callback store.
    ("native_bridge/abort.rs", 2),
    ("native_bridge/abort/event.rs", 1),
    // Browser-built FileReader progress steps, not page callbacks.
    ("native_bridge/context_host/directory_reader_callbacks.rs", 1),
    ("native_bridge/history_queue.rs", 3),
    ("script_vm/frame_script_jobs.rs", 3),
    ("worker/abort.rs", 2),
    // Browser-built FileReader progress steps, not page callbacks.
    ("worker/global_scope/state.rs", 1),
    ("worker/timer_callback.rs", 1),
];

const DIRECT_V8_CALL_ALLOWLIST: &[AllowedDirectCallFile] = &[
    // Typed Web IDL callback adapters. API-specific owner/currentness and
    // completion policy remain outside the renderer-neutral callback crate.
    allowed(
        "callback_invocation.rs",
        2,
        DirectCallOwner::TypedWebIdlAdapter,
    ),
    allowed(
        "context_bootstrap/navigation_handler_callbacks.rs",
        2,
        DirectCallOwner::TypedWebIdlAdapter,
    ),
    allowed(
        "context_bootstrap/trusted_types/policy_callbacks.rs",
        1,
        DirectCallOwner::TypedWebIdlAdapter,
    ),
    allowed(
        "context_bootstrap/view_transition_runtime/lifecycle.rs",
        1,
        DirectCallOwner::TypedWebIdlAdapter,
    ),
    // The typed Window callback adapter checks exact Realm currentness and
    // enters the Web IDL relevant/incumbent contexts before normalizing the
    // Promise-returning execute callback. It owns no raw author-function root.
    allowed(
        "context_bootstrap/web_mcp/execution.rs",
        1,
        DirectCallOwner::TypedWebIdlAdapter,
    ),
    // Ordinary calls, including HTML-owned callbacks and script wrappers,
    // enter through the common JavaScript execution boundary.
    allowed(
        "script_execution.rs",
        1,
        DirectCallOwner::JavaScriptEntryPoint,
    ),
    // Browser-created functions, Promise capabilities, and algorithm steps.
    allowed(
        "context_bootstrap/animation_runtime.rs",
        1,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "context_bootstrap/history_runtime/traversal.rs",
        // Post-commit settlement invokes the intercepted result's then method.
        // Precommit adoption now uses PromiseResolver in the shared coordinator.
        1,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "context_bootstrap/navigation_callbacks/navigation.rs",
        // Three settlement calls now go through the existing shared helpers.
        8,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "context_bootstrap/navigation_lifecycle.rs",
        // Committed and deferred fulfillment share one realm-aware settlement
        // helper. The other two calls reject browser-owned Promise capabilities.
        3,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "context_bootstrap/navigation_result.rs",
        3,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "context_bootstrap/stream_adapter/read_request.rs",
        2,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "context_bootstrap/stream_adapter/utils.rs",
        // Pending promise settlement and cancellation continuations use the
        // native Promise API; the remaining calls run stream algorithms.
        4,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "context_bootstrap/websocket/constructor.rs",
        1,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "context_bootstrap/websocket/stream.rs",
        2,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "network_host/body_source.rs",
        3,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "network_host/fetch/bindings.rs",
        1,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "network_host/fetch_surface/response.rs",
        2,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "worker/timer_callback.rs",
        1,
        DirectCallOwner::BrowserAlgorithm,
    ),
    // Captured native intrinsics, DOM/native forwarding, and compiled jobs.
    // These two calls invoke WeakMap.get/set captured before author code runs.
    // No page-supplied callback or mutable prototype method reaches this cache.
    allowed(
        "context_bootstrap/window_accessors/cross_origin_cache.rs",
        2,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/constructors/document_nodes.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/constructors/dom_implementation.rs",
        2,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/constructors/elements.rs",
        5,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/css_runtime/highlights.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/css_runtime/typed_om/mutable_map.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/runtime_state/window_bindings.rs",
        1,
        DirectCallOwner::BrowserAlgorithm,
    ),
    allowed(
        "context_bootstrap/web_storage/interceptors.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/window_events/console.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "module_runtime/wasm_synthetic.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "native_bridge/child_window_surface/webassembly_realm.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "native_bridge/context_host/child_events.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "native_bridge/context_host/host_loads.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "native_bridge/document/attributes/named_node_map/handlers.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "native_bridge/document/css_state/accessors.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "native_bridge/element/activation/default_action.rs",
        3,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "native_bridge/element/focus.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "native_bridge/element/forms/submission.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "script_vm/frame_script_jobs.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    // 迭代器步骤、原生任务与 SDK 函数转发；页面函数只在单次调用内使用，不在此处另存强引用。
    allowed(
        "context_bootstrap/bulk_surface/shell_declarations/shell_02.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/canvas/blob_output.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/constructors/data_objects.rs",
        2,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/constructors/data_objects/media.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/file_api/file_reading.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/huaibao/webidl_debug/create_function.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/huaibao/webidl_debug/reorder.rs",
        2,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/huaibao/webidl_debug/reorder/bindings.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "context_bootstrap/shared/console_task.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "execution.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "native_bridge/context_host/directory_reader_callbacks.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "worker/global_count.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "webidl_iterator.rs",
        4,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "worker/global_scope/console.rs",
        1,
        DirectCallOwner::NativeForwardingOrScript,
    ),
    allowed(
        "xml_serializer.rs",
        2,
        DirectCallOwner::NativeForwardingOrScript,
    ),
];

const fn allowed(
    path: &'static str,
    matches: usize,
    owner: DirectCallOwner,
) -> AllowedDirectCallFile {
    AllowedDirectCallFile {
        path,
        matches,
        owner,
    }
}

#[test]
fn raw_global_function_inventory_is_frozen() {
    let actual = renderer_source_inventory(count_raw_global_functions);
    let expected = RAW_GLOBAL_FUNCTION_ALLOWLIST
        .iter()
        .map(|(path, matches)| ((*path).to_owned(), *matches))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        actual, expected,
        "raw V8 function-root inventory changed; classify the semantic owner instead of extending \
         the allowlist for a page-supplied Web IDL callback"
    );
}

#[test]
fn direct_v8_call_inventory_is_frozen() {
    let actual = renderer_source_inventory(count_direct_v8_calls);
    let expected = DIRECT_V8_CALL_ALLOWLIST
        .iter()
        .map(|entry| (entry.path.to_owned(), entry.matches))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        actual,
        expected,
        "direct V8 Function::call inventory changed; expected owner classifications:\n{:#?}",
        DIRECT_V8_CALL_ALLOWLIST
            .iter()
            .map(|entry| (entry.path, entry.matches, entry.owner))
            .collect::<Vec<_>>()
    );
}

#[test]
fn script_and_module_execution_use_the_shared_entry_points() {
    let shared = BTreeMap::from([("script_execution.rs".to_owned(), 1)]);
    let script_runs = BTreeMap::from([
        // `Call::run` 是 WebGL 方法的原生分派，不执行脚本。
        ("context_bootstrap/canvas/webgl_state.rs".to_owned(), 2),
        // 只在单元测试模块里验证终止请求。
        ("runtime/isolate_control.rs".to_owned(), 1),
        ("script_execution.rs".to_owned(), 1),
    ]);
    assert_eq!(
        renderer_source_inventory(count_script_runs),
        script_runs,
        "execute compiled scripts through script_execution::execute_compiled_script"
    );
    assert_eq!(
        renderer_source_inventory(count_module_evaluations),
        shared,
        "evaluate modules through script_execution::evaluate_module"
    );
    assert!(
        renderer_source_inventory(count_microtask_scopes).is_empty(),
        "renderer execution must use moli_v8_util::with_microtasks_scope"
    );
    assert_eq!(
        renderer_source_inventory(count_shared_microtask_boundaries),
        shared,
        "the shared script entry point must own the renderer microtask boundary"
    );
}

fn count_script_runs(source: &str) -> usize {
    let source = compact_source(source);
    source.matches(concat!(".run(", "scope")).count()
        + source.matches(concat!(".run(&", "scope")).count()
        + source.matches(concat!(".run(&mut", "scope")).count()
}

fn count_module_evaluations(source: &str) -> usize {
    let source = compact_source(source);
    source.matches(concat!(".evaluate(", "scope")).count()
        + source.matches(concat!(".evaluate(&", "scope")).count()
        + source.matches(concat!(".evaluate(&mut", "scope")).count()
}

fn count_microtask_scopes(source: &str) -> usize {
    compact_source(source)
        .matches(concat!("v8::MicrotasksScope::", "new("))
        .count()
}

fn count_shared_microtask_boundaries(source: &str) -> usize {
    compact_source(source)
        .matches(concat!("moli_v8_util::", "with_microtasks_scope("))
        .count()
}

fn renderer_source_inventory(count: fn(&str) -> usize) -> BTreeMap<String, usize> {
    let source_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = Vec::new();
    collect_rust_sources(&source_root, &source_root, &mut sources);
    sources
        .into_iter()
        .filter_map(|(path, source)| {
            let matches = count(&source);
            (matches > 0).then_some((path, matches))
        })
        .collect()
}

fn collect_rust_sources(source_root: &Path, directory: &Path, sources: &mut Vec<(String, String)>) {
    let mut entries = fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", directory.display()))
        .collect::<Result<Vec<_>, _>>()
        .unwrap_or_else(|error| panic!("failed to enumerate {}: {error}", directory.display()));
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_rust_sources(source_root, &path, sources);
            continue;
        }
        if path.extension().and_then(|extension| extension.to_str()) != Some("rs") {
            continue;
        }
        let relative = path
            .strip_prefix(source_root)
            .expect("renderer source must remain below its source root");
        if relative == Path::new("webidl_callback_source_boundary_tests.rs") {
            continue;
        }
        let relative = relative.to_string_lossy().replace('\\', "/");
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
        sources.push((relative, source));
    }
}

fn compact_source(source: &str) -> String {
    source
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}

fn count_raw_global_functions(source: &str) -> usize {
    let source = compact_source(source);
    source.matches(concat!("Global<", "v8::Function>")).count()
        + source.matches(concat!("Global<", "Function>")).count()
}

fn count_direct_v8_calls(source: &str) -> usize {
    let source = compact_source(source);
    source.matches(concat!(".call(", "scope")).count()
        + source.matches(concat!(".call(&", "scope")).count()
        + source.matches(concat!(".call(&mut", "scope")).count()
}
