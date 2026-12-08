use crate::web_api_interfaces;
use moli_webapi_declare::{v8, WebApiFunctionTemplate};

fn gpu_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    interface: &str,
) -> bool {
    let valid = match interface {
        "GPU" => web_api_interfaces::GPU::is_instance(scope, args.this()),
        "GPUAdapter" => web_api_interfaces::GPUAdapter::is_instance(scope, args.this()),
        "GPUAdapterInfo" => web_api_interfaces::GPUAdapterInfo::is_instance(scope, args.this()),
        "GPUBuffer" => web_api_interfaces::GPUBuffer::is_instance(scope, args.this()),
        "GPUCommandEncoder" => {
            web_api_interfaces::GPUCommandEncoder::is_instance(scope, args.this())
        }
        "GPUDevice" => web_api_interfaces::GPUDevice::is_instance(scope, args.this()),
        _ => false,
    };
    if !valid {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return false;
    }
    true
}

fn gpu_empty_set_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPU") {
        return;
    }
    rv.set(v8::Set::new(scope).into());
}

fn gpu_adapter_empty_set_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUAdapter") {
        return;
    }
    rv.set(v8::Set::new(scope).into());
}

fn gpu_device_empty_set_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUDevice") {
        return;
    }
    rv.set(v8::Set::new(scope).into());
}

fn gpu_device_undefined_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUDevice") {
        return;
    }
    rv.set(v8::undefined(scope).into());
}

fn gpu_adapter_undefined_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUAdapter") {
        return;
    }
    rv.set(v8::undefined(scope).into());
}

fn gpu_adapter_info_empty_string_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUAdapterInfo") {
        return;
    }
    rv.set(v8::String::empty(scope).into());
}

fn gpu_adapter_info_zero_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUAdapterInfo") {
        return;
    }
    rv.set_uint32(0);
}

fn gpu_adapter_info_false_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUAdapterInfo") {
        return;
    }
    rv.set(v8::Boolean::new(scope, false).into());
}

fn gpu_empty_buffer_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUBuffer") {
        return;
    }
    rv.set(v8::ArrayBuffer::new(scope, 0).into());
}

fn gpu_null_promise_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPU") {
        return;
    }
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    resolver.resolve(scope, v8::null(scope).into());
    rv.set(resolver.get_promise(scope).into());
}

fn gpu_adapter_promise_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUAdapter") {
        return;
    }
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    resolver.resolve(scope, v8::undefined(scope).into());
    rv.set(resolver.get_promise(scope).into());
}

fn gpu_undefined_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUDevice") {
        return;
    }
    rv.set(v8::undefined(scope).into());
}

fn gpu_encoder_undefined_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !gpu_receiver(scope, &args, "GPUCommandEncoder") {
        return;
    }
    rv.set(v8::undefined(scope).into());
}

use crate::context_bootstrap::feature_policy_profile::{allowed_features as feature_policy_allowed_features_callback, all_features as feature_policy_features_callback, allows_feature as feature_policy_allows_callback, get_allowlist as feature_policy_get_allowlist_callback};
fn dom_rect_list_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<v8::Local<'s, v8::Array>> {
    let Ok(array) = v8::Local::<v8::Array>::try_from(args.this()) else {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return None;
    };
    Some(array)
}

fn dom_rect_list_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(array) = dom_rect_list_receiver(scope, &args) else {
        return;
    };
    rv.set_uint32(array.length());
}

fn dom_rect_list_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(array) = dom_rect_list_receiver(scope, &args) else {
        return;
    };
    let index = args.get(0).uint32_value(scope).unwrap_or(u32::MAX);
    rv.set(
        array
            .get_index(scope, index)
            .unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSTransformValue)]
struct CSSTransformValueSurfaceDeclaration {
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSTransformValue"), enumerable)]
    entries: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSTransformValue"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSTransformValue"), enumerable)]
    values: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSTransformValue"), enumerable)]
    for_each: (),
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSTransformValue"), enumerable)]
    length: (),
    #[webapi(accessor_property, name = "is2D", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSTransformValue"), enumerable)]
    is2_d: (),
    #[webapi(method, name = "toMatrix", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSTransformValue"), enumerable)]
    to_matrix: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSTransformValue"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSTransition)]
struct CSSTransitionSurfaceDeclaration {
    #[webapi(accessor_property, name = "transitionProperty", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSTransition"), enumerable)]
    transition_property: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSTranslate)]
struct CSSTranslateSurfaceDeclaration {
    #[webapi(accessor_property, name = "x", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSTranslate"), enumerable)]
    x: (),
    #[webapi(accessor_property, name = "y", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSTranslate"), enumerable)]
    y: (),
    #[webapi(accessor_property, name = "z", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSTranslate"), enumerable)]
    z: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSUnparsedValue)]
