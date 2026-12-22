pub(super) const MIN_LIFECYCLE_TIMING_DELTA_MILLIS: f64 = 0.001;
pub(super) const EVENT_COUNTS_TRACKED_TYPES: &[&str] = &[
    "pointerdown",
    "touchend",
    "input",
    "keydown",
    "mouseleave",
    "mouseenter",
    "drop",
    "beforeinput",
    "pointerenter",
    "dragend",
    "pointercancel",
    "compositionupdate",
    "mousedown",
    "dragleave",
    "dragover",
    "mouseup",
    "pointerover",
    "lostpointercapture",
    "mouseover",
    "gotpointercapture",
    "dblclick",
    "keyup",
    "keypress",
    "pointerup",
    "compositionstart",
    "auxclick",
    "dragstart",
    "touchstart",
    "compositionend",
    "pointerout",
    "dragenter",
    "touchcancel",
    "click",
    "contextmenu",
    "mouseout",
    "pointerleave",
];

const DOM_CONTENT_LOADED_START_INDEX: usize = 0;
pub(super) const DOM_CONTENT_LOADED_END_INDEX: usize = 1;
const LOAD_START_INDEX: usize = 2;
pub(super) const LOAD_END_INDEX: usize = 3;
const LIFECYCLE_TIMESTAMP_COUNT: usize = 4;

const TIMING_NAVIGATION_START_SLOT: &str = "__moliPerformanceTimingNavigationStart";
const TIMING_UNLOAD_EVENT_START_SLOT: &str = "__moliPerformanceTimingUnloadEventStart";
const TIMING_UNLOAD_EVENT_END_SLOT: &str = "__moliPerformanceTimingUnloadEventEnd";
const TIMING_REDIRECT_START_SLOT: &str = "__moliPerformanceTimingRedirectStart";
const TIMING_REDIRECT_END_SLOT: &str = "__moliPerformanceTimingRedirectEnd";
const TIMING_FETCH_START_SLOT: &str = "__moliPerformanceTimingFetchStart";
const TIMING_DOMAIN_LOOKUP_START_SLOT: &str = "__moliPerformanceTimingDomainLookupStart";
const TIMING_DOMAIN_LOOKUP_END_SLOT: &str = "__moliPerformanceTimingDomainLookupEnd";
const TIMING_CONNECT_START_SLOT: &str = "__moliPerformanceTimingConnectStart";
const TIMING_CONNECT_END_SLOT: &str = "__moliPerformanceTimingConnectEnd";
const TIMING_SECURE_CONNECTION_START_SLOT: &str = "__moliPerformanceTimingSecureConnectionStart";
const TIMING_REQUEST_START_SLOT: &str = "__moliPerformanceTimingRequestStart";
const TIMING_RESPONSE_START_SLOT: &str = "__moliPerformanceTimingResponseStart";
const TIMING_RESPONSE_END_SLOT: &str = "__moliPerformanceTimingResponseEnd";
const TIMING_DOM_LOADING_SLOT: &str = "__moliPerformanceTimingDomLoading";
const TIMING_DOM_INTERACTIVE_SLOT: &str = "__moliPerformanceTimingDomInteractive";
const TIMING_DOM_CONTENT_LOADED_START_SLOT: &str = "__moliPerformanceTimingDomContentLoadedEventStart";
const TIMING_DOM_CONTENT_LOADED_END_SLOT: &str = "__moliPerformanceTimingDomContentLoadedEventEnd";
const TIMING_DOM_COMPLETE_SLOT: &str = "__moliPerformanceTimingDomComplete";
const TIMING_LOAD_EVENT_START_SLOT: &str = "__moliPerformanceTimingLoadEventStart";
const TIMING_LOAD_EVENT_END_SLOT: &str = "__moliPerformanceTimingLoadEventEnd";

