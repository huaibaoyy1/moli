//! Global initialization and constructors for dedicated, shared and service workers.

use super::*;

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerGlobalBootstrapPropertiesDeclaration<'scope> {
    #[webapi(slot = WORKER_STATE_SLOT)]
    worker_state: v8::Local<'scope, v8::External>,
    #[webapi(slot = WORKER_CROSS_ORIGIN_ISOLATED_SLOT)]
    cross_origin_isolated: bool,
    #[webapi(slot = GLOBAL_SECURE_CONTEXT_SLOT)]
    is_secure_context: bool,
    #[webapi(data_property = "globalThis")]
    global_this: v8::Local<'scope, v8::Object>,
}

/// Worker 全局对象的跨源隔离标志，由 `crossOriginIsolated` 访问器读取。
const WORKER_CROSS_ORIGIN_ISOLATED_SLOT: &str = "__moliWorkerCrossOriginIsolated";

/// `WorkerGlobalScope.prototype` 上的只读访问器；`self` 须排在最前，与浏览器的属性顺序一致。
#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "WorkerGlobalScope", enumerable)]
struct WorkerGlobalStatePrototypeDeclaration {
    #[webapi(accessor_property = "self", getter = worker_global_state_getter, data = v8str(scope, "self"))]
    self_value: (),
    #[webapi(accessor_property, getter = worker_global_state_getter, data = v8str(scope, "isSecureContext"))]
    is_secure_context: (),
    #[webapi(accessor_property, getter = worker_global_state_getter, data = v8str(scope, "crossOriginIsolated"))]
    cross_origin_isolated: (),
    #[webapi(accessor_property, getter = worker_global_state_getter, data = v8str(scope, "location"))]
    location: (),
    #[webapi(accessor_property, getter = worker_global_state_getter, data = v8str(scope, "navigator"))]
    navigator: (),
    #[webapi(accessor_property = "indexedDB", getter = worker_global_state_getter, data = v8str(scope, "indexedDB"))]
    indexed_db: (),
    #[webapi(accessor_property, getter = worker_global_state_getter, setter = worker_global_replaceable_setter, data = v8str(scope, "performance"))]
    performance: (),
    #[webapi(accessor_property, getter = worker_global_state_getter, setter = worker_global_replaceable_setter, data = v8str(scope, "scheduler"))]
    scheduler: (),
}

/// `WorkerGlobalScope.prototype` 在 Chrome 154 中的属性顺序；安装分散在多处，最后统一按此排列。
const WORKER_GLOBAL_SCOPE_ORDER: &[&str] = &[
    "self", "location", "onerror", "onlanguagechange", "navigator", "onrejectionhandled", "onunhandledrejection", "origin", "performance", "trustedTypes",
    "crypto", "indexedDB", "fonts", "createImageBitmap", "fetch", "importScripts", "constructor", "isSecureContext", "crossOriginIsolated", "scheduler", "caches",
    "atob", "btoa", "queueMicrotask", "reportError", "structuredClone", "clearInterval", "clearTimeout", "setInterval", "setTimeout",
];

/// 三种 Worker 全局对象自身成员的顺序，取自 Chrome 156。
const DEDICATED_WORKER_OWN_ORDER: &[&str] = &[
    "console", "name", "onmessage", "onmessageerror", "cancelAnimationFrame", "close", "postMessage", "requestAnimationFrame", "onrtctransform",
    "webkitRequestFileSystem", "webkitRequestFileSystemSync", "webkitResolveLocalFileSystemSyncURL", "webkitResolveLocalFileSystemURL",
];
const SHARED_WORKER_OWN_ORDER: &[&str] = &[
    "console", "name", "onconnect", "close", "webkitRequestFileSystem", "webkitRequestFileSystemSync", "webkitResolveLocalFileSystemSyncURL", "webkitResolveLocalFileSystemURL",
];
const SERVICE_WORKER_OWN_ORDER: &[&str] = &[
    "console", "clients", "registration", "serviceWorker", "onactivate", "onfetch", "oninstall", "onmessage", "onmessageerror", "onsync", "cookieStore", "oncookiechange", "skipWaiting",
    "onbackgroundfetchsuccess", "onbackgroundfetchfail", "onbackgroundfetchabort", "onbackgroundfetchclick", "onperiodicsync", "onnotificationclick", "onnotificationclose", "onabortpayment",
    "oncanmakepayment", "onpaymentrequest", "onpush", "onpushsubscriptionchange",
];

