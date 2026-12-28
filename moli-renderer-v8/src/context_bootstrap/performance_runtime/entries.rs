use super::super::performance_observer_runtime::{
    filtered_entry_list_entries, queue_matching_performance_observers,
};
use super::*;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_value, set_private_value,
    throw_type_error, v8str,
};
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Performance.getEntriesByType")]
struct PerformanceGetEntriesByTypeArgs {
    #[webidl(required)]
    entry_type: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Performance.getEntriesByName")]
struct PerformanceGetEntriesByNameArgs {
    #[webidl(required)]
    name: String,
    entry_type: Option<String>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PerformanceEntry, scope_lifetime = 'scope)]
struct PerformanceEntryObjectDeclaration<'scope, 'name, 'entry_type> {
    #[webapi(slot = PERFORMANCE_ENTRY_NAME_SLOT)]
    name: &'name str,

    #[webapi(slot = PERFORMANCE_ENTRY_TYPE_SLOT)]
    entry_type: &'entry_type str,

    #[webapi(slot = PERFORMANCE_ENTRY_START_TIME_SLOT)]
    start_time: f64,

    #[webapi(slot = PERFORMANCE_ENTRY_DURATION_SLOT)]
    duration: f64,

    #[webapi(slot = PERFORMANCE_ENTRY_DETAIL_SLOT)]
    detail: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct PerformanceEntryJsonSnapshotDeclaration {
    name: String,
    entry_type: String,
    start_time: f64,
    duration: f64,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PerformanceResourceTiming)]
struct PerformanceResourceTimingSlotDeclaration {
    #[webapi(slot = PERFORMANCE_RESOURCE_INITIATOR_TYPE_SLOT)]
    initiator_type: String,

    #[webapi(slot = PERFORMANCE_RESOURCE_NEXT_HOP_PROTOCOL_SLOT, constructor_default = "")]
    next_hop_protocol: &'static str,

    #[webapi(slot = PERFORMANCE_RESOURCE_WORKER_START_SLOT, constructor_default)]
    worker_start: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_REDIRECT_START_SLOT, constructor_default)]
    redirect_start: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_REDIRECT_END_SLOT, constructor_default)]
    redirect_end: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_FETCH_START_SLOT, constructor_default)]
    fetch_start: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_DOMAIN_LOOKUP_START_SLOT, constructor_default)]
    domain_lookup_start: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_DOMAIN_LOOKUP_END_SLOT, constructor_default)]
    domain_lookup_end: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_CONNECT_START_SLOT, constructor_default)]
    connect_start: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_CONNECT_END_SLOT, constructor_default)]
    connect_end: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_SECURE_CONNECTION_START_SLOT, constructor_default)]
    secure_connection_start: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_REQUEST_START_SLOT, constructor_default)]
    request_start: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_RESPONSE_START_SLOT, constructor_default)]
    response_start: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_RESPONSE_END_SLOT, constructor_default)]
    response_end: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_TRANSFER_SIZE_SLOT)]
    transfer_size: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_ENCODED_BODY_SIZE_SLOT)]
    encoded_body_size: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_DECODED_BODY_SIZE_SLOT)]
    decoded_body_size: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_RENDER_BLOCKING_STATUS_SLOT)]
    render_blocking_status: String,

    #[webapi(slot = PERFORMANCE_RESOURCE_RESPONSE_STATUS_SLOT)]
    response_status: f64,

    #[webapi(slot = PERFORMANCE_RESOURCE_CONTENT_TYPE_SLOT)]
    content_type: String,
}