struct CSSUnparsedValueSurfaceDeclaration {
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSUnparsedValue"), enumerable)]
    entries: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSUnparsedValue"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSUnparsedValue"), enumerable)]
    values: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSUnparsedValue"), enumerable)]
    for_each: (),
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSUnparsedValue"), enumerable)]
    length: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSUnparsedValue"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSVariableReferenceValue)]
struct CSSVariableReferenceValueSurfaceDeclaration {
    #[webapi(accessor_property, name = "variable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSVariableReferenceValue"), enumerable)]
    variable: (),
    #[webapi(accessor_property, name = "fallback", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSVariableReferenceValue"), enumerable)]
    fallback: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSViewTransitionRule)]
struct CSSViewTransitionRuleSurfaceDeclaration {
    #[webapi(accessor_property, name = "navigation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSViewTransitionRule"), enumerable)]
    navigation: (),
    #[webapi(accessor_property, name = "types", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSViewTransitionRule"), enumerable)]
    types: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CaptureController)]
struct CaptureControllerSurfaceDeclaration {
    #[webapi(method, name = "setFocusBehavior", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CaptureController"), enumerable)]
    set_focus_behavior: (),
    #[webapi(accessor_property, name = "zoomLevel", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CaptureController"), enumerable)]
    zoom_level: (),
    #[webapi(accessor_property, name = "onzoomlevelchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CaptureController"), enumerable)]
    onzoomlevelchange: (),
    #[webapi(method, name = "decreaseZoomLevel", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CaptureController"), enumerable)]
    decrease_zoom_level: (),
    #[webapi(method, name = "forwardWheel", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CaptureController"), enumerable)]
    forward_wheel: (),
    #[webapi(method, name = "getSupportedZoomLevels", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CaptureController"), enumerable)]
    get_supported_zoom_levels: (),
    #[webapi(method, name = "increaseZoomLevel", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CaptureController"), enumerable)]
    increase_zoom_level: (),
    #[webapi(method, name = "resetZoomLevel", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CaptureController"), enumerable)]
    reset_zoom_level: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ChapterInformation)]
struct ChapterInformationSurfaceDeclaration {
    #[webapi(accessor_property, name = "title", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ChapterInformation"), enumerable)]
    title: (),
    #[webapi(accessor_property, name = "startTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ChapterInformation"), enumerable)]
    start_time: (),
    #[webapi(accessor_property, name = "artwork", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ChapterInformation"), enumerable)]
    artwork: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CharacterBoundsUpdateEvent)]
struct CharacterBoundsUpdateEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "rangeStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CharacterBoundsUpdateEvent"), enumerable)]
    range_start: (),
    #[webapi(accessor_property, name = "rangeEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CharacterBoundsUpdateEvent"), enumerable)]
    range_end: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ClipboardChangeEvent)]
struct ClipboardChangeEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "types", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ClipboardChangeEvent"), enumerable)]
    types: (),
    #[webapi(accessor_property, name = "changeId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ClipboardChangeEvent"), enumerable)]
    change_id: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CloseWatcher)]
struct CloseWatcherSurfaceDeclaration {
    #[webapi(accessor_property, name = "oncancel", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CloseWatcher"), enumerable)]
    oncancel: (),
    #[webapi(accessor_property, name = "onclose", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CloseWatcher"), enumerable)]
    onclose: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CloseWatcher"), enumerable)]
    close: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CloseWatcher"), enumerable)]
    destroy: (),
    #[webapi(method, name = "requestClose", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CloseWatcher"), enumerable)]
    request_close: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ConstantSourceNode)]
struct ConstantSourceNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "offset", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ConstantSourceNode"), enumerable)]
    offset: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ConvolverNode)]
struct ConvolverNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "buffer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "ConvolverNode"), enumerable)]
    buffer: (),
    #[webapi(accessor_property, name = "normalize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "ConvolverNode"), enumerable)]
    normalize: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CookieChangeEvent)]
struct CookieChangeEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "changed", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CookieChangeEvent"), enumerable)]
    changed: (),
    #[webapi(accessor_property, name = "deleted", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CookieChangeEvent"), enumerable)]
    deleted: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CookieStore)]
struct CookieStoreSurfaceDeclaration {
    #[webapi(method, name = "delete", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CookieStore"), enumerable)]
    delete: (),
    #[webapi(method, name = "get", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CookieStore"), enumerable)]
    get: (),
    #[webapi(method, name = "getAll", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CookieStore"), enumerable)]
    get_all: (),
    #[webapi(method, name = "set", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CookieStore"), enumerable)]
    set: (),
    #[webapi(accessor_property, name = "onchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CookieStore"), enumerable)]
    onchange: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CookieStoreManager)]
