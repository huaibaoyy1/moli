pub(in crate::context_bootstrap) fn navigator_service_worker_register_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if args.length() == 0 {
        throw_type_error(
            scope,
            "Failed to execute 'register' on 'ServiceWorkerContainer': 1 argument required, but only 0 present.",
        );
        return;
    }
    // Convert the union argument before the options dictionary. The Trusted
    // Types sink algorithm runs only after all WebIDL argument conversion.
    let script_argument = args.get(0);
    let script_argument = match v8::Local::<v8::Object>::try_from(script_argument) {
        Ok(object) if web_api_interfaces::TrustedScriptURL::is_instance(scope, object) => {
            script_argument
        }
        _ => {
            let Some(script) = script_argument.to_string(scope) else {
                return;
            };
            script.into()
        }
    };
    let Some(options) = service_worker_registration_options(scope, &args) else {
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        let Some(resolver) = v8::PromiseResolver::new(scope) else {
            return;
        };
        let promise = resolver.get_promise(scope);
        reject_service_worker_promise(scope, resolver, "failed to get native bridge");
        rv.set(promise.into());
        return;
    };
    let owner = service_worker_container_owner_scope(scope, args.this());
    let Some(request_context) =
        (unsafe { &mut *host_ptr }).service_worker_window_request_context(owner)
    else {
        let Some(resolver) = v8::PromiseResolver::new(scope) else {
            return;
        };
        let promise = resolver.get_promise(scope);
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "service worker document is no longer current",
        );
        rv.set(promise.into());
        return;
    };
    let Some(requirements) =
        (unsafe { &*host_ptr }).trusted_types_for_script_requirements_for_owner(owner)
    else {
        let Some(resolver) = v8::PromiseResolver::new(scope) else {
            return;
        };
        let promise = resolver.get_promise(scope);
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "service worker document is no longer current",
        );
        rv.set(promise.into());
        return;
    };
    let Some(script) = crate::context_bootstrap::trusted_script_url_string_or_throw(
        scope,
        script_argument,
        requirements,
        "ServiceWorkerContainer register",
        "Failed to execute 'register' on 'ServiceWorkerContainer'",
    ) else {
        return;
    };
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    if request_context.is_blank_document() {
        reject_service_worker_promise_with_dom_exception(scope, resolver, "Failed to register a ServiceWorker: The document is in an invalid state.", "InvalidStateError");
        rv.set(promise.into());
        return;
    }
    let (script_url, scope_url) = match resolve_service_worker_registration_urls(request_context.document_url(), &script, options.requested_scope.as_deref()) {
        Ok(urls) => urls,
        Err(ServiceWorkerUrlError::Type(message)) => {
            reject_service_worker_promise_with_type_error(scope, resolver, &message);
            rv.set(promise.into());
            return;
        }
        Err(ServiceWorkerUrlError::Security(message)) => {
            reject_service_worker_promise_with_dom_exception(scope, resolver, &message, "SecurityError");
            rv.set(promise.into());
            return;
        }
    };
    let host = unsafe { &mut *host_ptr };
    let Some(request_client) = host
        .document_resource_loader_for_window_owner(request_context.owner().window_document_owner())
        .map(|loader| loader.request_client().clone())
    else {
        reject_service_worker_promise(
            scope,
            resolver,
            "The ServiceWorker registration Document is no longer active.",
        );
        rv.set(promise.into());
        return;
    };
    let (request_id, document_owner, completion_tx) =
        host.register_pending_service_worker_register(scope, resolver, request_context.owner(), &scope_url, &script_url);
    host.start_service_worker_runtime(
        script_url,
        scope_url,
        options.script_kind,
        options.update_via_cache,
        &request_context,
        request_client,
        request_id,
        document_owner,
        completion_tx,
    );
    rv.set(promise.into());
}