/// `PerformanceResourceTiming.toJSON()` 的成员与顺序（真 Chrome 154）；槽位为空的成员由 `derived_timing_value` 给出。
const RESOURCE_TIMING_JSON_MEMBERS: &[(&str, &str)] = &[
    ("name", PERFORMANCE_ENTRY_NAME_SLOT),
    ("entryType", PERFORMANCE_ENTRY_TYPE_SLOT),
    ("startTime", PERFORMANCE_ENTRY_START_TIME_SLOT),
    ("duration", PERFORMANCE_ENTRY_DURATION_SLOT),
    ("navigationId", ""),
    ("initiatorType", PERFORMANCE_RESOURCE_INITIATOR_TYPE_SLOT),
    ("deliveryType", ""),
    ("nextHopProtocol", PERFORMANCE_RESOURCE_NEXT_HOP_PROTOCOL_SLOT),
    ("renderBlockingStatus", PERFORMANCE_RESOURCE_RENDER_BLOCKING_STATUS_SLOT),
    ("contentType", PERFORMANCE_RESOURCE_CONTENT_TYPE_SLOT),
    ("contentEncoding", ""),
    ("workerStart", PERFORMANCE_RESOURCE_WORKER_START_SLOT),
    ("workerRouterEvaluationStart", ""),
    ("workerCacheLookupStart", ""),
    ("workerMatchedSourceType", ""),
    ("workerFinalSourceType", ""),
    ("redirectStart", PERFORMANCE_RESOURCE_REDIRECT_START_SLOT),
    ("redirectEnd", PERFORMANCE_RESOURCE_REDIRECT_END_SLOT),
    ("fetchStart", PERFORMANCE_RESOURCE_FETCH_START_SLOT),
    ("domainLookupStart", PERFORMANCE_RESOURCE_DOMAIN_LOOKUP_START_SLOT),
    ("domainLookupEnd", PERFORMANCE_RESOURCE_DOMAIN_LOOKUP_END_SLOT),
    ("connectStart", PERFORMANCE_RESOURCE_CONNECT_START_SLOT),
    ("secureConnectionStart", PERFORMANCE_RESOURCE_SECURE_CONNECTION_START_SLOT),
    ("connectEnd", PERFORMANCE_RESOURCE_CONNECT_END_SLOT),
    ("requestStart", PERFORMANCE_RESOURCE_REQUEST_START_SLOT),
    ("responseStart", PERFORMANCE_RESOURCE_RESPONSE_START_SLOT),
    ("firstInterimResponseStart", ""),
    ("finalResponseHeadersStart", ""),
    ("responseEnd", PERFORMANCE_RESOURCE_RESPONSE_END_SLOT),
    ("transferSize", PERFORMANCE_RESOURCE_TRANSFER_SIZE_SLOT),
    ("encodedBodySize", PERFORMANCE_RESOURCE_ENCODED_BODY_SIZE_SLOT),
    ("decodedBodySize", PERFORMANCE_RESOURCE_DECODED_BODY_SIZE_SLOT),
    ("responseStatus", PERFORMANCE_RESOURCE_RESPONSE_STATUS_SLOT),
    ("serverTiming", ""),
];

const CONFIDENCE_RATE_SLOT: &str = "__moliBulkValue:PerformanceTimingConfidence::randomizedTriggerRate";
const CONFIDENCE_VALUE_SLOT: &str = "__moliBulkValue:PerformanceTimingConfidence::value";

/// 导航条目的 `confidence` 对象；槽名与占位属性读取一致，因此原型上的两个 getter 直接可用。
#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PerformanceTimingConfidence)]
struct PerformanceTimingConfidenceDeclaration {
    #[webapi(slot = CONFIDENCE_RATE_SLOT)]
    randomized_trigger_rate: f64,

    #[webapi(slot = CONFIDENCE_VALUE_SLOT)]
    value: String,
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct PerformanceTimingConfidenceJsonDeclaration {
    randomized_trigger_rate: f64,
    value: String,
}

/// 真 Chrome 154 冷启动导航的固定触发率。
const CONFIDENCE_TRIGGER_RATE: f64 = 0.4994798;

/// 返回导航条目的 `confidence`，首次读取时创建，之后返回同一对象。
fn navigation_confidence<'s>(scope: &mut v8::PinScope<'s, '_>, entry: v8::Local<'s, v8::Object>) -> v8::Local<'s, v8::Value> {
    const SLOT: &str = "__moliPerformanceNavigationConfidence";
    if let Some(value) = get_private_value(scope, entry, SLOT) { return value; }
    let Ok(value) = PerformanceTimingConfidenceDeclaration::new(CONFIDENCE_TRIGGER_RATE, "low".to_owned()).bind(scope) else { return v8::null(scope).into() };
    set_private_value(scope, entry, SLOT, value.into());
    value.into()
}

