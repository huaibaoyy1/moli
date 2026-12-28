fn throw_service_worker_wait_until_invalid_state(scope: &mut v8::PinScope<'_, '_>) {
    crate::context_bootstrap::throw_dom_exception_value(scope, "The event handler is already finished and no extend lifetime promises are outstanding.", "InvalidStateError");
}

fn promise_resolve_then2<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    on_fulfilled: v8::Local<'s, v8::Function>,
    on_rejected: v8::Local<'s, v8::Function>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let promise = promise_resolve_value(scope, value)?;
    promise.then2(scope, on_fulfilled, on_rejected)
}

fn promise_resolve_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let promise = if let Ok(promise) = v8::Local::<v8::Promise>::try_from(value) {
        promise
    } else {
        let resolver = v8::PromiseResolver::new(scope)?;
        let promise = resolver.get_promise(scope);
        if resolver.resolve(scope, value) != Some(true) {
            return None;
        }
        promise
    };
    Some(promise)
}

/// 按编号查找派发中的事件，返回未落定的延长 Promise 数、派发是否已结束，以及记录拒绝结果的位置（`fetch` 不记录）。
/// 编号由同一个计数器分配，在各类事件之间唯一。
fn service_worker_wait_until_entry(state: &mut super::WorkerGlobalState, event_id: ServiceWorkerEventId) -> Option<(&mut usize, bool, Option<&mut Result<(), String>>)> {
    macro_rules! find {
        ($($events:ident),+) => {$(
            if let Some(pending) = state.$events.get_mut(&event_id) {
                return Some((&mut pending.pending_wait_until_count, pending.dispatch_finished, Some(&mut pending.completion.result)));
            }
        )+};
    }
    find!(pending_service_worker_lifecycle_events, pending_service_worker_message_events, pending_service_worker_notification_events, pending_service_worker_push_events, pending_service_worker_sync_events, pending_service_worker_periodic_sync_events);
    let pending = state.pending_service_worker_fetch_events.get_mut(&event_id)?;
    Some((&mut pending.pending_wait_until_count, pending.dispatch_finished, None))
}

/// `ExtendableEvent.waitUntil(value)`：把事件寿命延长到 `value` 落定；拒绝时除 `fetch` 外的事件记为失败。
///
/// 事件由脚本构造，或派发已结束且没有未落定的延长 Promise 时抛出 `InvalidStateError`。
pub(in crate::worker) fn service_worker_wait_until_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let event = args.this();
    let Some(event_id) = service_worker_event_id(scope, event) else {
        crate::context_bootstrap::throw_dom_exception_value(scope, "Can not call waitUntil on a script constructed ExtendableEvent.", "InvalidStateError");
        return;
    };
    let registered = get_worker_state(scope).is_some_and(|state| {
        match service_worker_wait_until_entry(&mut state.borrow_mut(), event_id) {
            Some((count, finished, _)) if !finished || *count > 0 => { *count += 1; true }
            _ => false,
        }
    });
    if !registered {
        throw_service_worker_wait_until_invalid_state(scope);
        return;
    }
    if attach_service_worker_wait_until_reactions(scope, event_id, args.get(0)).is_none() {
        service_worker_wait_until_settled(scope, event_id, false);
    }
}

/// 在 `value` 落定后再过一个微任务才结束延长，使同一轮里的后续回调仍可继续 `waitUntil`；失败返回 `None`。
fn attach_service_worker_wait_until_reactions<'s>(scope: &mut v8::PinScope<'s, '_>, event_id: ServiceWorkerEventId, value: v8::Local<'s, v8::Value>) -> Option<()> {
    let data = v8::BigInt::new_from_u64(scope, event_id.as_u64());
    let pass = v8::Function::builder(service_worker_wait_until_pass_callback).build(scope)?;
    let rethrow = v8::Function::builder(service_worker_wait_until_rethrow_callback).build(scope)?;
    let on_fulfilled = v8::Function::builder(service_worker_wait_until_fulfilled_callback).data(data.into()).build(scope)?;
    let on_rejected = v8::Function::builder(service_worker_wait_until_rejected_callback).data(data.into()).build(scope)?;
    promise_resolve_then2(scope, value, pass, rethrow)?.then2(scope, on_fulfilled, on_rejected).map(|_| ())
}