pub(crate) fn settle_service_worker_register_completion<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    owner: OwnerDispatchScope,
    result: std::result::Result<
        crate::service_worker_runtime::ServiceWorkerRegistrationSnapshot,
        ServiceWorkerRegistrationError,
    >,
    error_prefix: &str,
) {
    match result {
        Ok(state) => {
            let script_url = state
                .active()
                .or_else(|| state.waiting())
                .or_else(|| state.installing())
                .map(|version| version.script_url().as_str())
                .unwrap_or_else(|| state.scope_url().as_str());
            let registration =
                if let Some(container) = service_worker_container_for_owner(scope, owner) {
                    build_service_worker_registration_object_for_container(
                        scope,
                        container,
                        state.scope_url().as_str(),
                        script_url,
                        ServiceWorkerRegistrationPhase::Snapshot(&state),
                    )
                } else {
                    build_service_worker_registration_object(
                        scope,
                        owner,
                        state.scope_url().as_str(),
                        script_url,
                        ServiceWorkerRegistrationPhase::Snapshot(&state),
                    )
                };
            let _ = resolver.resolve(scope, registration.into());
        }
        Err(mut error) => {
            if let Some(message) = error.page_message() {
                error.message = format!("{error_prefix}: {message}");
            }
            reject_service_worker_registration_promise(scope, resolver, error);
        }
    }
}

pub(crate) fn settle_service_worker_ready_completion<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    owner: OwnerDispatchScope,
    registration_snapshot: crate::service_worker_runtime::ServiceWorkerRegistrationSnapshot,
) {
    let script_url = service_worker_registration_snapshot_script_url(&registration_snapshot);
    let registration = if let Some(container) = service_worker_container_for_owner(scope, owner) {
        build_service_worker_registration_object_for_container(
            scope,
            container,
            registration_snapshot.scope_url().as_str(),
            script_url,
            ServiceWorkerRegistrationPhase::Snapshot(&registration_snapshot),
        )
    } else {
        build_service_worker_registration_object(
            scope,
            owner,
            registration_snapshot.scope_url().as_str(),
            script_url,
            ServiceWorkerRegistrationPhase::Snapshot(&registration_snapshot),
        )
    };
    let _ = resolver.resolve(scope, registration.into());
}

/// Whether one internal ServiceWorker event-dispatch pass entered callback
/// code.
///
/// The dispatch helper reports only the body fact. It does not decide when
/// the surrounding scheduler task performs its microtask checkpoint or
/// callback follow-up.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ServiceWorkerInternalEventCallbackDispatchEffect {
    CallbackBodyDispatched,
    NoCallbackBodyDispatched,
}

impl ServiceWorkerInternalEventCallbackDispatchEffect {
    fn merge(self, other: Self) -> Self {
        if matches!(self, Self::CallbackBodyDispatched)
            || matches!(other, Self::CallbackBodyDispatched)
        {
            Self::CallbackBodyDispatched
        } else {
            Self::NoCallbackBodyDispatched
        }
    }
}

