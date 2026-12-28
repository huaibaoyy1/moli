//! WebAssembly 命名空间中需要宿主提供的部分：流式编译入口，以及各 Realm 默认原型的记录。
//!
//! 其余成员一律用 V8 原生实现，不加提案阶段的接口（`type()`、`namespaceInstance` 等），与 Chrome 154 一致。

use super::*;
use crate::util::{get_private_object, get_private_value, new_null_prototype_object, set_private_value, v8_string, v8str};
use moli_webapi_declare::WebApiObject;

const STREAMING_OPTIONS_SLOT: &str = "__moliWebAssemblyStreamingOptions";
const STREAMING_IMPORT_OBJECT_SLOT: &str = "__moliWebAssemblyStreamingImportObject";
const WEBASSEMBLY_DEFAULT_PROTOTYPES_SLOT: &str = "__moliWebAssemblyDefaultPrototypes";

const WEBASSEMBLY_DEFAULT_PROTOTYPE_NAMES: &[&str] = &[
    "Module",
    "Instance",
    "Memory",
    "Table",
    "Global",
    "Tag",
    "Exception",
    "Function",
    "CompileError",
    "LinkError",
    "RuntimeError",
];

#[derive(WebApiObject)]
#[webapi(plain)]
struct WebAssemblyStreamingDataDeclaration<'scope> {
    #[webapi(slot = STREAMING_OPTIONS_SLOT)]
    options: v8::Local<'scope, v8::Value>,
    #[webapi(slot = STREAMING_IMPORT_OBJECT_SLOT)]
    import_object: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WebAssemblyInstantiateStreamingResultDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    module: v8::Local<'scope, v8::Object>,
    #[webapi(data_property, enumerable)]
    instance: v8::Local<'scope, v8::Object>,
}

/// 安装 `WebAssembly.compileStreaming` 与 `instantiateStreaming`；V8 只在宿主注册流式回调时才自带它们。
///
/// 当前 Realm 没有 WebAssembly 或已有同名函数时不做任何事；属性定义失败时返回错误。
pub(in crate::context_bootstrap) fn install_webassembly_streaming(scope: &mut v8::PinScope<'_, '_>) -> Result<()> {
    let Some(webassembly) = webassembly_namespace(scope) else { return Ok(()) };
    install_namespace_function(scope, webassembly, "compileStreaming", compile_streaming_callback)?;
    install_namespace_function(scope, webassembly, "instantiateStreaming", instantiate_streaming_callback)?;
    // Chrome 的流式方法排在 JSPI 成员之前。
    for name in ["Suspending", "promising", "SuspendError"] {
        let key = v8str(scope, name);
        crate::util::move_own_property(scope, webassembly, webassembly, key.into());
    }
    Ok(())
}

pub(in crate::context_bootstrap) fn capture_webassembly_default_prototypes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    webassembly: v8::Local<'s, v8::Object>,
) {
    let prototypes = new_null_prototype_object(scope);
    for name in WEBASSEMBLY_DEFAULT_PROTOTYPE_NAMES {
        let Some(prototype) = webassembly_constructor(scope, webassembly, name)
            .and_then(|constructor| constructor.get(scope, v8str(scope, "prototype").into()))
            .and_then(|prototype| v8::Local::<v8::Object>::try_from(prototype).ok())
        else {
            continue;
        };
        let _ = prototypes.create_data_property(scope, v8str(scope, name).into(), prototype.into());
    }
    set_private_value(
        scope,
        global,
        WEBASSEMBLY_DEFAULT_PROTOTYPES_SLOT,
        prototypes.into(),
    );
}

pub(crate) fn webassembly_default_prototype_for_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Context>,
    name: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = {
        let context_scope = &mut v8::ContextScope::new(scope, context);
        let name = v8_string(context_scope, name)?;
        let global = context.global(context_scope);
        let prototypes =
            get_private_object(context_scope, global, WEBASSEMBLY_DEFAULT_PROTOTYPES_SLOT)?;
        let prototype = prototypes
            .get(context_scope, name.into())
            .and_then(|prototype| v8::Local::<v8::Object>::try_from(prototype).ok())?;
        v8::Global::new(context_scope, prototype)
    };
    Some(v8::Local::new(scope, &prototype))
}

fn webassembly_namespace<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    scope
        .get_current_context()
        .global(scope)
        .get(scope, v8str(scope, "WebAssembly").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn webassembly_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    webassembly: v8::Local<'s, v8::Object>,
    name: &'static str,
) -> Option<v8::Local<'s, v8::Function>> {
    webassembly
        .get(scope, v8str(scope, name).into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
}

