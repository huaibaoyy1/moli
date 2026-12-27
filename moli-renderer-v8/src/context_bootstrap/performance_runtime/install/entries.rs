pub(super) fn create_performance_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: Option<v8::Local<'s, v8::Object>>,
    navigation_type: &str,
    time_origin: f64,
) -> v8::Local<'s, v8::Object> {
    // 在唯一创建点收敛，timing、csi、loadTimes等派生值才会与公开的timeOrigin一致。
    let owner = window.unwrap_or_else(|| scope.get_current_context().global(scope));
    let time_origin = crate::context_bootstrap::coarsened_time_origin_millis(scope, owner, time_origin);
    let performance = PerformanceObjectDeclaration::new(
        time_origin,
        v8::undefined(scope).into(),
        v8::undefined(scope).into(),
        v8::undefined(scope).into(),
    )
    .bind(scope)
    .expect("Performance declaration should bind");
    if let Some(window) = window { crate::context_bootstrap::copy_performance_monotonic_origin(scope, window, performance); }
    crate::context_bootstrap::cache_performance_isolated_capability(scope, performance);
    let navigation_type =
        v8_string(scope, navigation_type).unwrap_or_else(|| v8::String::empty(scope));
    set_private_value(
        scope,
        performance,
        PERFORMANCE_NAVIGATION_TYPE_SEED_SLOT,
        navigation_type.into(),
    );
    let navigation_entry_name = performance_navigation_entry_name(scope, window);
    let navigation_entry_name =
        v8_string(scope, &navigation_entry_name).unwrap_or_else(|| v8::String::empty(scope));
    set_private_value(
        scope,
        performance,
        PERFORMANCE_NAVIGATION_NAME_SEED_SLOT,
        navigation_entry_name.into(),
    );
    if let Some(window) = window
        && let Some((response_start, response_end)) =
            super::window_state::navigation_response_timing_seed(scope, window)
    {
        set_private_value(
            scope,
            performance,
            PERFORMANCE_NAVIGATION_RESPONSE_START_SEED_SLOT,
            v8::Number::new(scope, response_start).into(),
        );
        set_private_value(
            scope,
            performance,
            PERFORMANCE_NAVIGATION_RESPONSE_END_SEED_SLOT,
            v8::Number::new(scope, response_end).into(),
        );
    }
    // Performance 通过 EventTarget.prototype 继承事件方法；这里只登记运行时槽位，
    // 避免把 add/remove/dispatchEvent 错装成 Performance 实例 own 属性。
    mark_simple_event_target_slot(scope, performance, PERFORMANCE_EVENT_LISTENERS_SLOT);
    install_simple_event_target_ordered_handlers(scope, performance);
    performance
}

pub(super) fn build_lazy_performance_subobject_in_current_realm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    subobject: super::lazy_subobjects::PerformanceSubobject,
) -> anyhow::Result<v8::Local<'s, v8::Value>> {
    let value: v8::Local<'s, v8::Value> = match subobject {
        super::lazy_subobjects::PerformanceSubobject::Timing => {
            PerformanceTimingObjectDeclaration::from(performance_timing_snapshot(
                scope,
                performance,
            ))
            .bind(scope)
            .map_err(|error| anyhow!("failed to bind PerformanceTiming object: {error}"))?
            .into()
        }
        super::lazy_subobjects::PerformanceSubobject::Navigation => {
            let navigation_type = performance_navigation_type_seed(scope, performance);
            PerformanceNavigationObjectDeclaration::new(
                performance_navigation_legacy_type(&navigation_type),
                0.0,
            )
            .bind(scope)
            .map_err(|error| anyhow!("failed to bind PerformanceNavigation object: {error}"))?
            .into()
        }
        super::lazy_subobjects::PerformanceSubobject::EventCounts => {
            let values = take_pending_performance_event_counts(scope, performance);
            EventCountsObjectDeclaration { values }
                .bind(scope)
                .map_err(|error| anyhow!("failed to bind EventCounts object: {error}"))?
                .into()
        }
    };
    Ok(value)
}