fn service_worker_wait_until_pass_callback<'s>(_scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {}

fn service_worker_wait_until_rethrow_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    scope.throw_exception(args.get(0));
}

fn service_worker_wait_until_fulfilled_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    service_worker_wait_until_reaction(scope, args.data(), true);
}

fn service_worker_wait_until_rejected_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    service_worker_wait_until_reaction(scope, args.data(), false);
}

fn service_worker_wait_until_reaction(scope: &mut v8::PinScope<'_, '_>, data: v8::Local<'_, v8::Value>, fulfilled: bool) {
    let Some(event_id) = service_worker_event_id_value(scope, data).map(ServiceWorkerEventId::from_u64_for_worker) else { return };
    service_worker_wait_until_settled(scope, event_id, fulfilled);
}

/// 一个延长 Promise 落定：计数减一并记录拒绝，全部落定后向父端报告事件完成。
fn service_worker_wait_until_settled(scope: &mut v8::PinScope<'_, '_>, event_id: ServiceWorkerEventId, fulfilled: bool) {
    let Some(state) = get_worker_state(scope) else { return };
    {
        let mut state = state.borrow_mut();
        let Some((count, _, result)) = service_worker_wait_until_entry(&mut state, event_id) else { return };
        *count = count.saturating_sub(1);
        if let Some(result) = result.filter(|_| !fulfilled) { *result = Err("service worker waitUntil promise rejected".to_owned()); }
    }
    // 编号跨类型唯一，不匹配的类型直接返回。
    maybe_send_service_worker_lifecycle_completion(&state, event_id);
    maybe_send_service_worker_message_completion(&state, event_id);
    maybe_send_service_worker_notification_completion(&state, event_id);
    maybe_send_service_worker_push_completion(&state, event_id);
    maybe_send_service_worker_sync_completion(&state, event_id);
    maybe_send_service_worker_periodic_sync_completion(&state, event_id);
    maybe_send_service_worker_fetch_completion(&state, event_id, scope);
}

fn service_worker_respond_with_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let event = args.this();
    if !web_api_interfaces::FetchEvent::is_instance(scope, event) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if args.length() == 0 {
        moli_webapi_declare::__private::throw_missing_arguments(scope, 1, 0);
        return;
    }
    let Some(event_id) = service_worker_fetch_event_id(scope, event) else {
        throw_service_worker_wait_until_invalid_state(scope);
        return;
    };
    let is_event_active = get_worker_state(scope).is_some_and(|state| {
        let state = state.borrow();
        state
            .pending_service_worker_fetch_events
            .get(&event_id)
            .is_some_and(|pending| !pending.dispatch_finished && !pending.respond_with_called)
    });
    if !is_event_active {
        throw_service_worker_wait_until_invalid_state(scope);
        return;
    }
    let Some(on_fulfilled) = build_service_worker_respond_with_callback(
        scope,
        event_id,
        true,
        service_worker_respond_with_fulfilled_callback,
    ) else {
        return;
    };
    let Some(on_rejected) = build_service_worker_respond_with_callback(
        scope,
        event_id,
        false,
        service_worker_respond_with_rejected_callback,
    ) else {
        return;
    };
    let Some(on_lifetime_fulfilled) = build_service_worker_respond_with_lifetime_callback(
        scope,
        event_id,
        service_worker_respond_with_lifetime_fulfilled_callback,
    ) else {
        return;
    };
    let Some(on_lifetime_rejected) = build_service_worker_respond_with_lifetime_callback(
        scope,
        event_id,
        service_worker_respond_with_lifetime_rejected_callback,
    ) else {
        return;
    };
    let did_register = if let Some(state) = get_worker_state(scope) {
        let mut state = state.borrow_mut();
        if let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) {
            pending.respond_with_called = true;
            pending.pending_respond_with = true;
            pending.pending_wait_until_count += 1;
            true
        } else {
            false
        }
    } else {
        false
    };
    if !did_register {
        throw_service_worker_wait_until_invalid_state(scope);
        return;
    }
    set_event_stop_immediate_propagation(scope, event);
    let Some(settlement_promise) =
        promise_resolve_then2(scope, args.get(0), on_fulfilled, on_rejected)
    else {
        service_worker_respond_with_settled_for_event(
            scope,
            event_id,
            ServiceWorkerFetchResult::Failure(
                "FetchEvent.respondWith failed to attach promise reactions".to_owned(),
            ),
        );
        service_worker_respond_with_lifetime_settled_for_event(scope, event_id);
        return;
    };
    if settlement_promise
        .then2(scope, on_lifetime_fulfilled, on_lifetime_rejected)
        .is_none()
    {
        service_worker_respond_with_lifetime_settled_for_event(scope, event_id);
    }
}

