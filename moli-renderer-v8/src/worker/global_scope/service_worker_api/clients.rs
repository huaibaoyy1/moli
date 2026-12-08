pub(crate) fn service_worker_runtime_identity<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<(
    ServiceWorkerRegistrationId,
    ServiceWorkerVersionId,
    mpsc::UnboundedSender<WorkerToParentMessage>,
)> {
    let state = get_worker_state(scope)?;
    let state = state.borrow();
    let WorkerGlobalKind::Service {
        registration_id,
        version_id,
        ..
    } = &state.global_kind
    else {
        return None;
    };
    Some((*registration_id, *version_id, state.parent_tx.clone()))
}

fn worker_permission_state(state: &WorkerGlobalState, permission_name: &str) -> String {
    let current_origin = state
        .current_script_url
        .as_ref()
        .map(|url| url.origin().ascii_serialization())
        .unwrap_or_default();
    let mut fallback_state = None;

    for override_entry in state.permission_overrides.iter().rev() {
        let Some(name) = worker_permission_override_name(override_entry) else {
            continue;
        };
        if name != permission_name {
            continue;
        }

        if let Some(embedded_origin) = override_entry.embedded_origin.as_deref() {
            if embedded_origin == current_origin {
                return override_entry.setting.clone();
            }
            continue;
        }

        if override_entry
            .origin
            .as_deref()
            .is_some_and(|origin| origin == current_origin)
        {
            return override_entry.setting.clone();
        }

        if override_entry.origin.is_none() && fallback_state.is_none() {
            fallback_state = Some(override_entry.setting.clone());
        }
    }

    fallback_state.unwrap_or_else(|| match permission_name {
        "background-sync" | "periodic-background-sync" | "persistent-storage" => {
            "granted".to_owned()
        }
        _ => "prompt".to_owned(),
    })
}

pub(crate) fn worker_notification_permission_state(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<String> {
    let state = get_worker_state(scope)?;
    let state = state.borrow();
    if !state.secure_context {
        return Some("denied".to_owned());
    }
    Some(
        match worker_permission_state(&state, "notifications").as_str() {
            "granted" => "granted",
            "denied" => "denied",
            _ => "default",
        }
        .to_owned(),
    )
}

fn worker_permission_override_name(
    override_entry: &crate::protocol_types::PermissionOverrideRegistration,
) -> Option<&str> {
    match &override_entry.permission {
        serde_json::Value::String(name) => Some(name.as_str()),
        serde_json::Value::Object(map) => map.get("name").and_then(serde_json::Value::as_str),
        _ => None,
    }
}

pub(in crate::worker) fn build_service_worker_client_object_from_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    client: &ServiceWorkerClientSnapshot,
) -> Option<v8::Local<'s, v8::Object>> {
    build_service_worker_client_object(
        scope,
        client.id,
        &client.exposed_id,
        client.url.as_str(),
        client.client_type.as_webidl_str(),
        client.frame_type.as_webidl_str(),
        client.visibility_state.as_webidl_str(),
        client.focused,
    )
}

pub(in crate::worker) fn build_service_worker_client_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    client_id: crate::runtime::ServiceWorkerClientId,
    exposed_client_id: &str,
    url: &str,
    client_type: &'static str,
    frame_type: &'static str,
    visibility_state: &'static str,
    focused: bool,
) -> Option<v8::Local<'s, v8::Object>> {
    let url = v8_string(scope, url).unwrap_or_else(|| v8::String::empty(scope));
    let window_client = client_type == "window";
    let prototype_slot = if window_client { SERVICE_WORKER_WINDOW_CLIENT_PROTOTYPE_SLOT } else { SERVICE_WORKER_CLIENT_PROTOTYPE_SLOT };
    let global = scope.get_current_context().global(scope);
    let prototype = v8::Local::<v8::Object>::try_from(get_private_value(scope, global, prototype_slot)?).ok()?;
    let client = v8::Object::new(scope);
    if client.set_prototype(scope, prototype.into()) != Some(true) {
        return None;
    }
    if window_client {
        ServiceWorkerWindowClientDeclaration {
            id: exposed_client_id.to_owned(),
            url,
            client_type,
            frame_type,
            lifecycle_state: "active",
            visibility_state,
            focused,
        }
        .initialize(scope, client)
        .ok()?;
    } else {
        ServiceWorkerBaseClientDeclaration {
            id: exposed_client_id.to_owned(),
            url,
            client_type,
        }
        .initialize(scope, client)
        .ok()?;
    }
    set_private_value(
        scope,
        client,
        SERVICE_WORKER_CLIENT_ID_SLOT,
        v8::BigInt::new_from_u64(scope, client_id.as_u64()).into(),
    );
    Some(client)
}

fn service_worker_client_id_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    client: v8::Local<'s, v8::Object>,
) -> Option<crate::runtime::ServiceWorkerClientId> {
    let value = get_private_value(scope, client, SERVICE_WORKER_CLIENT_ID_SLOT)?;
    let big = v8::Local::<v8::BigInt>::try_from(value).ok()?;
    let (id, lossless) = big.u64_value();
    lossless.then(|| crate::runtime::ServiceWorkerClientId::from_u64_for_worker(id))
}