struct CookieStoreManagerSurfaceDeclaration {
    #[webapi(method, name = "getSubscriptions", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CookieStoreManager"), enumerable)]
    get_subscriptions: (),
    #[webapi(method, name = "subscribe", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CookieStoreManager"), enumerable)]
    subscribe: (),
    #[webapi(method, name = "unsubscribe", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CookieStoreManager"), enumerable)]
    unsubscribe: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CrashReportContext)]
struct CrashReportContextSurfaceDeclaration {
    #[webapi(method, name = "delete", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CrashReportContext"), enumerable)]
    delete: (),
    #[webapi(method, name = "initialize", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CrashReportContext"), enumerable)]
    initialize: (),
    #[webapi(method, name = "set", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CrashReportContext"), enumerable)]
    set: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CreateMonitor)]
struct CreateMonitorSurfaceDeclaration {
    #[webapi(accessor_property, name = "ondownloadprogress", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CreateMonitor"), enumerable)]
    ondownloadprogress: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Credential)]
struct CredentialSurfaceDeclaration {
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Credential"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Credential"), enumerable)]
    type_: (),
    #[webapi(static_method, name = "isConditionalMediationAvailable", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Credential"), enumerable)]
    is_conditional_mediation_available: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CredentialsContainer)]
struct CredentialsContainerSurfaceDeclaration {
    #[webapi(method, name = "create", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CredentialsContainer"), enumerable)]
    create: (),
    #[webapi(method, name = "get", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CredentialsContainer"), enumerable)]
    get: (),
    #[webapi(method, name = "preventSilentAccess", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CredentialsContainer"), enumerable)]
    prevent_silent_access: (),
    #[webapi(method, name = "store", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CredentialsContainer"), enumerable)]
    store: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CropTarget)]
struct CropTargetSurfaceDeclaration {
    #[webapi(static_method, name = "fromElement", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CropTarget"), enumerable)]
    from_element: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMRectList)]
struct DOMRectListSurfaceDeclaration {
    #[webapi(accessor_property, name = "length", getter = dom_rect_list_length_getter, enumerable)]
    length: (),
    #[webapi(method, name = "item", length = 1, callback = dom_rect_list_item_callback, enumerable)]
    item: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "DOMRectList"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DelayNode)]
struct DelayNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "delayTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DelayNode"), enumerable)]
    delay_time: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DelegatedInkTrailPresenter)]
struct DelegatedInkTrailPresenterSurfaceDeclaration {
    #[webapi(accessor_property, name = "presentationArea", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DelegatedInkTrailPresenter"), enumerable)]
    presentation_area: (),
    #[webapi(method, name = "updateInkTrailStartPoint", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "DelegatedInkTrailPresenter"), enumerable)]
    update_ink_trail_start_point: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DevicePosture)]
struct DevicePostureSurfaceDeclaration {
    #[webapi(accessor_property, name = "type", getter = device_posture_type_getter, enumerable)]
    type_: (),
    #[webapi(accessor_property, name = "onchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "DevicePosture"), enumerable)]
    onchange: (),
}

fn device_posture_type_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::DevicePosture::is_instance(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(crate::util::v8str(scope, "continuous").into());
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DigitalCredential)]
struct DigitalCredentialSurfaceDeclaration {
    #[webapi(accessor_property, name = "protocol", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DigitalCredential"), enumerable)]
    protocol: (),
    #[webapi(accessor_property, name = "data", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DigitalCredential"), enumerable)]
    data: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "DigitalCredential"), enumerable)]
    to_json: (),
    #[webapi(static_method, name = "userAgentAllowsProtocol", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "DigitalCredential"), enumerable)]
    user_agent_allows_protocol: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DocumentPictureInPicture)]
struct DocumentPictureInPictureSurfaceDeclaration {
    #[webapi(accessor_property, name = "window", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DocumentPictureInPicture"), enumerable)]
    window: (),
    #[webapi(accessor_property, name = "onenter", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "DocumentPictureInPicture"), enumerable)]
    onenter: (),
    #[webapi(method, name = "requestWindow", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "DocumentPictureInPicture"), enumerable)]
    request_window: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DocumentPictureInPictureEvent)]
struct DocumentPictureInPictureEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "window", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DocumentPictureInPictureEvent"), enumerable)]
    window: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::EditContext)]
