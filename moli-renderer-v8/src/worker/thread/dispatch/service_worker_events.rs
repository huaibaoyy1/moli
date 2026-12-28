pub(super) fn dispatch_service_worker_lifecycle_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerLifecycleEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    let global = ctx.global(scope);
    dispatch_service_worker_lifecycle_event_in_context(
        scope, global, state, event, parent_tx, script_url,
    );
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn dispatch_service_worker_fetch_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerFetchEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    let global = ctx.global(scope);
    dispatch_service_worker_fetch_event_in_context(
        scope, global, state, event, parent_tx, script_url,
    );
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn cancel_service_worker_fetch_stream(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
    body_source_id: NetworkBodySourceId,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    cancel_service_worker_fetch_stream_in_context(scope, state, event_id, body_source_id);
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn abort_service_worker_fetch_request_signal(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event_id: ServiceWorkerEventId,
    reason: Option<V8StructuredClonePayload>,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    abort_service_worker_fetch_request_signal_in_context(scope, state, event_id, reason);
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn dispatch_service_worker_message_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerMessageEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    let global = ctx.global(scope);
    dispatch_service_worker_message_event_in_context(
        scope, global, state, event, parent_tx, script_url,
    );
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn dispatch_service_worker_controller_change_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    dispatch_service_worker_controller_change(scope, crate::native_bridge::OwnerDispatchScope::Top);
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn dispatch_service_worker_notification_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerNotificationEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    let global = ctx.global(scope);
    dispatch_service_worker_notification_event_in_context(
        scope, global, state, event, parent_tx, script_url,
    );
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn dispatch_service_worker_push_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerPushEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    let global = ctx.global(scope);
    dispatch_service_worker_push_event_in_context(
        scope, global, state, event, parent_tx, script_url,
    );
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn dispatch_service_worker_sync_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerSyncEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    let global = ctx.global(scope);
    dispatch_service_worker_sync_event_in_context(
        scope, global, state, event, parent_tx, script_url,
    );
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn dispatch_service_worker_periodic_sync_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerPeriodicSyncEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    let global = ctx.global(scope);
    dispatch_service_worker_periodic_sync_event_in_context(
        scope, global, state, event, parent_tx, script_url,
    );
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

fn dispatch_service_worker_lifecycle_event_in_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerLifecycleEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let event_object = new_service_worker_lifecycle_event(scope, event.kind);
    set_service_worker_event_id(scope, event_object, event.event_id);
    set_event_dispatch_fields(scope, global, event_object);
    {
        let mut state = state.borrow_mut();
        state.pending_service_worker_lifecycle_events.insert(
            event.event_id,
            PendingServiceWorkerLifecycleEvent {
                completion: ServiceWorkerLifecycleCompletion {
                    event_id: event.event_id,
                    owner: event.owner.clone(),
                    kind: event.kind,
                    result: Ok(()),
                },
                pending_wait_until_count: 0,
                dispatch_finished: false,
            },
        );
    }

    let event_type = event.kind.as_str();
    let listeners = simple_object_event_listeners_snapshot(
        scope,
        global,
        WORKER_GLOBAL_LISTENERS_SLOT,
        event_type,
    );
    for listener in &listeners {
        if let Err(error) = invoke_worker_listener(
            scope,
            listener,
            global,
            event_object,
            event_type,
            "ServiceWorkerGlobalScope lifecycle listener",
        ) {
            let (report, exception) = *error;
            let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
            dispatch_worker_exception(
                scope,
                global,
                report,
                exception,
                WorkerParentErrorEventKind::ErrorEvent,
                parent_tx,
                script_url,
            );
        }
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    clear_event_dispatch_fields(scope, event_object);
    mark_service_worker_lifecycle_dispatch_finished(state, event.event_id);
    maybe_send_service_worker_lifecycle_completion(state, event.event_id);
}

fn dispatch_service_worker_fetch_event_in_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerFetchEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let Some((request, request_signal_id)) =
        new_service_worker_fetch_request(scope, &event)
    else {
        let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerFetchCompleted(
            ServiceWorkerFetchCompletion {
                event_id: event.event_id,
                owner: event.owner.clone(),
                result: ServiceWorkerFetchResult::Failure(
                    "failed to construct service worker FetchEvent request".to_owned(),
                ),
            },
        ));
        return;
    };
    let Some(handled_resolver) = v8::PromiseResolver::new(scope) else {
        let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerFetchCompleted(
            ServiceWorkerFetchCompletion {
                event_id: event.event_id,
                owner: event.owner.clone(),
                result: ServiceWorkerFetchResult::Failure(
                    "failed to construct service worker FetchEvent.handled promise".to_owned(),
                ),
            },
        ));
        return;
    };
    let handled = handled_resolver.get_promise(scope);
    let Some((preload_response, preload_response_resolver)) =
        new_service_worker_preload_response_promise(scope, event.navigation_preload_sent)
    else {
        let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerFetchCompleted(
            ServiceWorkerFetchCompletion {
                event_id: event.event_id,
                owner: event.owner.clone(),
                result: ServiceWorkerFetchResult::Failure(
                    "failed to construct service worker FetchEvent.preloadResponse promise"
                        .to_owned(),
                ),
            },
        ));
        return;
    };
    let event_object =
        new_service_worker_fetch_event(scope, &event, request, handled, preload_response);
    set_service_worker_fetch_event_id(scope, event_object, event.event_id);
    set_event_dispatch_fields(scope, global, event_object);
    {
        let mut state = state.borrow_mut();
        let mut pending = PendingServiceWorkerFetchEvent::fallback(
            ServiceWorkerFetchCompletion {
                event_id: event.event_id,
                owner: event.owner.clone(),
                result: ServiceWorkerFetchResult::Fallback,
            },
            event.request.url.to_string(),
            event.request.request_mode,
            event.request.destination,
        );
        pending.handled_resolver = Some(v8::Global::new(scope, handled_resolver));
        if event.navigation_preload_sent {
            state.pending_service_worker_navigation_preloads.insert(
                event.event_id,
                PendingServiceWorkerNavigationPreload {
                    owner: event.owner.clone(),
                    _promise: v8::Global::new(scope, preload_response),
                    resolver: Some(v8::Global::new(scope, preload_response_resolver)),
                    body_source_id: None,
                },
            );
        }
        pending.request_signal_id = request_signal_id;
        state
            .pending_service_worker_fetch_events
            .insert(event.event_id, pending);
    }

    let listeners = simple_object_event_listeners_snapshot(
        scope,
        global,
        WORKER_GLOBAL_LISTENERS_SLOT,
        "fetch",
    );
    for listener in &listeners {
        if let Err(error) = invoke_worker_listener(
            scope,
            listener,
            global,
            event_object,
            "fetch",
            "ServiceWorkerGlobalScope fetch listener",
        ) {
            let (report, exception) = *error;
            let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
            dispatch_worker_exception(
                scope,
                global,
                report,
                exception,
                WorkerParentErrorEventKind::ErrorEvent,
                parent_tx,
                script_url,
            );
        }
        if event_stop_immediate_propagation(scope, event_object) {
            break;
        }
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    let default_prevented_without_response =
        event_bool_property(scope, event_object, "defaultPrevented");
    if default_prevented_without_response {
        mark_service_worker_fetch_default_prevented(state, event.event_id);
    }
    clear_event_dispatch_fields(scope, event_object);
    mark_service_worker_fetch_dispatch_finished(state, event.event_id);
    settle_service_worker_fetch_handled_after_dispatch(scope, state, event.event_id);
    maybe_send_service_worker_fetch_completion(state, event.event_id, scope);
}

