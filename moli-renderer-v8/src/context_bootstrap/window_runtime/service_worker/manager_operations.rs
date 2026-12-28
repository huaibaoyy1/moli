fn service_worker_sync_manager_register_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(tag) = webidl::required_argument::<webidl::DomString>(
        scope,
        &args,
        0,
        webidl::Context::argument("SyncManager.register", 1),
        "Failed to execute 'register' on 'SyncManager': 1 argument required, but only 0 present.",
    ) else {
        return;
    };
    let Some(scope_url) = service_worker_sync_manager_scope_from_this(scope, args.this()) else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'register' on 'SyncManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for background sync",
        );
        return;
    };
    if service_worker_background_sync_permission_state(scope) != "granted" {
        reject_service_worker_promise_with_dom_exception(
            scope,
            resolver,
            "Permission denied.",
            "NotAllowedError",
        );
        return;
    }
    let host = unsafe { &*host_ptr };
    if !host.register_service_worker_sync(&scope_url, tag.0) {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'register' on 'SyncManager': no active Service Worker registration is available.",
        );
        return;
    }
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

fn service_worker_sync_manager_get_tags_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(scope_url) = service_worker_sync_manager_scope_from_this(scope, args.this()) else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'getTags' on 'SyncManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for background sync",
        );
        return;
    };
    let host = unsafe { &*host_ptr };
    let tags = host.service_worker_sync_tags(&scope_url);
    let array = v8::Array::new(scope, tags.len() as i32);
    for (index, tag) in tags.iter().enumerate() {
        if let Some(value) = v8_string(scope, tag) {
            let _ = array.set_index(scope, index as u32, value.into());
        }
    }
    let _ = resolver.resolve(scope, array.into());
}

fn service_worker_periodic_sync_manager_register_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(tag) = webidl::required_argument::<webidl::DomString>(
        scope,
        &args,
        0,
        webidl::Context::argument("PeriodicSyncManager.register", 1),
        "Failed to execute 'register' on 'PeriodicSyncManager': 1 argument required, but only 0 present.",
    ) else {
        return;
    };
    let Some(options) = service_worker_periodic_sync_options(scope, args.get(1)) else {
        return;
    };
    let Some(scope_url) = service_worker_periodic_sync_manager_scope_from_this(scope, args.this())
    else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'register' on 'PeriodicSyncManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for periodic background sync",
        );
        return;
    };
    if service_worker_periodic_sync_permission_state(scope) != "granted" {
        reject_service_worker_promise_with_dom_exception(
            scope,
            resolver,
            "Permission denied.",
            "NotAllowedError",
        );
        return;
    }
    let host = unsafe { &*host_ptr };
    if !host.register_service_worker_periodic_sync(&scope_url, tag.0, options.min_interval) {
        reject_service_worker_promise_with_dom_exception(
            scope,
            resolver,
            "Registration failed - no active Service Worker",
            "InvalidStateError",
        );
        return;
    }
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

fn service_worker_periodic_sync_manager_get_tags_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(scope_url) = service_worker_periodic_sync_manager_scope_from_this(scope, args.this())
    else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'getTags' on 'PeriodicSyncManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for periodic background sync",
        );
        return;
    };
    let host = unsafe { &*host_ptr };
    let tags = host.service_worker_periodic_sync_tags(&scope_url);
    let array = v8::Array::new(scope, tags.len() as i32);
    for (index, tag) in tags.iter().enumerate() {
        if let Some(value) = v8_string(scope, tag) {
            let _ = array.set_index(scope, index as u32, value.into());
        }
    }
    let _ = resolver.resolve(scope, array.into());
}

fn service_worker_periodic_sync_manager_unregister_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(tag) = webidl::required_argument::<webidl::DomString>(
        scope,
        &args,
        0,
        webidl::Context::argument("PeriodicSyncManager.unregister", 1),
        "Failed to execute 'unregister' on 'PeriodicSyncManager': 1 argument required, but only 0 present.",
    ) else {
        return;
    };
    let Some(scope_url) = service_worker_periodic_sync_manager_scope_from_this(scope, args.this())
    else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'unregister' on 'PeriodicSyncManager': registration scope is unavailable.",
        );
        return;
    };
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let host = unsafe { &*host_ptr };
        let _ = host.unregister_service_worker_periodic_sync(&scope_url, &tag.0);
    }
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