fn build_service_worker_respond_with_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_id: ServiceWorkerEventId,
    fulfilled: bool,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
) -> Option<v8::Local<'s, v8::Function>> {
    let data = ServiceWorkerRespondWithCallbackDataDeclaration {
        event_id: v8::BigInt::new_from_u64(scope, event_id.as_u64()),
        fulfilled,
    }
    .bind(scope)
    .ok()?;
    v8::Function::builder(callback)
        .data(data.into())
        .build(scope)
}

fn service_worker_respond_with_fulfilled_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    service_worker_respond_with_settled(scope, &args, true);
}

fn service_worker_respond_with_rejected_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    service_worker_respond_with_settled(scope, &args, false);
}

fn service_worker_respond_with_settled<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    fulfilled: bool,
) {
    let Some(data) = v8::Local::<v8::Object>::try_from(args.data()).ok() else {
        return;
    };
    let Some(event_id) = data
        .get(scope, v8str(scope, "eventId").into())
        .and_then(|value| service_worker_event_id_value(scope, value))
        .map(ServiceWorkerEventId::from_u64_for_worker)
    else {
        return;
    };
    let result = if fulfilled {
        match materialize_response_object_head_for_service_worker_respond_with(
            scope,
            args.get(0),
            "FetchEvent.respondWith",
        ) {
            Ok((head, response)) => {
                if let Some(error) =
                    service_worker_respond_with_response_head_rejection(scope, event_id, &head)
                {
                    service_worker_respond_with_settled_for_event(
                        scope,
                        event_id,
                        ServiceWorkerFetchResult::Failure(error),
                    );
                    return;
                }
                let body_source_id = new_network_body_source_id();
                let (body, stream_cancel_handle) =
                    build_service_worker_respond_with_stream_chunk_callback(
                        scope,
                        event_id,
                        body_source_id,
                    )
                    .map(|callback| {
                        materialize_response_object_body_with_chunk_callback(
                            scope,
                            response,
                            "FetchEvent.respondWith",
                            callback,
                        )
                    })
                    .unwrap_or_else(|| {
                        (
                            materialize_response_object_body(
                                scope,
                                response,
                                "FetchEvent.respondWith",
                            ),
                            None,
                        )
                    });
                match body {
                    MaterializedResponseBody::Ready(body) => ServiceWorkerFetchResult::Response(
                        service_worker_fetch_response_from_materialized(head, body),
                    ),
                    MaterializedResponseBody::Pending(promise) => {
                        let stream_body = stream_cancel_handle.is_some();
                        let started_head = stream_body
                            .then(|| service_worker_fetch_response_head_from_materialized(&head));
                        let stream_cancel_handle =
                            stream_cancel_handle.map(|handle| (body_source_id, handle));
                        if service_worker_respond_with_pending_body(
                            scope,
                            event_id,
                            head,
                            promise,
                            stream_cancel_handle,
                        ) {
                            if stream_body {
                                resolve_service_worker_fetch_handled_for_event(scope, event_id);
                            }
                            if let Some(started_head) = started_head {
                                send_service_worker_fetch_stream_started(
                                    scope,
                                    event_id,
                                    body_source_id,
                                    started_head,
                                );
                            }
                            return;
                        }
                        ServiceWorkerFetchResult::Failure(
                            "FetchEvent.respondWith failed to attach response body reactions"
                                .to_owned(),
                        )
                    }
                    MaterializedResponseBody::Failure(error) => {
                        ServiceWorkerFetchResult::Failure(error)
                    }
                }
            }
            Err(error) => ServiceWorkerFetchResult::Failure(error),
        }
    } else {
        ServiceWorkerFetchResult::Failure(format!(
            "FetchEvent.respondWith promise rejected: {}",
            js_value_error_string(scope, args.get(0))
        ))
    };
    service_worker_respond_with_settled_for_event(scope, event_id, result);
}