const PERFORMANCE_TIMING_ATTRIBUTE_SLOTS: &[&str] = &[
    TIMING_NAVIGATION_START_SLOT, TIMING_UNLOAD_EVENT_START_SLOT, TIMING_UNLOAD_EVENT_END_SLOT,
    TIMING_REDIRECT_START_SLOT, TIMING_REDIRECT_END_SLOT, TIMING_FETCH_START_SLOT,
    TIMING_DOMAIN_LOOKUP_START_SLOT, TIMING_DOMAIN_LOOKUP_END_SLOT, TIMING_CONNECT_START_SLOT,
    TIMING_CONNECT_END_SLOT, TIMING_SECURE_CONNECTION_START_SLOT, TIMING_REQUEST_START_SLOT,
    TIMING_RESPONSE_START_SLOT, TIMING_RESPONSE_END_SLOT, TIMING_DOM_LOADING_SLOT,
    TIMING_DOM_INTERACTIVE_SLOT, TIMING_DOM_CONTENT_LOADED_START_SLOT,
    TIMING_DOM_CONTENT_LOADED_END_SLOT, TIMING_DOM_COMPLETE_SLOT, TIMING_LOAD_EVENT_START_SLOT,
    TIMING_LOAD_EVENT_END_SLOT,
];

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Performance)]
struct PerformanceObjectDeclaration<'scope> {
    #[webapi(slot = PERFORMANCE_TIME_ORIGIN_SLOT)]
    time_origin: f64,

    #[webapi(slot = PERFORMANCE_ENTRIES_SLOT, init = "array")]
    entries: (),

    #[webapi(slot = PERFORMANCE_TIMING_SLOT)]
    timing: v8::Local<'scope, v8::Value>,

    #[webapi(slot = PERFORMANCE_NAVIGATION_SLOT)]
    navigation: v8::Local<'scope, v8::Value>,

    #[webapi(slot = PERFORMANCE_EVENT_COUNTS_SLOT)]
    event_counts: v8::Local<'scope, v8::Value>,
}

fn performance_interaction_count_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::Performance::is_instance(scope, args.this()) { crate::util::throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8::Integer::new(scope, 0).into());
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct PerformanceJsonSnapshotDeclaration<'scope> {
    time_origin: Option<v8::Local<'scope, v8::Value>>,
    timing: Option<v8::Local<'scope, v8::Value>>,
    navigation: Option<v8::Local<'scope, v8::Value>>,
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "PerformanceObserver")]
struct PerformanceObserverConstructorDeclaration {
    #[webapi(
        accessor_property,
        getter = performance_observer_supported_entry_types_getter_callback,
        enumerable
    )]
    supported_entry_types: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PerformanceNavigation)]
struct PerformanceNavigationObjectDeclaration {
    #[webapi(slot = PERFORMANCE_NAVIGATION_TYPE_SLOT)]
    navigation_type: f64,

    #[webapi(slot = PERFORMANCE_NAVIGATION_REDIRECT_COUNT_SLOT)]
    redirect_count: f64,
}
#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceNavigation)]
struct PerformanceNavigationConstantsDeclaration {
    #[webapi(constant = "TYPE_NAVIGATE", value = 0.0, dont_delete)]
    type_navigate: (),

    #[webapi(constant = "TYPE_RELOAD", value = 1.0, dont_delete)]
    type_reload: (),

    #[webapi(constant = "TYPE_BACK_FORWARD", value = 2.0, dont_delete)]
    type_back_forward: (),

    #[webapi(constant = "TYPE_RESERVED", value = 255.0, dont_delete)]
    type_reserved: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::EventCounts)]
struct EventCountsObjectDeclaration {
    #[webapi(slot = PERFORMANCE_EVENT_COUNTS_VALUES_SLOT)]
    values: Vec<u32>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Performance, enumerable)]