fn service_worker_periodic_sync_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<BackgroundSyncOptions> {
    match webidl::parse_dictionary::<BackgroundSyncOptions>(
        scope,
        value,
        webidl::Context::argument("PeriodicSyncManager.register", 2),
    ) {
        Ok(options) => Some(options.unwrap_or_default()),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

fn service_worker_background_sync_permission_state(scope: &mut v8::PinScope<'_, '_>) -> String {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return "prompt".to_owned();
    };
    let host = unsafe { &*host_ptr };
    if !moli_url::is_potentially_trustworthy_url(host.document_url()) {
        return "denied".to_owned();
    }
    match host.permission_state("background-sync") {
        "granted" => "granted",
        "denied" => "denied",
        _ => "prompt",
    }
    .to_owned()
}

fn service_worker_periodic_sync_permission_state(scope: &mut v8::PinScope<'_, '_>) -> String {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return "prompt".to_owned();
    };
    let host = unsafe { &*host_ptr };
    if !moli_url::is_potentially_trustworthy_url(host.document_url()) {
        return "denied".to_owned();
    }
    match host.permission_state("periodic-background-sync") {
        "granted" => "granted",
        "denied" => "denied",
        _ => "prompt",
    }
    .to_owned()
}

fn service_worker_periodic_sync_manager_scope_from_this(
    scope: &mut v8::PinScope<'_, '_>,
    this: v8::Local<'_, v8::Object>,
) -> Option<url::Url> {
    let value =
        object_own_hidden_value(scope, this, SERVICE_WORKER_PERIODIC_SYNC_MANAGER_SCOPE_SLOT)?;
    let scope_string = value.to_string(scope)?.to_rust_string_lossy(scope);
    url::Url::parse(&scope_string).ok()
}

fn service_worker_navigation_preload_manager_scope_from_this(
    scope: &mut v8::PinScope<'_, '_>,
    this: v8::Local<'_, v8::Object>,
) -> Option<url::Url> {
    let value = object_own_hidden_value(
        scope,
        this,
        SERVICE_WORKER_NAVIGATION_PRELOAD_MANAGER_SCOPE_SLOT,
    )?;
    let scope_string = value.to_string(scope)?.to_rust_string_lossy(scope);
    url::Url::parse(&scope_string).ok()
}

fn service_worker_navigation_preload_header_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Result<String, webidl::WebIdlError> {
    let context = webidl::Context::argument("NavigationPreloadManager.setHeaderValue", 1);
    if args.length() <= 0 {
        return Err(webidl::WebIdlError::missing_required(context));
    }
    webidl::convert::<webidl::ByteString>(scope, args.get(0), context).map(Into::into)
}

fn service_worker_navigation_preload_valid_header_value(value: &str) -> bool {
    value
        .chars()
        .all(|ch| ch as u32 <= 0xff && !matches!(ch, '\0' | '\r' | '\n'))
}

fn service_worker_push_manager_subscribe_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    if service_worker_push_permission_state(scope) != "granted" {
        let (message, name) = push_denied_reason(scope, args.get(0));
        reject_service_worker_promise_with_dom_exception(scope, resolver, message, name);
        return;
    }
    let Some(scope_url) = service_worker_push_manager_scope_from_this(scope, args.this()) else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'subscribe' on 'PushManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for PushManager.subscribe",
        );
        return;
    };
    let user_visible_only = service_worker_push_subscribe_user_visible_only(scope, args.get(0));
    let host = unsafe { &*host_ptr };
    let Some(subscription) = host.subscribe_service_worker_push(&scope_url, user_visible_only)
    else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'subscribe' on 'PushManager': no active Service Worker registration is available.",
        );
        return;
    };
    let value = build_service_worker_push_subscription_object(scope, &scope_url, &subscription)
        .map(v8::Local::into)
        .unwrap_or_else(|| v8::null(scope).into());
    let _ = resolver.resolve(scope, value);
}