fn dispatch_service_worker_message_event_in_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerMessageEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let (event_type, event_object) = new_service_worker_message_event(scope, &event)
        .unwrap_or_else(|| {
            (
                "messageerror",
                new_service_worker_messageerror_event(scope, &event),
            )
        });
    set_service_worker_message_event_id(scope, event_object, event.event_id);
    set_event_dispatch_fields(scope, global, event_object);
    {
        let mut state = state.borrow_mut();
        state.pending_service_worker_message_events.insert(
            event.event_id,
            PendingServiceWorkerMessageEvent {
                completion: ServiceWorkerMessageCompletion {
                    event_id: event.event_id,
                    owner: event.owner.clone(),
                    result: Ok(()),
                },
                pending_wait_until_count: 0,
                dispatch_finished: false,
                window_interaction_allowed: event.window_interaction_allowed,
            },
        );
        if event.window_interaction_allowed {
            state.service_worker_window_interaction_allowed_count = state
                .service_worker_window_interaction_allowed_count
                .saturating_add(1);
        }
    }

    let listeners = simple_object_event_listeners_snapshot(
        scope,
        global,
        WORKER_GLOBAL_LISTENERS_SLOT,
        event_type,
    );
    for listener in &listeners {
        if let Err(error) = invoke_worker_listener(
            scope,
            listener,
            global,
            event_object,
            event_type,
            "ServiceWorkerGlobalScope message listener",
        ) {
            let (report, exception) = *error;
            let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
            dispatch_worker_exception(
                scope,
                global,
                report,
                exception,
                WorkerParentErrorEventKind::ErrorEvent,
                parent_tx,
                script_url,
            );
        }
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    clear_event_dispatch_fields(scope, event_object);
    mark_service_worker_message_dispatch_finished(state, event.event_id);
    maybe_send_service_worker_message_completion(state, event.event_id);
}

