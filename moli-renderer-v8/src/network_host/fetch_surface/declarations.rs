use super::headers::{build_headers_object, headers_entries, headers_list, mark_headers_immutable};
use super::response::{ParsedResponseInit, install_response_body_methods};
use super::*;
use crate::context_bootstrap::{readable_stream_disturbed, readable_stream_locked, tee_body_stream};
pub(in crate::network_host) use crate::util::constructor_prototype;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_value, set_private_value,
    throw_range_error, v8_string,
};
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

pub(in crate::network_host) const REQUEST_METHOD_SLOT: &str = "__lmRequestMethod";
pub(crate) const REQUEST_URL_SLOT: &str = "__lmRequestUrl";
pub(in crate::network_host) const REQUEST_HEADERS_SLOT: &str = "__lmRequestHeaders";
pub(in crate::network_host) const REQUEST_DESTINATION_SLOT: &str = "__lmRequestDestination";
pub(in crate::network_host) const REQUEST_REFERRER_SLOT: &str = "__lmRequestReferrer";
pub(in crate::network_host) const REQUEST_REFERRER_POLICY_SLOT: &str = "__lmRequestReferrerPolicy";
pub(in crate::network_host) const REQUEST_MODE_SLOT: &str = "__lmRequestMode";
pub(in crate::network_host) const REQUEST_CREDENTIALS_SLOT: &str = "__lmRequestCredentials";
pub(in crate::network_host) const REQUEST_CACHE_SLOT: &str = "__lmRequestCache";
pub(in crate::network_host) const REQUEST_REDIRECT_SLOT: &str = "__lmRequestRedirect";
pub(in crate::network_host) const REQUEST_INTEGRITY_SLOT: &str = "__lmRequestIntegrity";
pub(in crate::network_host) const REQUEST_KEEPALIVE_SLOT: &str = "__lmRequestKeepalive";
pub(in crate::network_host) const REQUEST_PRIORITY_SLOT: &str = "__lmRequestPriority";
pub(in crate::network_host) const REQUEST_SIGNAL_SLOT: &str = "__lmRequestSignal";
pub(in crate::network_host) const REQUEST_DUPLEX_SLOT: &str = "__lmRequestDuplex";
pub(in crate::network_host) const REQUEST_IS_HISTORY_NAVIGATION_SLOT: &str =
    "__lmRequestIsHistoryNavigation";
pub(in crate::network_host) const REQUEST_IS_RELOAD_NAVIGATION_SLOT: &str =
    "__lmRequestIsReloadNavigation";
pub(in crate::network_host) const REQUEST_BODY_SLOT: &str = "__lmRequestBody";
pub(in crate::network_host) const REQUEST_BODY_USED_SLOT: &str = "__lmRequestBodyUsed";
pub(crate) const RESPONSE_TYPE_SLOT: &str = "__lmResponseType";
pub(crate) const RESPONSE_URL_SLOT: &str = "__lmResponseUrl";
pub(crate) const RESPONSE_INTERNAL_URL_SLOT: &str = "__lmResponseInternalUrl";
pub(crate) const RESPONSE_INTERNAL_STATUS_SLOT: &str = "__lmResponseInternalStatus";
pub(crate) const RESPONSE_INTERNAL_STATUS_TEXT_SLOT: &str = "__lmResponseInternalStatusText";
pub(crate) const RESPONSE_INTERNAL_HEADERS_SLOT: &str = "__lmResponseInternalHeadersObject";
pub(crate) const RESPONSE_REDIRECTED_SLOT: &str = "__lmResponseRedirected";
pub(crate) const RESPONSE_STATUS_SLOT: &str = "__lmResponseStatus";
pub(crate) const RESPONSE_OK_SLOT: &str = "__lmResponseOk";
pub(crate) const RESPONSE_STATUS_TEXT_SLOT: &str = "__lmResponseStatusText";
pub(crate) const RESPONSE_HEADERS_SLOT: &str = "__lmResponseHeadersObject";
pub(crate) const RESPONSE_BODY_SLOT: &str = "__lmResponseBody";
pub(crate) const RESPONSE_BODY_USED_SLOT: &str = "__lmResponseBodyUsed";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Response, prototype = "Response")]
struct ResponseCloneShellDeclaration<'scope> {
    #[webapi(slot = RESPONSE_BODY_USED_SLOT, init = false)]
    body_used: (),
    #[webapi(slot = RESPONSE_BODY_SLOT)]
    body: Option<v8::Local<'scope, v8::Value>>,
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct ResponseInitObjectDeclaration<'scope> {
    status: Option<f64>,
    status_text: Option<String>,
    headers: Option<v8::Local<'scope, v8::Value>>,
}

