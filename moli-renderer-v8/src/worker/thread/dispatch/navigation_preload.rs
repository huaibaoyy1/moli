pub(super) fn start_service_worker_navigation_preload_response(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    started: ServiceWorkerNavigationPreloadResponseStarted,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    start_service_worker_navigation_preload_response_in_context(scope, state, started);
}

fn start_service_worker_navigation_preload_response_in_context(
    scope: &mut v8::PinScope<'_, '_>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    started: ServiceWorkerNavigationPreloadResponseStarted,
) {
    let Some(resolver) = ({
        let mut state = state.borrow_mut();
        let Some(preload) = state
            .pending_service_worker_navigation_preloads
            .get_mut(&started.event_id)
        else {
            return;
        };
        if preload.owner != started.owner || preload.body_source_id.is_some() {
            return;
        }
        preload.body_source_id = Some(started.body_source_id);
        preload.resolver.take()
    }) else {
        return;
    };

    let head = moli_fetch::ResponseHead {
        final_url: started
            .response_head
            .final_url
            .clone()
            .unwrap_or_else(|| started.request_url.clone()),
        status: started.response_head.status,
        headers: started.response_head.headers.clone(),
        request_cookie_report: None,
        cookie_set_reports: Vec::new(),
        redirected: started.response_head.redirected,
        redirect_chain: Vec::new(),
        from_cache: false,
        negotiated_http_version: None,
    };
    let response_object = build_navigation_preload_response_object_from_stream_for_request_mode(
        scope,
        &started.request_url,
        crate::network_host::FetchResponseRequest {
            method: &started.request_method,
            mode: started.request_mode,
        },
        head,
        started.body_source_id,
    );
    let resolver = v8::Local::new(scope, resolver);
    let _ = resolver.resolve(scope, response_object.into());
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn enqueue_service_worker_navigation_preload_stream_chunk(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    chunk: ServiceWorkerNavigationPreloadStreamChunk,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    if !service_worker_navigation_preload_chunk_matches_pending_event(state, &chunk) {
        return;
    }
    enqueue_pending_network_body_chunk(scope, chunk.body_source_id, chunk.bytes);
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

fn service_worker_navigation_preload_chunk_matches_pending_event(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    chunk: &ServiceWorkerNavigationPreloadStreamChunk,
) -> bool {
    state
        .borrow()
        .pending_service_worker_navigation_preloads
        .get(&chunk.event_id)
        .is_some_and(|preload| preload.body_source_id == Some(chunk.body_source_id))
}

pub(super) fn finish_service_worker_navigation_preload_stream(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    finished: ServiceWorkerNavigationPreloadStreamFinished,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    if !service_worker_navigation_preload_finish_matches_pending_event(state, &finished) {
        return;
    }
    match finished.result {
        Ok(()) => {
            close_pending_network_body_stream(scope, finished.body_source_id);
        }
        Err(message) => {
            let reason = v8_string(scope, &message)
                .map(|message| moli_v8_util::type_error(scope, message))
                .unwrap_or_else(|| v8::undefined(scope).into());
            error_pending_network_body_stream_with_reason(
                scope,
                finished.body_source_id,
                message,
                reason,
            );
        }
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    state
        .borrow_mut()
        .pending_service_worker_navigation_preloads
        .remove(&finished.event_id);
}

fn service_worker_navigation_preload_finish_matches_pending_event(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    finished: &ServiceWorkerNavigationPreloadStreamFinished,
) -> bool {
    let state = state.borrow();
    let Some(preload) = state
        .pending_service_worker_navigation_preloads
        .get(&finished.event_id)
    else {
        return false;
    };
    if preload.owner != finished.owner || preload.body_source_id != Some(finished.body_source_id) {
        return false;
    }
    true
}

pub(super) fn fail_service_worker_navigation_preload_response(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    failure: ServiceWorkerNavigationPreloadFailure,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    fail_service_worker_navigation_preload_response_in_context(scope, state, failure);
}

fn fail_service_worker_navigation_preload_response_in_context(
    scope: &mut v8::PinScope<'_, '_>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    failure: ServiceWorkerNavigationPreloadFailure,
) {
    let Some(resolver) = ({
        let mut state = state.borrow_mut();
        let Some(preload) = state
            .pending_service_worker_navigation_preloads
            .get_mut(&failure.event_id)
        else {
            return;
        };
        if preload.owner != failure.owner {
            return;
        }
        preload.resolver.take()
    }) else {
        return;
    };
    let resolver = v8::Local::new(scope, resolver);
    let reason =
        crate::context_bootstrap::new_dom_exception_value(scope, &failure.message, "NetworkError");
    let _ = resolver.reject(scope, reason);
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    state
        .borrow_mut()
        .pending_service_worker_navigation_preloads
        .remove(&failure.event_id);
}

fn build_service_worker_respond_with_stream_chunk_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_id: ServiceWorkerEventId,
    body_source_id: NetworkBodySourceId,
) -> Option<v8::Local<'s, v8::Function>> {
    let data = ServiceWorkerRespondWithStreamChunkCallbackDataDeclaration {
        event_id: v8::BigInt::new_from_u64(scope, event_id.as_u64()),
        body_source_id: v8::BigInt::new_from_u64(scope, body_source_id),
    }
    .bind(scope)
    .ok()?;
    v8::Function::builder(service_worker_respond_with_stream_chunk_callback)
        .data(data.into())
        .build(scope)
}

fn service_worker_respond_with_stream_chunk_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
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
    let Some(body_source_id) = data
        .get(scope, v8str(scope, "bodySourceId").into())
        .and_then(|value| service_worker_event_id_value(scope, value))
    else {
        return;
    };
    let Some(state) = get_worker_state(scope) else {
        return;
    };
    if !service_worker_stream_chunk_matches_pending_event(&state, event_id, body_source_id) {
        return;
    }
    let Some(bytes) = crate::blob::buffer_source_bytes_from_value(scope, args.get(0)) else {
        throw_type_error(scope, "ReadableStream body chunk bytes are unavailable.");
        return;
    };
    let parent_tx = state.borrow().parent_tx.clone();
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerFetchStreamChunk(
        ServiceWorkerFetchStreamChunk {
            event_id,
            body_source_id,
            bytes,
        },
    ));
}