/// `PerformanceTimingConfidence.prototype.toJSON()`：返回两个成员的普通对象，receiver 不合法时抛 TypeError。
pub(in crate::context_bootstrap) fn timing_confidence_to_json_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::PerformanceTimingConfidence::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Ok(value) = PerformanceTimingConfidenceJsonDeclaration::new(CONFIDENCE_TRIGGER_RATE, "low".to_owned()).bind(scope) { rv.set(value.into()); }
}

/// 返回没有独立槽位的计时成员 `name`：由其他成员推出，或在 Moli 中恒为缺省值。
pub(super) fn derived_timing_value<'s>(scope: &mut v8::PinScope<'s, '_>, entry: v8::Local<'s, v8::Object>, name: &str) -> v8::Local<'s, v8::Value> {
    match name {
        // Chrome 每个文档一个编号，同一文档内的条目相同；由时间原点推出即可满足。
        "navigationId" => { let origin = super::current_performance_time_origin(scope); v8::Number::new(scope, 100.0 + (origin * 10.0).rem_euclid(9900.0).floor()).into() }
        "finalResponseHeadersStart" => get_private_value(scope, entry, PERFORMANCE_RESOURCE_RESPONSE_START_SLOT).unwrap_or_else(|| v8::Integer::new(scope, 0).into()),
        "contentEncoding" => get_private_value(scope, entry, PERFORMANCE_RESOURCE_CONTENT_ENCODING_SLOT).unwrap_or_else(|| v8::String::empty(scope).into()),
        "serverTiming" => configured_server_timing(scope).into(),
        "confidence" => navigation_confidence(scope, entry),
        "deliveryType" | "workerMatchedSourceType" | "workerFinalSourceType" => v8::String::empty(scope).into(),
        "notRestoredReasons" => v8::null(scope).into(),
        _ => v8::Integer::new(scope, 0).into(),
    }
}

/// `derived_timing_value` 对应的属性读取；回调数据为成员名，receiver 不是计时条目时抛 TypeError。
pub(super) fn derived_timing_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::PerformanceEntry::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let name = args.data().to_rust_string_lossy(scope);
    rv.set(derived_timing_value(scope, args.this(), &name));
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceEntry, receiver)]
struct PerformanceEntryPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = performance_entry_base_attribute_getter_callback,
        data = callback_data_index_value(scope, 0),
        enumerable
    )]
    name: (),
    #[webapi(
        accessor_property,
        getter = performance_entry_base_attribute_getter_callback,
        data = callback_data_index_value(scope, 1),
        enumerable
    )]
    entry_type: (),
    #[webapi(
        accessor_property,
        getter = performance_entry_base_attribute_getter_callback,
        data = callback_data_index_value(scope, 2),
        enumerable
    )]
    start_time: (),
    #[webapi(
        accessor_property,
        getter = performance_entry_base_attribute_getter_callback,
        data = callback_data_index_value(scope, 3),
        enumerable
    )]
    duration: (),
    #[webapi(accessor_property = "navigationId", getter = derived_timing_getter_callback, data = crate::util::v8str(scope, "navigationId"), enumerable)]
    navigation_id: (),
    #[webapi(
        method,
        name = "toJSON",
        length = 0,
        callback = performance_entry_to_json_callback,
        enumerable
    )]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "PerformanceEntryDetail")]
struct PerformanceEntryDetailPrototypeAccessorsDeclaration {
    #[webapi(
        accessor_property,
        getter = performance_entry_detail_attribute_getter_callback,
        data = callback_data_index_value(scope, 0),
        enumerable
    )]
    detail: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceResourceTiming, receiver)]