pub(super) fn apply_pending_window_performance_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    performance: v8::Local<'s, v8::Object>,
) {
    let [
        dom_content_loaded_start,
        dom_content_loaded_end,
        load_start,
        load_end,
    ] = super::window_state::take_pending_lifecycle_timestamps(scope, window);
    if let Some(timestamp) = dom_content_loaded_start {
        apply_dom_content_loaded_start(scope, performance, timestamp);
    }
    if let Some(timestamp) = dom_content_loaded_end {
        apply_dom_content_loaded_end(scope, performance, timestamp);
    }
    if let Some(timestamp) = load_start {
        apply_load_start(scope, performance, timestamp);
    }
    if let Some(timestamp) = load_end {
        apply_load_end(scope, performance, timestamp, false);
    }

    for entry in super::window_state::take_pending_resource_entries(scope, window) {
        super::append_resource_performance_entry(scope, performance, entry);
    }

    let pending_counts = super::window_state::take_pending_event_counts(scope, window);
    merge_pending_performance_event_counts(scope, performance, &pending_counts);
}

pub(crate) fn finalize_performance_observer_realm_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    constructor: v8::Local<'s, v8::Object>,
) -> anyhow::Result<()> {
    PerformanceObserverConstructorDeclaration::default()
        .initialize(scope, constructor)
        .map_err(|error| anyhow::anyhow!("failed to finalize PerformanceObserver: {error}"))
}

/// `PerformanceObserver.supportedEntryTypes`：每个 realm 首次读取时建立冻结数组，之后始终返回同一个对象。
fn performance_observer_supported_entry_types_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let global = scope.get_current_context().global(scope);
    if let Some(cached) = get_private_value(scope, global, PERFORMANCE_OBSERVER_SUPPORTED_ENTRY_TYPES_SLOT)
        .filter(|value| value.is_array())
    {
        rv.set(cached);
        return;
    }
    let types = performance_observer_supported_entry_types(scope);
    let Some(value) = serialize_v8_array(scope, types) else {
        return;
    };
    let _ = value.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
    set_private_value(
        scope,
        global,
        PERFORMANCE_OBSERVER_SUPPORTED_ENTRY_TYPES_SLOT,
        value.into(),
    );
    rv.set(value.into());
}

fn performance_navigation_timing_type(navigation_type: &str) -> &'static str {
    match navigation_type {
        "reload" => "reload",
        "traverse" => "back_forward",
        _ => "navigate",
    }
}

fn performance_navigation_legacy_type(navigation_type: &str) -> f64 {
    match navigation_type {
        "reload" => 1.0,
        "traverse" => 2.0,
        _ => 0.0,
    }
}

fn performance_navigation_entry_name<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: Option<v8::Local<'s, v8::Object>>,
) -> String {
    let location = window
        .and_then(|window| {
            get_private_value(scope, window, WINDOW_LOCATION_SLOT)
                .filter(|value| !value.is_undefined())
        })
        .or_else(|| {
            let global = scope.get_current_context().global(scope);
            get_private_value(scope, global, WINDOW_LOCATION_SLOT)
                .filter(|value| !value.is_undefined())
        })
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok());
    location
        .and_then(|location| object_string_property(scope, location, "href"))
        .unwrap_or_else(|| "document".to_owned())
}