#[derive(Default, WebApiObject)]
#[webapi(interface = web_api_interfaces::Response)]
struct ResponseErrorStateDeclaration {
    #[webapi(slot = RESPONSE_TYPE_SLOT, init = string("error"))]
    response_type: (),
    #[webapi(slot = RESPONSE_STATUS_SLOT, init = 0)]
    status: (),
    #[webapi(slot = RESPONSE_OK_SLOT, init = false)]
    ok: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Response, enumerable)]
struct ResponseTemplateMethodsDeclaration {
    #[webapi(static_method = "error", length = 0, callback = response_static_error_callback)]
    error: (),

    #[webapi(static_method = "json", length = 1, callback = response_static_json_callback)]
    json: (),

    #[webapi(
        static_method = "redirect",
        length = 1,
        callback = response_static_redirect_callback
    )]
    redirect: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Request, enumerable)]
struct RequestSlotAccessorsPrefixDeclaration {
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 0))]
    method: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 1))]
    url: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 2))]
    headers: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 3))]
    destination: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 4))]
    referrer: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 5))]
    referrer_policy: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 6))]
    mode: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 7))]
    credentials: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 8))]
    cache: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 9))]
    redirect: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 10))]
    integrity: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 11))]
    keepalive: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 12))]
    signal: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 13))]
    duplex: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 14))]
    is_history_navigation: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 17))]
    body_used: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Request, enumerable)]
struct RequestSlotAccessorsSuffixDeclaration {
    #[webapi(accessor_property, getter = request_target_address_space_getter_callback)]
    target_address_space: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 15))]
    is_reload_navigation: (),
    #[webapi(accessor_property, getter = request_slot_attribute_getter_callback, data = callback_data_index_value(scope, 16))]
    body: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Response, enumerable)]
struct ResponseSlotAccessorsDeclaration {
    #[webapi(accessor_property, name = "type", getter = response_slot_attribute_getter_callback, data = callback_data_index_value(scope, 18))]
    response_type: (),
    #[webapi(accessor_property, getter = response_slot_attribute_getter_callback, data = callback_data_index_value(scope, 19))]
    url: (),
    #[webapi(accessor_property, getter = response_slot_attribute_getter_callback, data = callback_data_index_value(scope, 20))]
    redirected: (),
    #[webapi(accessor_property, getter = response_slot_attribute_getter_callback, data = callback_data_index_value(scope, 21))]
    status: (),
    #[webapi(accessor_property, getter = response_slot_attribute_getter_callback, data = callback_data_index_value(scope, 22))]
    ok: (),
    #[webapi(accessor_property, getter = response_slot_attribute_getter_callback, data = callback_data_index_value(scope, 23))]
    status_text: (),
    #[webapi(accessor_property, getter = response_slot_attribute_getter_callback, data = callback_data_index_value(scope, 24))]
    headers: (),
    #[webapi(accessor_property, getter = response_slot_attribute_getter_callback, data = callback_data_index_value(scope, 25))]
    body: (),
    #[webapi(accessor_property, getter = response_slot_attribute_getter_callback, data = callback_data_index_value(scope, 26))]
    body_used: (),
}

pub(in crate::network_host) fn mark_request_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) {
    web_api_interfaces::Request::DESCRIPTOR
        .initialize(scope, object)
        .expect("Request brand declaration should initialize");
}

pub(crate) fn is_branded_request_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::Request::is_instance(scope, object)
}

pub(crate) fn request_headers_entries<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    request: v8::Local<'s, v8::Object>,
) -> Vec<(String, String)> {
    request_slot_object(scope, request, REQUEST_HEADERS_SLOT)
        .map(|headers| headers_list(scope, headers))
        .unwrap_or_default()
}

pub(crate) fn request_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    request: v8::Local<'s, v8::Object>,
) -> String {
    request_slot_string(scope, request, REQUEST_METHOD_SLOT).unwrap_or_else(|| "GET".to_owned())
}

fn require_request_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    if is_branded_request_object(scope, object) {
        return Some(object);
    }
    throw_type_error(scope, "Illegal invocation");
    None
}

pub(in crate::network_host) fn set_request_slot_value(
    scope: &mut v8::PinScope<'_, '_>,
    request: v8::Local<'_, v8::Object>,
    slot: &str,
    value: v8::Local<'_, v8::Value>,
) {
    set_private_value(scope, request, slot, value);
}

pub(crate) fn set_request_destination_for_service_worker_fetch_event(
    scope: &mut v8::PinScope<'_, '_>,
    request: v8::Local<'_, v8::Object>,
    destination: &str,
) {
    let Some(destination) = v8_string(scope, destination) else {
        return;
    };
    set_request_slot_value(scope, request, REQUEST_DESTINATION_SLOT, destination.into());
}

