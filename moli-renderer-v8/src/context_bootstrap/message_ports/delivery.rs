use super::{state::retire_removed_message_port_object, *};
use crate::context_bootstrap::dispatch_simple_event_target_event_collecting_errors;
use crate::context_bootstrap::events::mark_event_trusted;
use crate::message_port_runtime::{MessagePortPoll, MessagePortTask};
use crate::types::MessagePortId;
use crate::worker::worker_message_port_wrapper;

enum MessagePortDispatchTarget<'s> {
    Window {
        dispatch_scope: crate::native_bridge::OwnerDispatchScope,
        realm_token: crate::native_bridge::RuntimeObservableContextToken,
        context: v8::Local<'s, v8::Context>,
        wrapper: v8::Local<'s, v8::Object>,
    },
    Worker(v8::Local<'s, v8::Object>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MessagePortDeliveryRunResult {
    Idle,
    Consumed { callback_dispatched: bool },
}

pub(in crate::context_bootstrap) fn schedule_message_port_delivery(
    scope: &mut v8::PinScope<'_, '_>,
    port_id: MessagePortId,
) {
    if let Some(registry) = current_message_port_registry(scope) {
        registry.wake_message_port_if_pending(port_id);
    }
}

/// 启动端口时先恢复 Worker 已选的等候任务，再为仍在注册表中的消息发布唤醒。
pub(in crate::context_bootstrap) fn schedule_started_message_port_delivery(scope: &mut v8::PinScope<'_, '_>, port_id: MessagePortId) {
    crate::worker::start_worker_message_port_tasks(scope, port_id);
    if let Some(registry) = current_message_port_registry(scope) {
        registry.wake_started_message_port(port_id);
    }
}

/// 选定一次端口交付。Worker 任务受附件和消息上界约束，None 表示端口等待启动。
pub(crate) fn dispatch_message_port_event_for_task(
    scope: &mut v8::PinScope<'_, '_>,
    port_id: MessagePortId,
    task: Option<MessagePortTask>,
    callback_errors: Option<&mut Vec<V8ExceptionReport>>,
) -> Option<MessagePortDeliveryRunResult> {
    if scope.is_execution_terminating() || crate::worker::worker_termination_requested(scope) {
        return Some(MessagePortDeliveryRunResult::Idle);
    }
    let Some(target) = message_port_dispatch_target(scope, port_id) else {
        return Some(MessagePortDeliveryRunResult::Idle);
    };
    match target {
        MessagePortDispatchTarget::Window {
            dispatch_scope,
            realm_token,
            context,
            wrapper,
        } => {
            let scope = &mut v8::ContextScope::new(scope, context);
            if crate::native_bridge::current_runtime_observable_context_token(scope)
                != Some(realm_token)
            {
                if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
                    unsafe { &mut *host_ptr }.retire_message_port(port_id);
                }
                tracing::debug!(
                    port_id,
                    ?realm_token,
                    "closed MessagePort for mismatched execution context"
                );
                return Some(MessagePortDeliveryRunResult::Idle);
            }
            let previous_owner_context = dispatch_scope.enter(scope);
            let result = dispatch_one_message_port_event_in_current_context(scope, port_id, wrapper, task, callback_errors);
            // A materialized window keeps its realm through V8's Context. The
            // lightweight popup facade still needs its host-side scope through
            // the microtask checkpoint.
            if matches!(result, Some(MessagePortDeliveryRunResult::Consumed { callback_dispatched: true }))
                && matches!(
                    dispatch_scope,
                    crate::native_bridge::OwnerDispatchScope::LightweightPopup(_)
                )
            {
                dispatch_scope.defer_restore(scope, previous_owner_context);
            } else {
                dispatch_scope.restore(scope, previous_owner_context);
            }
            result
        }
        MessagePortDispatchTarget::Worker(wrapper) => {
            let result = dispatch_one_message_port_event_in_current_context(scope, port_id, wrapper, task, callback_errors);
            if message_port_is_closed(scope, wrapper)
                && current_message_port_registry(scope).is_none_or(|registry| !registry.contains_message_port(port_id))
            {
                forget_message_port_wrapper(scope, port_id);
            }
            result
        }
    }
}