fn dispatch_service_worker_notification_event_in_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerNotificationEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let Some(event_object) = new_service_worker_notification_event(scope, global, &event) else {
        let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerNotificationCompleted(
            ServiceWorkerNotificationCompletion {
                event_id: event.event_id,
                owner: event.owner.clone(),
                result: Err("failed to construct service worker notification event".to_owned()),
            },
        ));
        return;
    };
    set_service_worker_notification_event_id(scope, event_object, event.event_id);
    set_event_dispatch_fields(scope, global, event_object);
    {
        let mut state = state.borrow_mut();
        let window_interaction_allowed = event.kind.grants_window_interaction();
        state.pending_service_worker_notification_events.insert(
            event.event_id,
            PendingServiceWorkerNotificationEvent {
                completion: ServiceWorkerNotificationCompletion {
                    event_id: event.event_id,
                    owner: event.owner.clone(),
                    result: Ok(()),
                },
                pending_wait_until_count: 0,
                dispatch_finished: false,
                window_interaction_allowed,
            },
        );
        if window_interaction_allowed {
            state.service_worker_window_interaction_allowed_count = state
                .service_worker_window_interaction_allowed_count
                .saturating_add(1);
        }
    }

    let event_type = event.kind.as_str();
    let listeners = simple_object_event_listeners_snapshot(
        scope,
        global,
        WORKER_GLOBAL_LISTENERS_SLOT,
        event_type,
    );
    for listener in &listeners {
        if let Err(error) = invoke_worker_listener(
            scope,
            listener,
            global,
            event_object,
            event_type,
            "ServiceWorkerGlobalScope notification listener",
        ) {
            let (report, exception) = *error;
            let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
            dispatch_worker_exception(
                scope,
                global,
                report,
                exception,
                WorkerParentErrorEventKind::ErrorEvent,
                parent_tx,
                script_url,
            );
        }
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    clear_event_dispatch_fields(scope, event_object);
    mark_service_worker_notification_dispatch_finished(state, event.event_id);
    maybe_send_service_worker_notification_completion(state, event.event_id);
}

fn dispatch_service_worker_push_event_in_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerPushEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let Some(event_object) = new_service_worker_push_event(scope, &event) else {
        let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerPushCompleted(
            ServiceWorkerPushCompletion {
                event_id: event.event_id,
                owner: event.owner.clone(),
                result: Err("failed to construct service worker push event".to_owned()),
            },
        ));
        return;
    };
    set_service_worker_push_event_id(scope, event_object, event.event_id);
    set_event_dispatch_fields(scope, global, event_object);
    {
        let mut state = state.borrow_mut();
        state.pending_service_worker_push_events.insert(
            event.event_id,
            PendingServiceWorkerPushEvent {
                completion: ServiceWorkerPushCompletion {
                    event_id: event.event_id,
                    owner: event.owner.clone(),
                    result: Ok(()),
                },
                pending_wait_until_count: 0,
                dispatch_finished: false,
            },
        );
    }

    let listeners =
        simple_object_event_listeners_snapshot(scope, global, WORKER_GLOBAL_LISTENERS_SLOT, "push");
    for listener in &listeners {
        if let Err(error) = invoke_worker_listener(
            scope,
            listener,
            global,
            event_object,
            "push",
            "ServiceWorkerGlobalScope push listener",
        ) {
            let (report, exception) = *error;
            let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
            dispatch_worker_exception(
                scope,
                global,
                report,
                exception,
                WorkerParentErrorEventKind::ErrorEvent,
                parent_tx,
                script_url,
            );
        }
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    clear_event_dispatch_fields(scope, event_object);
    mark_service_worker_push_dispatch_finished(state, event.event_id);
    maybe_send_service_worker_push_completion(state, event.event_id);
}