fn service_worker_stream_chunk_matches_pending_event(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
    body_source_id: NetworkBodySourceId,
) -> bool {
    state
        .borrow()
        .pending_service_worker_fetch_events
        .get(&event_id)
        .is_some_and(|pending| {
            pending.pending_respond_with_stream_body_source_id == Some(body_source_id)
        })
}

fn build_service_worker_respond_with_body_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_id: ServiceWorkerEventId,
    callback: impl v8::MapFnTo<v8::FunctionCallback>,
) -> Option<v8::Local<'s, v8::Function>> {
    let data = ServiceWorkerRespondWithBodyCallbackDataDeclaration {
        event_id: v8::BigInt::new_from_u64(scope, event_id.as_u64()),
    }
    .bind(scope)
    .ok()?;
    v8::Function::builder(callback)
        .data(data.into())
        .build(scope)
}

fn service_worker_respond_with_body_fulfilled_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(event_id) = service_worker_respond_with_body_callback_event_id(scope, &args) else {
        return;
    };
    let body = materialized_body_bytes_from_value(scope, args.get(0))
        .map_err(|error| format!("FetchEvent.respondWith {error}"));
    service_worker_respond_with_body_settled_for_event(scope, event_id, body);
}

fn service_worker_respond_with_body_rejected_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(event_id) = service_worker_respond_with_body_callback_event_id(scope, &args) else {
        return;
    };
    let reason = js_value_error_string(scope, args.get(0));
    service_worker_respond_with_body_settled_for_event(
        scope,
        event_id,
        Err(format!(
            "FetchEvent.respondWith failed to materialize Response body: {reason}"
        )),
    );
}

