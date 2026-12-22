//! Host entry points into JavaScript. Keep the microtask nesting boundary at
//! the actual V8 invocation; entering a context alone does not execute script.

pub(crate) fn execute_compiled_script<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    script: v8::Local<'_, v8::Script>,
) -> Option<v8::Local<'s, v8::Value>> {
    run(scope, |scope| script.run(scope))
}

/// 执行 `module` 并返回求值 Promise；抛错时返回 `None`，异常留在调用方的 `TryCatch` 中。
///
/// 求值 Promise 由宿主上报（`error` 事件或 `import()` 的公开 Promise），这里标记为已处理，页面不会再收到 `unhandledrejection`。
pub(crate) fn evaluate_module<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    module: v8::Local<'_, v8::Module>,
) -> Option<v8::Local<'s, v8::Value>> {
    let value = run(scope, |scope| module.evaluate(scope))?;
    if let Ok(promise) = v8::Local::<v8::Promise>::try_from(value) {
        promise.mark_as_handled();
    }
    Some(value)
}

pub(crate) fn call_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    function: v8::Local<'_, v8::Function>,
    receiver: v8::Local<'_, v8::Value>,
    arguments: &[v8::Local<'_, v8::Value>],
) -> Option<v8::Local<'s, v8::Value>> {
    run(scope, |scope| function.call(scope, receiver, arguments))
}

pub(crate) fn construct<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    constructor: v8::Local<'_, v8::Function>,
    arguments: &[v8::Local<'_, v8::Value>],
) -> Option<v8::Local<'s, v8::Object>> {
    run(scope, |scope| constructor.new_instance(scope, arguments))
}

// Page and worker isolates use Explicit policy: this records native nesting,
// while the script owner still chooses when to checkpoint. Inspector's Scoped
// policy checkpoints on the outermost scope exit. Auto keeps V8's API behavior.
fn run<'s, R>(
    scope: &mut v8::PinScope<'s, '_>,
    execute: impl FnOnce(&mut v8::PinScope<'s, '_>) -> R,
) -> R {
    moli_v8_util::with_microtasks_scope(scope, execute)
}