fn create_navigation_performance_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    navigation_type: &str,
    name: &str,
) -> v8::Local<'s, v8::Object> {
    let response_start = performance_slot_number(
        scope,
        performance,
        PERFORMANCE_NAVIGATION_RESPONSE_START_SEED_SLOT,
    ).unwrap_or(0.0);
    let response_end = performance_slot_number(
        scope,
        performance,
        PERFORMANCE_NAVIGATION_RESPONSE_END_SEED_SLOT,
    ).map(|value| value.max(response_start)).unwrap_or(response_start);
    let entry = create_performance_entry(scope, "navigation", name, 0.0, 0.0, None);
    super::entries::initialize_resource_timing_slots(
        scope,
        entry,
        "navigation",
        0.0,
        0.0,
        0.0,
        "non-blocking",
        0.0,
        "",
    );
    set_performance_entry_slot_number(
        scope,
        entry,
        PERFORMANCE_RESOURCE_RESPONSE_START_SLOT,
        response_start,
    );
    set_performance_entry_slot_number(
        scope,
        entry,
        PERFORMANCE_RESOURCE_RESPONSE_END_SLOT,
        response_end,
    );
    if response_start > 0.0 {
        // 请求在起点后很快发出；建立连接各阶段未单独计时，均取抓取起点。
        let fetch_start = (response_start * 0.05).min(0.5);
        let fetch_start = (fetch_start * 10.0).round() / 10.0;
        for slot in [PERFORMANCE_RESOURCE_FETCH_START_SLOT, PERFORMANCE_RESOURCE_DOMAIN_LOOKUP_START_SLOT, PERFORMANCE_RESOURCE_DOMAIN_LOOKUP_END_SLOT, PERFORMANCE_RESOURCE_CONNECT_START_SLOT, PERFORMANCE_RESOURCE_CONNECT_END_SLOT, PERFORMANCE_RESOURCE_REQUEST_START_SLOT] {
            set_performance_entry_slot_number(scope, entry, slot, fetch_start.min(response_start));
        }
    }
    PerformanceNavigationTimingSlotDeclaration::new(performance_navigation_timing_type(
        navigation_type,
    ))
    .initialize(scope, entry)
    .expect("PerformanceNavigationTiming slot declaration should initialize");
    entry
}

pub(crate) fn record_performance_dom_content_loaded_event_start(scope: &mut v8::PinScope<'_, '_>) {
    let Some(performance) = window_performance_value(scope) else {
        super::window_state::record_pending_dom_content_loaded_start(scope);
        return;
    };
    let previous = 0.0;
    let timestamp = monotonic_lifecycle_timestamp(scope, performance, previous);
    apply_dom_content_loaded_start(scope, performance, timestamp);
}

fn apply_dom_content_loaded_start<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    timestamp: f64,
) {
    set_performance_lifecycle_timestamp(
        scope,
        performance,
        DOM_CONTENT_LOADED_START_INDEX,
        timestamp,
    );
    update_legacy_timing(scope, performance, "domInteractive", timestamp);
    update_legacy_timing(scope, performance, "domContentLoadedEventStart", timestamp);
    if let Some(entry) = navigation_performance_entry(scope, performance) {
        set_performance_entry_slot_number(scope, entry, NAV_DOM_INTERACTIVE_SLOT, timestamp);
        set_performance_entry_slot_number(
            scope,
            entry,
            NAV_DOM_CONTENT_LOADED_EVENT_START_SLOT,
            timestamp,
        );
    }
}

pub(crate) fn record_performance_dom_content_loaded_event_end(scope: &mut v8::PinScope<'_, '_>) {
    let Some(performance) = window_performance_value(scope) else {
        super::window_state::record_pending_dom_content_loaded_end(scope);
        return;
    };
    let previous =
        performance_lifecycle_timestamp(scope, performance, DOM_CONTENT_LOADED_START_INDEX)
            .unwrap_or(0.0);
    let timestamp = monotonic_lifecycle_timestamp(scope, performance, previous);
    apply_dom_content_loaded_end(scope, performance, timestamp);
}

fn apply_dom_content_loaded_end<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    timestamp: f64,
) {
    set_performance_lifecycle_timestamp(
        scope,
        performance,
        DOM_CONTENT_LOADED_END_INDEX,
        timestamp,
    );
    update_legacy_timing(scope, performance, "domContentLoadedEventEnd", timestamp);
    if let Some(entry) = navigation_performance_entry(scope, performance) {
        set_performance_entry_slot_number(
            scope,
            entry,
            NAV_DOM_CONTENT_LOADED_EVENT_END_SLOT,
            timestamp,
        );
    }
}