fn dispatch_service_worker_sync_event_in_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerSyncEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let Some(event_object) = new_service_worker_sync_event(scope, &event) else {
        let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerSyncCompleted(
            ServiceWorkerSyncCompletion {
                event_id: event.event_id,
                registration_id: event.registration_id,
                owner: event.owner.clone(),
                tag: event.tag,
                result: Err("failed to construct service worker sync event".to_owned()),
            },
        ));
        return;
    };
    set_service_worker_sync_event_id(scope, event_object, event.event_id);
    set_event_dispatch_fields(scope, global, event_object);
    {
        let mut state = state.borrow_mut();
        state.pending_service_worker_sync_events.insert(
            event.event_id,
            PendingServiceWorkerSyncEvent {
                completion: ServiceWorkerSyncCompletion {
                    event_id: event.event_id,
                    registration_id: event.registration_id,
                    owner: event.owner.clone(),
                    tag: event.tag.clone(),
                    result: Ok(()),
                },
                pending_wait_until_count: 0,
                dispatch_finished: false,
            },
        );
    }

    let listeners =
        simple_object_event_listeners_snapshot(scope, global, WORKER_GLOBAL_LISTENERS_SLOT, "sync");
    for listener in &listeners {
        if let Err(error) = invoke_worker_listener(
            scope,
            listener,
            global,
            event_object,
            "sync",
            "ServiceWorkerGlobalScope sync listener",
        ) {
            let (report, exception) = *error;
            let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
            dispatch_worker_exception(
                scope,
                global,
                report,
                exception,
                WorkerParentErrorEventKind::ErrorEvent,
                parent_tx,
                script_url,
            );
        }
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    clear_event_dispatch_fields(scope, event_object);
    mark_service_worker_sync_dispatch_finished(state, event.event_id);
    maybe_send_service_worker_sync_completion(state, event.event_id);
}

fn dispatch_service_worker_periodic_sync_event_in_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    state: &Rc<RefCell<super::WorkerGlobalState>>,
    event: ServiceWorkerPeriodicSyncEvent,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let Some(event_object) = new_service_worker_periodic_sync_event(scope, &event) else {
        let _ = parent_tx.send(WorkerToParentMessage::ServiceWorkerPeriodicSyncCompleted(
            ServiceWorkerPeriodicSyncCompletion {
                event_id: event.event_id,
                registration_id: event.registration_id,
                owner: event.owner.clone(),
                tag: event.tag,
                result: Err("failed to construct service worker periodic sync event".to_owned()),
            },
        ));
        return;
    };
    set_service_worker_periodic_sync_event_id(scope, event_object, event.event_id);
    set_event_dispatch_fields(scope, global, event_object);
    {
        let mut state = state.borrow_mut();
        state.pending_service_worker_periodic_sync_events.insert(
            event.event_id,
            PendingServiceWorkerPeriodicSyncEvent {
                completion: ServiceWorkerPeriodicSyncCompletion {
                    event_id: event.event_id,
                    registration_id: event.registration_id,
                    owner: event.owner.clone(),
                    tag: event.tag.clone(),
                    result: Ok(()),
                },
                pending_wait_until_count: 0,
                dispatch_finished: false,
            },
        );
    }

    let listeners = simple_object_event_listeners_snapshot(
        scope,
        global,
        WORKER_GLOBAL_LISTENERS_SLOT,
        "periodicsync",
    );
    for listener in &listeners {
        if let Err(error) = invoke_worker_listener(
            scope,
            listener,
            global,
            event_object,
            "periodicsync",
            "ServiceWorkerGlobalScope periodicsync listener",
        ) {
            let (report, exception) = *error;
            let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
            dispatch_worker_exception(
                scope,
                global,
                report,
                exception,
                WorkerParentErrorEventKind::ErrorEvent,
                parent_tx,
                script_url,
            );
        }
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    clear_event_dispatch_fields(scope, event_object);
    mark_service_worker_periodic_sync_dispatch_finished(state, event.event_id);
    maybe_send_service_worker_periodic_sync_completion(state, event.event_id);
}

fn new_service_worker_lifecycle_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    kind: ServiceWorkerLifecycleEventKind,
) -> v8::Local<'s, v8::Object> {
    // Chrome 派发的 install 事件是 InstallEvent，activate 仍是 ExtendableEvent。
    if matches!(kind, ServiceWorkerLifecycleEventKind::Install) {
        return new_service_worker_event_wrapper(scope, "InstallEvent", kind.as_str()).expect("intrinsic InstallEvent should initialize").1;
    }
    super::super::global_scope::new_service_worker_extendable_event(scope, kind.as_str())
        .expect("intrinsic ExtendableEvent should initialize")
}