fn service_worker_push_manager_get_subscription_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(scope_url) = service_worker_push_manager_scope_from_this(scope, args.this()) else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'getSubscription' on 'PushManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for PushManager.getSubscription",
        );
        return;
    };
    let host = unsafe { &*host_ptr };
    let value = host
        .service_worker_push_subscription(&scope_url)
        .and_then(|subscription| {
            build_service_worker_push_subscription_object(scope, &scope_url, &subscription)
        })
        .map(v8::Local::into)
        .unwrap_or_else(|| v8::null(scope).into());
    let _ = resolver.resolve(scope, value);
}

fn service_worker_push_manager_permission_state_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());
    let state = service_worker_push_permission_state(scope);
    let value = v8_string(scope, &state)
        .map(v8::Local::into)
        .unwrap_or_else(|| v8::undefined(scope).into());
    let _ = resolver.resolve(scope, value);
}

/// 没有推送权限时 `subscribe()` 的拒绝原因；Chrome 先检查有没有给 `applicationServerKey`。
pub(crate) fn push_denied_reason<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>) -> (&'static str, &'static str) {
    let has_key = v8::Local::<v8::Object>::try_from(options).ok()
        .and_then(|options| options.get(scope, v8str(scope, "applicationServerKey").into()))
        .is_some_and(|key| !key.is_null_or_undefined());
    if has_key { ("Registration failed - permission denied", "NotAllowedError") }
    else { ("Registration failed - missing applicationServerKey, and gcm_sender_id not found in manifest", "AbortError") }
}

fn service_worker_push_permission_state(scope: &mut v8::PinScope<'_, '_>) -> String {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return "prompt".to_owned();
    };
    let host = unsafe { &*host_ptr };
    if !moli_url::is_potentially_trustworthy_url(host.document_url()) {
        return "denied".to_owned();
    }
    match host.permission_state("notifications") {
        "granted" => "granted",
        "denied" => "denied",
        _ => "prompt",
    }
    .to_owned()
}

fn service_worker_push_subscribe_user_visible_only(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> bool {
    let Ok(options) = v8::Local::<v8::Object>::try_from(value) else {
        return false;
    };
    options
        .get(scope, v8str(scope, "userVisibleOnly").into())
        .is_some_and(|value| value.boolean_value(scope))
}

pub(crate) fn settle_service_worker_unregister_completion<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    registration: Option<v8::Local<'s, v8::Object>>,
    active_worker: Option<v8::Local<'s, v8::Object>>,
    removed: bool,
) {
    let retained_controller =
        registration
            .zip(active_worker)
            .is_some_and(|(registration, active_worker)| {
                let owner = service_worker_owner_scope_from_object(scope, registration);
                let active_version_id =
                    service_worker_worker_version_id_value(scope, active_worker);
                context_host_ptr_from_global_bridge(scope)
                    .and_then(|host_ptr| {
                        unsafe { &*host_ptr }.service_worker_control_state_for_window_owner(owner)
                    })
                    .is_some_and(|state| state.active_version_id() == active_version_id)
            });
    if removed && !retained_controller {
        if let Some(registration) = registration {
            service_worker_registration_clear_workers(scope, registration);
        }
        if let Some(active_worker) = active_worker {
            service_worker_worker_set_state(scope, active_worker, "redundant");
            dispatch_service_worker_simple_event(
                scope,
                active_worker,
                SERVICE_WORKER_WORKER_EVENTS_SLOT,
                "statechange",
            );
        }
    }
    let _ = resolver.resolve(scope, v8::Boolean::new(scope, removed).into());
}

fn reject_service_worker_promise(
    scope: &mut v8::PinScope<'_, '_>,
    resolver: v8::Local<'_, v8::PromiseResolver>,
    message: &str,
) {
    let message = v8_string(scope, message).unwrap_or_else(|| v8_string(scope, "").unwrap());
    let error = v8::Exception::error(scope, message);
    let _ = resolver.reject(scope, error);
}

fn reject_service_worker_promise_with_type_error(
    scope: &mut v8::PinScope<'_, '_>,
    resolver: v8::Local<'_, v8::PromiseResolver>,
    message: &str,
) {
    let message = v8_string(scope, message).unwrap_or_else(|| v8_string(scope, "").unwrap());
    let error = moli_v8_util::type_error(scope, message);
    let _ = resolver.reject(scope, error);
}