pub(crate) fn dispatch_service_worker_lifecycle_notification(
    scope: &mut v8::PinScope<'_, '_>,
    host: &mut crate::native_bridge::JsContextHost,
    notification: crate::types::ServiceWorkerLifecycleNotification,
) -> ServiceWorkerInternalEventCallbackDispatchEffect {
    let mut callback_effect =
        ServiceWorkerInternalEventCallbackDispatchEffect::NoCallbackBodyDispatched;
    let registrations = host.service_worker_registration_watchers_for_lifecycle(
        scope,
        notification.registration.scope_url(),
        &notification.storage_key,
        notification.document_owner,
    );
    for (owner, registration) in registrations {
        let previous_owner_context = owner.enter(scope);
        for event in &notification.events {
            match event {
                crate::types::ServiceWorkerLifecycleClientEvent::UpdateFound => {
                    if let Some(installing) = notification.registration.installing() {
                        let _ = service_worker_registration_worker_for_snapshot_version(
                            scope,
                            registration,
                            installing,
                        );
                    }
                    callback_effect = callback_effect.merge(dispatch_service_worker_simple_event(
                        scope,
                        registration,
                        SERVICE_WORKER_REGISTRATION_EVENTS_SLOT,
                        "updatefound",
                    ));
                }
                crate::types::ServiceWorkerLifecycleClientEvent::WorkerStateChanged {
                    version_id,
                    state,
                } => {
                    if let Some(worker) = service_worker_registration_cached_worker_for_version(
                        scope,
                        registration,
                        *version_id,
                    ) {
                        service_worker_worker_set_state(scope, worker, state);
                        callback_effect =
                            callback_effect.merge(dispatch_service_worker_simple_event(
                                scope,
                                worker,
                                SERVICE_WORKER_WORKER_EVENTS_SLOT,
                                "statechange",
                            ));
                    }
                }
            }
        }
        owner.restore(scope, previous_owner_context);
    }
    callback_effect
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ServiceWorkerClientMessageDispatchEffect {
    MessageDispatched {
        callback_effect: ServiceWorkerClientMessageCallbackDispatchEffect,
    },
    MessageErrorDispatched {
        callback_effect: ServiceWorkerClientMessageCallbackDispatchEffect,
    },
    /// The exact Window client remained current, but dispatch could not
    /// produce an event target/event pair. This deliberately does not claim
    /// whether the container was absent or event construction failed.
    CurrentTargetProducedNoDispatchableEvent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ServiceWorkerClientMessageCallbackDispatchEffect {
    /// At least one ordered handler/listener was registered for this event
    /// type when dispatch began.
    CallbackDispatched,
    /// The event target and event were valid, but dispatch began without a
    /// matching ordered handler/listener.
    CurrentTargetHadNoCallback,
}

impl ServiceWorkerClientMessageDispatchEffect {
    const fn dispatched(self) -> bool {
        matches!(
            self,
            Self::MessageDispatched { .. } | Self::MessageErrorDispatched { .. }
        )
    }
}

pub(crate) fn dispatch_service_worker_client_message_body(
    scope: &mut v8::PinScope<'_, '_>,
    owner: crate::native_bridge::OwnerDispatchScope,
    completion: crate::types::ServiceWorkerClientMessageCompletion,
) -> ServiceWorkerClientMessageDispatchEffect {
    let Some(container) = service_worker_container_for_owner(scope, owner) else {
        return ServiceWorkerClientMessageDispatchEffect::CurrentTargetProducedNoDispatchableEvent;
    };
    let Some(context) = container.get_creation_context(scope) else {
        return ServiceWorkerClientMessageDispatchEffect::CurrentTargetProducedNoDispatchableEvent;
    };
    let scope = &mut v8::ContextScope::new(scope, context);
    let previous_owner_context = owner.enter(scope);
    let effect =
        dispatch_service_worker_client_message_in_owner_scope(scope, container, completion);
    if effect.dispatched() {
        owner.defer_restore(scope, previous_owner_context);
    } else {
        owner.restore(scope, previous_owner_context);
    }
    effect
}

fn dispatch_service_worker_client_message_in_owner_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
    completion: crate::types::ServiceWorkerClientMessageCompletion,
) -> ServiceWorkerClientMessageDispatchEffect {
    let source = service_worker_container_cached_worker_for_version(
        scope,
        container,
        completion.source_version_id,
    )
    .unwrap_or_else(|| {
        let source = build_service_worker_object(
            scope,
            completion.source_script_url.as_str(),
            completion.source_state,
        );
        service_worker_worker_set_version_id(scope, source, completion.source_version_id);
        source
    });
    if !crate::context_bootstrap::runtime_message_allowed_for_current_target(
        scope,
        &completion.payload,
    ) {
        return if let Some(callback_effect) =
            dispatch_service_worker_client_messageerror(scope, container, source.into())
        {
            ServiceWorkerClientMessageDispatchEffect::MessageErrorDispatched { callback_effect }
        } else {
            ServiceWorkerClientMessageDispatchEffect::CurrentTargetProducedNoDispatchableEvent
        };
    }
    let Some((data, ports)) =
        crate::context_bootstrap::structured_deserialize_value_for_message_event(
            scope,
            &completion.payload,
        )
    else {
        return if let Some(callback_effect) =
            dispatch_service_worker_client_messageerror(scope, container, source.into())
        {
            ServiceWorkerClientMessageDispatchEffect::MessageErrorDispatched { callback_effect }
        } else {
            ServiceWorkerClientMessageDispatchEffect::CurrentTargetProducedNoDispatchableEvent
        };
    };
    let event = new_service_worker_message_event(
        scope,
        "message",
        data,
        completion
            .source_script_url
            .origin()
            .ascii_serialization()
            .as_str(),
        source.into(),
        ports,
    );
    if let Some(event) = event {
        let callback_effect =
            service_worker_client_message_callback_dispatch_effect(scope, container, "message");
        let _ = dispatch_simple_event_target_event(
            scope,
            container,
            SERVICE_WORKER_CONTAINER_LISTENERS_SLOT,
            "message",
            event,
        );
        return ServiceWorkerClientMessageDispatchEffect::MessageDispatched { callback_effect };
    }
    ServiceWorkerClientMessageDispatchEffect::CurrentTargetProducedNoDispatchableEvent
}

fn dispatch_service_worker_client_messageerror<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
    source: v8::Local<'s, v8::Value>,
) -> Option<ServiceWorkerClientMessageCallbackDispatchEffect> {
    let origin = crate::context_bootstrap::current_runtime_message_origin(scope)
        .unwrap_or_else(|| "null".to_owned());
    let event = new_service_worker_message_event(
        scope,
        "messageerror",
        v8::null(scope).into(),
        &origin,
        source,
        v8::Array::new(scope, 0),
    );
    if let Some(event) = event {
        let callback_effect = service_worker_client_message_callback_dispatch_effect(
            scope,
            container,
            "messageerror",
        );
        let _ = dispatch_simple_event_target_event(
            scope,
            container,
            SERVICE_WORKER_CONTAINER_LISTENERS_SLOT,
            "messageerror",
            event,
        );
        return Some(callback_effect);
    }
    None
}