fn new_service_worker_fetch_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: &ServiceWorkerFetchEvent,
    request: v8::Local<'s, v8::Object>,
    handled: v8::Local<'s, v8::Promise>,
    preload_response: v8::Local<'s, v8::Promise>,
) -> v8::Local<'s, v8::Object> {
    let client_id = v8::String::new(
        scope,
        &service_worker_exposed_client_id(event.request.client_id),
    )
    .unwrap_or_else(|| v8::String::empty(scope));
    let resulting_client_id = event
        .request
        .resulting_client_id
        .map(service_worker_exposed_client_id)
        .and_then(|client_id| v8::String::new(scope, &client_id))
        .unwrap_or_else(|| v8::String::empty(scope));
    let (state, wrapper) = new_service_worker_event_wrapper(scope, "FetchEvent", "fetch")
        .expect("native FetchEvent backing and prototype should initialize");
    set_private_value(scope, state, SERVICE_WORKER_EVENT_REQUEST_SLOT, request.into());
    set_private_value(scope, state, SERVICE_WORKER_EVENT_CLIENT_ID_SLOT, client_id.into());
    set_private_value(scope, state, SERVICE_WORKER_EVENT_RESULTING_CLIENT_ID_SLOT, resulting_client_id.into());
    set_private_value(scope, state, SERVICE_WORKER_EVENT_IS_RELOAD_SLOT, v8::Boolean::new(scope, event.request.is_reload).into());
    set_private_value(scope, state, SERVICE_WORKER_EVENT_HANDLED_SLOT, handled.into());
    set_private_value(scope, state, SERVICE_WORKER_EVENT_PRELOAD_RESPONSE_SLOT, preload_response.into());
    wrapper
}

fn new_service_worker_preload_response_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    navigation_preload_sent: bool,
) -> Option<(
    v8::Local<'s, v8::Promise>,
    v8::Local<'s, v8::PromiseResolver>,
)> {
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);
    if !navigation_preload_sent {
        let _ = resolver.resolve(scope, v8::undefined(scope).into());
    }
    Some((promise, resolver))
}

fn new_service_worker_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: &ServiceWorkerMessageEvent,
) -> Option<(&'static str, v8::Local<'s, v8::Object>)> {
    if !runtime_message_allowed_for_current_target(scope, &event.payload) {
        return None;
    }
    let (data, ports) = structured_deserialize_value_for_message_event(scope, &event.payload)?;
    Some((
        "message",
        new_service_worker_message_event_with_parts(scope, event, "message", data, ports),
    ))
}

fn new_service_worker_messageerror_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: &ServiceWorkerMessageEvent,
) -> v8::Local<'s, v8::Object> {
    let data = v8::null(scope).into();
    let ports = v8::Array::new(scope, 0);
    new_service_worker_message_event_with_parts(scope, event, "messageerror", data, ports)
}

fn new_service_worker_message_event_with_parts<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: &ServiceWorkerMessageEvent,
    event_type: &'static str,
    data: v8::Local<'s, v8::Value>,
    ports: v8::Local<'s, v8::Array>,
) -> v8::Local<'s, v8::Object> {
    let source = if let Some(source_client) = event.source_client_snapshot.as_ref() {
        super::super::global_scope::build_service_worker_client_object_from_snapshot(
            scope,
            source_client,
        )
        .map(v8::Local::into)
        .unwrap_or_else(|| v8::null(scope).into())
    } else if let Some(source_worker) = event.source_worker.as_ref() {
        super::super::global_scope::build_service_worker_global_service_worker(scope, source_worker)
            .map(v8::Local::into)
            .unwrap_or_else(|_| v8::null(scope).into())
    } else {
        event
            .source_client_id
            .map(|client_id| {
                let url = event
                    .source_client_url
                    .as_ref()
                    .map(|url| url.as_str())
                    .unwrap_or_default();
                super::super::global_scope::build_service_worker_client_object(
                    scope,
                    client_id,
                    &crate::runtime::service_worker_exposed_client_id(client_id),
                    url,
                    "window",
                    "top-level",
                    "visible",
                    false,
                )
                .map(v8::Local::into)
            })
            .unwrap_or_else(|| Some(v8::null(scope).into()))
            .unwrap_or_else(|| v8::null(scope).into())
    };
    new_service_worker_extendable_message_event_with_parts(
        scope,
        event_type,
        data,
        source,
        ports,
        &event.source_origin,
    )
    .expect("intrinsic ExtendableMessageEvent should initialize")
}

