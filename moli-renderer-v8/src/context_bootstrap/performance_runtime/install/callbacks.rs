fn performance_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        PERFORMANCE_ATTRIBUTE_SLOTS,
        "Performance attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    if let Some(subobject) = super::lazy_subobjects::PerformanceSubobject::from_slot(slot) {
        if performance_slot_value(scope, args.this(), PERFORMANCE_TIME_ORIGIN_SLOT).is_none() {
            rv.set_undefined();
            return;
        }
        match super::lazy_subobjects::ensure_performance_subobject(scope, args.this(), subobject) {
            Ok(value) => rv.set(value),
            Err(error) => throw_type_error(scope, &error.to_string()),
        }
        return;
    }
    rv.set(
        performance_slot_value(scope, args.this(), slot)
            .unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

const PERFORMANCE_ATTRIBUTE_SLOTS: &[&str] = &[
    PERFORMANCE_TIME_ORIGIN_SLOT,
    PERFORMANCE_TIMING_SLOT,
    PERFORMANCE_NAVIGATION_SLOT,
    PERFORMANCE_EVENT_COUNTS_SLOT,
];

pub(super) const PERFORMANCE_TIMING_ATTRIBUTE_NAMES: &[&str] = &[
    "navigationStart",
    "unloadEventStart",
    "unloadEventEnd",
    "redirectStart",
    "redirectEnd",
    "fetchStart",
    "domainLookupStart",
    "domainLookupEnd",
    "connectStart",
    "connectEnd",
    "secureConnectionStart",
    "requestStart",
    "responseStart",
    "responseEnd",
    "domLoading",
    "domInteractive",
    "domContentLoadedEventStart",
    "domContentLoadedEventEnd",
    "domComplete",
    "loadEventStart",
    "loadEventEnd",
];

const PERFORMANCE_NAVIGATION_JSON_KEYS: &[&str] = &["type", "redirectCount"];

/// 通过 PerformanceTiming 的私有槽返回规范时间值，避免实例数据属性遮盖原型访问器。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `args`：访问器调用参数，callback data 为标准字段名。
/// - `rv`：V8 返回值槽。
/// # 返回
/// 对应时间戳；未知字段或缺失槽返回 `undefined`。
/// # 错误
/// 非 `PerformanceTiming` receiver 抛出 `TypeError`。
/// # 调用注意事项
/// 字段名顺序与私有槽表保持一致；生命周期更新也必须写回相同私有槽。
fn performance_timing_legacy_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::PerformanceTiming::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(name) = args.data().to_string(scope).map(|value| value.to_rust_string_lossy(scope)) else { rv.set_undefined(); return; };
    rv.set(performance_timing_attribute(scope, args.this(), &name).unwrap_or_else(|| v8::undefined(scope).into()));
}

/// 直接取 `PerformanceTiming` 的内部时间值；未知字段返回 `None`。
pub(in crate::context_bootstrap::performance_runtime) fn performance_timing_attribute<'s>(scope: &mut v8::PinScope<'s, '_>, timing: v8::Local<'s, v8::Object>, name: &str) -> Option<v8::Local<'s, v8::Value>> {
    let index = PERFORMANCE_TIMING_ATTRIBUTE_NAMES.iter().position(|candidate| *candidate == name)?;
    get_private_value(scope, timing, PERFORMANCE_TIMING_ATTRIBUTE_SLOTS[index])
}

const PERFORMANCE_NAVIGATION_ATTRIBUTE_SLOTS: &[&str] = &[
    PERFORMANCE_NAVIGATION_TYPE_SLOT,
    PERFORMANCE_NAVIGATION_REDIRECT_COUNT_SLOT,
];

fn performance_navigation_timing_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        PERFORMANCE_NAVIGATION_TIMING_ATTRIBUTE_SLOTS,
        "PerformanceNavigationTiming attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    rv.set(
        performance_entry_slot_value(scope, args.this(), slot)
            .unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

fn performance_navigation_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        PERFORMANCE_NAVIGATION_ATTRIBUTE_SLOTS,
        "PerformanceNavigation attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    rv.set(
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

pub(in crate::context_bootstrap) fn event_counts_size_getter(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(v8::Integer::new(scope, EVENT_COUNTS_TRACKED_TYPES.len() as i32).into());
}

pub(in crate::context_bootstrap) fn event_counts_get_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(index) = event_counts_arg_tracked_index(scope, args.get(0)) else {
        rv.set(v8::Integer::new(scope, 0).into());
        return;
    };
    rv.set(event_counts_value_at(scope, args.this(), index));
}

pub(in crate::context_bootstrap) fn event_counts_has_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let tracked = event_counts_arg_is_tracked(scope, args.get(0));
    rv.set(v8::Boolean::new(scope, tracked).into());
}