struct EditContextSurfaceDeclaration {
    #[webapi(accessor_property, name = "text", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    text: (),
    #[webapi(accessor_property, name = "selectionStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    selection_start: (),
    #[webapi(accessor_property, name = "selectionEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    selection_end: (),
    #[webapi(accessor_property, name = "characterBoundsRangeStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    character_bounds_range_start: (),
    #[webapi(accessor_property, name = "ontextupdate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    ontextupdate: (),
    #[webapi(accessor_property, name = "ontextformatupdate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    ontextformatupdate: (),
    #[webapi(accessor_property, name = "oncharacterboundsupdate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    oncharacterboundsupdate: (),
    #[webapi(accessor_property, name = "oncompositionstart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    oncompositionstart: (),
    #[webapi(accessor_property, name = "oncompositionend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    oncompositionend: (),
    #[webapi(method, name = "attachedElements", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    attached_elements: (),
    #[webapi(method, name = "characterBounds", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    character_bounds: (),
    #[webapi(method, name = "updateCharacterBounds", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    update_character_bounds: (),
    #[webapi(method, name = "updateControlBounds", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    update_control_bounds: (),
    #[webapi(method, name = "updateSelection", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    update_selection: (),
    #[webapi(method, name = "updateSelectionBounds", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    update_selection_bounds: (),
    #[webapi(method, name = "updateText", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EditContext"), enumerable)]
    update_text: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::EncodedAudioChunk)]
struct EncodedAudioChunkSurfaceDeclaration {
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EncodedAudioChunk"), enumerable)]
    type_: (),
    #[webapi(accessor_property, name = "timestamp", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EncodedAudioChunk"), enumerable)]
    timestamp: (),
    #[webapi(accessor_property, name = "byteLength", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EncodedAudioChunk"), enumerable)]
    byte_length: (),
    #[webapi(accessor_property, name = "duration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EncodedAudioChunk"), enumerable)]
    duration: (),
    #[webapi(method, name = "copyTo", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EncodedAudioChunk"), enumerable)]
    copy_to: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::EyeDropper)]
struct EyeDropperSurfaceDeclaration {
    #[webapi(method, name = "open", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EyeDropper"), enumerable)]
    open: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FeaturePolicy)]
struct FeaturePolicySurfaceDeclaration {
    #[webapi(method, name = "allowedFeatures", length = 0, callback = feature_policy_allowed_features_callback, enumerable)]
    allowed_features: (),
    #[webapi(method, name = "allowsFeature", length = 1, callback = feature_policy_allows_callback, enumerable)]
    allows_feature: (),
    #[webapi(method, name = "features", length = 0, callback = feature_policy_features_callback, enumerable)]
    features: (),
    #[webapi(method, name = "getAllowlistForFeature", length = 1, callback = feature_policy_get_allowlist_callback, enumerable)]
    get_allowlist_for_feature: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FederatedCredential)]
struct FederatedCredentialSurfaceDeclaration {
    #[webapi(accessor_property, name = "provider", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "FederatedCredential"), enumerable)]
    provider: (),
    #[webapi(accessor_property, name = "protocol", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "FederatedCredential"), enumerable)]
    protocol: (),
    #[webapi(accessor_property, name = "name", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "FederatedCredential"), enumerable)]
    name: (),
    #[webapi(accessor_property, name = "iconURL", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "FederatedCredential"), enumerable)]
    icon_url: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Fence)]
struct FenceSurfaceDeclaration {
    #[webapi(method, name = "getNestedConfigs", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Fence"), enumerable)]
    get_nested_configs: (),
    #[webapi(method, name = "reportEvent", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Fence"), enumerable)]
    report_event: (),
    #[webapi(method, name = "setReportEventDataForAutomaticBeacons", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Fence"), enumerable)]
    set_report_event_data_for_automatic_beacons: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FetchLaterResult)]
struct FetchLaterResultSurfaceDeclaration {
    #[webapi(accessor_property, name = "activated", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "FetchLaterResult"), enumerable)]
    activated: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FileSystemObserver)]
struct FileSystemObserverSurfaceDeclaration {
    #[webapi(method, name = "disconnect", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "FileSystemObserver"), enumerable)]
    disconnect: (),
    #[webapi(method, name = "observe", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "FileSystemObserver"), enumerable)]
    observe: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FontData)]
struct FontDataSurfaceDeclaration {
    #[webapi(accessor_property, name = "postscriptName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "FontData"), enumerable)]
    postscript_name: (),
    #[webapi(accessor_property, name = "fullName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "FontData"), enumerable)]
    full_name: (),
    #[webapi(accessor_property, name = "family", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "FontData"), enumerable)]
    family: (),
    #[webapi(accessor_property, name = "style", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "FontData"), enumerable)]
    style: (),
    #[webapi(method, name = "blob", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "FontData"), enumerable)]
    blob: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPU)]
