fn worker_service_worker_runtime(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<crate::service_worker_runtime::ServiceWorkerRuntimeService> {
    let state = get_worker_state(scope)?;
    state.borrow().service_worker_runtime.clone()
}

fn service_worker_navigation_preload_manager_scope_from_this<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    this: v8::Local<'s, v8::Object>,
) -> Option<Url> {
    let value = get_private_value(
        scope,
        this,
        SERVICE_WORKER_NAVIGATION_PRELOAD_MANAGER_SCOPE_SLOT,
    )?;
    let scope_string = value.to_string(scope)?.to_rust_string_lossy(scope);
    Url::parse(&scope_string).ok()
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

fn build_worker_navigation_preload_state_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    state: &ServiceWorkerNavigationPreloadState,
) -> v8::Local<'s, v8::Object> {
    let object = v8::Object::new(scope);
    let _ = WorkerNavigationPreloadStateDeclaration::new(state.enabled, state.header_value.clone())
        .initialize(scope, object);
    object
}

fn reject_worker_navigation_preload_state_error(
    scope: &mut v8::PinScope<'_, '_>,
    resolver: v8::Local<'_, v8::PromiseResolver>,
    error: ServiceWorkerNavigationPreloadStateError,
) {
    match error {
        ServiceWorkerNavigationPreloadStateError::InvalidState => {
            let reason = worker_dom_exception_value(
                scope,
                "Registration failed - no active Service Worker",
                "InvalidStateError",
            );
            let _ = resolver.reject(scope, reason);
        }
        ServiceWorkerNavigationPreloadStateError::StorageFailure => {
            reject_worker_type_error(
                scope,
                resolver,
                "Failed to persist navigation preload state.",
            );
        }
    }
}

fn reject_worker_type_error(
    scope: &mut v8::PinScope<'_, '_>,
    resolver: v8::Local<'_, v8::PromiseResolver>,
    message: &str,
) {
    let Some(message) = v8_string(scope, message) else {
        let _ = resolver.reject(scope, v8::undefined(scope).into());
        return;
    };
    let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
}

pub(super) fn service_worker_push_manager_subscribe_callback<'s>(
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
        let reason = worker_dom_exception_value(
            scope,
            "Push permission has not been granted.",
            "NotAllowedError",
        );
        let _ = resolver.reject(scope, reason);
        return;
    }
    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let Some(message) = v8_string(
            scope,
            "Failed to execute 'subscribe' on 'PushManager': registration is unavailable.",
        ) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let Some(message) = v8_string(
            scope,
            "Failed to execute 'subscribe' on 'PushManager': Service Worker runtime is unavailable.",
        ) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let user_visible_only = service_worker_push_subscribe_user_visible_only(scope, args.get(0));
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_push_subscribe(v8::Global::new(scope, resolver))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerPushSubscribe(
        crate::runtime::ServiceWorkerPushSubscribe {
            request_id,
            registration_id,
            version_id,
            user_visible_only,
        },
    ));
}

pub(super) fn service_worker_push_manager_get_subscription_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let Some(message) = v8_string(
            scope,
            "Failed to execute 'getSubscription' on 'PushManager': registration is unavailable.",
        ) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let Some(message) = v8_string(
            scope,
            "Failed to execute 'getSubscription' on 'PushManager': Service Worker runtime is unavailable.",
        ) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let request_id = {
        let mut state = state.borrow_mut();
        state
            .register_pending_service_worker_push_get_subscription(v8::Global::new(scope, resolver))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerPushGetSubscription(
        crate::runtime::ServiceWorkerPushGetSubscription {
            request_id,
            registration_id,
            version_id,
        },
    ));
}

pub(super) fn service_worker_push_manager_permission_state_callback<'s>(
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

fn service_worker_push_permission_state(scope: &mut v8::PinScope<'_, '_>) -> String {
    let Some(state) = get_worker_state(scope) else {
        return "prompt".to_owned();
    };
    let state = state.borrow();
    if !state.secure_context {
        return "denied".to_owned();
    }
    match worker_permission_state(&state, "notifications").as_str() {
        "granted" => "granted",
        "denied" => "denied",
        _ => "prompt",
    }
    .to_owned()
}

pub(super) fn build_service_worker_push_subscription_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    snapshot: &ServiceWorkerPushSubscriptionSnapshot,
) -> Option<v8::Local<'s, v8::Object>> {
    let options = ServiceWorkerPushSubscriptionOptionsDeclaration::new(
        snapshot.user_visible_only,
        v8::null(scope).into(),
    )
    .bind(scope)
    .ok()?;
    set_service_worker_interface_prototype(scope, options, "PushSubscriptionOptions").ok()?;
    let subscription = ServiceWorkerPushSubscriptionDeclaration::new(snapshot.endpoint.clone(), v8::null(scope).into(), options)
    .bind(scope)
    .ok()?;
    set_service_worker_interface_prototype(scope, subscription, "PushSubscription").ok()?;
    Some(subscription)
}

pub(super) fn service_worker_push_subscription_unsubscribe_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let Some(message) = v8_string(
            scope,
            "Failed to execute 'unsubscribe' on 'PushSubscription': registration is unavailable.",
        ) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let Some(message) = v8_string(
            scope,
            "Failed to execute 'unsubscribe' on 'PushSubscription': Service Worker runtime is unavailable.",
        ) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_push_unsubscribe(v8::Global::new(scope, resolver))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerPushUnsubscribe(
        crate::runtime::ServiceWorkerPushUnsubscribe {
            request_id,
            registration_id,
            version_id,
        },
    ));
}