/// 定义一个与 V8 自带成员同形态的命名空间函数：可枚举、`length` 为 1、不能 `new`、没有 `prototype`。
fn install_namespace_function(scope: &mut v8::PinScope<'_, '_>, webassembly: v8::Local<'_, v8::Object>, name: &'static str, callback: impl v8::MapFnTo<v8::FunctionCallback>) -> Result<()> {
    let key = v8str(scope, name);
    if webassembly.get(scope, key.into()).is_some_and(|value| value.is_function()) { return Ok(()); }
    let function = v8::Function::builder(callback).length(1).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).ok_or_else(|| anyhow!("failed to build WebAssembly.{name}"))?;
    function.set_name(key);
    let mut descriptor = v8::PropertyDescriptor::new_from_value_writable(function.into(), true);
    descriptor.set_enumerable(true);
    descriptor.set_configurable(true);
    webassembly.define_property(scope, key.into(), &descriptor).unwrap_or(false).then_some(()).ok_or_else(|| anyhow!("failed to define WebAssembly.{name}"))
}

/// 等 `value` 兑现后调用 `on_fulfilled`。直接用 V8 的 Promise，页面改写 `Promise` 或 `then` 不影响结果，也观察不到。
fn promise_resolve_then<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, on_fulfilled: v8::Local<'s, v8::Function>) -> Option<v8::Local<'s, v8::Value>> {
    let promise = match v8::Local::<v8::Promise>::try_from(value) {
        Ok(promise) => promise,
        Err(_) => {
            let resolver = v8::PromiseResolver::new(scope)?;
            resolver.resolve(scope, value)?;
            resolver.get_promise(scope)
        }
    };
    promise.then(scope, on_fulfilled).map(Into::into)
}

fn streaming_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Value>,
    import_object: Option<v8::Local<'s, v8::Value>>,
) -> v8::Local<'s, v8::Object> {
    WebAssemblyStreamingDataDeclaration::new(
        options,
        import_object.unwrap_or_else(|| v8::undefined(scope).into()),
    )
    .bind(scope)
    .expect("WebAssembly streaming data declaration should bind")
}

fn compile_streaming_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let source = args.get(0);
    let options = args.get(1);
    let data = streaming_data(scope, options, None);
    let Some(on_response) = v8::Function::builder(compile_streaming_response_callback)
        .data(data.into())
        .build(scope)
    else {
        return;
    };
    if let Some(promise) = promise_resolve_then(scope, source, on_response) {
        rv.set(promise);
    }
}

fn instantiate_streaming_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let import_object = args.get(1);
    if !import_object.is_undefined() && !import_object.is_object() {
        let error = moli_v8_util::type_error(scope, v8str(scope, "WebAssembly.instantiateStreaming(): Argument 1 must be an object"));
        if let Some(resolver) = v8::PromiseResolver::new(scope) {
            let _ = resolver.reject(scope, error);
            rv.set(resolver.get_promise(scope).into());
        }
        return;
    }
    let data = streaming_data(scope, args.get(2), Some(import_object));
    let Some(on_response) = v8::Function::builder(instantiate_streaming_response_callback)
        .data(data.into())
        .build(scope)
    else {
        return;
    };
    if let Some(promise) = promise_resolve_then(scope, args.get(0), on_response) {
        rv.set(promise);
    }
}

fn compile_streaming_response_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(bytes_or_promise) =
        crate::network_host::consume_webassembly_streaming_response_value(scope, args.get(0))
    else {
        return;
    };
    let Some(on_bytes) = v8::Function::builder(compile_streaming_bytes_callback)
        .data(args.data())
        .build(scope)
    else {
        return;
    };
    if let Some(promise) = promise_resolve_then(scope, bytes_or_promise, on_bytes) {
        rv.set(promise);
    }
}

fn instantiate_streaming_response_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(bytes_or_promise) =
        crate::network_host::consume_webassembly_streaming_response_value(scope, args.get(0))
    else {
        return;
    };
    let Some(on_bytes) = v8::Function::builder(instantiate_streaming_bytes_callback)
        .data(args.data())
        .build(scope)
    else {
        return;
    };
    if let Some(promise) = promise_resolve_then(scope, bytes_or_promise, on_bytes) {
        rv.set(promise);
    }
}

fn streaming_callback_data<'s>(
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Object>> {
    v8::Local::<v8::Object>::try_from(value).ok()
}

fn streaming_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Value> {
    get_private_value(scope, data, STREAMING_OPTIONS_SLOT)
        .unwrap_or_else(|| v8::undefined(scope).into())
}