pub(crate) fn record_performance_load_event_start(scope: &mut v8::PinScope<'_, '_>) {
    let Some(performance) = window_performance_value(scope) else {
        super::window_state::record_pending_load_start(scope);
        return;
    };
    let previous =
        performance_lifecycle_timestamp(scope, performance, DOM_CONTENT_LOADED_END_INDEX)
            .unwrap_or(0.0);
    let timestamp = monotonic_lifecycle_timestamp(scope, performance, previous);
    apply_load_start(scope, performance, timestamp);
}

fn apply_load_start<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    timestamp: f64,
) {
    set_performance_lifecycle_timestamp(scope, performance, LOAD_START_INDEX, timestamp);
    update_legacy_timing(scope, performance, "domComplete", timestamp);
    update_legacy_timing(scope, performance, "loadEventStart", timestamp);
    if let Some(entry) = navigation_performance_entry(scope, performance) {
        set_performance_entry_slot_number(scope, entry, NAV_DOM_COMPLETE_SLOT, timestamp);
        set_performance_entry_slot_number(scope, entry, NAV_LOAD_EVENT_START_SLOT, timestamp);
    }
}

pub(crate) fn record_performance_load_event_end(scope: &mut v8::PinScope<'_, '_>) {
    let Some(performance) = window_performance_value(scope) else {
        super::window_state::record_pending_load_end(scope);
        return;
    };
    if performance_lifecycle_timestamp(scope, performance, LOAD_END_INDEX).unwrap_or(0.0) > 0.0 {
        return;
    }
    let previous =
        performance_lifecycle_timestamp(scope, performance, LOAD_START_INDEX).unwrap_or(0.0);
    let timestamp = monotonic_lifecycle_timestamp(scope, performance, previous);
    apply_load_end(scope, performance, timestamp, true);
}

fn apply_load_end<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    timestamp: f64,
    notify_observers: bool,
) {
    set_performance_lifecycle_timestamp(scope, performance, LOAD_END_INDEX, timestamp);
    update_legacy_timing(scope, performance, "loadEventEnd", timestamp);
    if let Some(entry) = navigation_performance_entry(scope, performance) {
        set_performance_entry_slot_number(scope, entry, NAV_LOAD_EVENT_END_SLOT, timestamp);
        // PerformanceNavigationTiming.duration is loadEventEnd relative to timeOrigin.
        set_performance_entry_slot_number(scope, entry, PERFORMANCE_ENTRY_DURATION_SLOT, timestamp);
        // 条目可能在正文收完前就被读取过，加载结束时补上最终大小。
        apply_response_to_navigation_entry(scope, entry);
        if notify_observers {
            queue_matching_performance_observers(scope, entry, "navigation");
        }
    }
}

fn monotonic_lifecycle_timestamp<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    previous: f64,
) -> f64 {
    let now = dom_time_since_origin_millis(scope, performance).max(0.0);
    if now > previous {
        now
    } else {
        previous + MIN_LIFECYCLE_TIMING_DELTA_MILLIS
    }
}

fn update_legacy_timing<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    name: &'static str,
    high_res_timestamp: f64,
) {
    let time_origin =
        performance_slot_number(scope, performance, PERFORMANCE_TIME_ORIGIN_SLOT).unwrap_or(0.0);
    if let Some(timing) = performance_slot_object(scope, performance, PERFORMANCE_TIMING_SLOT) {
        if let Some(index) = PERFORMANCE_TIMING_ATTRIBUTE_NAMES.iter().position(|candidate| *candidate == name) {
            let value = v8::Number::new(scope, legacy_timing_epoch_millis(time_origin + high_res_timestamp) as f64);
            set_private_value(scope, timing, PERFORMANCE_TIMING_ATTRIBUTE_SLOTS[index], value.into());
        }
    }
}