fn service_worker_client_message_callback_dispatch_effect<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
    event_type: &str,
) -> ServiceWorkerClientMessageCallbackDispatchEffect {
    if crate::context_bootstrap::simple_object_event_listeners_snapshot(
        scope,
        container,
        SERVICE_WORKER_CONTAINER_LISTENERS_SLOT,
        event_type,
    )
    .is_empty()
    {
        ServiceWorkerClientMessageCallbackDispatchEffect::CurrentTargetHadNoCallback
    } else {
        ServiceWorkerClientMessageCallbackDispatchEffect::CallbackDispatched
    }
}

pub(crate) fn dispatch_service_worker_controller_change(
    scope: &mut v8::PinScope<'_, '_>,
    owner: crate::native_bridge::OwnerDispatchScope,
) -> ServiceWorkerInternalEventCallbackDispatchEffect {
    let previous_owner_context = owner.enter(scope);
    let Some(container) = service_worker_container_for_owner(scope, owner) else {
        owner.restore(scope, previous_owner_context);
        return ServiceWorkerInternalEventCallbackDispatchEffect::NoCallbackBodyDispatched;
    };
    let callback_effect = dispatch_service_worker_simple_event(
        scope,
        container,
        SERVICE_WORKER_CONTAINER_LISTENERS_SLOT,
        "controllerchange",
    );
    owner.defer_restore(scope, previous_owner_context);
    callback_effect
}

fn service_worker_container_for_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: crate::native_bridge::OwnerDispatchScope,
) -> Option<v8::Local<'s, v8::Object>> {
    let window = match owner {
        crate::native_bridge::OwnerDispatchScope::Top => scope.get_current_context().global(scope),
        crate::native_bridge::OwnerDispatchScope::Child(handle) => {
            let host_ptr = context_host_ptr_from_global_bridge(scope)?;
            unsafe { &mut *host_ptr }.child_browsing_context_window_wrapper(scope, handle)?
        }
        crate::native_bridge::OwnerDispatchScope::LightweightPopup(popup_id) => {
            let host_ptr = context_host_ptr_from_global_bridge(scope)?;
            unsafe { &*host_ptr }.lightweight_popup_window(scope, popup_id)?
        }
    };
    service_worker_container_from_window(scope, window)
}