fn reject_service_worker_promise_with_dom_exception(
    scope: &mut v8::PinScope<'_, '_>,
    resolver: v8::Local<'_, v8::PromiseResolver>,
    message: &str,
    name: &str,
) {
    let error = crate::context_bootstrap::new_dom_exception_value(scope, message, name);
    let _ = resolver.reject(scope, error);
}

fn reject_service_worker_registration_promise(
    scope: &mut v8::PinScope<'_, '_>,
    resolver: v8::Local<'_, v8::PromiseResolver>,
    error: ServiceWorkerRegistrationError,
) {
    if error.kind.rejects_as_type_error_for_update() {
        reject_service_worker_promise_with_type_error(scope, resolver, &error.message);
    } else {
        reject_service_worker_promise_with_dom_exception(
            scope,
            resolver,
            &error.message,
            error.kind.dom_exception_name(),
        );
    }
}

fn reject_service_worker_navigation_preload_state_error(
    scope: &mut v8::PinScope<'_, '_>,
    resolver: v8::Local<'_, v8::PromiseResolver>,
    error: ServiceWorkerNavigationPreloadStateError,
) {
    match error {
        ServiceWorkerNavigationPreloadStateError::InvalidState => {
            reject_service_worker_promise_with_dom_exception(
                scope,
                resolver,
                "Registration failed - no active Service Worker",
                "InvalidStateError",
            );
        }
        ServiceWorkerNavigationPreloadStateError::StorageFailure => {
            reject_service_worker_promise_with_type_error(
                scope,
                resolver,
                "Failed to persist navigation preload state.",
            );
        }
    }
}

/// 注册参数中的地址错误，正文已含 Chrome 的 `Failed to register a ServiceWorker: ` 前缀。
enum ServiceWorkerUrlError {
    Type(String),
    Security(String),
}

/// 解析并校验注册用的脚本地址与作用域，返回去掉片段后的 `(脚本, 作用域)`。
///
/// 依次检查脚本协议、脚本来源、作用域协议、作用域来源、路径中的转义斜杠，顺序与 Chrome 相同。
fn resolve_service_worker_registration_urls(document_url: &url::Url, script: &str, requested_scope: Option<&str>) -> Result<(url::Url, url::Url), ServiceWorkerUrlError> {
    let check = |input: &str, kind: &str, label: &str| {
        let resolved = document_url.join(input).map(|mut url| {
            url.set_fragment(None);
            url
        });
        let url = match resolved {
            Ok(url) if matches!(url.scheme(), "http" | "https") => url,
            resolved => {
                let display = resolved.map_or_else(|_| moli_url::invalid_url_display(input.split('#').next().unwrap_or_default(), document_url), String::from);
                return Err(ServiceWorkerUrlError::Type(format!("Failed to register a ServiceWorker: The URL protocol of the {kind} ('{display}') is not supported.")));
            }
        };
        if !moli_url::same_origin(document_url, &url) {
            let (origin, current) = (moli_url::origin_ascii_serialization(&url), moli_url::origin_ascii_serialization(document_url));
            return Err(ServiceWorkerUrlError::Security(format!("Failed to register a ServiceWorker: The origin of the provided {label} ('{origin}') does not match the current origin ('{current}').")));
        }
        Ok(url)
    };
    let script_url = check(script, "script", "scriptURL")?;
    let scope_url = match requested_scope {
        Some(requested) => check(requested, "scope", "scope")?,
        None => default_service_worker_scope_url(&script_url),
    };
    if crate::service_worker_runtime::scope_or_script_contains_disallowed_escape(&scope_url, &script_url) {
        return Err(ServiceWorkerUrlError::Type(format!("Failed to register a ServiceWorker: The provided scope ('{scope_url}') or scriptURL ('{script_url}') includes a disallowed escape character.")));
    }
    Ok((script_url, scope_url))
}