/// 旧文件系统接口：方法名与必填参数个数。
const WORKER_LEGACY_FILE_SYSTEM_METHODS: &[(&str, i32)] = &[
    ("webkitRequestFileSystem", 2), ("webkitRequestFileSystemSync", 2), ("webkitResolveLocalFileSystemSyncURL", 1), ("webkitResolveLocalFileSystemURL", 2),
];

/// 在专用与共享 Worker 的全局对象上安装旧文件系统方法。
fn install_worker_legacy_file_system_methods<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) {
    for (name, length) in WORKER_LEGACY_FILE_SYSTEM_METHODS {
        let data = v8str(scope, name).into();
        let Some(function) = moli_webapi_declare::__private::build_contextual_function(scope, v8::MapFnTo::map_fn_to(worker_legacy_file_system_callback), *length, Some(data), "WorkerGlobalScope", name, 2) else { continue };
        let _ = global.define_own_property(scope, v8str(scope, name).into(), function.into(), v8::PropertyAttribute::NONE);
    }
}

/// shortcut: 没有真实的旧文件系统，异步方法不回调、同步方法抛 SecurityError；页面真正用到时再接 OPFS。
fn worker_legacy_file_system_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let name = args.data().to_rust_string_lossy(scope);
    let required = WORKER_LEGACY_FILE_SYSTEM_METHODS.iter().find(|(method, _)| *method == name).map_or(0, |(_, length)| *length);
    if args.length() < required { moli_webapi_declare::__private::throw_missing_arguments(scope, required, args.length()); return; }
    if name.contains("Sync") {
        crate::context_bootstrap::throw_dom_exception_value(scope, "It was determined that certain files are unsafe for access within a Web application, or that too many calls are being made on file resources.", "SecurityError");
    }
}

/// 给可替换的成员（`performance`、`scheduler`）赋值：在全局对象上建立普通数据属性，原 getter 仍返回原对象；`data` 为属性名。
fn worker_global_replaceable_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let global = scope.get_current_context().global(scope);
    if !args.this().strict_equals(global.into()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Ok(name) = v8::Local::<v8::Name>::try_from(args.data()) else { return };
    let _ = global.define_own_property(scope, name, args.get(0), v8::PropertyAttribute::NONE);
}

/// `WorkerGlobalScope.scheduler` 的缓存槽，首次读取时创建。
const WORKER_SCHEDULER_SLOT: &str = "__moliWorkerScheduler";

/// 读取 Worker 全局对象的状态与平台对象，`navigator`、`indexedDB` 首次读取时创建；`data` 为属性名，receiver 不是当前全局对象时抛 TypeError。
fn worker_global_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let global = scope.get_current_context().global(scope);
    let this = args.this();
    // 直接写变量名读取时 receiver 可能是 undefined 对应的全局代理，二者严格相等。
    if !this.strict_equals(global.into()) { throw_type_error(scope, "Illegal invocation"); return; }
    let slot = match args.data().to_rust_string_lossy(scope).as_str() {
        "self" => { rv.set(global.into()); return; }
        "name" => return rv.set(get_private_value(scope, global, WORKER_GLOBAL_NAME_SLOT).unwrap_or_else(|| v8::String::empty(scope).into())),
        "location" => return rv.set(get_private_value(scope, global, crate::context_bootstrap::WORKER_GLOBAL_LOCATION_SLOT).unwrap_or_else(|| v8::undefined(scope).into())),
        "performance" => return rv.set(get_private_value(scope, global, performance::WORKER_GLOBAL_PERFORMANCE_SLOT).unwrap_or_else(|| v8::undefined(scope).into())),
        "indexedDB" => { if let Some(factory) = crate::context_bootstrap::ensure_indexed_db_runtime_state(scope) { rv.set(factory.into()); } return; }
        "navigator" => {
            match crate::context_bootstrap::ensure_worker_navigator_in_current_realm(scope) {
                Ok(navigator) => rv.set(navigator.into()),
                Err(error) => moli_v8_util::throw_error(scope, &format!("Failed to materialize WorkerNavigator: {error}")),
            }
            return;
        }
        "scheduler" => {
            if let Some(scheduler) = get_private_value(scope, global, WORKER_SCHEDULER_SLOT) { rv.set(scheduler); return; }
            match crate::context_bootstrap::build_worker_scheduler(scope) {
                Ok(scheduler) => { set_private_value(scope, global, WORKER_SCHEDULER_SLOT, scheduler.into()); rv.set(scheduler.into()); }
                Err(error) => moli_v8_util::throw_error(scope, &error.to_string()),
            }
            return;
        }
        "isSecureContext" => GLOBAL_SECURE_CONTEXT_SLOT,
        _ => WORKER_CROSS_ORIGIN_ISOLATED_SLOT,
    };
    rv.set_bool(get_private_value(scope, global, slot).is_some_and(|value| value.is_true()));
}