pub(in crate::context_bootstrap) fn event_counts_keys_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let array = crate::util::serialize_v8_array(scope, EVENT_COUNTS_TRACKED_TYPES)
        .unwrap_or_else(|| v8::Array::new(scope, 0));
    set_event_counts_iterator(scope, array, &mut rv);
}

pub(in crate::context_bootstrap) fn event_counts_values_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let values = (0..EVENT_COUNTS_TRACKED_TYPES.len())
        .map(|index| event_counts_value_at(scope, args.this(), index))
        .collect::<Vec<_>>();
    let array =
        serialize_v8_array(scope, values.as_slice()).unwrap_or_else(|| v8::Array::new(scope, 0));
    set_event_counts_iterator(scope, array, &mut rv);
}

pub(in crate::context_bootstrap) fn event_counts_entries_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let array = event_counts_entries_array(scope, args.this());
    set_event_counts_iterator(scope, array, &mut rv);
}

pub(in crate::context_bootstrap) fn event_counts_for_each_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(callback) =
        prepare_webidl_collection_for_each_callback(scope, args.get(0), "EventCounts forEach")
    else {
        return;
    };
    let this_arg = if args.length() > 1 {
        args.get(1)
    } else {
        v8::undefined(scope).into()
    };
    for event_type in EVENT_COUNTS_TRACKED_TYPES {
        let index = event_counts_tracked_index(event_type).unwrap_or(0);
        let value = event_counts_value_at(scope, args.this(), index);
        let key = v8str(scope, event_type);
        if invoke_webidl_collection_for_each_callback(
            scope,
            &callback,
            this_arg,
            value,
            key.into(),
            args.this(),
        )
        .is_none()
        {
            return;
        }
    }
    rv.set_undefined();
}

pub(crate) fn increment_performance_event_count(
    scope: &mut v8::PinScope<'_, '_>,
    event_type: &str,
) {
    let Some(index) = event_counts_tracked_index(event_type) else {
        return;
    };
    let Some(performance) = window_performance_value(scope) else {
        super::window_state::increment_pending_event_count(scope, index);
        return;
    };
    let Some(event_counts) =
        performance_slot_object(scope, performance, PERFORMANCE_EVENT_COUNTS_SLOT)
    else {
        increment_pending_performance_event_count(scope, performance, index);
        return;
    };
    let Some(values) = event_counts_values_array(scope, event_counts) else {
        return;
    };
    let current = values
        .get_index(scope, index as u32)
        .and_then(|value| value.uint32_value(scope))
        .unwrap_or(0);
    let next = v8::Integer::new_from_unsigned(scope, current.saturating_add(1));
    let _ = values.set_own_index(scope, index as u32, next.into());
}

fn increment_pending_performance_event_count<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    index: usize,
) {
    let values = ensure_pending_performance_event_counts(scope, performance);
    let current = values
        .get_index(scope, index as u32)
        .and_then(|value| value.uint32_value(scope))
        .unwrap_or(0);
    let next = v8::Integer::new_from_unsigned(scope, current.saturating_add(1));
    let _ = values.set_own_index(scope, index as u32, next.into());
}

fn merge_pending_performance_event_counts<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
    pending: &[u32],
) {
    if pending.iter().all(|count| *count == 0) {
        return;
    }
    let values = ensure_pending_performance_event_counts(scope, performance);
    for (index, count) in pending.iter().copied().enumerate() {
        if count == 0 {
            continue;
        }
        let current = values
            .get_index(scope, index as u32)
            .and_then(|value| value.uint32_value(scope))
            .unwrap_or(0);
        let next = v8::Integer::new_from_unsigned(scope, current.saturating_add(count));
        let _ = values.set_own_index(scope, index as u32, next.into());
    }
}

fn take_pending_performance_event_counts<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
) -> Vec<u32> {
    let values = get_private_value(scope, performance, PERFORMANCE_PENDING_EVENT_COUNTS_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok());
    set_private_value(
        scope,
        performance,
        PERFORMANCE_PENDING_EVENT_COUNTS_SLOT,
        v8::undefined(scope).into(),
    );
    (0..EVENT_COUNTS_TRACKED_TYPES.len())
        .map(|index| {
            values
                .and_then(|values| values.get_index(scope, index as u32))
                .and_then(|value| value.uint32_value(scope))
                .unwrap_or(0)
        })
        .collect()
}

fn ensure_pending_performance_event_counts<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    performance: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Array> {
    if let Some(values) =
        get_private_value(scope, performance, PERFORMANCE_PENDING_EVENT_COUNTS_SLOT)
            .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
    {
        return values;
    }
    let values = v8::Array::new(scope, EVENT_COUNTS_TRACKED_TYPES.len() as i32);
    set_private_value(
        scope,
        performance,
        PERFORMANCE_PENDING_EVENT_COUNTS_SLOT,
        values.into(),
    );
    values
}