struct GPUSurfaceDeclaration {
    #[webapi(accessor_property, name = "wgslLanguageFeatures", getter = gpu_empty_set_getter, data = crate::util::v8str(scope, "GPU"), enumerable)]
    wgsl_language_features: (),
    #[webapi(method, name = "getPreferredCanvasFormat", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPU"), enumerable)]
    get_preferred_canvas_format: (),
    #[webapi(method, name = "requestAdapter", length = 0, callback = gpu_null_promise_callback, data = crate::util::v8str(scope, "GPU"), enumerable)]
    request_adapter: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUAdapter)]
struct GPUAdapterSurfaceDeclaration {
    #[webapi(accessor_property, name = "features", getter = gpu_adapter_empty_set_getter, data = crate::util::v8str(scope, "GPUAdapter"), enumerable)]
    features: (),
    #[webapi(accessor_property, name = "limits", getter = gpu_adapter_empty_set_getter, data = crate::util::v8str(scope, "GPUAdapter"), enumerable)]
    limits: (),
    #[webapi(accessor_property, name = "info", getter = gpu_adapter_undefined_getter, data = crate::util::v8str(scope, "GPUAdapter"), enumerable)]
    info: (),
    #[webapi(method, name = "requestDevice", length = 0, callback = gpu_adapter_promise_callback, data = crate::util::v8str(scope, "GPUAdapter"), enumerable)]
    request_device: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUAdapterInfo)]
struct GPUAdapterInfoSurfaceDeclaration {
    #[webapi(accessor_property, name = "vendor", getter = gpu_adapter_info_empty_string_getter, data = crate::util::v8str(scope, "GPUAdapterInfo"), enumerable)]
    vendor: (),
    #[webapi(accessor_property, name = "architecture", getter = gpu_adapter_info_empty_string_getter, data = crate::util::v8str(scope, "GPUAdapterInfo"), enumerable)]
    architecture: (),
    #[webapi(accessor_property, name = "device", getter = gpu_adapter_info_empty_string_getter, data = crate::util::v8str(scope, "GPUAdapterInfo"), enumerable)]
    device: (),
    #[webapi(accessor_property, name = "description", getter = gpu_adapter_info_empty_string_getter, data = crate::util::v8str(scope, "GPUAdapterInfo"), enumerable)]
    description: (),
    #[webapi(accessor_property, name = "subgroupMinSize", getter = gpu_adapter_info_zero_getter, data = crate::util::v8str(scope, "GPUAdapterInfo"), enumerable)]
    subgroup_min_size: (),
    #[webapi(accessor_property, name = "subgroupMaxSize", getter = gpu_adapter_info_zero_getter, data = crate::util::v8str(scope, "GPUAdapterInfo"), enumerable)]
    subgroup_max_size: (),
    #[webapi(accessor_property, name = "isFallbackAdapter", getter = gpu_adapter_info_false_getter, data = crate::util::v8str(scope, "GPUAdapterInfo"), enumerable)]
    is_fallback_adapter: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUBindGroup)]
struct GPUBindGroupSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUBindGroup"), enumerable)]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUBindGroupLayout)]
struct GPUBindGroupLayoutSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUBindGroupLayout::label"), enumerable)]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUBuffer)]
struct GPUBufferSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUBuffer"), enumerable)]
    size: (),
    #[webapi(accessor_property, name = "usage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUBuffer"), enumerable)]
    usage: (),
    #[webapi(accessor_property, name = "mapState", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUBuffer"), enumerable)]
    map_state: (),
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUBuffer::label"), enumerable)]
    label: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUBuffer"), enumerable)]
    destroy: (),
    #[webapi(method, name = "getMappedRange", length = 0, callback = gpu_empty_buffer_callback, data = crate::util::v8str(scope, "GPUBuffer"), enumerable)]
    get_mapped_range: (),
    #[webapi(method, name = "mapAsync", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUBuffer"), enumerable)]
    map_async: (),
    #[webapi(method, name = "unmap", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUBuffer"), enumerable)]
    unmap: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUCanvasContext)]
struct GPUCanvasContextSurfaceDeclaration {
    #[webapi(accessor_property, name = "canvas", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUCanvasContext"), enumerable)]
    canvas: (),
    #[webapi(method, name = "configure", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCanvasContext"), enumerable)]
    configure: (),
    #[webapi(method, name = "getConfiguration", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCanvasContext"), enumerable)]
    get_configuration: (),
    #[webapi(method, name = "getCurrentTexture", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCanvasContext"), enumerable)]
    get_current_texture: (),
    #[webapi(method, name = "unconfigure", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCanvasContext"), enumerable)]
    unconfigure: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUCommandBuffer)]