fn service_worker_container_from_window<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let navigator = window
        .get(scope, v8str(scope, "navigator").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    navigator
        .get(scope, v8str(scope, "serviceWorker").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn service_worker_container_registration_cache<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Array> {
    if let Some(cache) = get_private_value(
        scope,
        container,
        SERVICE_WORKER_CONTAINER_REGISTRATIONS_SLOT,
    )
    .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
    {
        return cache;
    }
    let cache = v8::Array::new(scope, 0);
    set_private_value(
        scope,
        container,
        SERVICE_WORKER_CONTAINER_REGISTRATIONS_SLOT,
        cache.into(),
    );
    cache
}

fn service_worker_container_cached_registration_for_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
    scope_url: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let cache = service_worker_container_registration_cache(scope, container);
    for index in 0..cache.length() {
        let Some(registration) = cache
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        else {
            continue;
        };
        let Some(value) =
            object_own_hidden_value(scope, registration, SERVICE_WORKER_REGISTRATION_SCOPE_SLOT)
        else {
            continue;
        };
        if value
            .to_string(scope)
            .is_some_and(|value| value.to_rust_string_lossy(scope) == scope_url)
        {
            return Some(registration);
        }
    }
    None
}

fn remember_service_worker_container_registration<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
    registration: v8::Local<'s, v8::Object>,
) {
    let Some(scope_value) =
        object_own_hidden_value(scope, registration, SERVICE_WORKER_REGISTRATION_SCOPE_SLOT)
    else {
        return;
    };
    let Some(scope_url) = scope_value.to_string(scope) else {
        return;
    };
    let scope_url = scope_url.to_rust_string_lossy(scope);
    if service_worker_container_cached_registration_for_scope(scope, container, &scope_url)
        .is_some()
    {
        return;
    }
    let cache = service_worker_container_registration_cache(scope, container);
    array_push_value(scope, cache, registration.into());
}

fn service_worker_container_cached_worker_for_version<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
    version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
) -> Option<v8::Local<'s, v8::Object>> {
    let cache = service_worker_container_registration_cache(scope, container);
    for index in 0..cache.length() {
        let Some(registration) = cache
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        else {
            continue;
        };
        if let Some(worker) =
            service_worker_registration_cached_worker_for_version(scope, registration, version_id)
        {
            return Some(worker);
        }
    }
    None
}

/// 返回 ServiceWorkerContainer.ready 私有槽中的 Promise。
///
/// 参数为 V8 作用域、WebIDL 回调参数和返回值；返回值通过 `rv` 写入，缺少初始化槽时返回
/// `undefined`。调用方必须通过模板 receiver 校验进入，非法 receiver 由生成绑定抛出 TypeError。
pub(in crate::context_bootstrap) fn service_worker_container_ready_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set(
        get_private_value(scope, args.this(), SERVICE_WORKER_CONTAINER_READY_SLOT)
            .unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

/// 实现 ServiceWorkerContainer.startMessages 的空调用。
///
/// 参数为 V8 作用域、WebIDL 回调参数和返回值；当前只完成浏览器表面 API，不启动额外消息
/// 通道，因此保持 `undefined` 返回。非法 receiver 由生成绑定在回调前抛出 TypeError。
pub(in crate::context_bootstrap) fn service_worker_container_start_messages_callback<'s>(
    _scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
}

pub(in crate::context_bootstrap) fn navigator_service_worker_message_handler_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let value = get_private_value(scope, args.this(), SERVICE_WORKER_CONTAINER_ONMESSAGE_SLOT)
        .unwrap_or_else(|| v8::null(scope).into());
    rv.set(value);
}

pub(in crate::context_bootstrap) fn navigator_service_worker_message_handler_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = args.get(0);
    let stored = if value.is_object() {
        value
    } else {
        v8::null(scope).into()
    };
    set_private_value(
        scope,
        args.this(),
        SERVICE_WORKER_CONTAINER_ONMESSAGE_SLOT,
        stored,
    );
    simple_object_event_set_ordered_handler(
        scope,
        args.this(),
        SERVICE_WORKER_CONTAINER_LISTENERS_SLOT,
        "message",
        SERVICE_WORKER_CONTAINER_ONMESSAGE_SLOT,
        stored.is_object(),
    );
}

pub(in crate::context_bootstrap) fn navigator_service_worker_messageerror_handler_getter_callback<
    's,
>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let value = get_private_value(
        scope,
        args.this(),
        SERVICE_WORKER_CONTAINER_ONMESSAGEERROR_SLOT,
    )
    .unwrap_or_else(|| v8::null(scope).into());
    rv.set(value);
}

pub(in crate::context_bootstrap) fn navigator_service_worker_messageerror_handler_setter_callback<
    's,
