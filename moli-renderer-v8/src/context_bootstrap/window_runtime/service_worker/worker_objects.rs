fn service_worker_registration_scope_from_this<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
) -> Option<url::Url> {
    let value =
        get_private_value(scope, registration, SERVICE_WORKER_REGISTRATION_SCOPE_SLOT)?;
    let scope_string = value.to_string(scope)?.to_rust_string_lossy(scope);
    url::Url::parse(&scope_string).ok()
}

fn service_worker_sync_manager_scope_from_this<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    sync_manager: v8::Local<'s, v8::Object>,
) -> Option<url::Url> {
    let value =
        get_private_value(scope, sync_manager, SERVICE_WORKER_SYNC_MANAGER_SCOPE_SLOT)?;
    let scope_string = value.to_string(scope)?.to_rust_string_lossy(scope);
    url::Url::parse(&scope_string).ok()
}

fn service_worker_push_manager_scope_from_this<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    push_manager: v8::Local<'s, v8::Object>,
) -> Option<url::Url> {
    let value =
        get_private_value(scope, push_manager, SERVICE_WORKER_PUSH_MANAGER_SCOPE_SLOT)?;
    let scope_string = value.to_string(scope)?.to_rust_string_lossy(scope);
    url::Url::parse(&scope_string).ok()
}

fn service_worker_push_subscription_scope_from_this<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    subscription: v8::Local<'s, v8::Object>,
) -> Option<url::Url> {
    let value = get_private_value(
        scope,
        subscription,
        SERVICE_WORKER_PUSH_SUBSCRIPTION_SCOPE_SLOT,
    )?;
    let scope_string = value.to_string(scope)?.to_rust_string_lossy(scope);
    url::Url::parse(&scope_string).ok()
}

fn build_service_worker_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    script_url: &str,
    state: &'static str,
) -> v8::Local<'s, v8::Object> {
    ensure_service_worker_constructor(scope, "ServiceWorker");
    let declaration = ServiceWorkerObjectDeclaration::new(script_url.to_owned(), state);
    let worker = bind_declared_service_worker_object(scope, &declaration);
    mark_service_worker_worker_event_target(scope, worker);
    worker
}

fn build_service_worker_object_for_version<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    version: &crate::service_worker_runtime::ServiceWorkerVersionSnapshot,
) -> v8::Local<'s, v8::Object> {
    let worker = build_service_worker_object(scope, version.script_url().as_str(), version.state());
    service_worker_worker_set_version_id(scope, worker, version.version_id());
    worker
}

/// 参数为作用域与接口名；缺失时按本域声明创建构造器，无返回值，V8 分配失败直接返回，已有 Realm 构造器保持身份。
fn ensure_service_worker_constructor(scope: &mut v8::PinScope<'_, '_>, name: &'static str) {
    let global = scope.get_current_context().global(scope);
    if global
        .get(scope, v8str(scope, name).into())
        .is_some_and(|value| !value.is_undefined())
    {
        return;
    }
    let template = v8::FunctionTemplate::builder(illegal_constructor_callback)
        .length(0)
        .build(scope);
    template.set_class_name(v8str(scope, name));
    template.set_interface_context(v8str(scope, name), 1);
    install_service_worker_template_bindings(scope, template, name);
    let Some(constructor) = template.get_function(scope) else {
        return;
    };
    let _ = define_global_value(scope, global, name, constructor.into());
    if let Some(prototype) = constructor
        .get(scope, v8str(scope, "prototype").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        let _ = prototype.define_own_property(
            scope,
            v8::Symbol::get_to_string_tag(scope).into(),
            v8str(scope, name).into(),
            v8::PropertyAttribute::DONT_ENUM,
        );
    }
}

fn build_service_worker_controller_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    state: &crate::runtime::ServiceWorkerControlState,
    owner: OwnerDispatchScope,
) -> v8::Local<'s, v8::Object> {
    let controller = build_service_worker_object(scope, state.script_url().as_str(), "activated");
    if let Some(version_id) = state.active_version_id() {
        service_worker_worker_set_version_id(scope, controller, version_id);
    }
    service_worker_worker_set_owner_scope(scope, controller, owner);
    set_private_value(scope, controller, "__moliServiceWorkerState", v8str(scope, "activated").into());
    controller
}