fn event_counts_arg_is_tracked(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> bool {
    event_counts_arg_tracked_index(scope, value).is_some()
}

fn event_counts_arg_tracked_index(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<usize> {
    let value = value.to_string(scope)?;
    let value = value.to_rust_string_lossy(scope);
    event_counts_tracked_index(&value)
}

fn event_counts_tracked_index(event_type: &str) -> Option<usize> {
    EVENT_COUNTS_TRACKED_TYPES
        .iter()
        .position(|candidate| *candidate == event_type)
}

fn event_counts_value_at<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_counts: v8::Local<'s, v8::Object>,
    index: usize,
) -> v8::Local<'s, v8::Value> {
    event_counts_values_array(scope, event_counts)
        .and_then(|values| values.get_index(scope, index as u32))
        .unwrap_or_else(|| v8::Integer::new(scope, 0).into())
}

fn event_counts_values_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_counts: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Array>> {
    get_private_value(scope, event_counts, PERFORMANCE_EVENT_COUNTS_VALUES_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
}

fn event_counts_entries_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_counts: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Array> {
    let entries: Vec<(&str, v8::Local<'s, v8::Value>)> = EVENT_COUNTS_TRACKED_TYPES
        .iter()
        .copied()
        .enumerate()
        .map(|(index, event_type)| {
            (
                event_type,
                event_counts_value_at(scope, event_counts, index),
            )
        })
        .collect();
    serialize_v8_array(scope, entries.as_slice()).unwrap_or_else(|| v8::Array::new(scope, 0))
}

fn set_event_counts_iterator<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    array: v8::Local<'s, v8::Array>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(iterator) =
        new_snapshot_webidl_iterator(scope, array, SnapshotWebIdlIteratorKind::EventCounts)
    {
        rv.set(iterator.into());
    } else {
        rv.set_undefined();
    }
}

pub(in crate::context_bootstrap) fn performance_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    // Chrome 直接放入 PerformanceTiming/PerformanceNavigation 对象，序列化时再各自走 toJSON。
    use super::lazy_subobjects::{PerformanceSubobject, ensure_performance_subobject};
    let window = is_window_performance(scope, args.this());
    let subobject = |scope: &mut v8::PinScope<'s, '_>, kind| window.then(|| ensure_performance_subobject(scope, args.this(), kind).ok()).flatten();
    let timing = subobject(scope, PerformanceSubobject::Timing);
    let navigation = subobject(scope, PerformanceSubobject::Navigation);
    let output = PerformanceJsonSnapshotDeclaration {
        time_origin: get_private_value(scope, args.this(), PERFORMANCE_TIME_ORIGIN_SLOT),
        timing,
        navigation,
    }
    .bind(scope)
    .expect("Performance toJSON snapshot declaration should bind");
    rv.set(output.into());
}

fn performance_timing_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(object_json_snapshot(scope, args.this(), PERFORMANCE_TIMING_ATTRIBUTE_NAMES).into());
}

fn performance_navigation_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(object_json_snapshot(scope, args.this(), PERFORMANCE_NAVIGATION_JSON_KEYS).into());
}

fn performance_navigation_timing_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(output) = super::entries::resource_timing_json_snapshot(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    // Inherited and navigation-only attributes are serialized from the same
    // native slots used by their getters, without consulting author properties.
    for (name, slot) in [
        "unloadEventStart",
        "unloadEventEnd",
        "domInteractive",
        "domContentLoadedEventStart",
        "domContentLoadedEventEnd",
        "domComplete",
        "loadEventStart",
        "loadEventEnd",
        "type",
        "redirectCount",
    ]
    .iter()
    .zip(PERFORMANCE_NAVIGATION_TIMING_ATTRIBUTE_SLOTS)
    {
        let value = get_private_value(scope, args.this(), slot)
            .expect("native PerformanceNavigationTiming should retain its attributes");
        let _ = output.create_data_property(scope, v8str(scope, name).into(), value);
    }
    for name in ["activationStart", "criticalCHRestart", "notRestoredReasons", "confidence"] {
        let value = crate::context_bootstrap::performance_runtime::entries::derived_timing_value(scope, args.this(), name);
        let _ = output.create_data_property(scope, v8str(scope, name).into(), value);
    }
    rv.set(output.into());
}

fn object_json_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: v8::Local<'s, v8::Object>,
    keys: &[&str],
) -> v8::Local<'s, v8::Object> {
    let output = ObjectLiteralDeclaration::bind(scope);
    for key in keys {
        output.copy_string_property(scope, source, key);
    }
    output.into_object()
}