struct GPUCommandBufferSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUCommandBuffer"), enumerable)]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUCommandEncoder)]
struct GPUCommandEncoderSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUCommandEncoder::label"), enumerable)]
    label: (),
    #[webapi(method, name = "beginComputePass", length = 0, callback = gpu_encoder_undefined_method, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    begin_compute_pass: (),
    #[webapi(method, name = "beginRenderPass", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    begin_render_pass: (),
    #[webapi(method, name = "copyBufferToTexture", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    copy_buffer_to_texture: (),
    #[webapi(method, name = "copyTextureToBuffer", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    copy_texture_to_buffer: (),
    #[webapi(method, name = "copyTextureToTexture", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    copy_texture_to_texture: (),
    #[webapi(method, name = "finish", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    finish: (),
    #[webapi(method, name = "insertDebugMarker", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    insert_debug_marker: (),
    #[webapi(method, name = "pushDebugGroup", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    push_debug_group: (),
    #[webapi(method, name = "clearBuffer", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    clear_buffer: (),
    #[webapi(method, name = "copyBufferToBuffer", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    copy_buffer_to_buffer: (),
    #[webapi(method, name = "popDebugGroup", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    pop_debug_group: (),
    #[webapi(method, name = "resolveQuerySet", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUCommandEncoder"), enumerable)]
    resolve_query_set: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUCompilationInfo)]
struct GPUCompilationInfoSurfaceDeclaration {
    #[webapi(accessor_property, name = "messages", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUCompilationInfo"), enumerable)]
    messages: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUCompilationMessage)]
struct GPUCompilationMessageSurfaceDeclaration {
    #[webapi(accessor_property, name = "message", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUCompilationMessage"), enumerable)]
    message: (),
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUCompilationMessage"), enumerable)]
    type_: (),
    #[webapi(accessor_property, name = "lineNum", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUCompilationMessage"), enumerable)]
    line_num: (),
    #[webapi(accessor_property, name = "linePos", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUCompilationMessage"), enumerable)]
    line_pos: (),
    #[webapi(accessor_property, name = "offset", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUCompilationMessage"), enumerable)]
    offset: (),
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUCompilationMessage"), enumerable)]
    length: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUComputePassEncoder)]
struct GPUComputePassEncoderSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder::label"), enumerable)]
    label: (),
    #[webapi(method, name = "insertDebugMarker", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    insert_debug_marker: (),
    #[webapi(method, name = "pushDebugGroup", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    push_debug_group: (),
    #[webapi(method, name = "setImmediates", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    set_immediates: (),
    #[webapi(method, name = "dispatchWorkgroups", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    dispatch_workgroups: (),
    #[webapi(method, name = "dispatchWorkgroupsIndirect", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    dispatch_workgroups_indirect: (),
    #[webapi(method, name = "end", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    end: (),
    #[webapi(method, name = "popDebugGroup", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    pop_debug_group: (),
    #[webapi(method, name = "setBindGroup", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    set_bind_group: (),
    #[webapi(method, name = "setPipeline", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    set_pipeline: (),
    #[webapi(method, name = "writeTimestamp", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePassEncoder"), enumerable)]
    write_timestamp: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUComputePipeline)]
struct GPUComputePipelineSurfaceDeclaration {
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUComputePipeline::label"), enumerable)]
    label: (),
    #[webapi(method, name = "getBindGroupLayout", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUComputePipeline"), enumerable)]
    get_bind_group_layout: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUDevice)]
