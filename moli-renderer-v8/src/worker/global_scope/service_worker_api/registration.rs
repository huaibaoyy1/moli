pub(super) fn service_worker_registration_unregister_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set(resolved_worker_promise(scope, v8::Boolean::new(scope, true).into()).into());
}

pub(super) fn service_worker_registration_show_notification_callback<'s>(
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
    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'showNotification' on 'ServiceWorkerRegistration': registration is unavailable.",
                ),
            ),
        );
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'showNotification' on 'ServiceWorkerRegistration': Service Worker runtime is unavailable.",
                ),
            ),
        );
        return;
    };
    let permission_state = {
        let state = state.borrow();
        worker_permission_state(&state, "notifications")
    };
    if permission_state != "granted" {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'showNotification' on 'ServiceWorkerRegistration': notification permission has not been granted.",
                ),
            ),
        );
        return;
    }
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_show_notification(v8::Global::new(scope, resolver))
    };
    if parent_tx
        .send(WorkerToParentMessage::ServiceWorkerShowNotification(
            crate::runtime::ServiceWorkerShowNotification {
                request_id,
                registration_id,
                version_id,
                title: title.0,
                tag: options.tag,
                metadata: options.metadata,
                actions: options.actions,
                data: options.data,
            },
        ))
        .is_err()
    {
        let pending = {
            let mut state = state.borrow_mut();
            state.take_pending_service_worker_show_notification(request_id)
        };
        if let Some(pending) = pending {
            let resolver = v8::Local::new(scope, &pending.resolver);
            let _ = resolver.reject(
                scope,
                v8::Exception::type_error(
                    scope,
                    v8str(
                        scope,
                        "Failed to execute 'showNotification' on 'ServiceWorkerRegistration': Service Worker runtime is unavailable.",
                    ),
                ),
            );
        }
    }
}

pub(super) fn service_worker_registration_get_notifications_callback<'s>(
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
    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'getNotifications' on 'ServiceWorkerRegistration': registration is unavailable.",
                ),
            ),
        );
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'getNotifications' on 'ServiceWorkerRegistration': Service Worker runtime is unavailable.",
                ),
            ),
        );
        return;
    };
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_get_notifications(v8::Global::new(scope, resolver))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerGetNotifications(
        crate::runtime::ServiceWorkerGetNotifications {
            request_id,
            registration_id,
            version_id,
            tag,
        },
    ));
}

pub(super) fn service_worker_sync_manager_register_callback<'s>(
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
    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'register' on 'SyncManager': registration is unavailable.",
                ),
            ),
        );
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'register' on 'SyncManager': Service Worker runtime is unavailable.",
                ),
            ),
        );
        return;
    };
    let permission_state = {
        let state = state.borrow();
        service_worker_background_sync_permission_state(&state)
    };
    if permission_state != "granted" {
        let reason = worker_dom_exception_value(
            scope,
            "Background Sync permission has not been granted.",
            "NotAllowedError",
        );
        let _ = resolver.reject(scope, reason);
        return;
    }
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_sync_registration(v8::Global::new(scope, resolver))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerSyncRegistration(
        crate::runtime::ServiceWorkerSyncRegistration {
            request_id,
            registration_id,
            version_id,
            tag: tag.0,
        },
    ));
}

pub(super) fn service_worker_sync_manager_get_tags_callback<'s>(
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
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'getTags' on 'SyncManager': registration is unavailable.",
                ),
            ),
        );
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'getTags' on 'SyncManager': Service Worker runtime is unavailable.",
                ),
            ),
        );
        return;
    };
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_sync_get_tags(v8::Global::new(scope, resolver))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerSyncGetTags(
        crate::runtime::ServiceWorkerSyncGetTags {
            request_id,
            registration_id,
            version_id,
        },
    ));
}

pub(super) fn service_worker_periodic_sync_manager_register_callback<'s>(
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
    let Some((registration_id, version_id, parent_tx)) = service_worker_runtime_identity(scope)
    else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'register' on 'PeriodicSyncManager': registration is unavailable.",
                ),
            ),
        );
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'register' on 'PeriodicSyncManager': Service Worker runtime is unavailable.",
                ),
            ),
        );
        return;
    };
    let permission_state = {
        let state = state.borrow();
        service_worker_periodic_sync_permission_state(&state)
    };
    if permission_state != "granted" {
        let reason = worker_dom_exception_value(
            scope,
            "Periodic Background Sync permission has not been granted.",
            "NotAllowedError",
        );
        let _ = resolver.reject(scope, reason);
        return;
    }
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_periodic_sync_registration(v8::Global::new(
            scope, resolver,
        ))
    };
    let _ = parent_tx.send(
        WorkerToParentMessage::ServiceWorkerPeriodicSyncRegistration(
            crate::runtime::ServiceWorkerPeriodicSyncRegistration {
                request_id,
                registration_id,
                version_id,
                tag: tag.0,
                min_interval_ms: options.min_interval,
            },
        ),
    );
}