struct PerformanceResourceTimingPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 0),
        enumerable
    )]
    initiator_type: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 1),
        enumerable
    )]
    next_hop_protocol: (),
    #[webapi(accessor_property = "deliveryType", getter = performance_resource_delivery_type_getter_callback, enumerable)]
    delivery_type: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 2),
        enumerable
    )]
    worker_start: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 3),
        enumerable
    )]
    redirect_start: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 4),
        enumerable
    )]
    redirect_end: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 5),
        enumerable
    )]
    fetch_start: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 6),
        enumerable
    )]
    domain_lookup_start: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 7),
        enumerable
    )]
    domain_lookup_end: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 8),
        enumerable
    )]
    connect_start: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 9),
        enumerable
    )]
    connect_end: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 10),
        enumerable
    )]
    secure_connection_start: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 11),
        enumerable
    )]
    request_start: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 12),
        enumerable
    )]
    response_start: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 13),
        enumerable
    )]
    response_end: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 14),
        enumerable
    )]
    transfer_size: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 15),
        enumerable
    )]
    encoded_body_size: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 16),
        enumerable
    )]
    decoded_body_size: (),
    #[webapi(accessor_property = "serverTiming", getter = performance_resource_server_timing_getter_callback, enumerable)]
    server_timing: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 17),
        enumerable
    )]
    render_blocking_status: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 18),
        enumerable
    )]
    response_status: (),
    #[webapi(
        accessor_property,
        getter = performance_resource_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 19),
        enumerable
    )]
    content_type: (),
    #[webapi(accessor_property = "contentEncoding", getter = derived_timing_getter_callback, data = crate::util::v8str(scope, "contentEncoding"), enumerable)]
    content_encoding: (),
    #[webapi(accessor_property = "finalResponseHeadersStart", getter = derived_timing_getter_callback, data = crate::util::v8str(scope, "finalResponseHeadersStart"), enumerable)]
    final_response_headers_start: (),
    #[webapi(accessor_property = "firstInterimResponseStart", getter = derived_timing_getter_callback, data = crate::util::v8str(scope, "firstInterimResponseStart"), enumerable)]
    first_interim_response_start: (),
    #[webapi(
        method,
        name = "toJSON",
        length = 0,
        callback = performance_resource_timing_to_json_callback,
        enumerable
    )]
    to_json: (),
    #[webapi(accessor_property = "workerRouterEvaluationStart", getter = derived_timing_getter_callback, data = crate::util::v8str(scope, "workerRouterEvaluationStart"), enumerable)]
    worker_router_evaluation_start: (),
    #[webapi(accessor_property = "workerCacheLookupStart", getter = derived_timing_getter_callback, data = crate::util::v8str(scope, "workerCacheLookupStart"), enumerable)]
    worker_cache_lookup_start: (),
    #[webapi(accessor_property = "workerMatchedSourceType", getter = derived_timing_getter_callback, data = crate::util::v8str(scope, "workerMatchedSourceType"), enumerable)]
    worker_matched_source_type: (),
    #[webapi(accessor_property = "workerFinalSourceType", getter = derived_timing_getter_callback, data = crate::util::v8str(scope, "workerFinalSourceType"), enumerable)]
    worker_final_source_type: (),
}

pub(in crate::context_bootstrap) fn install_performance_entry_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "PerformanceEntry" => {
            PerformanceEntryPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceMark" | "PerformanceMeasure" => {
            PerformanceEntryDetailPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceResourceTiming" => {
            PerformanceResourceTimingPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}

fn performance_entry_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let receiver = args.this();
    let Some(name) = performance_entry_slot_string(scope, receiver, PERFORMANCE_ENTRY_NAME_SLOT)
    else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let Some(entry_type) =
        performance_entry_slot_string(scope, receiver, PERFORMANCE_ENTRY_TYPE_SLOT)
    else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let Some(start_time) =
        performance_entry_slot_number(scope, receiver, PERFORMANCE_ENTRY_START_TIME_SLOT)
    else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let Some(duration) =
        performance_entry_slot_number(scope, receiver, PERFORMANCE_ENTRY_DURATION_SLOT)
    else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let snapshot =
        PerformanceEntryJsonSnapshotDeclaration::new(name, entry_type, start_time, duration)
            .bind(scope)
            .expect("PerformanceEntry toJSON snapshot declaration should bind");
    let navigation_id = derived_timing_value(scope, receiver, "navigationId");
    let _ = snapshot.create_data_property(scope, v8str(scope, "navigationId").into(), navigation_id);
    rv.set(snapshot.into());
}

