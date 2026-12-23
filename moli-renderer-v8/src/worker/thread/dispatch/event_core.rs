#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerPromiseRejectionEventInitDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    cancelable: bool,
    #[webapi(data_property, enumerable)]
    promise: v8::Local<'scope, v8::Promise>,
    #[webapi(data_property, enumerable)]
    reason: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct ServiceWorkerExtendableMessageEventInitDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    data: v8::Local<'scope, v8::Value>,
    #[webapi(data_property, enumerable)]
    origin: v8::Local<'scope, v8::String>,
    #[webapi(data_property = "lastEventId", enumerable)]
    last_event_id: v8::Local<'scope, v8::String>,
    #[webapi(data_property, enumerable)]
    source: v8::Local<'scope, v8::Value>,
    #[webapi(data_property, enumerable)]
    ports: v8::Local<'scope, v8::Array>,
}

const SERVICE_WORKER_EVENT_REQUEST_SLOT: &str = "__lmServiceWorkerFetchRequest";
const SERVICE_WORKER_EVENT_CLIENT_ID_SLOT: &str = "__lmServiceWorkerFetchClientId";
const SERVICE_WORKER_EVENT_RESULTING_CLIENT_ID_SLOT: &str = "__lmServiceWorkerFetchResultingClientId";
const SERVICE_WORKER_EVENT_IS_RELOAD_SLOT: &str = "__lmServiceWorkerFetchIsReload";
const SERVICE_WORKER_EVENT_HANDLED_SLOT: &str = "__lmServiceWorkerFetchHandled";
const SERVICE_WORKER_EVENT_PRELOAD_RESPONSE_SLOT: &str = "__lmServiceWorkerFetchPreloadResponse";
const SERVICE_WORKER_EVENT_NOTIFICATION_SLOT: &str = "__lmServiceWorkerNotification";
const SERVICE_WORKER_EVENT_ACTION_SLOT: &str = "__lmServiceWorkerNotificationAction";
const SERVICE_WORKER_EVENT_PUSH_DATA_SLOT: &str = "__lmServiceWorkerPushData";
const SERVICE_WORKER_EVENT_SYNC_TAG_SLOT: &str = "__lmServiceWorkerSyncTag";
const SERVICE_WORKER_EVENT_SYNC_LAST_CHANCE_SLOT: &str = "__lmServiceWorkerSyncLastChance";

#[derive(Default, WebApiObject)]
#[webapi(fragment, enumerable)]
struct ServiceWorkerFetchEventPrototypeDeclaration {
    #[webapi(accessor_property = "request", getter = service_worker_event_value_getter, receiver = web_api_interfaces::FetchEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_REQUEST_SLOT))]
    request: (),
    #[webapi(accessor_property = "clientId", getter = service_worker_event_value_getter, receiver = web_api_interfaces::FetchEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_CLIENT_ID_SLOT))]
    client_id: (),
    #[webapi(accessor_property = "resultingClientId", getter = service_worker_event_value_getter, receiver = web_api_interfaces::FetchEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_RESULTING_CLIENT_ID_SLOT))]
    resulting_client_id: (),
    #[webapi(accessor_property = "isReload", getter = service_worker_event_value_getter, receiver = web_api_interfaces::FetchEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_IS_RELOAD_SLOT))]
    is_reload: (),
    #[webapi(accessor_property = "handled", getter = service_worker_event_value_getter, receiver = web_api_interfaces::FetchEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_HANDLED_SLOT))]
    handled: (),
    #[webapi(accessor_property = "preloadResponse", getter = service_worker_event_value_getter, receiver = web_api_interfaces::FetchEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_PRELOAD_RESPONSE_SLOT))]
    preload_response: (),
    #[webapi(method = "respondWith", callback = service_worker_respond_with_callback, length = 1, receiver = web_api_interfaces::FetchEvent::is_instance)]
    respond_with: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, enumerable)]
struct ServiceWorkerNotificationEventPrototypeDeclaration {
    #[webapi(accessor_property = "notification", getter = service_worker_event_value_getter, receiver = web_api_interfaces::NotificationEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_NOTIFICATION_SLOT))]
    notification: (),
    #[webapi(accessor_property = "action", getter = service_worker_event_value_getter, receiver = web_api_interfaces::NotificationEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_ACTION_SLOT))]
    action: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, enumerable)]