pub(super) fn service_worker_periodic_sync_manager_get_tags_callback<'s>(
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
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'getTags' on 'PeriodicSyncManager': registration is unavailable.",
                ),
            ),
        );
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        let _ = resolver.reject(
            scope,
            v8::Exception::type_error(
                scope,
                v8str(
                    scope,
                    "Failed to execute 'getTags' on 'PeriodicSyncManager': Service Worker runtime is unavailable.",
                ),
            ),
        );
        return;
    };
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_periodic_sync_get_tags(v8::Global::new(
            scope, resolver,
        ))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerPeriodicSyncGetTags(
        crate::runtime::ServiceWorkerPeriodicSyncGetTags {
            request_id,
            registration_id,
            version_id,
        },
    ));
}

pub(super) fn service_worker_periodic_sync_manager_unregister_callback<'s>(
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
        state.register_pending_service_worker_periodic_sync_unregistration(v8::Global::new(
            scope, resolver,
        ))
    };
    let _ = parent_tx.send(
        WorkerToParentMessage::ServiceWorkerPeriodicSyncUnregistration(
            crate::runtime::ServiceWorkerPeriodicSyncUnregistration {
                request_id,
                registration_id,
                version_id,
                tag: tag.0,
            },
        ),
    );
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

fn service_worker_background_sync_permission_state(state: &WorkerGlobalState) -> String {
    if !state.secure_context {
        return "denied".to_owned();
    }
    match worker_permission_state(state, "background-sync").as_str() {
        "granted" => "granted",
        "denied" => "denied",
        _ => "prompt",
    }
    .to_owned()
}

fn service_worker_periodic_sync_permission_state(state: &WorkerGlobalState) -> String {
    if !state.secure_context {
        return "denied".to_owned();
    }
    match worker_permission_state(state, "periodic-background-sync").as_str() {
        "granted" => "granted",
        "denied" => "denied",
        _ => "prompt",
    }
    .to_owned()
}

pub(super) fn service_worker_navigation_preload_manager_enable_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    service_worker_navigation_preload_manager_set_enabled(scope, args, rv, true);
}

pub(super) fn service_worker_navigation_preload_manager_disable_callback<'s>(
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
        reject_worker_type_error(
            scope,
            resolver,
            "Failed to execute navigation preload operation: registration scope is unavailable.",
        );
        return;
    };
    let Some(runtime) = worker_service_worker_runtime(scope) else {
        reject_worker_type_error(
            scope,
            resolver,
            "Failed to execute navigation preload operation: Service Worker runtime is unavailable.",
        );
        return;
    };
    match runtime.set_navigation_preload_enabled_for_scope(&scope_url, enabled) {
        Ok(()) => {
            let _ = resolver.resolve(scope, v8::undefined(scope).into());
        }
        Err(error) => reject_worker_navigation_preload_state_error(scope, resolver, error),
    }
}

pub(super) fn service_worker_navigation_preload_manager_set_header_value_callback<'s>(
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
            reject_worker_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    if !service_worker_navigation_preload_valid_header_value(&header_value) {
        reject_worker_type_error(
            scope,
            resolver,
            "The string provided to setHeaderValue is not a valid HTTP header field value.",
        );
        return;
    }
    let Some(scope_url) =
        service_worker_navigation_preload_manager_scope_from_this(scope, args.this())
    else {
        reject_worker_type_error(
            scope,
            resolver,
            "Failed to execute 'setHeaderValue' on 'NavigationPreloadManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(runtime) = worker_service_worker_runtime(scope) else {
        reject_worker_type_error(
            scope,
            resolver,
            "Failed to execute 'setHeaderValue' on 'NavigationPreloadManager': Service Worker runtime is unavailable.",
        );
        return;
    };
    match runtime.set_navigation_preload_header_value_for_scope(&scope_url, header_value) {
        Ok(()) => {
            let _ = resolver.resolve(scope, v8::undefined(scope).into());
        }
        Err(error) => reject_worker_navigation_preload_state_error(scope, resolver, error),
    }
}

pub(super) fn service_worker_navigation_preload_manager_get_state_callback<'s>(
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
        reject_worker_type_error(
            scope,
            resolver,
            "Failed to execute 'getState' on 'NavigationPreloadManager': registration scope is unavailable.",
        );
        return;
    };
    let Some(runtime) = worker_service_worker_runtime(scope) else {
        reject_worker_navigation_preload_state_error(
            scope,
            resolver,
            ServiceWorkerNavigationPreloadStateError::InvalidState,
        );
        return;
    };
    let Some(state) = runtime.navigation_preload_state_for_scope(&scope_url) else {
        reject_worker_navigation_preload_state_error(
            scope,
            resolver,
            ServiceWorkerNavigationPreloadStateError::InvalidState,
        );
        return;
    };
    let state_object = build_worker_navigation_preload_state_object(scope, &state);
    let _ = resolver.resolve(scope, state_object.into());
}