fn new_service_worker_extendable_message_event_with_parts<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &'static str,
    data: v8::Local<'s, v8::Value>,
    source: v8::Local<'s, v8::Value>,
    ports: v8::Local<'s, v8::Array>,
    origin: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let origin = v8_string(scope, origin)?;
    let last_event_id = v8::String::empty(scope);
    let init = ServiceWorkerExtendableMessageEventInitDeclaration::new(
        data,
        origin,
        last_event_id,
        source,
        ports,
    )
    .bind(scope)
    .ok()?;
    super::super::global_scope::new_service_worker_extendable_message_event(
        scope,
        event_type,
        init,
    )
}

fn new_service_worker_notification_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _global: v8::Local<'s, v8::Object>,
    event: &ServiceWorkerNotificationEvent,
) -> Option<v8::Local<'s, v8::Object>> {
    let snapshot = crate::runtime::ServiceWorkerNotificationSnapshot {
        id: event.notification_id,
        registration_id: event.registration_id,
        title: event.title.clone(),
        tag: event.tag.clone(),
        metadata: event.metadata.clone(),
        actions: event.actions.clone(),
        data: event.data.clone(),
    };
    let notification =
        crate::context_bootstrap::build_notification_object_from_snapshot(scope, &snapshot)?;
    let (state, wrapper) = new_service_worker_event_wrapper(scope, "NotificationEvent", event.kind.as_str())?;
    let action = v8_string(scope, &event.action).unwrap_or_else(|| v8::String::empty(scope));
    set_private_value(scope, state, SERVICE_WORKER_EVENT_NOTIFICATION_SLOT, notification.into());
    set_private_value(scope, state, SERVICE_WORKER_EVENT_ACTION_SLOT, action.into());
    let reply = v8::null(scope).into();
    set_private_value(scope, state, SERVICE_WORKER_EVENT_REPLY_SLOT, reply);
    Some(wrapper)
}

fn new_service_worker_push_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: &ServiceWorkerPushEvent,
) -> Option<v8::Local<'s, v8::Object>> {
    let data = event
        .data
        .as_deref()
        .map(|bytes| new_service_worker_push_message_data(scope, bytes).map(v8::Local::into))
        .unwrap_or_else(|| Some(v8::null(scope).into()))?;
    let (state, wrapper) = new_service_worker_event_wrapper(scope, "PushEvent", "push")?;
    set_private_value(scope, state, SERVICE_WORKER_EVENT_PUSH_DATA_SLOT, data);
    Some(wrapper)
}

fn new_service_worker_push_message_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bytes: &[u8],
) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = service_worker_push_message_data_prototype(scope)?;
    let object = v8::Object::new(scope);
    if object.set_prototype(scope, prototype.into()) != Some(true) {
        return None;
    }
    web_api_interfaces::PushMessageData::DESCRIPTOR.initialize(scope, object).ok()?;
    let buffer = array_buffer_from_bytes(scope, bytes.to_vec());
    set_private_value(
        scope,
        object,
        SERVICE_WORKER_PUSH_MESSAGE_DATA_BYTES_SLOT,
        buffer.into(),
    );
    Some(object)
}

fn push_message_data_bytes_from_this<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    this: v8::Local<'s, v8::Object>,
) -> Option<Vec<u8>> {
    let value = get_private_value(scope, this, SERVICE_WORKER_PUSH_MESSAGE_DATA_BYTES_SLOT)?;
    let buffer = v8::Local::<v8::ArrayBuffer>::try_from(value).ok()?;
    let view = v8::Uint8Array::new(scope, buffer, 0, buffer.byte_length())?;
    let mut bytes = vec![0; view.byte_length()];
    let written = view.copy_contents(&mut bytes);
    bytes.truncate(written);
    Some(bytes)
}

fn array_buffer_from_bytes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bytes: Vec<u8>,
) -> v8::Local<'s, v8::ArrayBuffer> {
    let backing_store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    v8::ArrayBuffer::with_backing_store(scope, &backing_store)
}

fn uint8_array_from_bytes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bytes: Vec<u8>,
) -> Option<v8::Local<'s, v8::Uint8Array>> {
    let len = bytes.len();
    let buffer = array_buffer_from_bytes(scope, bytes);
    v8::Uint8Array::new(scope, buffer, 0, len)
}

fn push_message_data_array_buffer_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(bytes) = push_message_data_bytes_from_this(scope, args.this()) else {
        return;
    };
    let buffer = array_buffer_from_bytes(scope, bytes);
    rv.set(buffer.into());
}

fn push_message_data_bytes_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(bytes) = push_message_data_bytes_from_this(scope, args.this()) else {
        return;
    };
    let Some(array) = uint8_array_from_bytes(scope, bytes) else {
        return;
    };
    rv.set(array.into());
}