/// Worker 全局对象上保存名字的私有槽。
const WORKER_GLOBAL_NAME_SLOT: &str = "__moliWorkerGlobalName";

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerGlobalNameDeclaration {
    #[webapi(slot = WORKER_GLOBAL_NAME_SLOT)]
    value: String,
    #[webapi(accessor_property, enumerable, getter = worker_global_state_getter, setter = worker_global_replaceable_setter, data = v8str(scope, "name"))]
    name: (),
}

#[derive(Default, WebApiObject)]
#[webapi(plain, enumerable)]
struct ClosableWorkerGlobalMethodsDeclaration {
    #[webapi(method, callback = worker_close_callback, length = 0)]
    close: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DedicatedWorkerGlobalScope, enumerable)]
struct DedicatedWorkerStorageConstantsDeclaration {
    #[webapi(constant = "TEMPORARY", value = 0u32)]
    temporary: (),
    #[webapi(constant = "PERSISTENT", value = 1u32)]
    persistent: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "WorkerGlobalScope", enumerable)]
struct WorkerGlobalCommonOperationsDeclaration {
    #[webapi(
        method = "structuredClone",
        callback = worker_structured_clone_callback,
        length = 1
    )]
    structured_clone: (),
    #[webapi(method, callback = worker_fetch_callback, length = 1)]
    fetch: (),
    #[webapi(method = "reportError", callback = worker_report_error_callback, length = 1)]
    report_error: (),
    #[webapi(method = "importScripts", callback = worker_import_scripts_callback, length = 0)]
    import_scripts: (),
}

/// `WorkerGlobalScope.reportError(e)`：按未捕获异常处理，先派发 `error` 事件，未被取消再通知创建者；缺参数或 receiver 不对时抛 TypeError。
fn worker_report_error_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let global = scope.get_current_context().global(scope);
    if !args.this().is_null_or_undefined() && !args.this().strict_equals(global.into()) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, "Failed to execute 'reportError' on 'WorkerGlobalScope': 1 argument required, but only 0 present."); return; }
    let message = v8::Exception::create_message(scope, args.get(0));
    let mut report = crate::exception_reporting::build_exception_report_without_stack(scope, Some(args.get(0)), Some(message));
    report.exception.get_or_insert_with(|| v8::Global::new(scope, args.get(0)));
    let _ = crate::worker::dispatch_current_worker_callback_exception(scope, report);
}

/// 每个 Worker 全局的字体集合，首次读取时创建。
const WORKER_FONTS_SLOT: &str = "__moliWorkerFonts";

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "WorkerGlobalScope", enumerable)]
struct WorkerGlobalFontsDeclaration {
    #[webapi(accessor_property, getter = worker_fonts_getter_callback)]
    fonts: (),
}