pub(in crate::context_bootstrap) fn install_initial_service_worker_ready_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    service_worker: v8::Local<'s, v8::Object>,
) {
    ensure_service_worker_constructor(scope, "ServiceWorker");
    ensure_service_worker_constructor(scope, "ServiceWorkerRegistration");
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    let owner = service_worker_container_owner_scope(scope, service_worker);
    let state = context_host_ptr_from_global_bridge(scope).and_then(|host_ptr| {
        unsafe { &*host_ptr }.service_worker_control_state_for_window_owner(owner)
    });
    if let Some(state) = state.as_ref() {
        let snapshot =
            crate::service_worker_runtime::ServiceWorkerRegistrationSnapshot::from_active_control_for_binding(
                state.clone(),
            );
        let registration = build_service_worker_registration_object_for_container(
            scope,
            service_worker,
            state.scope_url().as_str(),
            state.script_url().as_str(),
            ServiceWorkerRegistrationPhase::Snapshot(&snapshot),
        );
        let _ = resolver.resolve(scope, registration.into());
    } else if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let host = unsafe { &mut *host_ptr };
        if let Some(request_context) = host.service_worker_window_request_context(owner) {
            host.install_pending_service_worker_ready(scope, resolver, request_context);
            host.watch_pending_service_worker_ready();
        }
    }
    set_private_value(
        scope,
        service_worker,
        SERVICE_WORKER_CONTAINER_READY_SLOT,
        promise.into(),
    );
}

fn set_service_worker_container_value(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    name: &str,
    value: v8::Local<'_, v8::Value>,
) {
    let Some(name) = v8_string(scope, name) else {
        return;
    };
    let _ = object.set(scope, name.into(), value);
}

/// 参数为作用域、原实例、生命周期属性名和值；更新实例私有状态，无返回值或 Rust 错误，避免重新创建自有属性。
fn set_service_worker_readonly_value(scope: &mut v8::PinScope<'_, '_>, object: v8::Local<'_, v8::Object>, name: &'static str, value: v8::Local<'_, v8::Value>) {
    let key = match name { "state" => "__moliServiceWorkerState", "updateViaCache" => "__moliServiceWorkerRegistrationUpdateViaCache", "installing" => "__moliServiceWorkerRegistrationInstalling", "waiting" => "__moliServiceWorkerRegistrationWaiting", "active" => "__moliServiceWorkerRegistrationActive", _ => return };
    set_private_value(scope, object, key, value);
}

fn mark_service_worker_registration_event_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
) {
    mark_simple_event_target_slot(scope, registration, SERVICE_WORKER_REGISTRATION_EVENTS_SLOT);
}

fn mark_service_worker_worker_event_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
) {
    mark_simple_event_target_slot(scope, worker, SERVICE_WORKER_WORKER_EVENTS_SLOT);
}

fn service_worker_registration_add_event_listener_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    simple_event_target_add_event_listener_callback(scope, args, rv);
}

fn service_worker_worker_add_event_listener_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    simple_event_target_add_event_listener_callback(scope, args, rv);
}

fn service_worker_post_message_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.length() == 0 {
        throw_type_error(
            scope,
            "Failed to execute 'postMessage' on 'ServiceWorker': 1 argument required, but only 0 present.",
        );
        return;
    }
    let Some(version_id) = service_worker_worker_version_id_value(scope, args.this()) else {
        return;
    };
    let transfer_arg = (args.length() > 1).then(|| args.get(1));
    let Some(payload) = crate::context_bootstrap::structured_serialize_value_for_post_message(
        scope,
        args.get(0),
        transfer_arg,
        "ServiceWorker",
    ) else {
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let owner = service_worker_worker_owner_scope(scope, args.this());
    let _ = unsafe { &*host_ptr }.dispatch_service_worker_message(version_id, owner, payload);
}

fn service_worker_worker_set_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
    state: &'static str,
) {
    set_service_worker_readonly_value(scope, worker, "state", v8str(scope, state).into());
}

fn service_worker_worker_set_version_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
    version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
) {
    if let Some(value) = v8_string(scope, &version_id.as_u64().to_string()) {
        set_private_value(
            scope,
            worker,
            SERVICE_WORKER_WORKER_VERSION_ID_SLOT,
            value.into(),
        );
    }
}

pub(in crate::context_bootstrap) fn service_worker_object_set_owner_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    owner: OwnerDispatchScope,
) {
    let owner_token = service_worker_owner_token_value(scope, owner);
    set_private_value(scope, object, SERVICE_WORKER_OWNER_TOKEN_SLOT, owner_token);
}

fn service_worker_worker_set_owner_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
    owner: OwnerDispatchScope,
) {
    service_worker_object_set_owner_scope(scope, worker, owner);
}

fn service_worker_worker_owner_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
) -> OwnerDispatchScope {
    service_worker_owner_scope_from_object(scope, worker)
}