fn legacy_timing_epoch_millis(epoch_millis: f64) -> u64 {
    // PerformanceTiming is the legacy Navigation Timing 1 surface. Blink
    // projects its pseudo-wall timestamps through uint64_t while keeping
    // PerformanceNavigationTiming as a DOMHighResTimeStamp.
    epoch_millis as u64
}

fn navigation_performance_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    get_private_value(scope, performance, PERFORMANCE_NAVIGATION_ENTRY_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

pub(super) fn ensure_navigation_performance_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    if let Some(entry) = navigation_performance_entry(scope, performance) {
        return entry;
    }
    let navigation_type = performance_navigation_type_seed(scope, performance);
    let name = get_private_value(scope, performance, PERFORMANCE_NAVIGATION_NAME_SEED_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_else(|| "document".to_owned());
    let entry = create_navigation_performance_entry(scope, performance, &navigation_type, &name);
    set_private_value(
        scope,
        performance,
        PERFORMANCE_NAVIGATION_ENTRY_SLOT,
        entry.into(),
    );
    apply_lifecycle_to_navigation_entry(scope, performance, entry);
    append_performance_entry(scope, performance, entry);
    append_initial_visibility_entry(scope, performance);
    entry
}

/// 在导航条目之后写入文档的初始可见性条目，起点与时长都是 0；Worker 没有文档，不写。
fn append_initial_visibility_entry<'s>(scope: &mut v8::PinScope<'s, '_>, performance: v8::Local<'s, v8::Object>) {
    let Some(host) = context_host_ptr_from_global_bridge(scope) else { return };
    // SAFETY: 宿主指针属于当前 Realm，在本次回调内有效且只读。
    let name = if unsafe { &*host }.document_activity().visible { "visible" } else { "hidden" };
    let entry = create_performance_entry(scope, "visibility-state", name, 0.0, 0.0, None);
    append_performance_entry(scope, performance, entry);
}

/// 把主文档响应的协议、状态码、类型与已收到的大小写入导航条目；没有网络响应的文档保持缺省值。
fn apply_response_to_navigation_entry<'s>(scope: &mut v8::PinScope<'s, '_>, entry: v8::Local<'s, v8::Object>) {
    let Some(response) = scope.get_current_context().get_slot::<moli_time::NavigationResponse>().filter(|response| response.status != 0) else { return };
    let decoded = response.body_bytes.load(std::sync::atomic::Ordering::Relaxed) as f64;
    let encoded = response.encoded_length.map_or(decoded, |length| length as f64);
    // 标准规定同源响应的头部大小按固定 300 字节计。
    for (slot, value) in [(PERFORMANCE_RESOURCE_TRANSFER_SIZE_SLOT, encoded + 300.0), (PERFORMANCE_RESOURCE_ENCODED_BODY_SIZE_SLOT, encoded), (PERFORMANCE_RESOURCE_DECODED_BODY_SIZE_SLOT, decoded), (PERFORMANCE_RESOURCE_RESPONSE_STATUS_SLOT, f64::from(response.status))] {
        set_performance_entry_slot_number(scope, entry, slot, value);
    }
    for (slot, value) in [(PERFORMANCE_RESOURCE_NEXT_HOP_PROTOCOL_SLOT, response.protocol), (PERFORMANCE_RESOURCE_CONTENT_TYPE_SLOT, &response.content_type), (PERFORMANCE_RESOURCE_CONTENT_ENCODING_SLOT, &response.content_encoding)] {
        if let Some(value) = v8_string(scope, value) { set_private_value(scope, entry, slot, value.into()); }
    }
}