/// `WorkerGlobalScope.fonts`：返回当前 Worker 唯一的 FontFaceSet；receiver 不是 Worker 全局时抛 TypeError。
fn worker_fonts_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let global = scope.get_current_context().global(scope);
    if !args.this().is_null_or_undefined() && !args.this().strict_equals(global.into()) { crate::util::throw_type_error(scope, "Illegal invocation"); return; }
    let fonts = get_private_value(scope, global, WORKER_FONTS_SLOT).or_else(|| {
        let fonts = crate::context_bootstrap::new_font_face_set(scope)?;
        set_private_value(scope, global, WORKER_FONTS_SLOT, fonts.into());
        Some(fonts.into())
    });
    if let Some(fonts) = fonts { rv.set(fonts); }
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "WorkerGlobalScope", enumerable)]
struct WorkerGlobalCreateImageBitmapDeclaration {
    #[webapi(
        method = "createImageBitmap",
        callback = worker_create_image_bitmap_callback,
        length = 1
    )]
    create_image_bitmap: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerGlobalScopeConstructorGlobalDeclaration<'scope> {
    #[webapi(data_property = "WorkerGlobalScope")]
    constructor: v8::Local<'scope, v8::Function>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct DedicatedWorkerGlobalScopeConstructorGlobalDeclaration<'scope> {
    #[webapi(data_property = "DedicatedWorkerGlobalScope")]
    constructor: v8::Local<'scope, v8::Function>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct SharedWorkerGlobalScopeConstructorGlobalDeclaration<'scope> {
    #[webapi(data_property = "SharedWorkerGlobalScope")]
    constructor: v8::Local<'scope, v8::Function>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct ServiceWorkerGlobalScopeConstructorGlobalDeclaration<'scope> {
    #[webapi(data_property = "ServiceWorkerGlobalScope")]
    constructor: v8::Local<'scope, v8::Function>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerScopePrototypeConstructorDeclaration<'scope> {
    #[webapi(data_property = "constructor")]
    constructor: v8::Local<'scope, v8::Function>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerPrototypeTagDeclaration {
    #[webapi(to_string_tag, readonly)]
    tag: &'static str,
}

/// Install the `DedicatedWorkerGlobalScope` APIs on the given V8 global object.
///
/// The `state_ptr` is stored as an external in V8 so callbacks can access
/// `WorkerGlobalState`.  Callers must ensure the `Rc<RefCell<WorkerGlobalState>>`
/// outlives the V8 context.
pub(in crate::worker) fn install_worker_global_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    state: Rc<RefCell<WorkerGlobalState>>,
    worker_templates: Option<&PreparedWorkerGlobalScopeTemplates>,
) -> Result<()> {
    // Store state pointer as an external on the global so callbacks can find it.
    let state_ptr = Rc::into_raw(state.clone()) as *mut c_void;
    let external = v8::External::new(scope, state_ptr);
    // Prevent leak: the Rc was consumed by into_raw, but we still hold `state`.
    // We reconstruct it so the ref-count is correct.  The raw pointer stored in
    // the external is valid as long as the Rc (held by the caller) is alive.
    unsafe { Rc::from_raw(state_ptr as *const RefCell<WorkerGlobalState>) };
    let global_kind = state.borrow().global_kind.clone();

    let (secure_context, cross_origin_isolated) = {
        let state = state.borrow();
        (
            state.secure_context,
            state.secure_context && state.policy_context.cross_origin_isolated,
        )
    };
    moli_v8_platform::install_isolation_policy(&scope.get_current_context(), cross_origin_isolated);
    WorkerGlobalBootstrapPropertiesDeclaration::new(
        external,
        cross_origin_isolated,
        secure_context,
        global,
    )
    .initialize(scope, global)
    .map_err(|error| anyhow!("failed to initialize worker global bootstrap properties: {error}"))?;
    install_worker_global_scope_constructors(scope, global, &global_kind, worker_templates)?;
    let worker_prototype = global_constructor_prototype(scope, "WorkerGlobalScope")
        .ok_or_else(|| anyhow!("WorkerGlobalScope prototype missing"))?;
    WorkerGlobalStatePrototypeDeclaration::default().initialize(scope, worker_prototype)?;
    let (_, realm_kind) = worker_global_scope_interface(&global_kind);
    crate::context_bootstrap::install_worker_lazy_exposed_interfaces(
        scope,
        global,
        realm_kind,
        secure_context,
    )?;
    if secure_context { crate::context_bootstrap::install_worker_gpu_constants(scope, global); }
    install_worker_performance(scope, global)?;
    crate::context_bootstrap::install_trusted_types_runtime_state(scope, global)?;
    let require_trusted_types_for_script =
        crate::content_security_policy::content_security_policy_requires_trusted_types_for_script(
            &state.borrow().content_security_policies,
        );
    // V8 bypasses the callback for primitive strings unless this fast path is disabled.
    let has_string_code_generation_policy = {
        let state = state.borrow();
        !state.content_security_policies.is_empty()
            || !state.content_security_report_only_policies.is_empty()
    };
    if has_string_code_generation_policy {
        scope
            .get_current_context()
            .set_allow_generation_from_strings(false);
    }
    if require_trusted_types_for_script {
        crate::context_bootstrap::install_trusted_types_eval_runtime_state(scope, global)?;
    }
    crate::context_bootstrap::install_webassembly_runtime_state(scope, global)?;
    if matches!(
        global_kind,
        crate::worker::thread::WorkerGlobalKind::Service { .. }
    ) {
        install_service_worker_extendable_event_constructors(scope, global)?;
    }
    crate::context_bootstrap::initialize_worker_fetch_realm_state(scope, global)?;
    let subtle_crypto_available = secure_context;
    crate::context_bootstrap::initialize_worker_crypto_realm_state(
        scope,
        global,
        subtle_crypto_available,
    )?;
    crate::context_bootstrap::initialize_worker_file_realm_state(scope, global)?;
    install_worker_create_image_bitmap(scope, worker_prototype)?;
    let identity = state
        .borrow()
        .loader
        .request_client()
        .browser_identity()
        .clone();
    crate::context_bootstrap::install_worker_navigator_runtime_state(scope, global, &identity)?;
    crate::context_bootstrap::install_worker_base64_runtime_state(scope, worker_prototype)?;
    install_simple_event_target_methods(scope, global, WORKER_GLOBAL_LISTENERS_SLOT, false);
    install_simple_event_target_ordered_handlers(scope, global);
    let script_url = state.borrow().current_script_url.clone();
    let origin = script_url
        .as_ref()
        .map(moli_url::origin_ascii_serialization)
        .unwrap_or_else(|| "null".to_owned());
    WorkerGlobalOriginDeclaration::new(origin)
        .initialize(scope, global)
        .map_err(|error| anyhow!("failed to initialize worker global origin: {error}"))?;
    WorkerGlobalOriginPrototypeDeclaration::default()
        .initialize(scope, worker_prototype)
        .map_err(|error| anyhow!("failed to initialize WorkerGlobalScope origin: {error}"))?;
    if let Some(script_url) = script_url {
        crate::context_bootstrap::install_worker_location_runtime_state(
            scope,
            global,
            &script_url,
        )?;
        crate::context_bootstrap::install_worker_script_url_runtime_state(
            scope,
            global,
            &script_url,
        )?;
    }

    match &global_kind {
        crate::worker::thread::WorkerGlobalKind::Dedicated { name } => {
            set_worker_global_name_prop(scope, global, name)?;
            ClosableWorkerGlobalMethodsDeclaration::default().initialize(scope, global)?;
            DedicatedWorkerGlobalPostMessageDeclaration::default()
                .initialize(scope, global)
                .map_err(|error| anyhow!("failed to initialize worker postMessage: {error}"))?;
        }
        crate::worker::thread::WorkerGlobalKind::Shared { name, .. } => {
            set_worker_global_name_prop(scope, global, name)?;
            ClosableWorkerGlobalMethodsDeclaration::default().initialize(scope, global)?;
        }
        crate::worker::thread::WorkerGlobalKind::Service {
            registration_id,
            version_id,
            scope_url,
        } => {
            install_service_worker_global_runtime(
                scope,
                global,
                *registration_id,
                *version_id,
                scope_url,
            )?;
        }
    }

    WorkerGlobalFontsDeclaration::default()
        .initialize(scope, worker_prototype)
        .map_err(|error| anyhow!("failed to initialize WorkerGlobalScope.fonts: {error}"))?;
    WorkerGlobalCommonOperationsDeclaration::default()
        .initialize(scope, worker_prototype)
        .map_err(|error| anyhow!("failed to initialize worker global operations: {error}"))?;

    install_worker_global_event_handler_accessors(scope, global, worker_prototype, &global_kind)?;

    // console
    install_console(scope, global)?;

    WorkerGlobalTimerOperationsDeclaration::default()
        .initialize(scope, worker_prototype)
        .map_err(|error| anyhow!("failed to initialize worker timers: {error}"))?;
    if matches!(global_kind, crate::worker::thread::WorkerGlobalKind::Dedicated { .. }) {
        DedicatedWorkerAnimationFrameDeclaration::default().initialize(scope, global)?;
    }
    // trustedTypes 由与 Window 共用的安装代码放在全局对象上，先移到原型。
    crate::util::move_own_property(scope, global, worker_prototype, v8str(scope, "trustedTypes").into());
    for name in WORKER_GLOBAL_SCOPE_ORDER {
        crate::util::move_own_property(scope, worker_prototype, worker_prototype, v8str(scope, name).into());
    }
    let own_order = match &global_kind {
        crate::worker::thread::WorkerGlobalKind::Dedicated { .. } => {
            install_worker_legacy_file_system_methods(scope, global);
            DEDICATED_WORKER_OWN_ORDER
        }
        crate::worker::thread::WorkerGlobalKind::Shared { .. } => {
            install_worker_legacy_file_system_methods(scope, global);
            SHARED_WORKER_OWN_ORDER
        }
        crate::worker::thread::WorkerGlobalKind::Service { .. } => SERVICE_WORKER_OWN_ORDER,
    };
    for name in own_order {
        crate::util::move_own_property(scope, global, global, v8str(scope, name).into());
    }

    crate::context_bootstrap::exposed_interfaces::capture_eager_intrinsic_interfaces(
        scope, global, realm_kind,
    )?;
    Ok(())
}

fn set_worker_global_name_prop<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    name: &str,
) -> Result<()> {
    // [Replaceable] 只读属性：初始是访问器，赋值后变成普通数据属性。
    WorkerGlobalNameDeclaration::new(name.to_owned())
        .initialize(scope, global)
        .map_err(|error| anyhow!("failed to initialize worker global `name`: {error}"))
}

fn install_worker_create_image_bitmap<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    prototype: v8::Local<'s, v8::Object>,
) -> Result<()> {
    WorkerGlobalCreateImageBitmapDeclaration::default()
        .initialize(scope, prototype)
        .map_err(|error| anyhow!("failed to initialize createImageBitmap: {error}"))
}