struct ServiceWorkerPushEventPrototypeDeclaration {
    #[webapi(accessor_property = "data", getter = service_worker_event_value_getter, receiver = web_api_interfaces::PushEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_PUSH_DATA_SLOT))]
    data: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, enumerable)]
struct ServiceWorkerSyncEventPrototypeDeclaration {
    #[webapi(accessor_property = "tag", getter = service_worker_event_value_getter, receiver = web_api_interfaces::SyncEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_SYNC_TAG_SLOT))]
    tag: (),
    #[webapi(accessor_property = "lastChance", getter = service_worker_event_value_getter, receiver = web_api_interfaces::SyncEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_SYNC_LAST_CHANCE_SLOT))]
    last_chance: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, enumerable)]
struct ServiceWorkerPeriodicSyncEventPrototypeDeclaration {
    #[webapi(accessor_property = "tag", getter = service_worker_event_value_getter, receiver = web_api_interfaces::PeriodicSyncEvent::is_instance, data = v8str(scope, SERVICE_WORKER_EVENT_SYNC_TAG_SLOT))]
    tag: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, enumerable)]
struct ServiceWorkerPushMessageDataPrototypeDeclaration {
    #[webapi(method = "arrayBuffer", length = 0, callback = push_message_data_array_buffer_callback, receiver = web_api_interfaces::PushMessageData::is_instance)]
    array_buffer: (),
    #[webapi(method = "bytes", length = 0, callback = push_message_data_bytes_callback, receiver = web_api_interfaces::PushMessageData::is_instance)]
    bytes: (),
    #[webapi(method = "text", length = 0, callback = push_message_data_text_callback, receiver = web_api_interfaces::PushMessageData::is_instance)]
    text: (),
    #[webapi(method = "json", length = 0, callback = push_message_data_json_callback, receiver = web_api_interfaces::PushMessageData::is_instance)]
    json: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct ServiceWorkerRespondWithCallbackDataDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    event_id: v8::Local<'scope, v8::BigInt>,
    #[webapi(data_property, enumerable)]
    fulfilled: bool,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct ServiceWorkerRespondWithLifetimeCallbackDataDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    event_id: v8::Local<'scope, v8::BigInt>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct ServiceWorkerRespondWithBodyCallbackDataDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    event_id: v8::Local<'scope, v8::BigInt>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct ServiceWorkerRespondWithStreamChunkCallbackDataDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    event_id: v8::Local<'scope, v8::BigInt>,
    #[webapi(data_property, enumerable)]
    body_source_id: v8::Local<'scope, v8::BigInt>,
}

#[derive(Clone)]
struct PendingWorkerPromiseRejection {
    promise: v8::Global<v8::Promise>,
    reason: Option<v8::Global<v8::Value>>,
}

struct WorkerPromiseRejectDispatchSlot {
    parent_tx: mpsc::UnboundedSender<WorkerToParentMessage>,
    worker_wake_tx: mpsc::UnboundedSender<WorkerMessage>,
    script_url: String,
    pending_unhandled_rejections: Rc<RefCell<Vec<PendingWorkerPromiseRejection>>>,
    reported_unhandled_rejections: Rc<RefCell<Vec<PendingWorkerPromiseRejection>>>,
    unhandled_rejection_task_queued: Rc<Cell<bool>>,
}

pub(super) fn install_worker_promise_rejection_dispatch(
    isolate: &mut v8::OwnedIsolate,
    parent_tx: mpsc::UnboundedSender<WorkerToParentMessage>,
    worker_wake_tx: mpsc::UnboundedSender<WorkerMessage>,
    script_url: String,
) {
    isolate.set_slot(WorkerPromiseRejectDispatchSlot {
        parent_tx,
        worker_wake_tx,
        script_url,
        pending_unhandled_rejections: Rc::new(RefCell::new(Vec::new())),
        reported_unhandled_rejections: Rc::new(RefCell::new(Vec::new())),
        unhandled_rejection_task_queued: Rc::new(Cell::new(false)),
    });
    isolate.set_promise_reject_callback(worker_promise_reject_callback);
    isolate.set_exception_propagation_callback(crate::context_bootstrap::add_exception_context_callback);
}