fn service_worker_respond_with_body_callback_event_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<ServiceWorkerEventId> {
    v8::Local::<v8::Object>::try_from(args.data())
        .ok()
        .and_then(|data| {
            data.get(scope, v8str(scope, "eventId").into())
                .and_then(|value| service_worker_event_id_value(scope, value))
        })
        .map(ServiceWorkerEventId::from_u64_for_worker)
}

fn service_worker_respond_with_body_settled_for_event(
    scope: &mut v8::PinScope<'_, '_>,
    event_id: ServiceWorkerEventId,
    body: Result<Vec<u8>, String>,
) {
    let Some(state) = get_worker_state(scope) else {
        return;
    };
    let handled_settled = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) else {
            return;
        };
        let result = match body {
            Ok(body) => {
                let Some(head) = pending.pending_respond_with_response.take() else {
                    return;
                };
                pending.pending_respond_with_stream_body_source_id = None;
                pending.pending_respond_with_stream_cancel_handle = None;
                ServiceWorkerFetchResult::Response(service_worker_fetch_response_from_materialized(
                    head, body,
                ))
            }
            Err(error) => {
                pending.pending_respond_with_response = None;
                pending.pending_respond_with_stream_body_source_id = None;
                pending.pending_respond_with_stream_cancel_handle = None;
                ServiceWorkerFetchResult::Failure(error)
            }
        };
        pending.pending_respond_with = false;
        pending.completion.result = result;
        settle_service_worker_fetch_handled_for_pending(scope, pending)
    };
    if handled_settled {
        perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    }
    maybe_send_service_worker_fetch_completion(&state, event_id, scope);
}

fn service_worker_respond_with_settled_for_event(
    scope: &mut v8::PinScope<'_, '_>,
    event_id: ServiceWorkerEventId,
    result: ServiceWorkerFetchResult,
) {
    let Some(state) = get_worker_state(scope) else {
        return;
    };
    let handled_settled = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) else {
            return;
        };
        pending.pending_respond_with_response = None;
        pending.pending_respond_with_stream_body_source_id = None;
        pending.pending_respond_with_stream_cancel_handle = None;
        pending.pending_respond_with = false;
        pending.completion.result = result;
        settle_service_worker_fetch_handled_for_pending(scope, pending)
    };
    if handled_settled {
        perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    }
    maybe_send_service_worker_fetch_completion(&state, event_id, scope);
}

fn settle_service_worker_fetch_handled_for_pending(
    scope: &mut v8::PinScope<'_, '_>,
    pending: &mut PendingServiceWorkerFetchEvent,
) -> bool {
    let Some(resolver) = pending.handled_resolver.take() else {
        return false;
    };
    let resolver = v8::Local::new(scope, resolver);
    match &pending.completion.result {
        ServiceWorkerFetchResult::Response(_) | ServiceWorkerFetchResult::Fallback => {
            let value = v8::undefined(scope);
            let _ = resolver.resolve(scope, value.into());
        }
        ServiceWorkerFetchResult::Failure(message) => {
            let message = service_worker_fetch_network_error_message(&pending.request_url, message);
            let reason = crate::context_bootstrap::new_dom_exception_value(scope, &message, "NetworkError");
            let _ = resolver.reject(scope, reason);
        }
    }
    true
}

/// 把内部失败原因转成 `FetchEvent.handled` 对页面可见的文案（Chrome 154 实测）。
///
/// `failure` 是内部诊断文字，主线程按它分类，因此只在这里转换；未单独实测的原因一律按“承诺被拒绝”表述。
fn service_worker_fetch_network_error_message(request_url: &str, failure: &str) -> String {
    let reason = match failure {
        "FetchEvent was canceled without respondWith()." => "preventDefault() was called without calling respondWith().",
        "FetchEvent.respondWith rejected an error Response." => "the promise was resolved with an error response object.",
        // Chrome 里已开始读取的正文同样报“已锁定”。
        "FetchEvent.respondWith rejected a Response whose body is locked." | "FetchEvent.respondWith rejected a Response whose body is already used." => "a Response whose \"body\" is locked cannot be used to respond to a request.",
        _ => "the promise was rejected.",
    };
    format!("The FetchEvent for \"{request_url}\" resulted in a network error response: {reason}")
}