struct PerformancePrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = performance_attribute_getter_callback,
        data = callback_data_index_value(scope, 0)
    )]
    time_origin: (),

    #[webapi(
        accessor_property,
        getter = super::resource_buffer::on_resource_timing_buffer_full_getter,
        setter = super::resource_buffer::on_resource_timing_buffer_full_setter,
        enumerable
    )]
    onresourcetimingbufferfull: (),

    #[webapi(method, length = 0, callback = performance_clear_marks_callback)]
    clear_marks: (),

    #[webapi(method, length = 0, callback = performance_clear_measures_callback)]
    clear_measures: (),

    #[webapi(method, length = 0, callback = super::resource_buffer::clear_resource_timings_callback)]
    clear_resource_timings: (),

    #[webapi(method, length = 0, callback = performance_get_entries_callback)]
    get_entries: (),

    #[webapi(method, length = 1, callback = performance_get_entries_by_name_callback)]
    get_entries_by_name: (),

    #[webapi(method, length = 1, callback = performance_get_entries_by_type_callback)]
    get_entries_by_type: (),

    #[webapi(method, length = 1, callback = performance_mark_callback)]
    mark: (),

    #[webapi(method, length = 1, callback = performance_measure_callback)]
    measure: (),

    #[webapi(method, length = 1, callback = super::resource_buffer::set_resource_timing_buffer_size_callback)]
    set_resource_timing_buffer_size: (),

    #[webapi(method, name = "toJSON", length = 0, callback = performance_to_json_callback)]
    to_json: (),

    #[webapi(method, length = 0, callback = performance_now_callback)]
    now: (),

    #[webapi(
        accessor_property,
        getter = performance_attribute_getter_callback,
        data = callback_data_index_value(scope, 1)
    )]
    timing: (),

    #[webapi(
        accessor_property,
        getter = performance_attribute_getter_callback,
        data = callback_data_index_value(scope, 2)
    )]
    navigation: (),

    #[webapi(accessor_property, getter = super::memory::performance_memory_getter)]
    memory: (),

    #[webapi(
        accessor_property,
        getter = performance_attribute_getter_callback,
        data = callback_data_index_value(scope, 3)
    )]
    event_counts: (),

    #[webapi(accessor_property = "interactionCount", getter = performance_interaction_count_getter_callback)]
    interaction_count: (),
}

/// Worker 中 `Performance` 原型的用户计时与缓冲区成员，实现与页面共用；`timeOrigin`、`now` 由 Worker 自己安装。
#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Performance, enumerable)]
struct WorkerPerformanceTimelineDeclaration {
    #[webapi(accessor_property, getter = super::resource_buffer::on_resource_timing_buffer_full_getter, setter = super::resource_buffer::on_resource_timing_buffer_full_setter)]
    onresourcetimingbufferfull: (),
    #[webapi(method, length = 0, callback = performance_clear_marks_callback)]
    clear_marks: (),
    #[webapi(method, length = 0, callback = performance_clear_measures_callback)]
    clear_measures: (),
    #[webapi(method, length = 0, callback = super::resource_buffer::clear_resource_timings_callback)]
    clear_resource_timings: (),
    #[webapi(method, length = 0, callback = performance_get_entries_callback)]
    get_entries: (),
    #[webapi(method, length = 1, callback = performance_get_entries_by_name_callback)]
    get_entries_by_name: (),
    #[webapi(method, length = 1, callback = performance_get_entries_by_type_callback)]
    get_entries_by_type: (),
    #[webapi(method, length = 1, callback = performance_mark_callback)]
    mark: (),
    #[webapi(method, length = 1, callback = performance_measure_callback)]
    measure: (),
    #[webapi(method, length = 1, callback = super::resource_buffer::set_resource_timing_buffer_size_callback)]
    set_resource_timing_buffer_size: (),
    #[webapi(method, name = "toJSON", length = 0, callback = performance_to_json_callback)]
    to_json: (),
}

/// 在 Worker 的 `Performance` 原型模板上安装用户计时与缓冲区成员；参数为模板作用域与原型模板，无返回值，每个模板只调用一次。
pub(crate) fn install_worker_performance_timeline<'s>(scope: &mut v8::PinScope<'s, '_, ()>, prototype: v8::Local<'s, v8::ObjectTemplate>) {
    WorkerPerformanceTimelineDeclaration::initialize_prototype_template(scope, prototype);
}