fn worker_create_image_bitmap_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set_undefined();
        return;
    };
    let promise = resolver.get_promise(scope);
    let reason = worker_dom_exception_value(
        scope,
        "The source image could not be decoded.",
        "InvalidStateError",
    );
    let _ = resolver.reject(scope, reason);
    rv.set(promise.into());
}

pub(in crate::worker) struct PreparedWorkerGlobalScopeTemplates {
    event_target: v8::Global<v8::FunctionTemplate>,
    worker: v8::Global<v8::FunctionTemplate>,
    specific_worker: v8::Global<v8::FunctionTemplate>,
}

impl PreparedWorkerGlobalScopeTemplates {
    pub(in crate::worker) fn global_template<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_, ()>,
    ) -> v8::Local<'s, v8::ObjectTemplate> {
        v8::Local::new(scope, &self.specific_worker).instance_template(scope)
    }
}

fn worker_global_scope_interface(
    global_kind: &crate::worker::thread::WorkerGlobalKind,
) -> (
    &'static str,
    crate::context_bootstrap::exposed_interfaces::RealmKind,
) {
    use crate::context_bootstrap::exposed_interfaces::RealmKind;
    match global_kind {
        crate::worker::thread::WorkerGlobalKind::Dedicated { .. } => {
            ("DedicatedWorkerGlobalScope", RealmKind::DedicatedWorker)
        }
        crate::worker::thread::WorkerGlobalKind::Shared { .. } => {
            ("SharedWorkerGlobalScope", RealmKind::SharedWorker)
        }
        crate::worker::thread::WorkerGlobalKind::Service { .. } => {
            ("ServiceWorkerGlobalScope", RealmKind::ServiceWorker)
        }
    }
}