fn service_worker_registration_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<ServiceWorkerRegistrationOptions> {
    let context = webidl::Context::argument("ServiceWorkerContainer.register", 2);
    match webidl::dictionary_arg(args, 1, "RegistrationOptions", context) {
        Ok(Some(options)) => {
            match webidl::parse_dictionary_object::<ServiceWorkerRegistrationOptions>(
                scope, options,
            ) {
                Ok(options) => Some(options),
                Err(error) => {
                    webidl::throw_error(scope, &error);
                    None
                }
            }
        }
        Ok(None) => Some(ServiceWorkerRegistrationOptions::default()),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

/// 解析 `getRegistration()` 的地址；无法解析或跨源时返回 Chrome 的 SecurityError 正文，无法解析的来源显示为 `null`。
fn service_worker_client_url(document_url: &url::Url, client: &str) -> Result<url::Url, String> {
    match document_url.join(client) {
        Ok(mut url) if moli_url::same_origin(document_url, &url) => {
            url.set_fragment(None);
            Ok(url)
        }
        other => {
            let origin = match &other {
                Ok(url) if url.scheme() == "file" => "file://".to_owned(),
                Ok(url) => moli_url::origin_ascii_serialization(url),
                Err(_) => "null".to_owned(),
            };
            Err(format!("Failed to get a ServiceWorkerRegistration: The origin of the provided documentURL ('{origin}') does not match the current origin ('{}').", moli_url::origin_ascii_serialization(document_url)))
        }
    }
}

fn default_service_worker_scope_url(script_url: &url::Url) -> url::Url {
    let mut scope_url = script_url.clone();
    let path = script_url.path();
    let scope_path = path.rfind('/').map(|index| &path[..=index]).unwrap_or("/");
    scope_url.set_path(scope_path);
    scope_url.set_query(None);
    scope_url.set_fragment(None);
    scope_url
}

fn service_worker_registration_snapshot_script_url(
    snapshot: &crate::service_worker_runtime::ServiceWorkerRegistrationSnapshot,
) -> &str {
    snapshot
        .active()
        .or_else(|| snapshot.waiting())
        .or_else(|| snapshot.installing())
        .map(|version| version.script_url().as_str())
        .unwrap_or_else(|| snapshot.scope_url().as_str())
}

fn service_worker_registration_snapshot_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
) -> Option<crate::service_worker_runtime::ServiceWorkerRegistrationSnapshot> {
    let scope_url = service_worker_registration_scope_from_this(scope, registration)?;
    let owner = service_worker_owner_scope_from_object(scope, registration);
    context_host_ptr_from_global_bridge(scope).and_then(|host_ptr| {
        let host = unsafe { &mut *host_ptr };
        let request_context = host.service_worker_window_request_context(owner)?;
        host.service_worker_registration_for_client(&request_context, &scope_url)
    })
}

fn service_worker_registration_worker_for_phase<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
    phase: &'static str,
) -> v8::Local<'s, v8::Value> {
    let Some(snapshot) = service_worker_registration_snapshot_from_object(scope, registration)
    else {
        return v8::null(scope).into();
    };
    let version = match phase {
        "installing" => snapshot.installing(),
        "waiting" => snapshot.waiting(),
        "active" => snapshot.active(),
        _ => None,
    };
    let Some(version) = version else {
        return v8::null(scope).into();
    };
    service_worker_registration_worker_for_snapshot_version(scope, registration, version)
}

fn service_worker_registration_worker_for_snapshot_version<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
    version: &crate::service_worker_runtime::ServiceWorkerVersionSnapshot,
) -> v8::Local<'s, v8::Value> {
    if let Some(worker) = service_worker_registration_cached_worker_for_version(
        scope,
        registration,
        version.version_id(),
    ) {
        service_worker_worker_set_state(scope, worker, version.state());
        define_non_enumerable_value_property(
            scope,
            worker,
            SERVICE_WORKER_WORKER_REGISTRATION_SLOT,
            registration.into(),
        );
        return worker.into();
    }
    let worker = build_service_worker_object_for_version(scope, version);
    define_non_enumerable_value_property(
        scope,
        registration,
        SERVICE_WORKER_REGISTRATION_WORKER_SLOT,
        worker.into(),
    );
    define_non_enumerable_value_property(
        scope,
        worker,
        SERVICE_WORKER_WORKER_REGISTRATION_SLOT,
        registration.into(),
    );
    remember_service_worker_registration_worker(scope, registration, worker);
    worker.into()
}