fn push_message_data_text_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(bytes) = push_message_data_bytes_from_this(scope, args.this()) else {
        return;
    };
    let text = String::from_utf8_lossy(&bytes);
    let Some(value) = v8_string(scope, text.as_ref()) else {
        return;
    };
    rv.set(value.into());
}

fn push_message_data_blob_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(bytes) = push_message_data_bytes_from_this(scope, args.this()) else { return };
    if let Some(blob) = crate::blob::build_blob_object(scope, bytes, String::new()) { rv.set(blob.into()); }
}

fn push_message_data_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(bytes) = push_message_data_bytes_from_this(scope, args.this()) else {
        return;
    };
    let text = String::from_utf8_lossy(&bytes);
    let Some(source) = v8_string(scope, text.as_ref()) else {
        return;
    };
    let Some(value) = v8::json::parse(scope, source) else {
        let message = v8str(
            scope,
            "PushMessageData.json() could not parse the payload as JSON.",
        );
        let exception = v8::Exception::syntax_error(scope, message);
        scope.throw_exception(exception);
        return;
    };
    rv.set(value);
}

fn new_service_worker_sync_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: &ServiceWorkerSyncEvent,
) -> Option<v8::Local<'s, v8::Object>> {
    let (state, wrapper) = new_service_worker_event_wrapper(scope, "SyncEvent", "sync")?;
    let tag = v8_string(scope, &event.tag).unwrap_or_else(|| v8::String::empty(scope));
    set_private_value(scope, state, SERVICE_WORKER_EVENT_SYNC_TAG_SLOT, tag.into());
    set_private_value(scope, state, SERVICE_WORKER_EVENT_SYNC_LAST_CHANCE_SLOT, v8::Boolean::new(scope, event.last_chance).into());
    Some(wrapper)
}

fn new_service_worker_periodic_sync_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: &ServiceWorkerPeriodicSyncEvent,
) -> Option<v8::Local<'s, v8::Object>> {
    let (state, wrapper) = new_service_worker_event_wrapper(scope, "PeriodicSyncEvent", "periodicsync")?;
    let tag = v8_string(scope, &event.tag).unwrap_or_else(|| v8::String::empty(scope));
    set_private_value(scope, state, SERVICE_WORKER_EVENT_SYNC_TAG_SLOT, tag.into());
    Some(wrapper)
}

fn new_service_worker_fetch_request<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: &ServiceWorkerFetchEvent,
) -> Option<(v8::Local<'s, v8::Object>, Option<u32>)> {
    let request_ctor = crate::context_bootstrap::ensure_intrinsic_interface_constructor(scope, "Request").ok()?;
    let init = v8::Object::new(scope);
    set_object_string(scope, init, "method", &event.request.method);
    let constructible_mode = if event.request.request_mode == moli_fetch::RequestMode::Navigate {
        "same-origin"
    } else {
        event.request.request_mode.into()
    };
    set_object_string(scope, init, "mode", constructible_mode);
    set_object_string(
        scope,
        init,
        "credentials",
        event.request.credentials_mode.into(),
    );
    set_object_string(scope, init, "redirect", event.request.redirect_mode.into());
    set_object_string(scope, init, "cache", &event.request.metadata.cache);
    set_object_string(scope, init, "referrer", &event.request.metadata.referrer);
    set_object_string(
        scope,
        init,
        "referrerPolicy",
        &event.request.metadata.referrer_policy,
    );
    set_object_string(scope, init, "integrity", &event.request.metadata.integrity);
    set_object_bool(scope, init, "keepalive", event.request.metadata.keepalive);
    if let Some(priority) = event.request.priority {
        let priority: &'static str = priority.into();
        set_object_string(scope, init, "priority", priority);
    }
    let headers = v8::Object::new(scope);
    for (name, value) in &event.request.headers {
        set_object_string(scope, headers, name, value);
    }
    let _ = init.set(scope, v8str(scope, "headers").into(), headers.into());
    if !matches!(event.request.method.as_str(), "GET" | "HEAD")
        && let Some(body) = event.request.body.clone()
    {
        let backing_store = v8::ArrayBuffer::new_backing_store_from_vec(body).make_shared();
        let body = v8::ArrayBuffer::with_backing_store(scope, &backing_store);
        let _ = init.set(scope, v8str(scope, "body").into(), body.into());
    }
    let url = v8::String::new(scope, event.request.url.as_str())?;
    let request = request_ctor.new_instance(scope, &[url.into(), init.into()])?;
    set_request_destination_for_service_worker_fetch_event(
        scope,
        request,
        event.request.destination.as_str(),
    );
    set_request_mode_for_service_worker_fetch_event(
        scope,
        request,
        event.request.request_mode.into(),
    );
    set_request_reload_navigation_for_service_worker_fetch_event(
        scope,
        request,
        event.request.is_reload,
    );
    let request_signal_id = request
        .get(scope, v8str(scope, "signal").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .and_then(|signal| worker_abort_signal_id(scope, signal));
    Some((request, request_signal_id))
}

fn set_object_string(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
    value: &str,
) {
    let Some(value) = v8::String::new(scope, value) else {
        return;
    };
    let Some(key) = v8::String::new(scope, key) else {
        return;
    };
    let _ = object.set(scope, key.into(), value.into());
}

fn set_object_bool(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
    value: bool,
) {
    let Some(key) = v8::String::new(scope, key) else {
        return;
    };
    let _ = object.set(scope, key.into(), v8::Boolean::new(scope, value).into());
}

fn set_service_worker_event_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    event_id: ServiceWorkerEventId,
) {
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        SERVICE_WORKER_LIFECYCLE_EVENT_ID_SLOT,
        v8::BigInt::new_from_u64(scope, event_id.as_u64()).into(),
    );
}