fn service_worker_respond_with_response_head_rejection(
    scope: &mut v8::PinScope<'_, '_>,
    event_id: ServiceWorkerEventId,
    head: &MaterializedResponseHead,
) -> Option<String> {
    if head.response_type != "opaque" {
        return None;
    }
    let state = get_worker_state(scope)?;
    let state = state.borrow();
    let pending = state.pending_service_worker_fetch_events.get(&event_id)?;
    crate::service_worker_runtime::service_worker_opaque_response_rejection(
        pending.request_mode,
        pending.request_destination,
    )
}

fn build_service_worker_respond_with_lifetime_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_id: ServiceWorkerEventId,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
) -> Option<v8::Local<'s, v8::Function>> {
    let data = ServiceWorkerRespondWithLifetimeCallbackDataDeclaration {
        event_id: v8::BigInt::new_from_u64(scope, event_id.as_u64()),
    }
    .bind(scope)
    .ok()?;
    v8::Function::builder(callback)
        .data(data.into())
        .build(scope)
}

fn service_worker_respond_with_lifetime_fulfilled_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    service_worker_respond_with_lifetime_settled(scope, &args);
}

fn service_worker_respond_with_lifetime_rejected_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    service_worker_respond_with_lifetime_settled(scope, &args);
}

fn service_worker_respond_with_lifetime_settled<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) {
    let Some(data) = v8::Local::<v8::Object>::try_from(args.data()).ok() else {
        return;
    };
    let Some(event_id) = data
        .get(scope, v8str(scope, "eventId").into())
        .and_then(|value| service_worker_event_id_value(scope, value))
        .map(ServiceWorkerEventId::from_u64_for_worker)
    else {
        return;
    };
    service_worker_respond_with_lifetime_settled_for_event(scope, event_id);
}

fn service_worker_respond_with_lifetime_settled_for_event(
    scope: &mut v8::PinScope<'_, '_>,
    event_id: ServiceWorkerEventId,
) {
    let Some(state) = get_worker_state(scope) else {
        return;
    };
    {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) else {
            return;
        };
        pending.pending_wait_until_count = pending.pending_wait_until_count.saturating_sub(1);
    }
    maybe_send_service_worker_fetch_completion(&state, event_id, scope);
}

fn service_worker_fetch_response_from_materialized(
    head: MaterializedResponseHead,
    body: Vec<u8>,
) -> ServiceWorkerFetchResponse {
    let response = head.with_body(body);
    ServiceWorkerFetchResponse {
        final_url: response.final_url,
        response_type: response.response_type,
        redirected: response.redirected,
        status: response.status,
        status_text: response.status_text,
        headers: response.headers,
        body: response.body,
    }
}

fn service_worker_fetch_response_head_from_materialized(
    head: &MaterializedResponseHead,
) -> MaterializedServiceWorkerFetchResponseHead {
    MaterializedServiceWorkerFetchResponseHead {
        final_url: head.final_url.clone(),
        response_type: head.response_type.clone(),
        redirected: head.redirected,
        status: head.status,
        headers: head.headers.clone(),
    }
}