fn performance_resource_timing_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(snapshot) = resource_timing_json_snapshot(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(snapshot.into());
}

pub(super) fn resource_timing_json_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entry: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let output = v8::Object::new(scope);
    for (name, slot) in RESOURCE_TIMING_JSON_MEMBERS {
        let value = if slot.is_empty() { derived_timing_value(scope, entry, name) } else { get_private_value(scope, entry, slot)? };
        let _ = output.create_data_property(scope, v8str(scope, name).into(), value);
    }
    Some(output)
}

fn performance_entry_base_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        PERFORMANCE_ENTRY_BASE_ATTRIBUTE_SLOTS,
        "PerformanceEntry base attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    performance_entry_attribute_getter(scope, args.this(), slot, &mut rv);
}

fn performance_entry_detail_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        PERFORMANCE_ENTRY_DETAIL_ATTRIBUTE_SLOTS,
        "PerformanceEntry detail attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    performance_entry_attribute_getter(scope, args.this(), slot, &mut rv);
}

fn performance_resource_timing_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        PERFORMANCE_RESOURCE_TIMING_ATTRIBUTE_SLOTS,
        "PerformanceResourceTiming attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    performance_entry_attribute_getter(scope, args.this(), slot, &mut rv);
}

pub(in crate::context_bootstrap) fn performance_resource_delivery_type_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::PerformanceResourceTiming::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8str(scope, "").into());
}

pub(in crate::context_bootstrap) fn performance_resource_server_timing_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::PerformanceResourceTiming::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(configured_server_timing(scope).into());
}

/// 返回 `performance.serverTiming` 配置对应的数组；未配置时为空数组。
fn configured_server_timing<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Array> {
    let Some(profile) = crate::fingerprint_profile::profile(scope) else { return v8::Array::new(scope, 0); };
    let Some(config) = profile.section("performance").and_then(|section| section.get("serverTiming")).cloned() else { return v8::Array::new(scope, 0); };
    let Some(fields) = config.as_object() else { return v8::Array::new(scope, 0); };
    let timing = v8::Object::new(scope);
    let name = fields.get("name").and_then(|value| value.as_str()).unwrap_or("timings");
    let description = fields.get("description").and_then(|value| value.as_str()).unwrap_or("");
    let duration = fields.get("duration").and_then(|value| value.as_f64()).unwrap_or(0.0);
    let name_value = v8::String::new(scope, name).unwrap_or_else(|| v8::String::empty(scope));
    let description_value = v8::String::new(scope, description).unwrap_or_else(|| v8::String::empty(scope));
    let _ = timing.create_data_property(scope, v8str(scope, "name").into(), name_value.into());
    let _ = timing.create_data_property(scope, v8str(scope, "description").into(), description_value.into());
    let _ = timing.create_data_property(scope, v8str(scope, "duration").into(), v8::Number::new(scope, duration).into());
    let result = v8::Array::new(scope, 1);
    let _ = result.set_own_index(scope, 0, timing.into());
    result
}

pub(in crate::context_bootstrap) fn performance_server_timing_name_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::PerformanceServerTiming::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8str(scope, "").into());
}

pub(in crate::context_bootstrap) fn performance_server_timing_duration_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::PerformanceServerTiming::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8::Number::new(scope, 0.0).into());
}

fn performance_entry_attribute_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Some(value) = performance_entry_slot_value(scope, object, slot) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(value);
}

pub(in crate::context_bootstrap) fn performance_entry_slot_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, object, slot)
}

pub(in crate::context_bootstrap) fn performance_entry_slot_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<String> {
    let value = performance_entry_slot_value(scope, object, slot)?;
    if value.is_null_or_undefined() {
        return None;
    }
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
}

pub(in crate::context_bootstrap) fn performance_entry_slot_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<f64> {
    performance_entry_slot_value(scope, object, slot).and_then(|value| value.number_value(scope))
}

pub(in crate::context_bootstrap) fn set_performance_entry_slot_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
    value: f64,
) {
    let stored = v8::Number::new(scope, value);
    set_private_value(scope, object, slot, stored.into());
}