pub(in crate::worker) fn prepare_worker_global_scope_templates<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    global_kind: &crate::worker::thread::WorkerGlobalKind,
) -> Result<PreparedWorkerGlobalScopeTemplates> {
    let (interface, realm_kind) = worker_global_scope_interface(global_kind);
    let event_target =
        crate::context_bootstrap::prepare_worker_event_target_template(scope, realm_kind)?;
    // Every object in a [Global] object's prototype chain has an immutable
    // prototype. Install the inherited templates before creating the context.
    event_target.prototype_template(scope).set_immutable_proto();

    let worker = worker_global_scope_template(scope, "WorkerGlobalScope");
    worker.inherit(event_target);
    let specific_worker = worker_global_scope_template(scope, interface);
    specific_worker.inherit(worker);
    specific_worker
        .instance_template(scope)
        .set_immutable_proto();

    Ok(PreparedWorkerGlobalScopeTemplates {
        event_target: v8::Global::new(scope, event_target),
        worker: v8::Global::new(scope, worker),
        specific_worker: v8::Global::new(scope, specific_worker),
    })
}

/// 创建Worker全局原生模板；参数为V8作用域/接口名，返回函数模板，无可恢复错误；常量在实例化前安装，保证constructor成员顺序及属性描述符来自同一声明。
fn worker_global_scope_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    name: &'static str,
) -> v8::Local<'s, v8::FunctionTemplate> {
    let template =
        v8::FunctionTemplate::builder(worker_global_scope_constructor_callback).data(v8str(scope, name).into()).build(scope);
    template.set_class_name(v8str(scope, name));
    template.read_only_prototype();
    if name == "DedicatedWorkerGlobalScope" || name == "SharedWorkerGlobalScope" {
        DedicatedWorkerStorageConstantsDeclaration::initialize_template(scope, template);
        let prototype = template.prototype_template(scope);
        DedicatedWorkerStorageConstantsDeclaration::initialize_prototype_template(scope, prototype);
    }
    template.prototype_template(scope).set_immutable_proto();
    template
}