/// 参数为作用域、合法注册对象调用与返回句柄；优先返回已通知的实例快照，否则查询注册状态，无 Rust 错误，receiver 由原型声明校验。
fn service_worker_registration_installing_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = get_private_value(scope, args.this(), "__moliServiceWorkerRegistrationInstalling") { rv.set(value); return; }
    rv.set(service_worker_registration_worker_for_phase(
        scope,
        args.this(),
        "installing",
    ));
}

/// 参数为作用域、合法注册对象调用与返回句柄；优先返回已通知的实例快照，否则查询注册状态，无 Rust 错误，receiver 由原型声明校验。
fn service_worker_registration_waiting_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = get_private_value(scope, args.this(), "__moliServiceWorkerRegistrationWaiting") { rv.set(value); return; }
    rv.set(service_worker_registration_worker_for_phase(
        scope,
        args.this(),
        "waiting",
    ));
}

/// 参数为作用域、合法注册对象调用与返回句柄；优先返回已通知的实例快照，否则查询注册状态，无 Rust 错误，receiver 由原型声明校验。
fn service_worker_registration_active_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = get_private_value(scope, args.this(), "__moliServiceWorkerRegistrationActive") { rv.set(value); return; }
    rv.set(service_worker_registration_worker_for_phase(
        scope,
        args.this(),
        "active",
    ));
}

fn build_service_worker_registration_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: OwnerDispatchScope,
    scope_url: &str,
    script_url: &str,
    phase: ServiceWorkerRegistrationPhase<'_>,
) -> v8::Local<'s, v8::Object> {
    ensure_service_worker_constructor(scope, "ServiceWorkerRegistration");
    let resolved = resolve_service_worker_registration_phase(scope, None, script_url, phase);
    let sync_manager = build_service_worker_sync_manager(scope, scope_url);
    let periodic_sync_manager = build_service_worker_periodic_sync_manager(scope, scope_url);
    let push_manager = build_service_worker_push_manager(scope, scope_url);
    let navigation_preload = build_service_worker_navigation_preload_manager(scope, scope_url);
    let declaration = ServiceWorkerRegistrationObjectDeclaration::new(
        scope_url.to_owned(),
        resolved.update_via_cache,
        sync_manager,
        periodic_sync_manager,
        push_manager,
        navigation_preload,
    );
    let registration = bind_declared_service_worker_object(scope, &declaration);
    mark_service_worker_registration_event_target(scope, registration);
    if let Some(scope_value) = v8_string(scope, scope_url) {
        define_non_enumerable_value_property(
            scope,
            registration,
            SERVICE_WORKER_REGISTRATION_SCOPE_SLOT,
            scope_value.into(),
        );
    }
    service_worker_worker_set_owner_scope(scope, registration, owner);
    define_non_enumerable_value_property(
        scope,
        registration,
        SERVICE_WORKER_REGISTRATION_WORKER_SLOT,
        resolved.hidden_worker.into(),
    );
    define_non_enumerable_value_property(
        scope,
        registration,
        SERVICE_WORKER_REGISTRATION_WORKERS_SLOT,
        v8::Array::new(scope, 0).into(),
    );
    remember_service_worker_registration_workers(scope, registration, resolved);
    watch_service_worker_registration_object_lifecycle(scope, owner, scope_url, registration);
    registration
}

fn build_service_worker_registration_object_for_container<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
    scope_url: &str,
    script_url: &str,
    phase: ServiceWorkerRegistrationPhase<'_>,
) -> v8::Local<'s, v8::Object> {
    let owner = service_worker_container_owner_scope(scope, container);
    if let Some(registration) =
        service_worker_container_cached_registration_for_scope(scope, container, scope_url)
    {
        service_worker_worker_set_owner_scope(scope, registration, owner);
        update_service_worker_registration_object(scope, registration, script_url, phase);
        watch_service_worker_registration_object_lifecycle(scope, owner, scope_url, registration);
        return registration;
    }
    let registration =
        build_service_worker_registration_object(scope, owner, scope_url, script_url, phase);
    remember_service_worker_container_registration(scope, container, registration);
    registration
}