fn service_worker_version_id_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
) -> Option<crate::runtime::ServiceWorkerVersionId> {
    let value = get_private_value(scope, worker, SERVICE_WORKER_VERSION_ID_SLOT)?;
    let big = v8::Local::<v8::BigInt>::try_from(value).ok()?;
    let (id, lossless) = big.u64_value();
    lossless.then(|| crate::runtime::ServiceWorkerVersionId::from_u64_for_binding(id))
}

pub(super) fn service_worker_worker_post_message_callback<'s>(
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
    let Some(target_version_id) = service_worker_version_id_from_object(scope, args.this()) else {
        return;
    };
    let Some((source_version_id, parent_tx)) = service_worker_runtime_message_identity(scope)
    else {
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
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerWorkerMessage(
        crate::runtime::ServiceWorkerWorkerMessage {
            source_version_id,
            target_version_id,
            payload,
        },
    ));
}

fn service_worker_runtime_message_identity<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<(
    crate::runtime::ServiceWorkerVersionId,
    mpsc::UnboundedSender<WorkerToParentMessage>,
)> {
    let state = get_worker_state(scope)?;
    let state = state.borrow();
    let WorkerGlobalKind::Service { version_id, .. } = &state.global_kind else {
        return None;
    };
    Some((*version_id, state.parent_tx.clone()))
}

pub(super) fn service_worker_client_post_message_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.length() == 0 {
        throw_type_error(
            scope,
            "Failed to execute 'postMessage' on 'Client': 1 argument required, but only 0 present.",
        );
        return;
    }
    let Some(target_client_id) = service_worker_client_id_from_object(scope, args.this()) else {
        return;
    };
    let Some((source_version_id, parent_tx)) = service_worker_runtime_message_identity(scope)
    else {
        return;
    };
    let transfer_arg = (args.length() > 1).then(|| args.get(1));
    let Some(payload) = crate::context_bootstrap::structured_serialize_value_for_post_message(
        scope,
        args.get(0),
        transfer_arg,
        "Client",
    ) else {
        return;
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerClientMessage(
        crate::runtime::ServiceWorkerClientMessage {
            source_version_id,
            target_client_id,
            payload,
        },
    ));
}

pub(super) fn service_worker_window_client_focus_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());

    let Some(state) = get_worker_state(scope) else {
        let Some(message) = v8_string(scope, "Service Worker runtime is unavailable.") else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    if !state
        .borrow_mut()
        .consume_service_worker_window_interaction()
    {
        let reason = worker_dom_exception_value(
            scope,
            "Not allowed to focus a window.",
            "InvalidAccessError",
        );
        let _ = resolver.reject(scope, reason);
        return;
    }
    let Some(target_client_id) = service_worker_client_id_from_object(scope, args.this()) else {
        let Some(message) = v8_string(scope, "The client was not found.") else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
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
        state.register_pending_service_worker_client_focus(v8::Global::new(scope, resolver))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerClientFocus(
        crate::runtime::ServiceWorkerClientFocus {
            request_id,
            source_version_id,
            target_client_id,
        },
    ));
}

pub(super) fn service_worker_window_client_navigate_callback<'s>(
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
    let Some(target_client_id) = service_worker_client_id_from_object(scope, args.this()) else {
        let Some(message) = v8_string(scope, "The client was not found.") else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let Some((source_version_id, parent_tx)) = service_worker_runtime_message_identity(scope)
    else {
        let Some(message) = v8_string(scope, "Service Worker runtime is unavailable.") else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let base_url = {
        let Some(state) = get_worker_state(scope) else {
            let Some(message) = v8_string(scope, "Service Worker runtime is unavailable.") else {
                let _ = resolver.reject(scope, v8::undefined(scope).into());
                return;
            };
            let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
            return;
        };
        let state = state.borrow();
        state.current_script_url.clone()
    };
    let parsed_url = base_url
        .as_ref()
        .and_then(|base_url| base_url.join(&url).ok())
        .or_else(|| Url::parse(&url).ok());
    if parsed_url
        .as_ref()
        .is_none_or(|url| url.scheme() == "about")
    {
        let Some(message) = v8_string(
            scope,
            "Failed to execute 'navigate' on 'WindowClient': URL is invalid.",
        ) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    }
    let parsed_url = parsed_url.expect("checked parsed service worker client navigate URL");
    if !service_worker_window_client_can_display_url(&parsed_url) {
        let message = format!("'{}' cannot navigate.", parsed_url.as_str());
        let Some(message) = v8_string(scope, &message) else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    }
    let Some(state) = get_worker_state(scope) else {
        let Some(message) = v8_string(scope, "Service Worker runtime is unavailable.") else {
            let _ = resolver.reject(scope, v8::undefined(scope).into());
            return;
        };
        let _ = resolver.reject(scope, v8::Exception::type_error(scope, message));
        return;
    };
    let request_id = {
        let mut state = state.borrow_mut();
        state.register_pending_service_worker_client_navigate(v8::Global::new(scope, resolver))
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerClientNavigate(
        crate::runtime::ServiceWorkerClientNavigate {
            request_id,
            source_version_id,
            target_client_id,
            url: parsed_url,
        },
    ));
}

fn service_worker_window_client_can_display_url(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
}

