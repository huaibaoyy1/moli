use super::*;
use crate::webidl;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "SubmitEvent.respondWith")]
struct RespondWithArgs<'s> {
    #[webidl(required)]
    response: v8::Local<'s, v8::Promise>,
}

#[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
pub(in crate::context_bootstrap) fn submit_event_agent_invoked_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set_bool(
        event_private_value(scope, args.this(), SUBMIT_EVENT_AGENT_INVOKED_SLOT)
            .is_some_and(|value| value.is_true()),
    );
}

#[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
pub(in crate::context_bootstrap) fn submit_event_respond_with_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<RespondWithArgs<'s>>(scope, &args) else {
        return;
    };
    let event = args.this();
    let agent_invoked = event_private_value(scope, event, SUBMIT_EVENT_AGENT_INVOKED_SLOT)
        .is_some_and(|value| value.is_true());
    let problem = if !agent_invoked { "You can only call respondWith on an submit event that has agentInvoked == true." }
        else if !event_bool_attribute(scope, event, "defaultPrevented") { "To call respondWith, you must first call preventDefault." }
        else if !event_is_dispatching(scope, event) { "To call respondWith, the event must be currently being dispatched." }
        else { "" };
    if !problem.is_empty() {
        crate::native_bridge::throw_dom_exception(scope, "InvalidStateError", 11, problem);
        return;
    }
    set_event_private_value(
        scope,
        event,
        SUBMIT_EVENT_RESPONSE_SLOT,
        parsed.response.into(),
    );
}

pub(crate) fn mark_agent_submit_event(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
) {
    set_event_private_value(
        scope,
        event,
        SUBMIT_EVENT_AGENT_INVOKED_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
}

pub(crate) fn take_submit_event_response<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let response = event_private_value(scope, event, SUBMIT_EVENT_RESPONSE_SLOT)
        .and_then(|value| v8::Local::<v8::Promise>::try_from(value).ok());
    set_event_private_value(
        scope,
        event,
        SUBMIT_EVENT_RESPONSE_SLOT,
        v8::undefined(scope).into(),
    );
    response
}