>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = args.get(0);
    let stored = if value.is_object() {
        value
    } else {
        v8::null(scope).into()
    };
    set_private_value(
        scope,
        args.this(),
        SERVICE_WORKER_CONTAINER_ONMESSAGEERROR_SLOT,
        stored,
    );
    simple_object_event_set_ordered_handler(
        scope,
        args.this(),
        SERVICE_WORKER_CONTAINER_LISTENERS_SLOT,
        "messageerror",
        SERVICE_WORKER_CONTAINER_ONMESSAGEERROR_SLOT,
        stored.is_object(),
    );
}

pub(in crate::context_bootstrap) fn navigator_service_worker_controllerchange_handler_getter_callback<
    's,
>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let value = get_private_value(
        scope,
        args.this(),
        SERVICE_WORKER_CONTAINER_ONCONTROLLERCHANGE_SLOT,
    )
    .unwrap_or_else(|| v8::null(scope).into());
    rv.set(value);
}

pub(in crate::context_bootstrap) fn navigator_service_worker_controllerchange_handler_setter_callback<
    's,
>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = args.get(0);
    let stored = if value.is_object() {
        value
    } else {
        v8::null(scope).into()
    };
    set_private_value(
        scope,
        args.this(),
        SERVICE_WORKER_CONTAINER_ONCONTROLLERCHANGE_SLOT,
        stored,
    );
    simple_object_event_set_ordered_handler(
        scope,
        args.this(),
        SERVICE_WORKER_CONTAINER_LISTENERS_SLOT,
        "controllerchange",
        SERVICE_WORKER_CONTAINER_ONCONTROLLERCHANGE_SLOT,
        stored.is_object(),
    );
}

pub(in crate::context_bootstrap) fn navigator_service_worker_get_registration_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<ServiceWorkerGetRegistrationArgs>(scope, &args) else {
        return;
    };
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        let _ = resolver.resolve(scope, v8::undefined(scope).into());
        rv.set(promise.into());
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let owner = service_worker_container_owner_scope(scope, args.this());
    let Some(request_context) = host.service_worker_window_request_context(owner) else {
        let _ = resolver.resolve(scope, v8::undefined(scope).into());
        rv.set(promise.into());
        return;
    };
    if request_context.is_blank_document() {
        reject_service_worker_promise_with_dom_exception(scope, resolver, "Failed to get a ServiceWorkerRegistration: The document is in an invalid state.", "InvalidStateError");
        rv.set(promise.into());
        return;
    }
    let client_url = match service_worker_client_url(request_context.document_url(), &parsed.client_url) {
        Ok(client_url) => client_url,
        Err(message) => {
            reject_service_worker_promise_with_dom_exception(scope, resolver, &message, "SecurityError");
            rv.set(promise.into());
            return;
        }
    };
    let value: v8::Local<'_, v8::Value> = host
        .service_worker_registration_for_client(&request_context, &client_url)
        .map(|state| {
            build_service_worker_registration_object_for_container(
                scope,
                args.this(),
                state.scope_url().as_str(),
                service_worker_registration_snapshot_script_url(&state),
                ServiceWorkerRegistrationPhase::Snapshot(&state),
            )
            .into()
        })
        .unwrap_or_else(|| v8::undefined(scope).into());
    let _ = resolver.resolve(scope, value);
    rv.set(promise.into());
}

pub(in crate::context_bootstrap) fn navigator_service_worker_get_registrations_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let owner = service_worker_container_owner_scope(scope, args.this());
    let states = match context_host_ptr_from_global_bridge(scope).and_then(|host_ptr| {
        let host = unsafe { &mut *host_ptr };
        let request_context = host.service_worker_window_request_context(owner)?;
        Some((!request_context.is_blank_document()).then(|| host.service_worker_registrations(&request_context)))
    }) {
        Some(None) => {
            reject_service_worker_promise_with_dom_exception(scope, resolver, "Failed to get ServiceWorkerRegistration objects: The document is in an invalid state.", "InvalidStateError");
            rv.set(resolver.get_promise(scope).into());
            return;
        }
        states => states.flatten().unwrap_or_default(),
    };
    let registrations = v8::Array::new(scope, states.len() as i32);
    for (index, state) in states.into_iter().enumerate() {
        let registration = build_service_worker_registration_object_for_container(
            scope,
            args.this(),
            state.scope_url().as_str(),
            service_worker_registration_snapshot_script_url(&state),
            ServiceWorkerRegistrationPhase::Snapshot(&state),
        );
        let value: v8::Local<'_, v8::Value> = registration.into();
        let _ = registrations.set_index(scope, index as u32, value);
    }
    let _ = resolver.resolve(scope, registrations.into());
    rv.set(resolver.get_promise(scope).into());
}