fn worker_promise_reject_dispatch_state(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<(
    mpsc::UnboundedSender<WorkerToParentMessage>,
    String,
    Rc<RefCell<Vec<PendingWorkerPromiseRejection>>>,
    Rc<RefCell<Vec<PendingWorkerPromiseRejection>>>,
    Rc<Cell<bool>>,
)> {
    scope
        .get_slot::<WorkerPromiseRejectDispatchSlot>()
        .map(|slot| {
            (
                slot.parent_tx.clone(),
                slot.script_url.clone(),
                slot.pending_unhandled_rejections.clone(),
                slot.reported_unhandled_rejections.clone(),
                slot.unhandled_rejection_task_queued.clone(),
            )
        })
}

fn worker_promise_reject_task_state(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<(
    mpsc::UnboundedSender<WorkerMessage>,
    Rc<RefCell<Vec<PendingWorkerPromiseRejection>>>,
    Rc<Cell<bool>>,
)> {
    scope
        .get_slot::<WorkerPromiseRejectDispatchSlot>()
        .map(|slot| {
            (
                slot.worker_wake_tx.clone(),
                slot.pending_unhandled_rejections.clone(),
                slot.unhandled_rejection_task_queued.clone(),
            )
        })
}

fn pending_worker_promise_rejection_matches<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rejection: &PendingWorkerPromiseRejection,
    promise: v8::Local<'s, v8::Promise>,
) -> bool {
    v8::Local::new(scope, &rejection.promise).strict_equals(promise.into())
}

pub(super) fn perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(
    scope: &mut v8::PinScope<'_, '_>,
) {
    scope.perform_microtask_checkpoint();
    queue_pending_worker_promise_rejection_task(scope);
    crate::context_bootstrap::run_end_of_microtask_checkpoint_tasks(scope);
}

/// 有未处理的 Promise 拒绝时排入一次派发任务。
///
/// 参数 `scope` 为当前 Worker 作用域；无返回值与错误。已排队或没有待派发项时不做事，可重复调用；
/// 自行执行微任务的原生步骤（如动态导入收尾）结束后须调用，否则循环空闲时事件会一直不派发。
pub(super) fn queue_pending_worker_promise_rejection_task(scope: &mut v8::PinScope<'_, '_>) {
    let Some((worker_wake_tx, pending_unhandled_rejections, task_queued)) =
        worker_promise_reject_task_state(scope)
    else {
        return;
    };
    if pending_unhandled_rejections.borrow().is_empty() || task_queued.get() {
        return;
    }
    task_queued.set(true);
    let _ = worker_wake_tx.send(WorkerMessage::DispatchPendingPromiseRejections);
}

pub(super) fn dispatch_queued_worker_promise_rejections(scope: &mut v8::PinScope<'_, '_>) {
    if let Some((_, _, task_queued)) = worker_promise_reject_task_state(scope) {
        task_queued.set(false);
    }
    flush_pending_worker_promise_rejections(scope);
}

fn flush_pending_worker_promise_rejections(scope: &mut v8::PinScope<'_, '_>) {
    let Some((
        parent_tx,
        script_url,
        pending_unhandled_rejections,
        reported_unhandled_rejections,
        _task_queued,
    )) = worker_promise_reject_dispatch_state(scope)
    else {
        return;
    };
    let pending = std::mem::take(&mut *pending_unhandled_rejections.borrow_mut());

    for rejection in pending {
        let promise = v8::Local::new(scope, &rejection.promise);
        // 同 Window 宿主：拒绝之后才被原生算法标记为已处理的 promise 不派发。
        if promise.has_handler() {
            continue;
        }
        let reason = rejection
            .reason
            .as_ref()
            .map(|reason| v8::Local::new(scope, reason));
        let allows_default = dispatch_worker_promise_rejection_event(
            scope,
            "unhandledrejection",
            promise,
            reason,
            &parent_tx,
            &script_url,
        );
        // Do not expose a `rejectionhandled` transition when the handler was
        // attached by the `unhandledrejection` listener itself.
        if !promise.has_handler() {
            remember_reported_worker_promise_rejection(
                &reported_unhandled_rejections,
                rejection.clone(),
            );
        }
        if allows_default {
            log_unhandled_promise_rejection(scope, reason);
        }
    }
}

fn remember_reported_worker_promise_rejection(
    reported_unhandled_rejections: &Rc<RefCell<Vec<PendingWorkerPromiseRejection>>>,
    rejection: PendingWorkerPromiseRejection,
) {
    let mut reported = reported_unhandled_rejections.borrow_mut();
    if reported.len() >= MAX_REPORTED_WORKER_PROMISE_REJECTIONS {
        reported.remove(0);
    }
    reported.push(rejection);
}

unsafe extern "C" fn worker_promise_reject_callback(message: v8::PromiseRejectMessage<'_>) {
    let scope = pin!(unsafe { v8::CallbackScope::new(&message) });
    let scope = &mut scope.init();
    let context = scope.get_current_context();
    let scope = &mut v8::ContextScope::new(scope, context);

    let Some((
        parent_tx,
        script_url,
        pending_unhandled_rejections,
        reported_unhandled_rejections,
        _task_queued,
    )) = worker_promise_reject_dispatch_state(scope)
    else {
        return;
    };

    match message.get_event() {
        v8::PromiseRejectEvent::PromiseRejectWithNoHandler => {
            let promise = message.get_promise();
            let mut pending = pending_unhandled_rejections.borrow_mut();
            if pending.iter().any(|rejection| {
                pending_worker_promise_rejection_matches(scope, rejection, promise)
            }) {
                return;
            }
            pending.push(PendingWorkerPromiseRejection {
                promise: v8::Global::new(scope, promise),
                reason: message
                    .get_value()
                    .map(|reason| v8::Global::new(scope, reason)),
            });
        }
        v8::PromiseRejectEvent::PromiseHandlerAddedAfterReject => {
            let promise = message.get_promise();
            let mut pending = pending_unhandled_rejections.borrow_mut();
            if let Some(index) = pending.iter().position(|rejection| {
                pending_worker_promise_rejection_matches(scope, rejection, promise)
            }) {
                pending.swap_remove(index);
                return;
            }
            drop(pending);

            let reported = {
                let mut reported = reported_unhandled_rejections.borrow_mut();
                reported
                    .iter()
                    .position(|rejection| {
                        pending_worker_promise_rejection_matches(scope, rejection, promise)
                    })
                    .map(|index| reported.swap_remove(index))
            };
            let Some(rejection) = reported else {
                return;
            };
            let reason = rejection
                .reason
                .as_ref()
                .map(|reason| v8::Local::new(scope, reason))
                .or_else(|| message.get_value());
            let _ = dispatch_worker_promise_rejection_event(
                scope,
                "rejectionhandled",
                promise,
                reason,
                &parent_tx,
                &script_url,
            );
        }
        _ => {}
    }
}

pub(super) fn event_bool_property(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
    key: &str,
) -> bool {
    let key = v8::String::new(scope, key).unwrap();
    crate::context_bootstrap::event_backing(scope, event)
        .get(scope, key.into())
        .is_some_and(|value| value.is_true())
}

fn event_stop_immediate_propagation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
) -> bool {
    event_internal_bool_flag(scope, event, EVENT_STOP_IMMEDIATE_PROPAGATION_SLOT)
}