fn watch_service_worker_registration_object_lifecycle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: OwnerDispatchScope,
    scope_url: &str,
    registration: v8::Local<'s, v8::Object>,
) {
    let Ok(scope_url) = url::Url::parse(scope_url) else {
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    unsafe { &mut *host_ptr }.watch_service_worker_registration_lifecycle(
        scope,
        owner,
        scope_url,
        registration,
    );
}

struct ResolvedServiceWorkerRegistrationPhase<'s> {
    update_via_cache: &'static str,
    hidden_worker: v8::Local<'s, v8::Object>,
    cached_workers: Vec<v8::Local<'s, v8::Object>>,
}

fn resolve_service_worker_registration_phase<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: Option<v8::Local<'s, v8::Object>>,
    script_url: &str,
    phase: ServiceWorkerRegistrationPhase<'_>,
) -> ResolvedServiceWorkerRegistrationPhase<'s> {
    match phase {
        ServiceWorkerRegistrationPhase::Snapshot(snapshot) => {
            let mut cached_workers = Vec::new();
            let installing_worker = snapshot.installing().map(|version| {
                service_worker_registration_worker_for_snapshot_version_with_cache(
                    scope,
                    registration,
                    version,
                )
            });
            let waiting_worker = snapshot.waiting().map(|version| {
                service_worker_registration_worker_for_snapshot_version_with_cache(
                    scope,
                    registration,
                    version,
                )
            });
            let active_worker = snapshot.active().map(|version| {
                service_worker_registration_worker_for_snapshot_version_with_cache(
                    scope,
                    registration,
                    version,
                )
            });
            cached_workers.extend(installing_worker);
            cached_workers.extend(waiting_worker);
            cached_workers.extend(active_worker);
            let hidden_worker = active_worker
                .or(waiting_worker)
                .or(installing_worker)
                .or_else(|| {
                    registration.and_then(|registration| {
                        service_worker_registration_hidden_worker(scope, registration)
                    })
                })
                .unwrap_or_else(|| build_service_worker_object(scope, script_url, "redundant"));
            ResolvedServiceWorkerRegistrationPhase {
                update_via_cache: snapshot.update_via_cache().as_str(),
                hidden_worker,
                cached_workers,
            }
        }
    }
}

fn service_worker_registration_worker_for_snapshot_version_with_cache<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: Option<v8::Local<'s, v8::Object>>,
    version: &crate::service_worker_runtime::ServiceWorkerVersionSnapshot,
) -> v8::Local<'s, v8::Object> {
    if let Some(registration) = registration
        && let Some(worker) = service_worker_registration_cached_worker_for_version(
            scope,
            registration,
            version.version_id(),
        )
    {
        service_worker_worker_set_state(scope, worker, version.state());
        return worker;
    }
    build_service_worker_object_for_version(scope, version)
}

fn update_service_worker_registration_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
    script_url: &str,
    phase: ServiceWorkerRegistrationPhase<'_>,
) {
    let resolved =
        resolve_service_worker_registration_phase(scope, Some(registration), script_url, phase);
    set_service_worker_readonly_value(
        scope,
        registration,
        "updateViaCache",
        v8str(scope, resolved.update_via_cache).into(),
    );
    define_non_enumerable_value_property(
        scope,
        registration,
        SERVICE_WORKER_REGISTRATION_WORKER_SLOT,
        resolved.hidden_worker.into(),
    );
    remember_service_worker_registration_workers(scope, registration, resolved);
}

fn remember_service_worker_registration_workers<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
    resolved: ResolvedServiceWorkerRegistrationPhase<'s>,
) {
    let owner = service_worker_owner_scope_from_object(scope, registration);
    for worker in resolved.cached_workers {
        service_worker_worker_set_owner_scope(scope, worker, owner);
        remember_service_worker_registration_worker(scope, registration, worker);
        define_non_enumerable_value_property(
            scope,
            worker,
            SERVICE_WORKER_WORKER_REGISTRATION_SLOT,
            registration.into(),
        );
    }
    service_worker_worker_set_owner_scope(scope, resolved.hidden_worker, owner);
    define_non_enumerable_value_property(
        scope,
        resolved.hidden_worker,
        SERVICE_WORKER_WORKER_REGISTRATION_SLOT,
        registration.into(),
    );
}