pub(in crate::context_bootstrap) fn navigator_service_worker_controller_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let owner = service_worker_container_owner_scope(scope, args.this());
    let state = context_host_ptr_from_global_bridge(scope)
        .and_then(|host_ptr| {
            unsafe { &*host_ptr }.service_worker_control_state_for_window_owner(owner)
        })
        .or_else(|| crate::worker::worker_service_worker_control_state(scope));
    let Some(state) = state else {
        rv.set(v8::null(scope).into());
        return;
    };
    let cached_for_version = state.active_version_id().and_then(|version_id| {
        service_worker_container_cached_worker_for_version(scope, args.this(), version_id).or_else(
            || {
                get_private_value(scope, args.this(), SERVICE_WORKER_CONTAINER_CONTROLLER_SLOT)
                    .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
                    .filter(|worker| {
                        service_worker_worker_matches_version(scope, *worker, version_id)
                    })
            },
        )
    });
    let controller = cached_for_version
        .unwrap_or_else(|| build_service_worker_controller_object(scope, &state, owner));
    service_worker_worker_set_state(scope, controller, "activated");
    service_worker_worker_set_owner_scope(scope, controller, owner);
    set_private_value(
        scope,
        args.this(),
        SERVICE_WORKER_CONTAINER_CONTROLLER_SLOT,
        controller.into(),
    );
    rv.set(controller.into());
}

fn service_worker_container_owner_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    container: v8::Local<'s, v8::Object>,
) -> OwnerDispatchScope {
    service_worker_owner_scope_from_object(scope, container)
}

fn navigator_service_worker_unregister_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    let scope_url = service_worker_registration_scope_from_this(scope, args.this());
    let active_worker = service_worker_registration_active_worker(scope, args.this());
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        settle_service_worker_unregister_completion(
            scope,
            resolver,
            Some(args.this()),
            active_worker,
            false,
        );
        rv.set(promise.into());
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let owner = service_worker_owner_scope_from_object(scope, args.this());
    let Some(request_context) = host.service_worker_window_request_context(owner) else {
        settle_service_worker_unregister_completion(
            scope,
            resolver,
            Some(args.this()),
            active_worker,
            false,
        );
        rv.set(promise.into());
        return;
    };
    let (request_id, document_owner, completion_tx) = host
        .register_pending_service_worker_unregister(
            scope,
            resolver,
            args.this(),
            active_worker,
            request_context.owner(),
        );
    let start = match scope_url.as_ref() {
        Some(scope_url) => host.unregister_service_worker_scope(
            &request_context,
            scope_url,
            request_id,
            document_owner,
            completion_tx,
        ),
        None => host.unregister_service_worker_control(
            &request_context,
            request_id,
            document_owner,
            completion_tx,
        ),
    };
    if let crate::service_worker_runtime::ServiceWorkerUnregisterStart::Completed(removed) = start {
        let _ = host.take_pending_service_worker_unregister(request_id);
        settle_service_worker_unregister_completion(
            scope,
            resolver,
            Some(args.this()),
            active_worker,
            removed,
        );
    }
    rv.set(promise.into());
}

fn service_worker_registration_show_notification_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(title) = webidl::required_argument::<webidl::DomString>(
        scope,
        &args,
        0,
        webidl::Context::argument("ServiceWorkerRegistration.showNotification", 1),
        "Failed to execute 'showNotification' on 'ServiceWorkerRegistration': 1 argument required, but only 0 present.",
    ) else {
        return;
    };
    let Some(options) = crate::context_bootstrap::notification_options_payload(scope, args.get(1))
    else {
        return;
    };
    let Some(scope_url) = service_worker_registration_scope_from_this(scope, args.this()) else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'showNotification' on 'ServiceWorkerRegistration': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for showNotification",
        );
        return;
    };
    let host = unsafe { &*host_ptr };
    if host.permission_state("notifications") != "granted" {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'showNotification' on 'ServiceWorkerRegistration': No notification permission has been granted for this origin.",
        );
        return;
    }
    if !host.show_service_worker_notification(
        &scope_url,
        title.0,
        options.tag,
        options.metadata,
        options.actions,
        options.data,
    ) {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'showNotification' on 'ServiceWorkerRegistration': no active Service Worker registration is available.",
        );
        return;
    }
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