fn service_worker_owner_scope_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> OwnerDispatchScope {
    let Some(token) = get_private_value(scope, object, SERVICE_WORKER_OWNER_TOKEN_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
    else {
        return OwnerDispatchScope::Top;
    };
    if let Some(raw) = token.strip_prefix("child:")
        && let Ok(index) = raw.parse::<usize>()
    {
        return OwnerDispatchScope::Child(DomHandle::new(index));
    }
    if let Some(raw) = token.strip_prefix("popup:")
        && let Ok(popup_id) = raw.parse::<u64>()
        && popup_id != 0
    {
        return OwnerDispatchScope::LightweightPopup(popup_id);
    }
    OwnerDispatchScope::Top
}

fn service_worker_worker_version_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
) -> Option<String> {
    get_private_value(scope, worker, SERVICE_WORKER_WORKER_VERSION_ID_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

fn service_worker_worker_version_id_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
) -> Option<crate::service_worker_runtime::ServiceWorkerVersionId> {
    let raw = service_worker_worker_version_id(scope, worker)?
        .parse::<u64>()
        .ok()?;
    Some(crate::service_worker_runtime::ServiceWorkerVersionId::from_u64_for_binding(raw))
}

fn service_worker_worker_matches_version<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
    version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
) -> bool {
    service_worker_worker_version_id(scope, worker)
        .is_some_and(|worker_version_id| worker_version_id == version_id.as_u64().to_string())
}

fn service_worker_registration_worker_cache<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Array> {
    if let Some(cache) = get_private_value(
        scope,
        registration,
        SERVICE_WORKER_REGISTRATION_WORKERS_SLOT,
    )
    .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
    {
        return cache;
    }
    let cache = v8::Array::new(scope, 0);
    set_private_value(
        scope,
        registration,
        SERVICE_WORKER_REGISTRATION_WORKERS_SLOT,
        cache.into(),
    );
    cache
}

fn service_worker_registration_cached_worker_for_version<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
    version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
) -> Option<v8::Local<'s, v8::Object>> {
    let cache = service_worker_registration_worker_cache(scope, registration);
    for index in 0..cache.length() {
        let Some(worker) = cache
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        else {
            continue;
        };
        if service_worker_worker_matches_version(scope, worker, version_id) {
            return Some(worker);
        }
    }
    service_worker_registration_hidden_worker(scope, registration)
        .filter(|worker| service_worker_worker_matches_version(scope, *worker, version_id))
}

fn remember_service_worker_registration_worker<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
    worker: v8::Local<'s, v8::Object>,
) {
    let owner = service_worker_owner_scope_from_object(scope, registration);
    service_worker_worker_set_owner_scope(scope, worker, owner);
    let Some(version_id) = service_worker_worker_version_id(scope, worker) else {
        return;
    };
    let cache = service_worker_registration_worker_cache(scope, registration);
    for index in 0..cache.length() {
        let Some(existing) = cache
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        else {
            continue;
        };
        if service_worker_worker_version_id(scope, existing).as_deref() == Some(version_id.as_str())
        {
            return;
        }
    }
    array_push_value(scope, cache, worker.into());
}

fn service_worker_registration_active_worker<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    // 与 `active` 属性相同：没有通知过实例时查注册状态，但不经过页面可改写的访问器。
    get_private_value(scope, registration, "__moliServiceWorkerRegistrationActive")
        .or_else(|| Some(service_worker_registration_worker_for_phase(scope, registration, "active")))
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn service_worker_registration_hidden_worker<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    get_private_value(scope, registration, SERVICE_WORKER_REGISTRATION_WORKER_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn service_worker_registration_clear_workers<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
) {
    let null_value: v8::Local<'_, v8::Value> = v8::null(scope).into();
    set_service_worker_registration_worker_values(
        scope,
        registration,
        null_value,
        null_value,
        null_value,
    );
}

fn set_service_worker_registration_worker_values<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration: v8::Local<'s, v8::Object>,
    installing: v8::Local<'s, v8::Value>,
    waiting: v8::Local<'s, v8::Value>,
    active: v8::Local<'s, v8::Value>,
) {
    set_service_worker_readonly_value(scope, registration, "installing", installing);
    set_service_worker_readonly_value(scope, registration, "waiting", waiting);
    set_service_worker_readonly_value(scope, registration, "active", active);
}

fn dispatch_service_worker_simple_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    slot_name: &str,
    event_type: &'static str,
) -> ServiceWorkerInternalEventCallbackDispatchEffect {
    let callback_effect = if crate::context_bootstrap::simple_object_event_listeners_snapshot(
        scope, target, slot_name, event_type,
    )
    .is_empty()
    {
        ServiceWorkerInternalEventCallbackDispatchEffect::NoCallbackBodyDispatched
    } else {
        ServiceWorkerInternalEventCallbackDispatchEffect::CallbackBodyDispatched
    };
    let Some(event) = crate::context_bootstrap::construct_original_event(scope, event_type) else {
        return callback_effect;
    };
    dispatch_simple_event_target_event(scope, target, slot_name, event_type, event);
    callback_effect
}

fn new_service_worker_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    data: v8::Local<'s, v8::Value>,
    origin: &str,
    source: v8::Local<'s, v8::Value>,
    ports: v8::Local<'s, v8::Array>,
) -> Option<v8::Local<'s, v8::Object>> {
    crate::context_bootstrap::construct_original_message_event(
        scope,
        event_type,
        data,
        origin,
        &[],
        source,
        ports,
    )
}