pub(super) fn service_worker_push_subscription_to_json_callback<'s>(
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

pub(super) fn service_worker_skip_waiting_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let undefined: v8::Local<'_, v8::Value> = v8::undefined(scope).into();
        rv.set(resolved_worker_promise(scope, undefined).into());
        return;
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerSkipWaiting {
        registration_id,
        version_id,
    });
    let undefined: v8::Local<'_, v8::Value> = v8::undefined(scope).into();
    rv.set(resolved_worker_promise(scope, undefined).into());
}

pub(super) fn service_worker_clients_claim_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope) {
        let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerClientsClaim {
            registration_id,
            version_id,
        });
    }
    let undefined: v8::Local<'_, v8::Value> = v8::undefined(scope).into();
    rv.set(resolved_worker_promise(scope, undefined).into());
}

pub(super) fn service_worker_clients_get_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());
    let id = args.get(0).to_rust_string_lossy(scope);
    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let _ = resolver.resolve(scope, v8::undefined(scope).into());
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let _ = resolver.resolve(scope, v8::undefined(scope).into());
        return;
    };
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_client_query(
            v8::Global::new(scope, resolver),
            PendingServiceWorkerClientQueryType::Get,
        )
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerClientQuery(
        crate::runtime::ServiceWorkerClientQuery {
            request_id,
            registration_id,
            version_id,
            kind: crate::runtime::ServiceWorkerClientQueryKind::Get {
                exposed_client_id: id,
            },
        },
    ));
}

pub(super) fn service_worker_clients_match_all_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());
    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let _ = resolver.resolve(scope, v8::Array::new(scope, 0).into());
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let _ = resolver.resolve(scope, v8::Array::new(scope, 0).into());
        return;
    };
    let options = service_worker_client_query_options(scope, args.get(0));
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_client_query(
            v8::Global::new(scope, resolver),
            PendingServiceWorkerClientQueryType::MatchAll,
        )
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerClientQuery(
        crate::runtime::ServiceWorkerClientQuery {
            request_id,
            registration_id,
            version_id,
            kind: crate::runtime::ServiceWorkerClientQueryKind::MatchAll { options },
        },
    ));
}

pub(super) fn service_worker_clients_open_window_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let url = args.get(0).to_rust_string_lossy(scope);
    let Some(state) = get_worker_state(scope) else {
        let Some(message) = v8_string(scope, "Service Worker runtime is unavailable.") else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let base_url = {
        let state = state.borrow();
        state.current_script_url.clone()
    };
    let parsed_url = base_url
        .as_ref()
        .and_then(|base_url| base_url.join(&url).ok())
        .or_else(|| Url::parse(&url).ok());
    let Some(parsed_url) = parsed_url else {
        let Some(message) = v8_string(scope, &format!("'{url}' is not a valid URL.")) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    if !service_worker_clients_open_window_scheme_can_display(&parsed_url) {
        let Some(message) = v8_string(
            scope,
            &format!("'{}' cannot be opened.", parsed_url.as_str()),
        ) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    }
    if !state
        .borrow_mut()
        .consume_service_worker_window_interaction()
    {
        let reason = worker_dom_exception_value(
            scope,
            "Not allowed to open a window.",
            "InvalidAccessError",
        );
        let _ = resolver.reject(scope, reason);
        return;
    }

    let Some((source_version_id, parent_tx)) = service_worker_runtime_message_identity(scope)
    else {
        let Some(message) = v8_string(scope, "Service Worker runtime is unavailable.") else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_clients_open_window(v8::Global::new(scope, resolver))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerClientsOpenWindow(
        crate::runtime::ServiceWorkerClientsOpenWindow {
            request_id,
            source_version_id,
            url: parsed_url,
        },
    ));
}

fn service_worker_clients_open_window_scheme_can_display(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
}

fn service_worker_client_query_options(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> crate::runtime::ServiceWorkerClientQueryOptions {
    let default = crate::runtime::ServiceWorkerClientQueryOptions {
        include_uncontrolled: false,
        client_type: ServiceWorkerClientQueryType::Window,
    };
    let Ok(object) = v8::Local::<v8::Object>::try_from(value) else {
        return default;
    };
    let include_uncontrolled = object
        .get(scope, v8str(scope, "includeUncontrolled").into())
        .is_some_and(|value| value.boolean_value(scope));
    let client_type = object
        .get(scope, v8str(scope, "type").into())
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .map(|value| match value.as_str() {
            "all" => ServiceWorkerClientQueryType::All,
            "worker" => ServiceWorkerClientQueryType::Worker,
            "sharedworker" => ServiceWorkerClientQueryType::SharedWorker,
            "window" => ServiceWorkerClientQueryType::Window,
            _ => ServiceWorkerClientQueryType::Window,
        })
        .unwrap_or(ServiceWorkerClientQueryType::Window);
    crate::runtime::ServiceWorkerClientQueryOptions {
        include_uncontrolled,
        client_type,
    }
}

fn resolved_worker_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> v8::Local<'s, v8::Promise> {
    let resolver = v8::PromiseResolver::new(scope).expect("promise resolver");
    let _ = resolver.resolve(scope, value);
    resolver.get_promise(scope)
}