/// 给 Worker 的 `performance` 对象建立条目列表与事件监听槽；参数为作用域与新建对象，无返回值，须在暴露给脚本前调用。
/// shortcut: Worker 内的网络请求不产生 resource 条目；需要时在 Worker 的 fetch 完成处登记。
pub(crate) fn initialize_worker_performance_timeline<'s>(scope: &mut v8::PinScope<'s, '_>, performance: v8::Local<'s, v8::Object>) {
    let entries = v8::Array::new(scope, 0);
    set_performance_slot_value(scope, performance, PERFORMANCE_ENTRIES_SLOT, entries.into());
    mark_simple_event_target_slot(scope, performance, PERFORMANCE_EVENT_LISTENERS_SLOT);
    install_simple_event_target_ordered_handlers(scope, performance);
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceNavigation, enumerable)]
struct PerformanceNavigationPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = performance_navigation_attribute_getter_callback,
        data = callback_data_index_value(scope, 0)
    )]
    r#type: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_attribute_getter_callback,
        data = callback_data_index_value(scope, 1)
    )]
    redirect_count: (),

    #[webapi(constant = "TYPE_NAVIGATE", value = 0.0, dont_delete)]
    type_navigate: (),

    #[webapi(constant = "TYPE_RELOAD", value = 1.0, dont_delete)]
    type_reload: (),

    #[webapi(constant = "TYPE_BACK_FORWARD", value = 2.0, dont_delete)]
    type_back_forward: (),

    #[webapi(constant = "TYPE_RESERVED", value = 255.0, dont_delete)]
    type_reserved: (),

    #[webapi(method, name = "toJSON", length = 0, callback = performance_navigation_to_json_callback)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::EventCounts, enumerable)]
struct EventCountsPrototypeMethodsDeclaration {
    #[webapi(accessor_property, getter = event_counts_size_getter)]
    size: (),

    #[webapi(method, length = 0, callback = event_counts_entries_callback)]
    entries: (),

    #[webapi(method, length = 1, callback = event_counts_for_each_callback)]
    for_each: (),

    #[webapi(method, length = 1, callback = event_counts_get_callback)]
    get: (),

    #[webapi(method, length = 1, callback = event_counts_has_callback)]
    has: (),

    #[webapi(method, length = 0, callback = event_counts_keys_callback)]
    keys: (),

    #[webapi(method, length = 0, callback = event_counts_values_callback)]
    values: (),

    #[webapi(alias = "entries", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PerformanceTiming)]
struct PerformanceTimingObjectDeclaration {
    #[webapi(slot = TIMING_NAVIGATION_START_SLOT)]
    navigation_start: u64,
    #[webapi(slot = TIMING_UNLOAD_EVENT_START_SLOT)]
    unload_event_start: u64,
    #[webapi(slot = TIMING_UNLOAD_EVENT_END_SLOT)]
    unload_event_end: u64,
    #[webapi(slot = TIMING_REDIRECT_START_SLOT)]
    redirect_start: u64,
    #[webapi(slot = TIMING_REDIRECT_END_SLOT)]
    redirect_end: u64,
    #[webapi(slot = TIMING_FETCH_START_SLOT)]
    fetch_start: u64,
    #[webapi(slot = TIMING_DOMAIN_LOOKUP_START_SLOT)]
    domain_lookup_start: u64,
    #[webapi(slot = TIMING_DOMAIN_LOOKUP_END_SLOT)]
    domain_lookup_end: u64,
    #[webapi(slot = TIMING_CONNECT_START_SLOT)]
    connect_start: u64,
    #[webapi(slot = TIMING_CONNECT_END_SLOT)]
    connect_end: u64,
    #[webapi(slot = TIMING_SECURE_CONNECTION_START_SLOT)]
    secure_connection_start: u64,
    #[webapi(slot = TIMING_REQUEST_START_SLOT)]
    request_start: u64,
    #[webapi(slot = TIMING_RESPONSE_START_SLOT)]
    response_start: u64,
    #[webapi(slot = TIMING_RESPONSE_END_SLOT)]
    response_end: u64,
    #[webapi(slot = TIMING_DOM_LOADING_SLOT)]
    dom_loading: u64,
    #[webapi(slot = TIMING_DOM_INTERACTIVE_SLOT)]
    dom_interactive: u64,
    #[webapi(slot = TIMING_DOM_CONTENT_LOADED_START_SLOT)]
    dom_content_loaded_event_start: u64,
    #[webapi(slot = TIMING_DOM_CONTENT_LOADED_END_SLOT)]
    dom_content_loaded_event_end: u64,
    #[webapi(slot = TIMING_DOM_COMPLETE_SLOT)]
    dom_complete: u64,
    #[webapi(slot = TIMING_LOAD_EVENT_START_SLOT)]
    load_event_start: u64,
    #[webapi(slot = TIMING_LOAD_EVENT_END_SLOT)]
    load_event_end: u64,
}
#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceTiming, enumerable)]
struct PerformanceTimingPrototypeDeclaration {
    #[webapi(accessor_property = "navigationStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "navigationStart"))]
    navigation_start: (),