fn apply_lifecycle_to_navigation_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    entry: v8::Local<'s, v8::Object>,
) {
    if let Some(timestamp) =
        performance_lifecycle_timestamp(scope, performance, DOM_CONTENT_LOADED_START_INDEX)
    {
        set_performance_entry_slot_number(scope, entry, NAV_DOM_INTERACTIVE_SLOT, timestamp);
        set_performance_entry_slot_number(
            scope,
            entry,
            NAV_DOM_CONTENT_LOADED_EVENT_START_SLOT,
            timestamp,
        );
    }
    if let Some(timestamp) =
        performance_lifecycle_timestamp(scope, performance, DOM_CONTENT_LOADED_END_INDEX)
    {
        set_performance_entry_slot_number(
            scope,
            entry,
            NAV_DOM_CONTENT_LOADED_EVENT_END_SLOT,
            timestamp,
        );
    }
    if let Some(timestamp) = performance_lifecycle_timestamp(scope, performance, LOAD_START_INDEX) {
        set_performance_entry_slot_number(scope, entry, NAV_DOM_COMPLETE_SLOT, timestamp);
        set_performance_entry_slot_number(scope, entry, NAV_LOAD_EVENT_START_SLOT, timestamp);
    }
    apply_response_to_navigation_entry(scope, entry);
    if let Some(timestamp) = performance_lifecycle_timestamp(scope, performance, LOAD_END_INDEX) {
        set_performance_entry_slot_number(scope, entry, NAV_LOAD_EVENT_END_SLOT, timestamp);
        set_performance_entry_slot_number(scope, entry, PERFORMANCE_ENTRY_DURATION_SLOT, timestamp);
    }
}

pub(super) fn is_window_performance<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
) -> bool {
    get_private_value(scope, performance, PERFORMANCE_NAVIGATION_TYPE_SEED_SLOT).is_some()
}

pub(super) fn performance_navigation_type_seed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
) -> String {
    get_private_value(scope, performance, PERFORMANCE_NAVIGATION_TYPE_SEED_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_else(|| "navigate".to_owned())
}

pub(super) fn performance_lifecycle_timestamp<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    index: usize,
) -> Option<f64> {
    performance_lifecycle_timestamps(scope, performance)?
        .get_index(scope, index as u32)
        .filter(|value| !value.is_undefined())
        .and_then(|value| value.number_value(scope))
}

fn set_performance_lifecycle_timestamp<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    index: usize,
    timestamp: f64,
) {
    let timestamps = performance_lifecycle_timestamps(scope, performance).unwrap_or_else(|| {
        let timestamps = v8::Array::new(scope, LIFECYCLE_TIMESTAMP_COUNT as i32);
        set_private_value(
            scope,
            performance,
            PERFORMANCE_LIFECYCLE_TIMESTAMPS_SLOT,
            timestamps.into(),
        );
        timestamps
    });
    let timestamp = v8::Number::new(scope, timestamp);
    let _ = timestamps.set_index(scope, index as u32, timestamp.into());
}