const PERFORMANCE_ENTRY_BASE_ATTRIBUTE_SLOTS: &[&str] = &[
    PERFORMANCE_ENTRY_NAME_SLOT,
    PERFORMANCE_ENTRY_TYPE_SLOT,
    PERFORMANCE_ENTRY_START_TIME_SLOT,
    PERFORMANCE_ENTRY_DURATION_SLOT,
];

const PERFORMANCE_ENTRY_DETAIL_ATTRIBUTE_SLOTS: &[&str] = &[PERFORMANCE_ENTRY_DETAIL_SLOT];

const PERFORMANCE_RESOURCE_TIMING_ATTRIBUTE_SLOTS: &[&str] = &[
    PERFORMANCE_RESOURCE_INITIATOR_TYPE_SLOT,
    PERFORMANCE_RESOURCE_NEXT_HOP_PROTOCOL_SLOT,
    PERFORMANCE_RESOURCE_WORKER_START_SLOT,
    PERFORMANCE_RESOURCE_REDIRECT_START_SLOT,
    PERFORMANCE_RESOURCE_REDIRECT_END_SLOT,
    PERFORMANCE_RESOURCE_FETCH_START_SLOT,
    PERFORMANCE_RESOURCE_DOMAIN_LOOKUP_START_SLOT,
    PERFORMANCE_RESOURCE_DOMAIN_LOOKUP_END_SLOT,
    PERFORMANCE_RESOURCE_CONNECT_START_SLOT,
    PERFORMANCE_RESOURCE_CONNECT_END_SLOT,
    PERFORMANCE_RESOURCE_SECURE_CONNECTION_START_SLOT,
    PERFORMANCE_RESOURCE_REQUEST_START_SLOT,
    PERFORMANCE_RESOURCE_RESPONSE_START_SLOT,
    PERFORMANCE_RESOURCE_RESPONSE_END_SLOT,
    PERFORMANCE_RESOURCE_TRANSFER_SIZE_SLOT,
    PERFORMANCE_RESOURCE_ENCODED_BODY_SIZE_SLOT,
    PERFORMANCE_RESOURCE_DECODED_BODY_SIZE_SLOT,
    PERFORMANCE_RESOURCE_RENDER_BLOCKING_STATUS_SLOT,
    PERFORMANCE_RESOURCE_RESPONSE_STATUS_SLOT,
    PERFORMANCE_RESOURCE_CONTENT_TYPE_SLOT,
];

pub(in crate::context_bootstrap) fn performance_get_entries_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    super::install::ensure_navigation_performance_entry(scope, args.this());
    rv.set(filtered_performance_entries(scope, args.this(), None, None).into());
}

pub(in crate::context_bootstrap) fn performance_get_entries_by_type_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<PerformanceGetEntriesByTypeArgs>(scope, &args) else {
        return;
    };
    if matches!(parsed.entry_type.as_str(), "navigation" | "visibility-state") {
        super::install::ensure_navigation_performance_entry(scope, args.this());
    }
    rv.set(filtered_performance_entries(scope, args.this(), Some(&parsed.entry_type), None).into());
}

pub(in crate::context_bootstrap) fn performance_get_entries_by_name_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<PerformanceGetEntriesByNameArgs>(scope, &args) else {
        return;
    };
    if parsed
        .entry_type
        .as_deref()
        .is_none_or(|value| matches!(value, "navigation" | "visibility-state"))
    {
        super::install::ensure_navigation_performance_entry(scope, args.this());
    }
    rv.set(
        filtered_performance_entries(
            scope,
            args.this(),
            parsed.entry_type.as_deref(),
            Some(&parsed.name),
        )
        .into(),
    );
}

pub(super) fn filtered_performance_entries<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    expected_type: Option<&str>,
    expected_name: Option<&str>,
) -> v8::Local<'s, v8::Array> {
    let Some(entries) = performance_slot_array(scope, performance, PERFORMANCE_ENTRIES_SLOT) else {
        return v8::Array::new(scope, 0);
    };
    filtered_entry_list_entries(scope, entries, expected_type, expected_name)
}