    #[webapi(accessor_property = "unloadEventStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "unloadEventStart"))]
    unload_event_start: (),

    #[webapi(accessor_property = "unloadEventEnd", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "unloadEventEnd"))]
    unload_event_end: (),

    #[webapi(accessor_property = "redirectStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "redirectStart"))]
    redirect_start: (),

    #[webapi(accessor_property = "redirectEnd", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "redirectEnd"))]
    redirect_end: (),

    #[webapi(accessor_property = "fetchStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "fetchStart"))]
    fetch_start: (),

    #[webapi(accessor_property = "domainLookupStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "domainLookupStart"))]
    domain_lookup_start: (),

    #[webapi(accessor_property = "domainLookupEnd", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "domainLookupEnd"))]
    domain_lookup_end: (),

    #[webapi(accessor_property = "connectStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "connectStart"))]
    connect_start: (),

    #[webapi(accessor_property = "connectEnd", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "connectEnd"))]
    connect_end: (),

    #[webapi(accessor_property = "secureConnectionStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "secureConnectionStart"))]
    secure_connection_start: (),

    #[webapi(accessor_property = "requestStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "requestStart"))]
    request_start: (),

    #[webapi(accessor_property = "responseStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "responseStart"))]
    response_start: (),

    #[webapi(accessor_property = "responseEnd", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "responseEnd"))]
    response_end: (),

    #[webapi(accessor_property = "domLoading", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "domLoading"))]
    dom_loading: (),

    #[webapi(accessor_property = "domInteractive", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "domInteractive"))]
    dom_interactive: (),

    #[webapi(accessor_property = "domContentLoadedEventStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "domContentLoadedEventStart"))]
    dom_content_loaded_event_start: (),

    #[webapi(accessor_property = "domContentLoadedEventEnd", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "domContentLoadedEventEnd"))]
    dom_content_loaded_event_end: (),

    #[webapi(accessor_property = "domComplete", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "domComplete"))]
    dom_complete: (),

    #[webapi(accessor_property = "loadEventStart", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "loadEventStart"))]
    load_event_start: (),

    #[webapi(accessor_property = "loadEventEnd", getter = performance_timing_legacy_getter_callback, data = crate::util::v8str(scope, "loadEventEnd"))]
    load_event_end: (),