fn set_event_stop_immediate_propagation(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
) {
    set_event_internal_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT, true);
    set_event_internal_flag(scope, event, EVENT_STOP_IMMEDIATE_PROPAGATION_SLOT, true);
}

fn set_event_dispatch_fields<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    event: v8::Local<'s, v8::Object>,
) {
    mark_event_trusted(scope, event);
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "target").into(),
        target.into(),
    );
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "srcElement").into(),
        target.into(),
    );
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "currentTarget").into(),
        target.into(),
    );
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "eventPhase").into(),
        v8::Integer::new_from_unsigned(scope, 2).into(),
    );
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        EVENT_DISPATCHING_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
}

fn clear_event_dispatch_fields(scope: &mut v8::PinScope<'_, '_>, event: v8::Local<'_, v8::Object>) {
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "currentTarget").into(),
        v8::null(scope).into(),
    );
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "eventPhase").into(),
        v8::Integer::new_from_unsigned(scope, 0).into(),
    );
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        EVENT_DISPATCHING_SLOT,
        v8::Boolean::new(scope, false).into(),
    );
}

fn service_worker_event_prototype<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    interface: &'static str,
) -> Option<v8::Local<'s, v8::Object>> {
    let slot = match interface {
        "FetchEvent" => "__lmServiceWorkerFetchEventPrototype",
        "NotificationEvent" => "__lmServiceWorkerNotificationEventPrototype",
        "PushEvent" => "__lmServiceWorkerPushEventPrototype",
        "SyncEvent" => "__lmServiceWorkerSyncEventPrototype",
        "PeriodicSyncEvent" => "__lmServiceWorkerPeriodicSyncEventPrototype",
        _ => return None,
    };
    let global = scope.get_current_context().global(scope);
    if let Some(prototype) = crate::util::get_private_value(scope, global, slot)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        return Some(prototype);
    }
    let parent = super::super::global_scope::service_worker_extendable_event_prototype(scope)?;
    let prototype = v8::Object::new(scope);
    if prototype.set_prototype(scope, parent.into()) != Some(true) {
        return None;
    }
    match interface {
        "FetchEvent" => ServiceWorkerFetchEventPrototypeDeclaration::default().initialize(scope, prototype).ok()?,
        "NotificationEvent" => ServiceWorkerNotificationEventPrototypeDeclaration::default().initialize(scope, prototype).ok()?,
        "PushEvent" => ServiceWorkerPushEventPrototypeDeclaration::default().initialize(scope, prototype).ok()?,
        "SyncEvent" => ServiceWorkerSyncEventPrototypeDeclaration::default().initialize(scope, prototype).ok()?,
        "PeriodicSyncEvent" => ServiceWorkerPeriodicSyncEventPrototypeDeclaration::default().initialize(scope, prototype).ok()?,
        _ => return None,
    }
    moli_webapi_declare::define_to_string_tag(scope, prototype, interface);
    crate::util::set_private_value(scope, global, slot, prototype.into());
    Some(prototype)
}