fn service_worker_registration_get_notifications_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(tag) = crate::context_bootstrap::notification_get_options_tag(scope, args.get(0))
    else {
        return;
    };
    let Some(scope_url) = service_worker_registration_scope_from_this(scope, args.this()) else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'getNotifications' on 'ServiceWorkerRegistration': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for getNotifications",
        );
        return;
    };
    let host = unsafe { &*host_ptr };
    let notifications = host.service_worker_notifications(&scope_url, tag.as_deref());
    let array = v8::Array::new(scope, notifications.len() as i32);
    for (index, notification) in notifications.iter().enumerate() {
        if let Some(object) =
            crate::context_bootstrap::build_notification_object_from_snapshot(scope, notification)
        {
            let _ = array.set_index(scope, index as u32, object.into());
        }
    }
    let _ = resolver.resolve(scope, array.into());
}

fn service_worker_navigation_preload_manager_enable_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    service_worker_navigation_preload_manager_set_enabled(scope, args, rv, true);
}

fn service_worker_navigation_preload_manager_disable_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    service_worker_navigation_preload_manager_set_enabled(scope, args, rv, false);
}

fn service_worker_navigation_preload_manager_set_enabled<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    enabled: bool,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(scope_url) =
        service_worker_navigation_preload_manager_scope_from_this(scope, args.this())
    else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute navigation preload operation: registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for navigation preload",
        );
        return;
    };
    let host = unsafe { &*host_ptr };
    match host.set_service_worker_navigation_preload_enabled(&scope_url, enabled) {
        Ok(()) => {
            let _ = resolver.resolve(scope, v8::undefined(scope).into());
        }
        Err(error) => reject_service_worker_navigation_preload_state_error(scope, resolver, error),
    }
}

fn service_worker_navigation_preload_manager_set_header_value_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let header_value = match service_worker_navigation_preload_header_value(scope, &args) {
        Ok(header_value) => header_value,
        Err(error) => {
            reject_service_worker_promise_with_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    if !service_worker_navigation_preload_valid_header_value(&header_value) {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "The string provided to setHeaderValue is not a valid HTTP header field value.",
        );
        return;
    }
    let Some(scope_url) =
        service_worker_navigation_preload_manager_scope_from_this(scope, args.this())
    else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'setHeaderValue' on 'NavigationPreloadManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for NavigationPreloadManager.setHeaderValue",
        );
        return;
    };
    let host = unsafe { &*host_ptr };
    match host.set_service_worker_navigation_preload_header_value(&scope_url, header_value) {
        Ok(()) => {
            let _ = resolver.resolve(scope, v8::undefined(scope).into());
        }
        Err(error) => reject_service_worker_navigation_preload_state_error(scope, resolver, error),
    }
}

fn service_worker_navigation_preload_manager_get_state_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(scope_url) =
        service_worker_navigation_preload_manager_scope_from_this(scope, args.this())
    else {
        reject_service_worker_promise_with_type_error(
            scope,
            resolver,
            "Failed to execute 'getState' on 'NavigationPreloadManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        reject_service_worker_promise(
            scope,
            resolver,
            "failed to get native bridge for NavigationPreloadManager.getState",
        );
        return;
    };
    let host = unsafe { &*host_ptr };
    let Some(state) = host.service_worker_navigation_preload_state(&scope_url) else {
        reject_service_worker_navigation_preload_state_error(
            scope,
            resolver,
            ServiceWorkerNavigationPreloadStateError::InvalidState,
        );
        return;
    };
    let state_object = build_service_worker_navigation_preload_state_object(scope, &state);
    let _ = resolver.resolve(scope, state_object.into());
}

