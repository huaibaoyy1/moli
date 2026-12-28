use super::shared::WINDOW_NAVIGATOR_SLOT;
use crate::util::{
    callback_data_index_value, context_host_ptr_from_context_slot,
    context_host_ptr_from_window_object, get_private_value, throw_type_error,
};

/// Recognizes a native Window receiver for WebIDL brand checks.
///
/// A retained, detached global proxy can lose both its creation context and
/// observable private slots. When one of its own methods is called, however,
/// V8 still enters that function's context. That exact current-global
/// association is enough to preserve the Window brand while the operation
/// itself subsequently reports that its LocalWindow has shut down.
pub(crate) fn is_window_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    if is_live_window_receiver(scope, receiver) {
        return true;
    }
    let current_context = scope.get_current_context();
    receiver.strict_equals(current_context.global(scope).into())
        && context_host_ptr_from_context_slot(current_context).is_some()
}

/// 校验 Window 成员的 `this`；不是 Window 时抛 `Illegal invocation` 并返回 `false`，调用方应立即返回。
pub(in crate::context_bootstrap) fn require_window_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    receiver: v8::Local<'_, v8::Object>,
) -> bool {
    let receiver = v8::Local::new(scope, receiver);
    let valid = is_window_receiver(scope, receiver);
    if !valid {
        throw_type_error(scope, "Illegal invocation");
    }
    valid
}

/// Recognizes a Window whose V8 object still exposes its live realm markers.
///
/// This is deliberately narrower than the WebIDL brand check above. Bound
/// Window accessors use the distinction to return their captured SameObject
/// fallback after V8 detaches the old global proxy. Treating the retained
/// current global as live would make `navigator`, `performance`, and similar
/// surfaces incorrectly become `undefined` after child navigation.
///
/// 读取已脱离代理的私有标记会触发 V8 访问检查异常；这里只回答是否有效，异常在内部丢弃，
/// 否则会盖过调用方随后返回的备用值。
fn is_live_window_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    v8::tc_scope!(let scope, scope);
    if context_host_ptr_from_window_object(scope, receiver).is_some() {
        return true;
    }
    // The shared helper maps an `undefined` rollback marker to `None`.
    if get_private_value(scope, receiver, WINDOW_NAVIGATOR_SLOT).is_some() {
        return true;
    }
    let Some(context) = receiver.get_creation_context(scope) else {
        return false;
    };
    receiver.strict_equals(context.global(scope).into())
        && context_host_ptr_from_context_slot(context).is_some()
}

pub(in crate::context_bootstrap) fn bound_callback_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: usize,
    receiver: v8::Local<'s, v8::Object>,
    detached_fallback: v8::Local<'s, v8::Value>,
) -> v8::Local<'s, v8::Value> {
    let index = callback_data_index_value(scope, index);
    v8::Array::new_with_elements(scope, &[index, receiver.into(), detached_fallback]).into()
}

pub(in crate::context_bootstrap) fn bound_callback_data_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    items: &'static [&'static str],
    context: &'static str,
) -> Option<(&'static str, Option<v8::Local<'s, v8::Value>>)> {
    let data = v8::Local::<v8::Array>::try_from(args.data()).ok();
    let index = data
        .and_then(|data| data.get_index(scope, 0))
        .and_then(|value| value.uint32_value(scope))
        .and_then(|index| usize::try_from(index).ok());
    let live_receiver = is_live_window_receiver(scope, args.this());
    // 绝大多数读取来自活动 Window；只有已断开的 receiver 才需要与绑定时的对象比较。
    let accepted = live_receiver
        || data
            .and_then(|data| data.get_index(scope, 1))
            .is_some_and(|expected| expected.is_object() && args.this().strict_equals(expected));
    if !accepted {
        throw_type_error(scope, "Illegal invocation");
        return None;
    }
    let Some(item) = index.and_then(|index| items.get(index)).copied() else {
        throw_type_error(scope, &format!("Invalid callback data for {context}."));
        return None;
    };
    let detached_fallback = (!live_receiver)
        .then(|| data.and_then(|data| data.get_index(scope, 2)))
        .flatten();
    Some((item, detached_fallback))
}
