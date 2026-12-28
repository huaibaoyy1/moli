use super::super::*;
use crate::context_bootstrap::{
    construct_original_event, dispatch_simple_event_target_event, simple_object_event_listeners_snapshot,
};

pub(in crate::network_host::xhr) fn xhr_fire_readystatechange(
    scope: &mut v8::PinScope<'_, '_>,
    xhr: v8::Local<'_, v8::Object>,
    ready_state: u32,
) {
    // Many XHR entrypoints receive `xhr` through different callback/value paths, so its
    // `Local` lifetime is not always tied to the current scope.
    let xhr = local_object_in_scope(scope, xhr);
    set_xhr_state_number(scope, xhr, XHR_READY_STATE_SLOT, ready_state as f64);
    if !xhr_has_event_observers(scope, xhr, "readystatechange") {
        return;
    }
    if let Some(event) = construct_original_event(scope, "readystatechange") {
        xhr_dispatch_event(scope, xhr, "readystatechange", event);
    }
}

/// 向 XHR 或其 upload 派发事件：`onxxx` 与监听器按登记先后调用，都直接取内部登记表。
fn xhr_dispatch_event<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>, event_type: &str, event: v8::Local<'s, v8::Object>) {
    let _ = dispatch_simple_event_target_event(scope, target, XHR_SIMPLE_EVENT_TARGET_LISTENERS_SLOT, event_type, event);
}

pub(crate) fn xhr_dispatch_progress_event(
    scope: &mut v8::PinScope<'_, '_>,
    xhr: v8::Local<'_, v8::Object>,
    event_type: &str,
    loaded: f64,
    total: f64,
) {
    xhr_dispatch_progress_event_with_length_computable(
        scope,
        xhr,
        event_type,
        loaded > 0.0 || total > 0.0,
        loaded,
        total,
    );
}

pub(crate) fn xhr_dispatch_progress_event_with_length_computable(
    scope: &mut v8::PinScope<'_, '_>,
    xhr: v8::Local<'_, v8::Object>,
    event_type: &str,
    length_computable: bool,
    loaded: f64,
    total: f64,
) {
    let xhr = local_object_in_scope(scope, xhr);
    if !xhr_has_event_observers(scope, xhr, event_type) {
        return;
    }
    if let Some(event) = super::progress::new_progress_event(scope, event_type, length_computable, loaded, total) {
        xhr_dispatch_event(scope, xhr, event_type, event);
    }
}

pub(crate) fn xhr_dispatch_upload_progress_event(
    scope: &mut v8::PinScope<'_, '_>,
    xhr: v8::Local<'_, v8::Object>,
    event_type: &str,
    loaded: f64,
    total: f64,
) {
    if !xhr_state_bool_property(scope, xhr, XHR_UPLOAD_LISTENER_SLOT).unwrap_or(false) {
        return;
    }
    let Some(upload) = xhr_upload_object(scope, xhr) else {
        return;
    };
    xhr_dispatch_progress_event_with_length_computable(scope, upload, event_type, total > 0.0, loaded, total);
}

fn local_object_in_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'_, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    // XHR helpers are reached from a mix of ordinary Rust entrypoints and V8 callback trampolines.
    // Those paths do not guarantee that the incoming `Local<Object>` already carries the exact same
    // lifetime as the current scope. Most V8 operations are fine with that, but our structured
    // callback-reporting helper intentionally works with one coherent scope lifetime so it can build
    // `TryCatch`, inspect message/stack state, and keep the call contract explicit.
    //
    // Re-rooting through a short-lived `Global` is the least invasive way to normalize the value
    // back into the current scope without changing all caller signatures or tightening V8 callback
    // template types.
    let global = v8::Global::new(scope, object);
    v8::Local::new(scope, global)
}

/// 没有监听者时不必创建事件对象。
fn xhr_has_event_observers<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>, event_type: &str) -> bool {
    !simple_object_event_listeners_snapshot(scope, target, XHR_SIMPLE_EVENT_TARGET_LISTENERS_SLOT, event_type).is_empty()
}