fn new_service_worker_event_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    interface: &'static str,
    event_type: &str,
) -> Option<(v8::Local<'s, v8::Object>, v8::Local<'s, v8::Object>)> {
    let prototype = service_worker_event_prototype(scope, interface)?;
    let state = crate::context_bootstrap::new_event_state(scope);
    // Chrome 154 的 Service Worker 事件里只有 fetch 可取消：preventDefault() 且不 respondWith() 即网络错误。
    crate::context_bootstrap::initialize_event_object(scope, state, event_type, false, interface == "FetchEvent");
    web_api_interfaces::initialize(scope, state, interface).ok()?;
    crate::context_bootstrap::mark_event_trusted(scope, state);
    let wrapper = v8::Object::new(scope);
    if wrapper.set_prototype(scope, prototype.into()) != Some(true) {
        return None;
    }
    crate::context_bootstrap::initialize_event_wrapper(scope, wrapper, state)?;
    Some((state, wrapper))
}

fn service_worker_event_value_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let slot = args.data().to_rust_string_lossy(scope);
    let Some(value) = crate::context_bootstrap::event_private_value(scope, args.this(), &slot) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(value);
}

fn service_worker_push_message_data_prototype<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    const PROTOTYPE_SLOT: &str = "__lmServiceWorkerPushMessageDataPrototype";
    let global = scope.get_current_context().global(scope);
    if let Some(prototype) = crate::util::get_private_value(scope, global, PROTOTYPE_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        return Some(prototype);
    }
    let prototype = v8::Object::new(scope);
    ServiceWorkerPushMessageDataPrototypeDeclaration::default()
        .initialize(scope, prototype)
        .ok()?;
    moli_webapi_declare::define_to_string_tag(scope, prototype, "PushMessageData");
    crate::util::set_private_value(scope, global, PROTOTYPE_SLOT, prototype.into());
    Some(prototype)
}