fn send_service_worker_fetch_stream_started(
    scope: &mut v8::PinScope<'_, '_>,
    event_id: ServiceWorkerEventId,
    body_source_id: NetworkBodySourceId,
    response_head: MaterializedServiceWorkerFetchResponseHead,
) {
    let Some(state) = get_worker_state(scope) else {
        return;
    };
    let Some((parent_tx, version_id, run)) = ({
        let state = state.borrow();
        state
            .pending_service_worker_fetch_events
            .get(&event_id)
            .map(|pending| {
                (
                    state.parent_tx.clone(),
                    pending.completion.owner.version_id(),
                    pending.completion.owner.cloned_run_identity(),
                )
            })
    }) else {
        return;
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerFetchStreamStarted(
        ServiceWorkerFetchStreamStarted {
            event_id,
            owner: crate::service_worker_runtime::ServiceWorkerRunOwner::new(version_id, run),
            body_source_id,
            response_head,
        },
    ));
}

fn service_worker_respond_with_pending_body<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_id: ServiceWorkerEventId,
    head: MaterializedResponseHead,
    promise: v8::Local<'s, v8::Promise>,
    stream_cancel_handle: Option<(NetworkBodySourceId, v8::Global<v8::Object>)>,
) -> bool {
    let Some(on_fulfilled) = build_service_worker_respond_with_body_callback(
        scope,
        event_id,
        service_worker_respond_with_body_fulfilled_callback,
    ) else {
        return false;
    };
    let Some(on_rejected) = build_service_worker_respond_with_body_callback(
        scope,
        event_id,
        service_worker_respond_with_body_rejected_callback,
    ) else {
        return false;
    };
    let Some(state) = get_worker_state(scope) else {
        return true;
    };
    {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) else {
            return true;
        };
        pending.pending_respond_with_response = Some(head);
        if let Some((body_source_id, cancel_handle)) = stream_cancel_handle {
            pending.pending_respond_with_stream_body_source_id = Some(body_source_id);
            pending.pending_respond_with_stream_cancel_handle = Some(cancel_handle);
        } else {
            pending.pending_respond_with_stream_body_source_id = None;
            pending.pending_respond_with_stream_cancel_handle = None;
        }
    }
    if promise.then2(scope, on_fulfilled, on_rejected).is_some() {
        return true;
    }
    if let Some(state) = get_worker_state(scope)
        && let Some(pending) = state
            .borrow_mut()
            .pending_service_worker_fetch_events
            .get_mut(&event_id)
    {
        pending.pending_respond_with_response = None;
        pending.pending_respond_with_stream_body_source_id = None;
        pending.pending_respond_with_stream_cancel_handle = None;
    }
    false
}

fn cancel_service_worker_fetch_stream_in_context(
    scope: &mut v8::PinScope<'_, '_>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
    body_source_id: NetworkBodySourceId,
) {
    let cancel_handle = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) else {
            return;
        };
        if pending.pending_respond_with_stream_body_source_id != Some(body_source_id) {
            return;
        }
        pending.pending_respond_with_stream_body_source_id = None;
        pending.pending_respond_with_stream_cancel_handle.take()
    };
    let Some(cancel_handle) = cancel_handle else {
        return;
    };
    let stream = v8::Local::new(scope, &cancel_handle);
    let reason = "The operation was aborted.";
    let reason_value: v8::Local<'_, v8::Value> = match v8_string(scope, reason) {
        Some(reason) => reason.into(),
        None => v8::undefined(scope).into(),
    };
    crate::context_bootstrap::cancel_readable_stream(scope, stream, reason_value);
    service_worker_respond_with_body_settled_for_event(
        scope,
        event_id,
        Err(format!(
            "FetchEvent.respondWith stream body was canceled: {reason}"
        )),
    );
}

fn abort_service_worker_fetch_request_signal_in_context(
    scope: &mut v8::PinScope<'_, '_>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
    reason_payload: Option<V8StructuredClonePayload>,
) {
    let Some(signal_id) = state
        .borrow()
        .pending_service_worker_fetch_events
        .get(&event_id)
        .and_then(|pending| pending.request_signal_id)
    else {
        return;
    };
    let reason = reason_payload
        .as_ref()
        .and_then(|payload| {
            structured_deserialize_value_for_message_event(scope, payload).map(|(value, _)| value)
        })
        .unwrap_or_else(|| worker_abort_error_value(scope));
    abort_worker_signal_by_id(scope, signal_id, reason);
}

