use super::*;
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::WebApiObject;

const PROGRESS_EVENT_LENGTH_COMPUTABLE_SLOT: &str = "__lmProgressEventLengthComputable";
const PROGRESS_EVENT_LOADED_SLOT: &str = "__lmProgressEventLoaded";
const PROGRESS_EVENT_TOTAL_SLOT: &str = "__lmProgressEventTotal";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::ProgressEvent)]
struct ProgressEventStateDeclaration {
    #[webapi(slot = PROGRESS_EVENT_LENGTH_COMPUTABLE_SLOT)]
    length_computable: bool,
    #[webapi(slot = PROGRESS_EVENT_LOADED_SLOT)]
    loaded: f64,
    #[webapi(slot = PROGRESS_EVENT_TOTAL_SLOT)]
    total: f64,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "ProgressEventInit")]
struct ProgressEventInitArgs {
    #[webidl(default = false)]
    bubbles: bool,
    #[webidl(default = false)]
    cancelable: bool,
    #[webidl(default = false)]
    composed: bool,
    #[webidl(default = false)]
    length_computable: bool,
    #[webidl(converter = "double", default = 0.0)]
    loaded: f64,
    #[webidl(converter = "double", default = 0.0)]
    total: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "ProgressEvent")]
struct ProgressEventConstructorArgs {
    #[webidl(
        required
    )]
    event_type: String,
    #[webidl(dictionary)]
    init: ProgressEventInitArgs,
}

pub(crate) fn progress_event_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let wrapper = args.this();
    let obj = crate::context_bootstrap::new_event_state(scope);
    let Some(parsed) = webidl::parse_args::<ProgressEventConstructorArgs>(scope, &args) else {
        return;
    };
    crate::context_bootstrap::initialize_event_object(
        scope,
        obj,
        &parsed.event_type,
        parsed.init.bubbles,
        parsed.init.cancelable,
    );
    let composed = v8::Boolean::new(scope, parsed.init.composed).into();
    crate::context_bootstrap::define_event_property(scope, obj, "composed", composed);
    ProgressEventStateDeclaration::new(
        parsed.init.length_computable,
        parsed.init.loaded,
        parsed.init.total,
    )
    .initialize(scope, obj)
    .expect("ProgressEvent state declaration should initialize");
    web_api_interfaces::initialize(scope, obj, "ProgressEvent").expect("ProgressEvent brand");
    if crate::context_bootstrap::initialize_event_wrapper(scope, wrapper, obj).is_some() {
        rv.set(wrapper.into());
    }
}

fn progress_event_slot_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    slot: &'static str,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = crate::context_bootstrap::event_private_value(scope, receiver, slot)
        .unwrap_or_else(|| v8::undefined(scope).into());
    if value.is_undefined() {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(value);
}

pub(crate) fn progress_event_length_computable_function_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    progress_event_slot_getter(
        scope,
        args.this(),
        PROGRESS_EVENT_LENGTH_COMPUTABLE_SLOT,
        rv,
    );
}

pub(crate) fn progress_event_loaded_function_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    progress_event_slot_getter(scope, args.this(), PROGRESS_EVENT_LOADED_SLOT, rv);
}

pub(crate) fn progress_event_total_function_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    progress_event_slot_getter(scope, args.this(), PROGRESS_EVENT_TOTAL_SLOT, rv);
}