fn new_worker_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    data: v8::Local<'s, v8::Value>,
    source: Option<v8::Local<'s, v8::Value>>,
    ports: v8::Local<'s, v8::Array>,
) -> v8::Local<'s, v8::Object> {
    let source = source.unwrap_or_else(|| v8::null(scope).into());
    crate::context_bootstrap::construct_original_message_event(
        scope,
        event_type,
        data,
        "",
        &[],
        source,
        ports,
    )
    .expect("worker MessageEvent should initialize")
}

fn new_worker_error_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    report: &V8ExceptionReport,
    default_url: &str,
    exception: Option<v8::Local<'s, v8::Value>>,
) -> v8::Local<'s, v8::Object> {
    let error = exception.unwrap_or_else(|| v8::undefined(scope).into());
    crate::context_bootstrap::construct_original_error_event(
        scope,
        &report.summary,
        report.source.as_deref().unwrap_or(default_url),
        report.line.unwrap_or(0) as u32,
        report.column.unwrap_or(0) as u32,
        error,
    )
    .expect("native Worker ErrorEvent should initialize")
}

fn new_worker_promise_rejection_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    promise: v8::Local<'s, v8::Promise>,
    reason: Option<v8::Local<'s, v8::Value>>,
) -> v8::Local<'s, v8::Object> {
    let event_ctor = crate::context_bootstrap::ensure_intrinsic_interface_constructor(
        scope,
        "PromiseRejectionEvent",
    )
    .expect("intrinsic PromiseRejectionEvent constructor should be registered in Worker Realm");
    let init = WorkerPromiseRejectionEventInitDeclaration::new(
        event_type == "unhandledrejection",
        promise,
        reason.unwrap_or_else(|| v8::null(scope).into()),
    )
    .bind(scope)
    .expect("worker PromiseRejectionEvent init declaration should bind");
    let event_type = v8_string(scope, event_type)
        .expect("worker promise rejection event type should be a valid V8 string");
    event_ctor
        .new_instance(scope, &[event_type.into(), init.into()])
        .expect("intrinsic PromiseRejectionEvent constructor should initialize")
}

fn dispatch_worker_promise_rejection_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    promise: v8::Local<'s, v8::Promise>,
    reason: Option<v8::Local<'s, v8::Value>>,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) -> bool {
    let global = scope.get_current_context().global(scope);
    let event = new_worker_promise_rejection_event(scope, event_type, promise, reason);
    set_event_dispatch_fields(scope, global, event);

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
            event,
            event_type,
            "WorkerGlobalScope promise rejection listener",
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

    let allows_default = !event_bool_property(scope, event, "defaultPrevented");
    clear_event_dispatch_fields(scope, event);
    allows_default
}

pub(super) fn report_exception_to_parent(
    report: &V8ExceptionReport,
    script_url: &str,
    event_kind: WorkerParentErrorEventKind,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
) {
    report_exception_to_parent_with_phase(
        report,
        script_url,
        event_kind,
        WorkerErrorPhase::Runtime,
        parent_tx,
    );
}

pub(super) fn report_exception_to_parent_with_phase(
    report: &V8ExceptionReport,
    script_url: &str,
    event_kind: WorkerParentErrorEventKind,
    phase: WorkerErrorPhase,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
) {
    report_exception_to_parent_with_phase_and_source(
        report,
        script_url,
        event_kind,
        phase,
        WorkerErrorSource::Runtime,
        parent_tx,
    );
}

pub(super) fn report_exception_to_parent_with_phase_and_source(
    report: &V8ExceptionReport,
    script_url: &str,
    event_kind: WorkerParentErrorEventKind,
    phase: WorkerErrorPhase,
    source: WorkerErrorSource,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
) {
    let clock=moli_v8_platform::current_clock();
    if let Some(clock)=&clock { clock.message_enqueued(); }
    let sent = parent_tx.send(WorkerToParentMessage::Error {
        message: report.summary.clone(),
        filename: report
            .source
            .clone()
            .unwrap_or_else(|| script_url.to_owned()),
        lineno: report.line.unwrap_or(0) as u32,
        colno: report.column.unwrap_or(0) as u32,
        event_kind,
        phase,
        source,
    });
    if sent.is_err() { if let Some(clock)=clock { clock.message_published(); } }
}