struct GPUDeviceSurfaceDeclaration {
    #[webapi(accessor_property, name = "features", getter = gpu_device_empty_set_getter, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    features: (),
    #[webapi(accessor_property, name = "limits", getter = gpu_device_empty_set_getter, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    limits: (),
    #[webapi(accessor_property, name = "adapterInfo", getter = gpu_device_undefined_getter, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    adapter_info: (),
    #[webapi(accessor_property, name = "lost", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    lost: (),
    #[webapi(accessor_property, name = "queue", getter = gpu_device_undefined_getter, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    queue: (),
    #[webapi(accessor_property, name = "onuncapturederror", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    onuncapturederror: (),
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    label: (),
    #[webapi(method, name = "createBindGroup", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_bind_group: (),
    #[webapi(method, name = "createBindGroupLayout", length = 1, callback = gpu_undefined_method, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_bind_group_layout: (),
    #[webapi(method, name = "createBuffer", length = 1, callback = gpu_undefined_method, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_buffer: (),
    #[webapi(method, name = "createCommandEncoder", length = 0, callback = gpu_undefined_method, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_command_encoder: (),
    #[webapi(method, name = "createComputePipeline", length = 1, callback = gpu_undefined_method, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_compute_pipeline: (),
    #[webapi(method, name = "createComputePipelineAsync", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_compute_pipeline_async: (),
    #[webapi(method, name = "createPipelineLayout", length = 1, callback = gpu_undefined_method, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_pipeline_layout: (),
    #[webapi(method, name = "createQuerySet", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_query_set: (),
    #[webapi(method, name = "createRenderBundleEncoder", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_render_bundle_encoder: (),
    #[webapi(method, name = "createRenderPipeline", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_render_pipeline: (),
    #[webapi(method, name = "createRenderPipelineAsync", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_render_pipeline_async: (),
    #[webapi(method, name = "createSampler", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_sampler: (),
    #[webapi(method, name = "createShaderModule", length = 1, callback = gpu_undefined_method, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_shader_module: (),
    #[webapi(method, name = "createTexture", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    create_texture: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    destroy: (),
    #[webapi(method, name = "importExternalTexture", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    import_external_texture: (),
    #[webapi(method, name = "popErrorScope", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    pop_error_scope: (),
    #[webapi(method, name = "pushErrorScope", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "GPUDevice"), enumerable)]
    push_error_scope: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GPUDeviceLostInfo)]
struct GPUDeviceLostInfoSurfaceDeclaration {
    #[webapi(accessor_property, name = "reason", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUDeviceLostInfo"), enumerable)]
    reason: (),
    #[webapi(accessor_property, name = "message", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "GPUDeviceLostInfo"), enumerable)]
    message: (),
}