fn performance_lifecycle_timestamps<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Array>> {
    get_private_value(scope, performance, PERFORMANCE_LIFECYCLE_TIMESTAMPS_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
}

#[derive(Default)]
struct PerformanceTimingSnapshot {
    navigation_start: u64,
    unload_event_start: u64,
    unload_event_end: u64,
    redirect_start: u64,
    redirect_end: u64,
    fetch_start: u64,
    domain_lookup_start: u64,
    domain_lookup_end: u64,
    connect_start: u64,
    connect_end: u64,
    secure_connection_start: u64,
    request_start: u64,
    response_start: u64,
    response_end: u64,
    dom_loading: u64,
    dom_interactive: u64,
    dom_content_loaded_event_start: u64,
    dom_content_loaded_event_end: u64,
    dom_complete: u64,
    load_event_start: u64,
    load_event_end: u64,
}

impl PerformanceTimingSnapshot {
    fn new(time_origin: f64) -> Self {
        let time_origin = legacy_timing_epoch_millis(time_origin);
        Self {
            navigation_start: time_origin,
            unload_event_start: 0,
            unload_event_end: 0,
            redirect_start: 0,
            redirect_end: 0,
            fetch_start: time_origin,
            domain_lookup_start: time_origin,
            domain_lookup_end: time_origin,
            connect_start: time_origin,
            connect_end: time_origin,
            secure_connection_start: 0,
            request_start: time_origin,
            response_start: time_origin,
            response_end: time_origin,
            dom_loading: time_origin,
            dom_interactive: 0,
            dom_content_loaded_event_start: 0,
            dom_content_loaded_event_end: 0,
            dom_complete: 0,
            load_event_start: 0,
            load_event_end: 0,
        }
    }
}

fn performance_timing_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
) -> PerformanceTimingSnapshot {
    let time_origin =
        performance_slot_number(scope, performance, PERFORMANCE_TIME_ORIGIN_SLOT).unwrap_or(0.0);
    let mut snapshot = PerformanceTimingSnapshot::new(time_origin);
    if let Some(start) = performance_slot_number(scope, performance, PERFORMANCE_NAVIGATION_RESPONSE_START_SEED_SLOT) {
        let end = performance_slot_number(scope, performance, PERFORMANCE_NAVIGATION_RESPONSE_END_SEED_SLOT).unwrap_or(start);
        snapshot.response_start = legacy_timing_epoch_millis(time_origin + start);
        snapshot.response_end = legacy_timing_epoch_millis(time_origin + end);
        snapshot.dom_loading = snapshot.response_start;
    }
    if let Some(timestamp) =
        performance_lifecycle_timestamp(scope, performance, DOM_CONTENT_LOADED_START_INDEX)
    {
        let timestamp = legacy_timing_epoch_millis(time_origin + timestamp);
        snapshot.dom_interactive = timestamp;
        snapshot.dom_content_loaded_event_start = timestamp;
    }
    if let Some(timestamp) =
        performance_lifecycle_timestamp(scope, performance, DOM_CONTENT_LOADED_END_INDEX)
    {
        snapshot.dom_content_loaded_event_end = legacy_timing_epoch_millis(time_origin + timestamp);
    }
    if let Some(timestamp) = performance_lifecycle_timestamp(scope, performance, LOAD_START_INDEX) {
        let timestamp = legacy_timing_epoch_millis(time_origin + timestamp);
        snapshot.dom_complete = timestamp;
        snapshot.load_event_start = timestamp;
    }
    if let Some(timestamp) = performance_lifecycle_timestamp(scope, performance, LOAD_END_INDEX) {
        snapshot.load_event_end = legacy_timing_epoch_millis(time_origin + timestamp);
    }
    snapshot
}

impl From<PerformanceTimingSnapshot> for PerformanceTimingObjectDeclaration {
    fn from(snapshot: PerformanceTimingSnapshot) -> Self {
        Self {
            navigation_start: snapshot.navigation_start,
            unload_event_start: snapshot.unload_event_start,
            unload_event_end: snapshot.unload_event_end,
            redirect_start: snapshot.redirect_start,
            redirect_end: snapshot.redirect_end,
            fetch_start: snapshot.fetch_start,
            domain_lookup_start: snapshot.domain_lookup_start,
            domain_lookup_end: snapshot.domain_lookup_end,
            connect_start: snapshot.connect_start,
            connect_end: snapshot.connect_end,
            secure_connection_start: snapshot.secure_connection_start,
            request_start: snapshot.request_start,
            response_start: snapshot.response_start,
            response_end: snapshot.response_end,
            dom_loading: snapshot.dom_loading,
            dom_interactive: snapshot.dom_interactive,
            dom_content_loaded_event_start: snapshot.dom_content_loaded_event_start,
            dom_content_loaded_event_end: snapshot.dom_content_loaded_event_end,
            dom_complete: snapshot.dom_complete,
            load_event_start: snapshot.load_event_start,
            load_event_end: snapshot.load_event_end,
        }
    }
}