pub(super) fn find_latest_performance_mark_start<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<f64> {
    let entries = performance_slot_array(scope, performance, PERFORMANCE_ENTRIES_SLOT)?;
    let mut found = None;
    for index in 0..entries.length() {
        let entry = entries.get_index(scope, index)?;
        let entry = v8::Local::<v8::Object>::try_from(entry).ok()?;
        if performance_entry_slot_string(scope, entry, PERFORMANCE_ENTRY_TYPE_SLOT).as_deref()
            == Some("mark")
            && performance_entry_slot_string(scope, entry, PERFORMANCE_ENTRY_NAME_SLOT).as_deref()
                == Some(name)
        {
            found = performance_entry_slot_number(scope, entry, PERFORMANCE_ENTRY_START_TIME_SLOT);
        }
    }
    found
}

pub(super) fn create_performance_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entry_type: &str,
    name: &str,
    start_time: f64,
    duration: f64,
    detail: Option<v8::Local<'s, v8::Value>>,
) -> v8::Local<'s, v8::Object> {
    let detail = detail.unwrap_or_else(|| v8::null(scope).into());
    let entry = PerformanceEntryObjectDeclaration {
        name,
        entry_type,
        start_time,
        duration,
        detail,
    }
    .bind(scope)
    .expect("PerformanceEntry declaration should bind");
    let prototype_name = match entry_type {
        "navigation" => "PerformanceNavigationTiming",
        "mark" => "PerformanceMark",
        "measure" => "PerformanceMeasure",
        "resource" => "PerformanceResourceTiming",
        "visibility-state" => "VisibilityStateEntry",
        _ => "PerformanceEntry",
    };
    web_api_interfaces::initialize(scope, entry, prototype_name)
        .expect("PerformanceEntry primary interface should initialize");
    if let Ok(prototype) =
        crate::context_bootstrap::ensure_intrinsic_interface_prototype(scope, prototype_name)
    {
        let _ = entry.set_prototype(scope, prototype.into());
    }
    entry
}

pub(super) fn initialize_performance_entry_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entry: v8::Local<'s, v8::Object>,
    entry_type: &str,
    name: &str,
    start_time: f64,
    duration: f64,
    detail: Option<v8::Local<'s, v8::Value>>,
) {
    let detail = detail.unwrap_or_else(|| v8::null(scope).into());
    PerformanceEntryObjectDeclaration {
        name,
        entry_type,
        start_time,
        duration,
        detail,
    }
    .initialize(scope, entry)
    .expect("PerformanceEntry declaration should initialize object");
}

pub(super) fn push_performance_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    entry: v8::Local<'s, v8::Object>,
) {
    let entry_type = performance_entry_slot_string(scope, entry, PERFORMANCE_ENTRY_TYPE_SLOT)
        .unwrap_or_default();
    if entry_type == "resource" {
        queue_matching_performance_observers(scope, entry, &entry_type);
        super::resource_buffer::add_resource_timing_entry(scope, performance, entry);
        return;
    }
    append_performance_entry(scope, performance, entry);
    queue_matching_performance_observers(scope, entry, &entry_type);
}

pub(super) fn append_performance_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    entry: v8::Local<'s, v8::Object>,
) {
    let Some(entries) = performance_slot_array(scope, performance, PERFORMANCE_ENTRIES_SLOT) else {
        return;
    };
    let _ = entries.set_own_index(scope, entries.length(), entry.into());
}

pub(in crate::context_bootstrap) fn initialize_resource_timing_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entry: v8::Local<'s, v8::Object>,
    initiator_type: &str,
    transfer_size: f64,
    encoded_body_size: f64,
    decoded_body_size: f64,
    render_blocking_status: &str,
    response_status: f64,
    content_type: &str,
) {
    PerformanceResourceTimingSlotDeclaration::new(
        initiator_type.to_owned(),
        transfer_size,
        encoded_body_size,
        decoded_body_size,
        render_blocking_status.to_owned(),
        response_status,
        content_type.to_owned(),
    )
    .initialize(scope, entry)
    .expect("PerformanceResourceTiming slot declaration should initialize");
}