/// 参数为作用域、模板和接口名；按固定源码序列安装纯占位成员，无返回值或 Rust 错误；只在模板创建时调用，不排序 Realm 对象。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "CSSTransformValue" => {
            CSSTransformValueSurfaceDeclaration::initialize_template(scope, template);
            CSSTransformValueSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSTransition" => {
            CSSTransitionSurfaceDeclaration::initialize_template(scope, template);
            CSSTransitionSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSTranslate" => {
            CSSTranslateSurfaceDeclaration::initialize_template(scope, template);
            CSSTranslateSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSUnparsedValue" => {
            CSSUnparsedValueSurfaceDeclaration::initialize_template(scope, template);
            CSSUnparsedValueSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSVariableReferenceValue" => {
            CSSVariableReferenceValueSurfaceDeclaration::initialize_template(scope, template);
            CSSVariableReferenceValueSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "CSSViewTransitionRule" => {
            CSSViewTransitionRuleSurfaceDeclaration::initialize_template(scope, template);
            CSSViewTransitionRuleSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "CaptureController" => {
            CaptureControllerSurfaceDeclaration::initialize_template(scope, template);
            CaptureControllerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ChapterInformation" => {
            ChapterInformationSurfaceDeclaration::initialize_template(scope, template);
            ChapterInformationSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CharacterBoundsUpdateEvent" => {
            CharacterBoundsUpdateEventSurfaceDeclaration::initialize_template(scope, template);
            CharacterBoundsUpdateEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "ClipboardChangeEvent" => {
            ClipboardChangeEventSurfaceDeclaration::initialize_template(scope, template);
            ClipboardChangeEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CloseWatcher" => {
            CloseWatcherSurfaceDeclaration::initialize_template(scope, template);
            CloseWatcherSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ConstantSourceNode" => {
            ConstantSourceNodeSurfaceDeclaration::initialize_template(scope, template);
            ConstantSourceNodeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ConvolverNode" => {
            ConvolverNodeSurfaceDeclaration::initialize_template(scope, template);
            ConvolverNodeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CookieChangeEvent" => {
            CookieChangeEventSurfaceDeclaration::initialize_template(scope, template);
            CookieChangeEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CookieStore" => {
            CookieStoreSurfaceDeclaration::initialize_template(scope, template);
            CookieStoreSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CookieStoreManager" => {
            CookieStoreManagerSurfaceDeclaration::initialize_template(scope, template);
            CookieStoreManagerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CrashReportContext" => {
            CrashReportContextSurfaceDeclaration::initialize_template(scope, template);
            CrashReportContextSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CreateMonitor" => {
            CreateMonitorSurfaceDeclaration::initialize_template(scope, template);
            CreateMonitorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Credential" => {
            CredentialSurfaceDeclaration::initialize_template(scope, template);
            CredentialSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CredentialsContainer" => {
            CredentialsContainerSurfaceDeclaration::initialize_template(scope, template);
            CredentialsContainerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CropTarget" => {
            CropTargetSurfaceDeclaration::initialize_template(scope, template);
            CropTargetSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "DOMRectList" => {
            DOMRectListSurfaceDeclaration::initialize_template(scope, template);
            DOMRectListSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "DelayNode" => {
            DelayNodeSurfaceDeclaration::initialize_template(scope, template);
            DelayNodeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "DelegatedInkTrailPresenter" => {
            DelegatedInkTrailPresenterSurfaceDeclaration::initialize_template(scope, template);
            DelegatedInkTrailPresenterSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "DevicePosture" => {
            DevicePostureSurfaceDeclaration::initialize_template(scope, template);
            DevicePostureSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "DigitalCredential" => {
            DigitalCredentialSurfaceDeclaration::initialize_template(scope, template);
            DigitalCredentialSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "DocumentPictureInPicture" => {
            DocumentPictureInPictureSurfaceDeclaration::initialize_template(scope, template);
            DocumentPictureInPictureSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "DocumentPictureInPictureEvent" => {
            DocumentPictureInPictureEventSurfaceDeclaration::initialize_template(scope, template);
            DocumentPictureInPictureEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "EditContext" => {
            EditContextSurfaceDeclaration::initialize_template(scope, template);
            EditContextSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "EncodedAudioChunk" => {
            EncodedAudioChunkSurfaceDeclaration::initialize_template(scope, template);
            EncodedAudioChunkSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "EyeDropper" => {
            EyeDropperSurfaceDeclaration::initialize_template(scope, template);
            EyeDropperSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "FeaturePolicy" => {
            FeaturePolicySurfaceDeclaration::initialize_template(scope, template);
            FeaturePolicySurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "FederatedCredential" => {
            FederatedCredentialSurfaceDeclaration::initialize_template(scope, template);
            FederatedCredentialSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Fence" => {
            FenceSurfaceDeclaration::initialize_template(scope, template);
            FenceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "FetchLaterResult" => {
            FetchLaterResultSurfaceDeclaration::initialize_template(scope, template);
            FetchLaterResultSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "FileSystemObserver" => {
            FileSystemObserverSurfaceDeclaration::initialize_template(scope, template);
            FileSystemObserverSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "FontData" => {
            FontDataSurfaceDeclaration::initialize_template(scope, template);
            FontDataSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPU" => {
            GPUSurfaceDeclaration::initialize_template(scope, template);
            GPUSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUAdapter" => {
            GPUAdapterSurfaceDeclaration::initialize_template(scope, template);
            GPUAdapterSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUAdapterInfo" => {
            GPUAdapterInfoSurfaceDeclaration::initialize_template(scope, template);
            GPUAdapterInfoSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUBindGroup" => {
            GPUBindGroupSurfaceDeclaration::initialize_template(scope, template);
            GPUBindGroupSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUBindGroupLayout" => {
            GPUBindGroupLayoutSurfaceDeclaration::initialize_template(scope, template);
            GPUBindGroupLayoutSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUBuffer" => {
            GPUBufferSurfaceDeclaration::initialize_template(scope, template);
            GPUBufferSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUCanvasContext" => {
            GPUCanvasContextSurfaceDeclaration::initialize_template(scope, template);
            GPUCanvasContextSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUCommandBuffer" => {
            GPUCommandBufferSurfaceDeclaration::initialize_template(scope, template);
            GPUCommandBufferSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUCommandEncoder" => {
            GPUCommandEncoderSurfaceDeclaration::initialize_template(scope, template);
            GPUCommandEncoderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUCompilationInfo" => {
            GPUCompilationInfoSurfaceDeclaration::initialize_template(scope, template);
            GPUCompilationInfoSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUCompilationMessage" => {
            GPUCompilationMessageSurfaceDeclaration::initialize_template(scope, template);
            GPUCompilationMessageSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "GPUComputePassEncoder" => {
            GPUComputePassEncoderSurfaceDeclaration::initialize_template(scope, template);
            GPUComputePassEncoderSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "GPUComputePipeline" => {
            GPUComputePipelineSurfaceDeclaration::initialize_template(scope, template);
            GPUComputePipelineSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUDevice" => {
            GPUDeviceSurfaceDeclaration::initialize_template(scope, template);
            GPUDeviceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "GPUDeviceLostInfo" => {
            GPUDeviceLostInfoSurfaceDeclaration::initialize_template(scope, template);
            GPUDeviceLostInfoSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}