    #[webapi(method, name = "toJSON", length = 0, callback = performance_timing_to_json_callback)]
    to_json: (),
}

/// 参数 scope/template/interface_name 指定 Realm 模板；按声明源序安装成员，无返回值；V8 安装失败沿用原处理，不能在此修改实例状态。
pub(in crate::context_bootstrap) fn install_performance_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    install_performance_entry_template_bindings(scope, template, interface_name);
    let prototype = template.prototype_template(scope);
    match interface_name {
        "Performance" => {
            PerformancePrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PerformanceNavigation" => {
            PerformanceNavigationConstantsDeclaration::initialize_template(scope, template);
            PerformanceNavigationPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceTiming" => {
            PerformanceTimingPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PerformanceNavigationTiming" => {
            PerformanceNavigationTimingPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "EventCounts" => {
            EventCountsPrototypeMethodsDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}

const NAV_UNLOAD_EVENT_START_SLOT: &str = "__moliPerformanceNavigationTimingUnloadEventStart";
const NAV_UNLOAD_EVENT_END_SLOT: &str = "__moliPerformanceNavigationTimingUnloadEventEnd";
const NAV_DOM_INTERACTIVE_SLOT: &str = "__moliPerformanceNavigationTimingDomInteractive";
const NAV_DOM_CONTENT_LOADED_EVENT_START_SLOT: &str =
    "__moliPerformanceNavigationTimingDomContentLoadedEventStart";
const NAV_DOM_CONTENT_LOADED_EVENT_END_SLOT: &str =
    "__moliPerformanceNavigationTimingDomContentLoadedEventEnd";
const NAV_DOM_COMPLETE_SLOT: &str = "__moliPerformanceNavigationTimingDomComplete";
const NAV_LOAD_EVENT_START_SLOT: &str = "__moliPerformanceNavigationTimingLoadEventStart";
const NAV_LOAD_EVENT_END_SLOT: &str = "__moliPerformanceNavigationTimingLoadEventEnd";
const NAV_TYPE_SLOT: &str = "__moliPerformanceNavigationTimingType";
const NAV_REDIRECT_COUNT_SLOT: &str = "__moliPerformanceNavigationTimingRedirectCount";

const PERFORMANCE_NAVIGATION_TIMING_ATTRIBUTE_SLOTS: &[&str] = &[
    NAV_UNLOAD_EVENT_START_SLOT,
    NAV_UNLOAD_EVENT_END_SLOT,
    NAV_DOM_INTERACTIVE_SLOT,
    NAV_DOM_CONTENT_LOADED_EVENT_START_SLOT,
    NAV_DOM_CONTENT_LOADED_EVENT_END_SLOT,
    NAV_DOM_COMPLETE_SLOT,
    NAV_LOAD_EVENT_START_SLOT,
    NAV_LOAD_EVENT_END_SLOT,
    NAV_TYPE_SLOT,
    NAV_REDIRECT_COUNT_SLOT,
];

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PerformanceNavigationTiming)]
struct PerformanceNavigationTimingSlotDeclaration {
    #[webapi(slot = NAV_UNLOAD_EVENT_START_SLOT, constructor_default)]
    unload_event_start: f64,
    #[webapi(slot = NAV_UNLOAD_EVENT_END_SLOT, constructor_default)]
    unload_event_end: f64,
    #[webapi(slot = NAV_DOM_INTERACTIVE_SLOT, constructor_default)]
    dom_interactive: f64,
    #[webapi(slot = NAV_DOM_CONTENT_LOADED_EVENT_START_SLOT, constructor_default)]
    dom_content_loaded_event_start: f64,
    #[webapi(slot = NAV_DOM_CONTENT_LOADED_EVENT_END_SLOT, constructor_default)]
    dom_content_loaded_event_end: f64,
    #[webapi(slot = NAV_DOM_COMPLETE_SLOT, constructor_default)]
    dom_complete: f64,
    #[webapi(slot = NAV_LOAD_EVENT_START_SLOT, constructor_default)]
    load_event_start: f64,
    #[webapi(slot = NAV_LOAD_EVENT_END_SLOT, constructor_default)]
    load_event_end: f64,
    #[webapi(slot = NAV_TYPE_SLOT)]
    navigation_type: &'static str,
    #[webapi(slot = NAV_REDIRECT_COUNT_SLOT, constructor_default)]
    redirect_count: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceNavigationTiming, enumerable, receiver)]
struct PerformanceNavigationTimingPrototypeAccessorsDeclaration {
    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 0)
    )]
    unload_event_start: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 1)
    )]
    unload_event_end: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 2)
    )]
    dom_interactive: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 3)
    )]
    dom_content_loaded_event_start: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 4)
    )]
    dom_content_loaded_event_end: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 5)
    )]
    dom_complete: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 6)
    )]
    load_event_start: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 7)
    )]
    load_event_end: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 8)
    )]
    r#type: (),

    #[webapi(
        accessor_property,
        getter = performance_navigation_timing_attribute_getter_callback,
        data = callback_data_index_value(scope, 9)
    )]
    redirect_count: (),

    #[webapi(accessor_property = "confidence", getter = crate::context_bootstrap::performance_runtime::entries::derived_timing_getter_callback, data = crate::util::v8str(scope, "confidence"))]
    confidence: (),

    #[webapi(accessor_property = "criticalCHRestart", getter = crate::context_bootstrap::performance_runtime::entries::derived_timing_getter_callback, data = crate::util::v8str(scope, "criticalCHRestart"))]
    critical_c_h_restart: (),

    #[webapi(accessor_property = "activationStart", getter = crate::context_bootstrap::performance_runtime::entries::derived_timing_getter_callback, data = crate::util::v8str(scope, "activationStart"))]
    activation_start: (),

    #[webapi(method, name = "toJSON", length = 0, callback = performance_navigation_timing_to_json_callback)]
    to_json: (),

    #[webapi(accessor_property = "notRestoredReasons", getter = crate::context_bootstrap::performance_runtime::entries::derived_timing_getter_callback, data = crate::util::v8str(scope, "notRestoredReasons"))]
    not_restored_reasons: (),
}