fn streaming_import_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Value> {
    get_private_value(scope, data, STREAMING_IMPORT_OBJECT_SLOT)
        .unwrap_or_else(|| v8::undefined(scope).into())
}

/// 启动时保存的原生构造器；页面改写 `WebAssembly.Module` 等成员后仍用原生实现，也不会触发页面的替换函数。
fn native_constructor<'s>(scope: &mut v8::PinScope<'s, '_>, slot: &'static str) -> Option<v8::Local<'s, v8::Function>> {
    let global = scope.get_current_context().global(scope);
    get_private_value(scope, global, slot).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
}

/// 用原生构造器新建对象；出错时把正文开头的 `WebAssembly.Module()`/`Instance()` 换成页面实际调用的 `WebAssembly.{operation}()`。
///
/// `error_slot` 为对应错误类型的构造器槽。异常已抛出时返回 None；导入对象的 getter 抛出的页面异常原样保留。
fn construct_native<'s>(scope: &mut v8::PinScope<'s, '_>, constructor: v8::Local<'s, v8::Function>, args: &[v8::Local<'s, v8::Value>], operation: &str, error_slot: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    let error = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        if let Some(object) = constructor.new_instance(&scope, args) { return Some(object); }
        let error = scope.exception()?;
        scope.reset();
        error
    };
    let text = v8::Local::<v8::Object>::try_from(error).ok().filter(|error| error.is_native_error())
        .and_then(|error| error.get_own_property_descriptor(scope, v8str(scope, "message").into()))
        .and_then(|descriptor| v8::Local::<v8::Object>::try_from(descriptor).ok())
        .and_then(|descriptor| descriptor.get(scope, v8str(scope, "value").into()))
        .filter(|message| message.is_string())
        .map(|message| message.to_rust_string_lossy(scope));
    let detail = text.as_deref().and_then(|text| text.strip_prefix("WebAssembly.Module(): ").or_else(|| text.strip_prefix("WebAssembly.Instance(): ")));
    let renamed = detail.and_then(|detail| {
        let message = v8_string(scope, &format!("WebAssembly.{operation}(): {detail}"))?;
        // Instance 的导入缺失是 TypeError，其余是 CompileError 或 LinkError。
        if v8::Local::<v8::Object>::try_from(error).is_ok_and(|error| error.get_constructor_name().to_rust_string_lossy(scope) == "TypeError") { return Some(v8::Exception::type_error(scope, message)); }
        native_constructor(scope, error_slot)?.new_instance(scope, &[message.into()]).map(Into::into)
    });
    scope.throw_exception(renamed.unwrap_or(error));
    None
}

fn compile_streaming_bytes_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(data) = streaming_callback_data(args.data()) else {
        return;
    };
    let Some(module_ctor) = native_constructor(scope, ORIGINAL_WEBASSEMBLY_MODULE_CONSTRUCTOR_SLOT) else {
        return;
    };
    let options = streaming_options(scope, data);
    if let Some(module) = construct_native(scope, module_ctor, &[args.get(0), options], "compileStreaming", ORIGINAL_WEBASSEMBLY_COMPILE_ERROR_CONSTRUCTOR_SLOT) {
        rv.set(module.into());
    }
}

fn instantiate_streaming_bytes_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(data) = streaming_callback_data(args.data()) else {
        return;
    };
    let Some(module_ctor) = native_constructor(scope, ORIGINAL_WEBASSEMBLY_MODULE_CONSTRUCTOR_SLOT) else {
        return;
    };
    let Some(instance_ctor) = native_constructor(scope, ORIGINAL_WEBASSEMBLY_INSTANCE_CONSTRUCTOR_SLOT) else {
        return;
    };
    let options = streaming_options(scope, data);
    let Some(module) = construct_native(scope, module_ctor, &[args.get(0), options], "instantiateStreaming", ORIGINAL_WEBASSEMBLY_COMPILE_ERROR_CONSTRUCTOR_SLOT) else {
        return;
    };
    let import_object = streaming_import_object(scope, data);
    let Some(instance) = construct_native(scope, instance_ctor, &[module.into(), import_object], "instantiateStreaming", ORIGINAL_WEBASSEMBLY_LINK_ERROR_CONSTRUCTOR_SLOT) else {
        return;
    };
    let result = WebAssemblyInstantiateStreamingResultDeclaration::new(module, instance)
        .bind(scope)
        .expect("WebAssembly instantiateStreaming result declaration should bind");
    rv.set(result.into());
}