/// Consume at most one MessagePort event after the Page arbiter has matched the
/// selected task against the port's current exact Window attachment.
pub(crate) fn dispatch_one_authorized_message_port_event(
    scope: &mut v8::PinScope<'_, '_>,
    port_id: MessagePortId,
    expected: crate::native_bridge::WindowExecutionContextIdentity,
    same_attachment_task_is_ready: bool,
) -> MessagePortDeliveryRunResult {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return MessagePortDeliveryRunResult::Idle;
    };
    let Some((dispatch_scope, realm_token, context, wrapper)) =
        (unsafe { &*host_ptr }).authorized_message_port_dispatch_target(scope, port_id, expected)
    else {
        return MessagePortDeliveryRunResult::Idle;
    };
    let scope = &mut v8::ContextScope::new(scope, context);
    assert_eq!(
        crate::native_bridge::current_runtime_observable_context_token(scope),
        Some(realm_token),
        "authorized MessagePort binding diverged from its V8 context token"
    );
    let previous_owner_context = dispatch_scope.enter(scope);
    let result = dispatch_one_message_port_event_in_current_context(scope, port_id, wrapper, None, None)
        .unwrap_or(MessagePortDeliveryRunResult::Idle);
    dispatch_scope.restore(scope, previous_owner_context);
    if !same_attachment_task_is_ready
        && matches!(result, MessagePortDeliveryRunResult::Consumed { .. })
        && let Some(registry) = current_message_port_registry(scope)
    {
        // One selected Page turn consumes one event. If the port still has a
        // backlog, publish a fresh task through whichever owner is attached
        // after the callback (the handler may have transferred the port).
        registry.wake_message_port_if_pending(port_id);
    }
    if message_port_is_closed(scope, wrapper)
        && current_message_port_registry(scope)
            .is_none_or(|registry| !registry.contains_message_port(port_id))
    {
        // `close()` during a callback detaches the JS-facing endpoint but
        // accepted delivery tasks still target this exact wrapper. Release the
        // retained binding only after the registry has consumed that backlog.
        forget_message_port_wrapper(scope, port_id);
    }
    result
}

fn message_port_dispatch_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    port_id: MessagePortId,
) -> Option<MessagePortDispatchTarget<'s>> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        return unsafe { &mut *host_ptr }
            .message_port_dispatch_target(scope, port_id)
            .map(|(dispatch_scope, realm_token, context, wrapper)| {
                MessagePortDispatchTarget::Window {
                    dispatch_scope,
                    realm_token,
                    context,
                    wrapper,
                }
            });
    }
    worker_message_port_wrapper(scope, port_id).map(MessagePortDispatchTarget::Worker)
}

/// 在已授权的 `scope` 为 `target` 消费 `port_id` 的一项事件，JS 异常进入 `callback_errors`。
fn dispatch_one_message_port_event_in_current_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    port_id: MessagePortId,
    target: v8::Local<'s, v8::Object>,
    task: Option<MessagePortTask>,
    callback_errors: Option<&mut Vec<V8ExceptionReport>>,
) -> Option<MessagePortDeliveryRunResult> {
    let Some(registry) = current_message_port_registry(scope) else {
        return Some(MessagePortDeliveryRunResult::Idle);
    };
    let started = message_port_is_started(scope, target);
    let next = match task {
        Some(task) => registry.poll_worker_message_port_task(port_id, started, task)?,
        None => registry.poll_message_port(port_id, started),
    };
    let payload = match next {
        MessagePortPoll::Removed => {
            retire_removed_message_port_object(scope, port_id, target);
            return Some(MessagePortDeliveryRunResult::Idle);
        }
        MessagePortPoll::Idle => return Some(MessagePortDeliveryRunResult::Idle),
        MessagePortPoll::Message(payload) => payload,
        MessagePortPoll::Close => {
            return Some(MessagePortDeliveryRunResult::Consumed {
                callback_dispatched: dispatch_message_port_close_event(scope, port_id, target, callback_errors),
            });
        }
    };

    let target_origin = crate::context_bootstrap::current_runtime_message_origin(scope);
    let target_agent_cluster =
        crate::context_bootstrap::current_runtime_message_agent_cluster(scope);
    let callback_dispatched = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        if !crate::context_bootstrap::wasm_module_message_allowed_for_target(
            &payload,
            target_origin.as_deref(),
            target_agent_cluster,
        ) {
            registry.discard_message(payload);
            dispatch_message_port_messageerror_event(
                &mut scope,
                &registry,
                port_id,
                target,
                callback_errors,
            )
        } else if let Some((data, ports)) =
            crate::context_bootstrap::structured_deserialize_value_for_message_event(
                &mut scope, &payload,
            )
        {
            if crate::worker::worker_termination_requested(&mut scope) {
                false
            } else {
                dispatch_message_port_message_event(
                    &mut scope,
                    &registry,
                    port_id,
                    target,
                    "message",
                    data,
                    ports,
                    callback_errors,
                )
            }
        } else if scope.has_terminated()
            || scope.is_execution_terminating()
            || crate::worker::worker_termination_requested(&mut scope)
        {
            // `Worker.terminate()` interrupts V8 immediately. If that races a
            // queued MessagePort delivery, a valid payload can return an empty
            // MaybeLocal solely because the worker realm is terminating. This
            // is teardown, not a structured-clone failure, so it must not
            // become a receiver-visible `messageerror`.
            registry.discard_message(payload);
            false
        } else {
            if scope.has_caught() {
                scope.reset();
            }
            registry.discard_message(payload);
            dispatch_message_port_messageerror_event(
                &mut scope,
                &registry,
                port_id,
                target,
                callback_errors,
            )
        }
    };
    Some(MessagePortDeliveryRunResult::Consumed {
        callback_dispatched,
    })
}