fn set_service_worker_fetch_event_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    event_id: ServiceWorkerEventId,
) {
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        SERVICE_WORKER_FETCH_EVENT_ID_SLOT,
        v8::BigInt::new_from_u64(scope, event_id.as_u64()).into(),
    );
}

fn service_worker_fetch_event_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
) -> Option<ServiceWorkerEventId> {
    let value = crate::context_bootstrap::event_private_value(
        scope,
        event,
        SERVICE_WORKER_FETCH_EVENT_ID_SLOT,
    )?;
    let id = service_worker_event_id_value(scope, value)?;
    Some(ServiceWorkerEventId::from_u64_for_worker(id))
}

fn set_service_worker_message_event_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    event_id: ServiceWorkerEventId,
) {
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        SERVICE_WORKER_MESSAGE_EVENT_ID_SLOT,
        v8::BigInt::new_from_u64(scope, event_id.as_u64()).into(),
    );
}

fn set_service_worker_notification_event_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    event_id: ServiceWorkerEventId,
) {
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        SERVICE_WORKER_NOTIFICATION_EVENT_ID_SLOT,
        v8::BigInt::new_from_u64(scope, event_id.as_u64()).into(),
    );
}

fn set_service_worker_push_event_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    event_id: ServiceWorkerEventId,
) {
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        SERVICE_WORKER_PUSH_EVENT_ID_SLOT,
        v8::BigInt::new_from_u64(scope, event_id.as_u64()).into(),
    );
}

fn set_service_worker_sync_event_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    event_id: ServiceWorkerEventId,
) {
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        SERVICE_WORKER_SYNC_EVENT_ID_SLOT,
        v8::BigInt::new_from_u64(scope, event_id.as_u64()).into(),
    );
}

fn set_service_worker_periodic_sync_event_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    event_id: ServiceWorkerEventId,
) {
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        SERVICE_WORKER_PERIODIC_SYNC_EVENT_ID_SLOT,
        v8::BigInt::new_from_u64(scope, event_id.as_u64()).into(),
    );
}

/// 读取浏览器派发的任意一类 Service Worker 事件的编号；脚本构造的事件返回 `None`。
fn service_worker_event_id<'s>(scope: &mut v8::PinScope<'s, '_>, event: v8::Local<'s, v8::Object>) -> Option<ServiceWorkerEventId> {
    let slots = [SERVICE_WORKER_LIFECYCLE_EVENT_ID_SLOT, SERVICE_WORKER_FETCH_EVENT_ID_SLOT, SERVICE_WORKER_MESSAGE_EVENT_ID_SLOT, SERVICE_WORKER_NOTIFICATION_EVENT_ID_SLOT, SERVICE_WORKER_PUSH_EVENT_ID_SLOT, SERVICE_WORKER_SYNC_EVENT_ID_SLOT, SERVICE_WORKER_PERIODIC_SYNC_EVENT_ID_SLOT];
    let value = slots.into_iter().find_map(|slot| crate::context_bootstrap::event_private_value(scope, event, slot))?;
    service_worker_event_id_value(scope, value).map(ServiceWorkerEventId::from_u64_for_worker)
}

fn service_worker_event_id_value(
    _scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<u64> {
    let big = v8::Local::<v8::BigInt>::try_from(value).ok()?;
    let (id, lossless) = big.u64_value();
    lossless.then_some(id)
}