pub(crate) fn set_request_mode_for_service_worker_fetch_event(
    scope: &mut v8::PinScope<'_, '_>,
    request: v8::Local<'_, v8::Object>,
    mode: &str,
) {
    let Some(mode) = v8_string(scope, mode) else {
        return;
    };
    set_request_slot_value(scope, request, REQUEST_MODE_SLOT, mode.into());
}

pub(crate) fn set_request_reload_navigation_for_service_worker_fetch_event(
    scope: &mut v8::PinScope<'_, '_>,
    request: v8::Local<'_, v8::Object>,
    is_reload: bool,
) {
    set_request_slot_bool(scope, request, REQUEST_IS_RELOAD_NAVIGATION_SLOT, is_reload);
}

pub(in crate::network_host) fn set_request_slot_bool(
    scope: &mut v8::PinScope<'_, '_>,
    request: v8::Local<'_, v8::Object>,
    slot: &str,
    value: bool,
) {
    set_request_slot_value(scope, request, slot, v8::Boolean::new(scope, value).into());
}

/// `Request` 的 `signal`，直接取内部槽。
pub(crate) fn request_signal_value<'s>(scope: &mut v8::PinScope<'s, '_>, request: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Value>> {
    request_slot_value(scope, request, REQUEST_SIGNAL_SLOT)
}

pub(in crate::network_host) fn request_slot_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    request: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, request, slot)
}

pub(in crate::network_host) fn request_slot_bool<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    request: v8::Local<'s, v8::Object>,
    slot: &str,
) -> bool {
    request_slot_value(scope, request, slot).is_some_and(|value| value.boolean_value(scope))
}

pub(crate) fn request_slot_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    request: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<String> {
    request_slot_value(scope, request, slot)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

pub(in crate::network_host) fn request_slot_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    request: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    request_slot_value(scope, request, slot)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

pub(in crate::network_host) fn mark_response_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) {
    web_api_interfaces::Response::DESCRIPTOR
        .initialize(scope, object)
        .expect("Response brand declaration should initialize");
}

pub(crate) fn is_branded_response_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::Response::is_instance(scope, object)
}

fn require_response_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    if is_branded_response_object(scope, object) {
        return Some(object);
    }
    throw_type_error(scope, "Illegal invocation");
    None
}

pub(in crate::network_host) fn set_response_slot_value(
    scope: &mut v8::PinScope<'_, '_>,
    response: v8::Local<'_, v8::Object>,
    slot: &str,
    value: v8::Local<'_, v8::Value>,
) {
    set_private_value(scope, response, slot, value);
}

pub(crate) fn set_response_slot_bool(
    scope: &mut v8::PinScope<'_, '_>,
    response: v8::Local<'_, v8::Object>,
    slot: &str,
    value: bool,
) {
    set_response_slot_value(scope, response, slot, v8::Boolean::new(scope, value).into());
}

pub(crate) fn set_response_slot_string(
    scope: &mut v8::PinScope<'_, '_>,
    response: v8::Local<'_, v8::Object>,
    slot: &str,
    value: &str,
) {
    let Some(value) = v8_string(scope, value) else {
        return;
    };
    set_response_slot_value(scope, response, slot, value.into());
}

pub(in crate::network_host) fn response_slot_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    response: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, response, slot)
}

pub(crate) fn response_slot_bool<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    response: v8::Local<'s, v8::Object>,
    slot: &str,
) -> bool {
    response_slot_value(scope, response, slot).is_some_and(|value| value.boolean_value(scope))
}

pub(crate) fn response_slot_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    response: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<f64> {
    response_slot_value(scope, response, slot).and_then(|value| value.number_value(scope))
}

pub(crate) fn response_slot_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    response: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<String> {
    response_slot_value(scope, response, slot)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

pub(crate) fn response_slot_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    response: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    response_slot_value(scope, response, slot)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

pub(crate) fn consume_webassembly_streaming_response_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let Some(response) = webassembly_streaming_response_object(scope, value) else {
        throw_type_error(
            scope,
            "Failed to execute 'compile' on 'WebAssembly': An argument must be provided, which must be a Response or Promise<Response> object",
        );
        return None;
    };
    if !response_ok(scope, response) {
        throw_type_error(scope, "Failed to execute 'compile' on 'WebAssembly': HTTP status code is not ok");
        return None;
    }
    if !response_content_type(scope, response)
        .is_some_and(|content_type| moli_web_mime::is_webassembly_mime(&content_type))
    {
        throw_type_error(
            scope,
            "Failed to execute 'compile' on 'WebAssembly': Incorrect response MIME type. Expected 'application/wasm'.",
        );
        return None;
    }
    if body_already_used(scope, response, RESPONSE_BODY_USED_SLOT) {
        throw_type_error(
            scope,
            "Failed to execute 'compile' on 'WebAssembly': Cannot compile WebAssembly.Module from an already read Response",
        );
        return None;
    }

    set_response_slot_bool(scope, response, RESPONSE_BODY_USED_SLOT, true);
    match consume_network_body_value_from_object(
        scope,
        response,
        NetworkBodyConsumptionKind::ArrayBuffer,
    ) {
        NetworkBodyConsumption::Ready(value) => Some(value),
        NetworkBodyConsumption::Pending(promise) => Some(promise.into()),
        NetworkBodyConsumption::Rejected(error) => {
            scope.throw_exception(error);
            None
        }
        NetworkBodyConsumption::Failed => {
            throw_type_error(scope, "Failed to fetch");
            None
        }
    }
}