/// 安装Worker原生构造器及对应原型；参数为作用域/全局/类型及预建模板，返回安装结果；模板或父链错误返回Err，常量和操作按实际所属层安装，不能靠事后过滤反射。
fn install_worker_global_scope_constructors<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    global_kind: &crate::worker::thread::WorkerGlobalKind,
    worker_templates: Option<&PreparedWorkerGlobalScopeTemplates>,
) -> Result<()> {
    let (interface, _) = worker_global_scope_interface(global_kind);
    web_api_interfaces::initialize(scope, global, interface)?;
    let templates = worker_templates.ok_or_else(|| {
        anyhow!("worker global scope templates were not prepared before context creation")
    })?;
    let event_target_template = v8::Local::new(scope, &templates.event_target);
    let event_target_ctor = event_target_template
        .get_function(scope)
        .ok_or_else(|| anyhow!("failed to instantiate worker EventTarget constructor"))?;
    let worker_template = v8::Local::new(scope, &templates.worker);
    let worker_ctor = worker_template
        .get_function(scope)
        .ok_or_else(|| anyhow!("failed to instantiate WorkerGlobalScope constructor"))?;
    worker_ctor
        .set_prototype(scope, event_target_ctor.into())
        .unwrap_or(false)
        .then_some(())
        .ok_or_else(|| anyhow!("failed to inherit worker EventTarget constructor"))?;
    let worker_proto = constructor_prototype(scope, worker_ctor, "WorkerGlobalScope")?;
    set_worker_to_string_tag(scope, worker_proto, "WorkerGlobalScope");
    WorkerGlobalScopeConstructorGlobalDeclaration::new(worker_ctor)
        .initialize(scope, global)
        .map_err(|error| anyhow!("failed to initialize WorkerGlobalScope global: {error}"))?;

    let specific_template = v8::Local::new(scope, &templates.specific_worker);
    let specific_ctor = specific_template
        .get_function(scope)
        .ok_or_else(|| anyhow!("failed to instantiate {interface} constructor"))?;
    specific_ctor
        .set_prototype(scope, worker_ctor.into())
        .unwrap_or(false)
        .then_some(())
        .ok_or_else(|| anyhow!("failed to inherit {interface} constructor"))?;
    let specific_proto = constructor_prototype(scope, specific_ctor, interface)?;
    set_worker_to_string_tag(scope, specific_proto, interface);
    match global_kind {
        crate::worker::thread::WorkerGlobalKind::Dedicated { .. } => {
            DedicatedWorkerGlobalScopeConstructorGlobalDeclaration::new(specific_ctor)
                .initialize(scope, global)?;
        }
        crate::worker::thread::WorkerGlobalKind::Shared { .. } => {
            SharedWorkerGlobalScopeConstructorGlobalDeclaration::new(specific_ctor)
                .initialize(scope, global)?;
        }
        crate::worker::thread::WorkerGlobalKind::Service { .. } => {
            ServiceWorkerGlobalScopeConstructorGlobalDeclaration::new(specific_ctor)
                .initialize(scope, global)?;
            ensure_worker_interface_constructor(scope, "NavigationPreloadManager")?;
        }
    }
    if !global
        .get_prototype(scope)
        .is_some_and(|prototype| prototype.strict_equals(specific_proto.into()))
    {
        return Err(anyhow!(
            "worker global template did not install {interface}.prototype"
        ));
    }
    Ok(())
}