fn dispatch_message_port_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registry: &crate::message_port_runtime::SharedMessagePortRegistry,
    port_id: MessagePortId,
    target: v8::Local<'s, v8::Object>,
    event_type: &'static str,
    data: v8::Local<'s, v8::Value>,
    ports: v8::Local<'s, v8::Array>,
    callback_errors: Option<&mut Vec<V8ExceptionReport>>,
) -> bool {
    let Some(event) = new_message_event(scope, event_type, data, v8::null(scope).into(), ports)
    else {
        return false;
    };
    dispatch_message_port_event(
        scope,
        registry,
        port_id,
        target,
        event_type,
        event,
        callback_errors,
    )
}

fn dispatch_message_port_messageerror_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registry: &crate::message_port_runtime::SharedMessagePortRegistry,
    port_id: MessagePortId,
    target: v8::Local<'s, v8::Object>,
    callback_errors: Option<&mut Vec<V8ExceptionReport>>,
) -> bool {
    let data = v8::null(scope).into();
    let ports = v8::Array::new(scope, 0);
    dispatch_message_port_message_event(
        scope,
        registry,
        port_id,
        target,
        "messageerror",
        data,
        ports,
        callback_errors,
    )
}

fn dispatch_message_port_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registry: &crate::message_port_runtime::SharedMessagePortRegistry,
    port_id: MessagePortId,
    target: v8::Local<'s, v8::Object>,
    event_type: &'static str,
    event: v8::Local<'s, v8::Object>,
    callback_errors: Option<&mut Vec<V8ExceptionReport>>,
) -> bool {
    mark_event_trusted(scope, event);
    registry.begin_message_port_message_delivery(port_id);
    let dispatched = dispatch_simple_event_target_event_collecting_errors(
        scope,
        target,
        MESSAGE_PORT_EVENT_LISTENERS_SLOT,
        event_type,
        event,
        callback_errors,
    )
    .dispatched;
    registry.finish_message_port_message_delivery(port_id);
    dispatched
}

fn dispatch_message_port_close_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _port_id: MessagePortId,
    target: v8::Local<'s, v8::Object>,
    callback_errors: Option<&mut Vec<V8ExceptionReport>>,
) -> bool {
    let Some(event) = new_simple_event(scope, "close") else {
        return false;
    };
    mark_event_trusted(scope, event);
    dispatch_simple_event_target_event_collecting_errors(
        scope,
        target,
        MESSAGE_PORT_EVENT_LISTENERS_SLOT,
        "close",
        event,
        callback_errors,
    )
    .dispatched
}

fn new_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    data: v8::Local<'s, v8::Value>,
    source: v8::Local<'s, v8::Value>,
    ports: v8::Local<'s, v8::Array>,
) -> Option<v8::Local<'s, v8::Object>> {
    crate::context_bootstrap::construct_original_message_event(
        scope,
        event_type,
        data,
        "",
        &[],
        source,
        ports,
    )
}

fn new_simple_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    let event_ctor = global
        .get(scope, v8str(scope, "Event").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let event_type = v8_string(scope, event_type)?;
    event_ctor.new_instance(scope, &[event_type.into()])
}