fn resolve_service_worker_fetch_handled_for_event(
    scope: &mut v8::PinScope<'_, '_>,
    event_id: ServiceWorkerEventId,
) {
    let Some(state) = get_worker_state(scope) else {
        return;
    };
    let handled_settled = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) else {
            return;
        };
        let Some(resolver) = pending.handled_resolver.take() else {
            return;
        };
        let resolver = v8::Local::new(scope, resolver);
        let value = v8::undefined(scope);
        let _ = resolver.resolve(scope, value.into());
        true
    };
    if handled_settled {
        perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    }
}

fn settle_service_worker_fetch_handled_after_dispatch(
    scope: &mut v8::PinScope<'_, '_>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let handled_settled = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) else {
            return;
        };
        if !pending.dispatch_finished || pending.pending_respond_with {
            return;
        }
        settle_service_worker_fetch_handled_for_pending(scope, pending)
    };
    if handled_settled {
        perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    }
}

fn js_value_error_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> String {
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown rejection".to_owned())
}

fn mark_service_worker_lifecycle_dispatch_finished(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let mut state = state.borrow_mut();
    if let Some(pending) = state
        .pending_service_worker_lifecycle_events
        .get_mut(&event_id)
    {
        pending.dispatch_finished = true;
    }
}

fn mark_service_worker_fetch_dispatch_finished(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let mut state = state.borrow_mut();
    if let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) {
        pending.dispatch_finished = true;
    }
}

fn mark_service_worker_fetch_default_prevented(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let mut state = state.borrow_mut();
    if let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id)
        && !pending.respond_with_called
    {
        pending.completion.result = ServiceWorkerFetchResult::Failure(
            "FetchEvent was canceled without respondWith().".to_owned(),
        );
    }
}

fn mark_service_worker_message_dispatch_finished(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let mut state = state.borrow_mut();
    if let Some(pending) = state
        .pending_service_worker_message_events
        .get_mut(&event_id)
    {
        pending.dispatch_finished = true;
    }
}

fn mark_service_worker_notification_dispatch_finished(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let mut state = state.borrow_mut();
    if let Some(pending) = state
        .pending_service_worker_notification_events
        .get_mut(&event_id)
    {
        pending.dispatch_finished = true;
    }
}

fn mark_service_worker_push_dispatch_finished(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let mut state = state.borrow_mut();
    if let Some(pending) = state.pending_service_worker_push_events.get_mut(&event_id) {
        pending.dispatch_finished = true;
    }
}

fn mark_service_worker_sync_dispatch_finished(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let mut state = state.borrow_mut();
    if let Some(pending) = state.pending_service_worker_sync_events.get_mut(&event_id) {
        pending.dispatch_finished = true;
    }
}

fn mark_service_worker_periodic_sync_dispatch_finished(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let mut state = state.borrow_mut();
    if let Some(pending) = state
        .pending_service_worker_periodic_sync_events
        .get_mut(&event_id)
    {
        pending.dispatch_finished = true;
    }
}

fn maybe_send_service_worker_lifecycle_completion(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let (parent_tx, completion) = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_lifecycle_events.get(&event_id) else {
            return;
        };
        if !pending.dispatch_finished || pending.pending_wait_until_count > 0 {
            return;
        }
        let completion = pending.completion.clone();
        state
            .pending_service_worker_lifecycle_events
            .remove(&event_id);
        (state.parent_tx.clone(), completion)
    };
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerLifecycleCompleted(
        completion,
    ));
}