/// 参数为作用域与接口名；确保构造器并安装本 Worker 的真实回调，返回 Result，V8 创建或绑定失败报错，已有 Realm 构造器保持身份。
pub(super) fn ensure_worker_interface_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &'static str,
) -> Result<()> {
    let global = scope.get_current_context().global(scope);
    if let Some(value) = global.get(scope, v8str(scope, name).into()).filter(|value| !value.is_undefined()) {
        if let Ok(constructor) = v8::Local::<v8::Object>::try_from(value) { install_worker_service_worker_prototype(scope, constructor, name)?; }
        return Ok(());
    }
    let constructor = worker_scope_constructor(scope, name)?;
    let prototype = constructor_prototype(scope, constructor, name)?;
    set_worker_to_string_tag(scope, prototype, name);
    install_worker_service_worker_prototype(scope, constructor.into(), name)?;
    set_prop(scope, global, name, constructor.into())
}

fn worker_scope_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &'static str,
) -> Result<v8::Local<'s, v8::Function>> {
    let constructor = v8::Function::builder(worker_global_scope_constructor_callback)
        .data(v8str(scope, name).into())
        .build(scope)
        .ok_or_else(|| anyhow!("failed to build {name} constructor"))?;
    constructor.set_name(v8str(scope, name));
    Ok(constructor)
}

pub(super) fn constructor_prototype<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    constructor: v8::Local<'s, v8::Function>,
    name: &'static str,
) -> Result<v8::Local<'s, v8::Object>> {
    let prototype_key = v8str(scope, "prototype");
    let prototype = constructor
        .get(scope, prototype_key.into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .ok_or_else(|| anyhow!("{name} constructor prototype missing"))?;
    WorkerScopePrototypeConstructorDeclaration::new(constructor)
        .initialize(scope, prototype)
        .map_err(|error| anyhow!("failed to initialize {name}.prototype.constructor: {error}"))?;
    Ok(prototype)
}

pub(super) fn set_worker_to_string_tag<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    prototype: v8::Local<'s, v8::Object>,
    tag: &'static str,
) {
    let _ = WorkerPrototypeTagDeclaration::new(tag).initialize(scope, prototype);
}

fn worker_global_scope_constructor_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let name = args.data().to_rust_string_lossy(scope);
    throw_type_error(scope, &if args.is_construct_call() { format!("Failed to construct '{name}': Illegal constructor") } else { "Illegal constructor".to_owned() });
}

fn set_prop(
    scope: &mut v8::PinScope<'_, '_>,
    obj: v8::Local<'_, v8::Object>,
    name: &str,
    value: v8::Local<'_, v8::Value>,
) -> Result<()> {
    let key =
        v8_string(scope, name).ok_or_else(|| anyhow!("failed to allocate worker key `{name}`"))?;
    obj.define_own_property(scope, key.into(), value, v8::PropertyAttribute::DONT_ENUM)
        .unwrap_or(false)
        .then_some(())
        .ok_or_else(|| anyhow!("failed to set worker global `{name}`"))
}