fn build_service_worker_sync_manager<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    scope_url: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let declaration = ServiceWorkerSyncManagerDeclaration::new();
    let sync_manager = bind_declared_service_worker_object(scope, &declaration);
    let scope_value = v8_string(scope, scope_url)?;
    define_non_enumerable_value_property(
        scope,
        sync_manager,
        SERVICE_WORKER_SYNC_MANAGER_SCOPE_SLOT,
        scope_value.into(),
    );
    Some(sync_manager)
}

fn build_service_worker_periodic_sync_manager<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    scope_url: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let declaration = ServiceWorkerPeriodicSyncManagerDeclaration::new();
    let periodic_sync_manager = bind_declared_service_worker_object(scope, &declaration);
    let scope_value = v8_string(scope, scope_url)?;
    define_non_enumerable_value_property(
        scope,
        periodic_sync_manager,
        SERVICE_WORKER_PERIODIC_SYNC_MANAGER_SCOPE_SLOT,
        scope_value.into(),
    );
    Some(periodic_sync_manager)
}

fn build_service_worker_push_manager<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    scope_url: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let declaration = ServiceWorkerPushManagerDeclaration::new();
    let push_manager = bind_declared_service_worker_object(scope, &declaration);
    let scope_value = v8_string(scope, scope_url)?;
    define_non_enumerable_value_property(
        scope,
        push_manager,
        SERVICE_WORKER_PUSH_MANAGER_SCOPE_SLOT,
        scope_value.into(),
    );
    Some(push_manager)
}

fn build_service_worker_navigation_preload_manager<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    scope_url: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    ensure_service_worker_constructor(scope, "NavigationPreloadManager");
    let declaration = ServiceWorkerNavigationPreloadManagerDeclaration::new();
    let navigation_preload = bind_declared_service_worker_object(scope, &declaration);
    let scope_value = v8_string(scope, scope_url)?;
    define_non_enumerable_value_property(
        scope,
        navigation_preload,
        SERVICE_WORKER_NAVIGATION_PRELOAD_MANAGER_SCOPE_SLOT,
        scope_value.into(),
    );
    Some(navigation_preload)
}

fn build_service_worker_navigation_preload_state_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    state: &ServiceWorkerNavigationPreloadState,
) -> v8::Local<'s, v8::Object> {
    let declaration = ServiceWorkerNavigationPreloadStateDeclaration::new(
        state.enabled,
        state.header_value.clone(),
    );
    bind_declared_service_worker_object(scope, &declaration)
}

fn build_service_worker_push_subscription_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    scope_url: &url::Url,
    snapshot: &crate::service_worker_runtime::ServiceWorkerPushSubscriptionSnapshot,
) -> Option<v8::Local<'s, v8::Object>> {
    let options = ServiceWorkerPushSubscriptionOptionsDeclaration::new(
        snapshot.user_visible_only,
        v8::null(scope).into(),
    )
    .bind(scope)
    .ok()?;
    let subscription = ServiceWorkerPushSubscriptionDeclaration {
        endpoint: snapshot.endpoint.clone(),
        expiration_time: v8::null(scope).into(),
        options,
    }
    .bind(scope)
    .ok()?;
    let scope_value = v8_string(scope, scope_url.as_str())?;
    define_non_enumerable_value_property(
        scope,
        subscription,
        SERVICE_WORKER_PUSH_SUBSCRIPTION_SCOPE_SLOT,
        scope_value.into(),
    );
    Some(subscription)
}

fn service_worker_push_subscription_unsubscribe_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());
    let Some(scope_url) = service_worker_push_subscription_scope_from_this(scope, args.this())
    else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'unsubscribe' on 'PushSubscription': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for PushSubscription.unsubscribe",
        );
        return;
    };
    let host = unsafe { &*host_ptr };
    let unsubscribed = host.unsubscribe_service_worker_push(&scope_url);
    let _ = resolver.resolve(scope, v8::Boolean::new(scope, unsubscribed).into());
}

fn service_worker_push_subscription_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let object = ObjectLiteralDeclaration::bind(scope);
    for name in ["endpoint", "expirationTime", "options"] {
        let value = args
            .this()
            .get(scope, v8str(scope, name).into())
            .unwrap_or_else(|| v8::undefined(scope).into());
        object.set_string_property(scope, name, value);
    }
    rv.set(object.into_value());
}