fn maybe_send_service_worker_fetch_completion(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
    scope: &mut v8::PinScope<'_, '_>,
) {
    let (parent_tx, completion, handled_settled) = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_fetch_events.get_mut(&event_id) else {
            return;
        };
        if !pending.dispatch_finished
            || pending.pending_respond_with
            || pending.pending_wait_until_count > 0
        {
            return;
        }
        let handled_settled = settle_service_worker_fetch_handled_for_pending(scope, pending);
        let completion = pending.completion.clone();
        state.pending_service_worker_fetch_events.remove(&event_id);
        (state.parent_tx.clone(), completion, handled_settled)
    };
    if handled_settled {
        perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    }
    let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerFetchCompleted(
        completion,
    ));
}

fn maybe_send_service_worker_message_completion(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let (parent_tx, completion) = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_message_events.get(&event_id) else {
            return;
        };
        if !pending.dispatch_finished || pending.pending_wait_until_count > 0 {
            return;
        }
        let completion = pending.completion.clone();
        let window_interaction_allowed = pending.window_interaction_allowed;
        state
            .pending_service_worker_message_events
            .remove(&event_id);
        if window_interaction_allowed {
            state.service_worker_window_interaction_allowed_count = state
                .service_worker_window_interaction_allowed_count
                .saturating_sub(1);
        }
        (state.parent_tx.clone(), completion)
    };
    let message = WorkerToParentMessage::ServiceWorkerMessageCompleted(completion);
    let _ = parent_tx.send(message);
}

fn maybe_send_service_worker_notification_completion(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let (parent_tx, completion) = {
        let mut state = state.borrow_mut();
        let Some(pending) = state
            .pending_service_worker_notification_events
            .get(&event_id)
        else {
            return;
        };
        if !pending.dispatch_finished || pending.pending_wait_until_count > 0 {
            return;
        }
        let completion = pending.completion.clone();
        let window_interaction_allowed = pending.window_interaction_allowed;
        state
            .pending_service_worker_notification_events
            .remove(&event_id);
        if window_interaction_allowed {
            state.service_worker_window_interaction_allowed_count = state
                .service_worker_window_interaction_allowed_count
                .saturating_sub(1);
        }
        (state.parent_tx.clone(), completion)
    };
    let message = WorkerToParentMessage::ServiceWorkerNotificationCompleted(completion);
    let _ = parent_tx.send(message);
}

fn maybe_send_service_worker_push_completion(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let (parent_tx, completion) = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_push_events.get(&event_id) else {
            return;
        };
        if !pending.dispatch_finished || pending.pending_wait_until_count > 0 {
            return;
        }
        let completion = pending.completion.clone();
        state.pending_service_worker_push_events.remove(&event_id);
        (state.parent_tx.clone(), completion)
    };
    let message = WorkerToParentMessage::ServiceWorkerPushCompleted(completion);
    let _ = parent_tx.send(message);
}

fn maybe_send_service_worker_sync_completion(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let (parent_tx, completion) = {
        let mut state = state.borrow_mut();
        let Some(pending) = state.pending_service_worker_sync_events.get(&event_id) else {
            return;
        };
        if !pending.dispatch_finished || pending.pending_wait_until_count > 0 {
            return;
        }
        let completion = pending.completion.clone();
        state.pending_service_worker_sync_events.remove(&event_id);
        (state.parent_tx.clone(), completion)
    };
    let message = WorkerToParentMessage::ServiceWorkerSyncCompleted(completion);
    let _ = parent_tx.send(message);
}

fn maybe_send_service_worker_periodic_sync_completion(
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
) {
    let (parent_tx, completion) = {
        let mut state = state.borrow_mut();
        let Some(pending) = state
            .pending_service_worker_periodic_sync_events
            .get(&event_id)
        else {
            return;
        };
        if !pending.dispatch_finished || pending.pending_wait_until_count > 0 {
            return;
        }
        let completion = pending.completion.clone();
        state
            .pending_service_worker_periodic_sync_events
            .remove(&event_id);
        (state.parent_tx.clone(), completion)
    };
    let message = WorkerToParentMessage::ServiceWorkerPeriodicSyncCompleted(completion);
    let _ = parent_tx.send(message);
}