fn webassembly_streaming_response_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Object>> {
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    is_branded_response_object(scope, object).then_some(object)
}

fn response_ok<'s>(scope: &mut v8::PinScope<'s, '_>, response: v8::Local<'s, v8::Object>) -> bool {
    response_slot_bool(scope, response, RESPONSE_OK_SLOT)
}

fn response_content_type<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    response: v8::Local<'s, v8::Object>,
) -> Option<String> {
    let headers = response_slot_object(scope, response, RESPONSE_HEADERS_SLOT)?;
    moli_web_mime::response_header_value(
        &moli_fetch::headers_from_byte_strings(&headers_entries(scope, headers))
            .expect("Headers contain ByteStrings"),
        "content-type",
    )
}

fn request_slot_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(this) = require_request_receiver(scope, args.this()) else {
        return;
    };
    let Some(slot) = callback_data_item(scope, &args, SLOT_ACCESSOR_SLOTS, "slot accessor slots")
    else {
        rv.set_undefined();
        return;
    };
    if slot == REQUEST_BODY_USED_SLOT {
        let body_used = request_slot_bool(scope, this, slot)
            || body_stream_is_disturbed(scope, this, REQUEST_BODY_SLOT, false);
        rv.set(v8::Boolean::new(scope, body_used).into());
        return;
    }
    let value =
        request_slot_value(scope, this, slot).unwrap_or_else(|| v8::undefined(scope).into());
    rv.set(value);
}

fn request_target_address_space_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if require_request_receiver(scope, args.this()).is_some() {
        rv.set(crate::util::v8str(scope, "unknown").into());
    }
}

fn response_slot_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(this) = require_response_receiver(scope, args.this()) else {
        return;
    };
    let Some(slot) = callback_data_item(scope, &args, SLOT_ACCESSOR_SLOTS, "slot accessor slots")
    else {
        rv.set_undefined();
        return;
    };
    if slot == RESPONSE_BODY_USED_SLOT {
        let body_used = response_slot_bool(scope, this, slot)
            || body_stream_is_disturbed(scope, this, RESPONSE_BODY_SLOT, true);
        rv.set(v8::Boolean::new(scope, body_used).into());
        return;
    }
    if slot == RESPONSE_URL_SLOT {
        let url = response_slot_string(scope, this, slot).unwrap_or_default();
        let url = url.split_once('#').map_or(url.as_str(), |(url, _)| url);
        rv.set(
            v8_string(scope, url)
                .map(|value| value.into())
                .unwrap_or_else(|| v8::undefined(scope).into()),
        );
        return;
    }
    let value =
        response_slot_value(scope, this, slot).unwrap_or_else(|| v8::undefined(scope).into());
    rv.set(value);
}

const SLOT_ACCESSOR_SLOTS: &[&str] = &[
    REQUEST_METHOD_SLOT,
    REQUEST_URL_SLOT,
    REQUEST_HEADERS_SLOT,
    REQUEST_DESTINATION_SLOT,
    REQUEST_REFERRER_SLOT,
    REQUEST_REFERRER_POLICY_SLOT,
    REQUEST_MODE_SLOT,
    REQUEST_CREDENTIALS_SLOT,
    REQUEST_CACHE_SLOT,
    REQUEST_REDIRECT_SLOT,
    REQUEST_INTEGRITY_SLOT,
    REQUEST_KEEPALIVE_SLOT,
    REQUEST_SIGNAL_SLOT,
    REQUEST_DUPLEX_SLOT,
    REQUEST_IS_HISTORY_NAVIGATION_SLOT,
    REQUEST_IS_RELOAD_NAVIGATION_SLOT,
    REQUEST_BODY_SLOT,
    REQUEST_BODY_USED_SLOT,
    RESPONSE_TYPE_SLOT,
    RESPONSE_URL_SLOT,
    RESPONSE_REDIRECTED_SLOT,
    RESPONSE_STATUS_SLOT,
    RESPONSE_OK_SLOT,
    RESPONSE_STATUS_TEXT_SLOT,
    RESPONSE_HEADERS_SLOT,
    RESPONSE_BODY_SLOT,
    RESPONSE_BODY_USED_SLOT,
];