fn worker_exception_source_override<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exception: v8::Local<'s, v8::Value>,
) -> Option<String> {
    let object = v8::Local::<v8::Object>::try_from(exception).ok()?;
    get_private_value(scope, object, WORKER_EXCEPTION_SOURCE_SLOT)?
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .filter(|value| !value.is_empty())
}

fn worker_exception_number_override<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exception: v8::Local<'s, v8::Value>,
    slot: &str,
) -> Option<usize> {
    let object = v8::Local::<v8::Object>::try_from(exception).ok()?;
    let value = get_private_value(scope, object, slot)?;
    let number = value.number_value(scope)?;
    if !number.is_finite() || number < 0.0 {
        return None;
    }
    Some(number as usize)
}

fn apply_worker_exception_location_overrides<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    report: &mut V8ExceptionReport,
    exception: Option<v8::Local<'s, v8::Value>>,
) {
    let Some(exception) = exception else {
        return;
    };
    if let Some(source) = worker_exception_source_override(scope, exception) {
        report.source = Some(source);
    }
    if let Some(line) =
        worker_exception_number_override(scope, exception, WORKER_EXCEPTION_LINE_SLOT)
    {
        report.line = Some(line);
    }
    if let Some(column) =
        worker_exception_number_override(scope, exception, WORKER_EXCEPTION_COLUMN_SLOT)
    {
        report.column = Some(column);
    }
}

fn invoke_worker_listener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    listener: &SimpleObjectEventListenerSnapshot<'s>,
    target: v8::Local<'s, v8::Object>,
    event: v8::Local<'s, v8::Object>,
    event_type: &str,
    callback_name: &str,
) -> Result<(), WorkerExceptionError> {
    if event_stop_immediate_propagation(scope, event) {
        return Ok(());
    }
    let Some(listener) =
        listener.prepare_for_invocation(scope, target, WORKER_GLOBAL_LISTENERS_SLOT, event_type)
    else {
        return Ok(());
    };
    let arguments = [event.into()];
    let invocation = listener.invocation(target.into(), &arguments, Some(event));
    match CallbackInvoker::invoke(
        scope,
        "event listener",
        "worker event listener threw",
        CallbackExceptionLogLevel::Debug,
        callback_name,
        invocation,
    ) {
        CallbackInvocationOutcome::Returned(_) | CallbackInvocationOutcome::Retired => Ok(()),
        CallbackInvocationOutcome::Threw(report) => {
            let exception = report
                .exception
                .as_ref()
                .map(|exception| v8::Global::new(scope, v8::Local::new(scope, exception)));
            Err(Box::new((*report, exception)))
        }
    }
}

struct WorkerErrorReportingScope(Rc<RefCell<super::WorkerGlobalState>>);

impl Drop for WorkerErrorReportingScope {
    fn drop(&mut self) {
        self.0.borrow_mut().in_error_reporting_mode = false;
    }
}

pub(super) fn dispatch_worker_error_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    report: &V8ExceptionReport,
    exception: Option<v8::Local<'s, v8::Value>>,
    script_url: &str,
) -> bool {
    let _reporting_scope = if let Some(state) = get_worker_state(scope) {
        if state.borrow().in_error_reporting_mode {
            // A nested exception remains unhandled and propagates to the
            // parent, without recursively firing another local error event.
            return false;
        }
        state.borrow_mut().in_error_reporting_mode = true;
        Some(WorkerErrorReportingScope(state))
    } else {
        None
    };
    let event = new_worker_error_event(scope, report, script_url, exception);
    mark_event_trusted(scope, event);
    !crate::context_bootstrap::dispatch_simple_event_target_event(
        scope,
        global,
        WORKER_GLOBAL_LISTENERS_SLOT,
        "error",
        event,
    )
}

