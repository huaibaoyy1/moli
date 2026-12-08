use super::{
    context_bootstrap::CHILD_BROWSING_CONTEXT_HANDLE_SLOT as WINDOW_CHILD_CONTEXT_HANDLE_SLOT,
    context_bootstrap::DOCUMENT_SELECTION_CHANGE_LISTENER_SLOT,
    context_bootstrap::PERFORMANCE_TIME_ORIGIN_SLOT,
    context_bootstrap::current_performance_time_origin,
    context_bootstrap::dom_time_since_origin_millis,
    context_bootstrap::event_initialized,
    context_bootstrap::event_is_dispatching,
    context_bootstrap::event_is_mouse_event,
    context_bootstrap::increment_performance_event_count,
    context_bootstrap::mark_event_trusted,
    context_bootstrap::performance_slot_number,
    context_bootstrap::simple_event_target_add_event_listener_callback,
    context_bootstrap::simple_event_target_dispatch_event_callback,
    context_bootstrap::simple_event_target_remove_event_listener_callback,
    context_bootstrap::simple_event_target_slot_name,
    context_bootstrap::trusted_script_string_or_type_error,
    document_runtime::{DocumentContentSecurityPolicyViolation, DomHandle, EventTargetHandle},
    native_bridge::{
        ComputedStyleDescriptor, ComputedStylePseudoKey, ComputedStyleTargetKey, JsContextHost,
        PendingWindowMessage, PendingWindowMessageEndpoint, PendingWindowMessageSource,
        RuntimeObservableContextToken, WindowExecutionContextOwner, WindowTaskTarget,
        active_child_window_handle, active_lightweight_popup_id,
        current_or_live_delegate_node_arg_handle,
        element::{
            ComputedStyleTargetContext, STYLE_DECLARATION_FORCED_EMPTY_COMPUTED_SLOT,
            STYLE_DECLARATION_PSEUDO_ELEMENT_SLOT, STYLE_DECLARATION_READ_DOCUMENT_SLOT,
            STYLE_DECLARATION_SCREEN_HEIGHT_SLOT, STYLE_DECLARATION_SCREEN_WIDTH_SLOT,
            STYLE_DECLARATION_TARGET_CONTEXT_EPOCH_SLOT,
            STYLE_DECLARATION_TARGET_EMPTY_COMPUTED_SLOT, STYLE_DECLARATION_VIEWPORT_HEIGHT_SLOT,
            STYLE_DECLARATION_VIEWPORT_WIDTH_SLOT, computed_style_target_context,
            dispatched_click_activation_target, finish_legacy_activation_for_dispatched_click,
            iframe_handle_viewport, observable_event_offset,
            perform_click_default_action_for_dispatched_event,
            prepare_legacy_activation_for_dispatched_click,
            queue_animation_start_for_listener_target, queue_scroll_observable_effects,
        },
        enter_active_child_window_scope, enter_top_level_lightweight_popup_scope,
        node_runtime_and_handle_from_object, throw_dom_exception,
    },
    script_provenance::CompiledStringProvenance,
    util::{
        context_host_from_global_bridge, context_host_ptr_from_global_bridge,
        context_host_ptr_from_window_object, define_non_enumerable_static_bool_property,
        get_private_value, script_base_url_from_continuation_data,
        script_base_url_from_host_defined_options, set_private_value, throw_type_error, v8_string,
        v8str,
    },
    webidl,
};
use crate::event_listener_args::{
    AddEventListenerArgs, RemoveEventListenerArgs, parse_listener_args,
};
use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};
use url::Url;

const WINDOW_SCROLL_X_SLOT: &str = "__moliWindowScrollX";
const WINDOW_SCROLL_Y_SLOT: &str = "__moliWindowScrollY";
const WINDOW_PENDING_ANIMATION_FRAME_TIMESTAMP_SLOT: &str =
    "__moliWindowPendingAnimationFrameTimestamp";
const IDLE_CALLBACK_BUDGET_MS: f64 = 50.0;
const IDLE_DEADLINE_DID_TIMEOUT_SLOT: &str = "__moliIdleDeadlineDidTimeout";
const IDLE_DEADLINE_MS_SLOT: &str = "__moliIdleDeadlineMs";
const IDLE_DEADLINE_TIME_ORIGIN_SLOT: &str = "__moliIdleDeadlineTimeOrigin";
const IDLE_OPPORTUNITY_DELAY_MS: u32 = 1;
const WINDOW_REQUEST_ANIMATION_FRAME_DELAY_MS: u32 = 16;
pub(crate) const TOP_WINDOW_MESSAGE_ENDPOINT_SLOT: &str = "__moliTopWindowMessageEndpoint";

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct WindowDocumentEventInitDeclaration {
    bubbles: bool,
    cancelable: bool,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::IdleDeadline)]
struct IdleDeadlineDeclaration {
    #[webapi(slot = IDLE_DEADLINE_MS_SLOT)]
    deadline_ms: f64,
    #[webapi(slot = IDLE_DEADLINE_TIME_ORIGIN_SLOT)]
    time_origin_ms: f64,
    #[webapi(slot = IDLE_DEADLINE_DID_TIMEOUT_SLOT)]
    did_timeout: bool,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Window.requestAnimationFrame")]
struct WindowRequestAnimationFrameArgs {
    #[webidl(
        required,
        converter = "callback_function",
        missing_message = "Failed to execute 'requestAnimationFrame' on 'Window': parameter 1 is not a function."
    )]
    callback: webidl::WebIdlCallbackFunction,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Window.requestIdleCallback")]
struct WindowRequestIdleCallbackArgs<'s> {
    #[webidl(
        required,
        converter = "callback_function",
        missing_message = "Failed to execute 'requestIdleCallback' on 'Window': parameter 1 is not a function."
    )]
    callback: webidl::WebIdlCallbackFunction,
    #[webidl(index = 1, converter = "raw")]
    options: Option<v8::Local<'s, v8::Value>>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Window.cancelAnimationFrame")]
struct WindowCancelAnimationFrameArgs {
    #[webidl(required, converter = "unsigned_long")]
    handle: u32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Window.cancelIdleCallback")]
struct WindowCancelIdleCallbackArgs {
    #[webidl(required, converter = "unsigned_long")]
    handle: u32,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IdleDeadline, enumerable)]
struct IdleDeadlinePrototypeDeclaration {
    #[webapi(
        accessor_property = "didTimeout",
        getter = window_idle_deadline_did_timeout_getter
    )]
    did_timeout: (),
    #[webapi(
        method,
        length = 0,
        callback = window_idle_deadline_time_remaining_callback
    )]
    time_remaining: (),
}
