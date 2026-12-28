use super::*;
use crate::util::get_private_value;

pub(crate) fn simple_event_target_slot_name<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) -> Option<String> {
    let value = simple_event_target_private_value(scope, target, SIMPLE_EVENT_TARGET_SLOT)?;
    if value.is_null_or_undefined() {
        return None;
    }
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
}

pub(in crate::context_bootstrap::media_queries::events::simple_event_target) fn simple_event_target_private_value<
    's,
>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let mut current = Some(target);
    for _ in 0..64 {
        let object = current?;
        if let Some(value) = get_private_value(scope, object, slot) {
            return Some(value);
        }
        let prototype = object.get_prototype(scope)?;
        if prototype.is_null_or_undefined() {
            return None;
        }
        current = v8::Local::<v8::Object>::try_from(prototype).ok();
    }
    None
}

/// 平台对象没有登记监听列表时使用的默认槽。
const DEFAULT_LISTENERS_SLOT: &str = "__moliEventTargetListeners";

/// 监听列表的槽名；带 EventTarget 品牌但还没登记过的平台对象在此登记。节点与窗口另有派发路径，返回 `None`。
pub(crate) fn ensure_simple_event_target_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) -> Option<String> {
    use crate::web_api_interfaces::{EventTarget, Node, Window};
    if let Some(slot) = simple_event_target_slot_name(scope, target) {
        return Some(slot);
    }
    // Attr 不在节点树里，没有树句柄，监听器只能存在对象自己身上。
    let in_tree = Node::is_instance(scope, target) && !crate::web_api_interfaces::Attr::is_instance(scope, target);
    if !EventTarget::is_instance(scope, target) || in_tree || Window::is_instance(scope, target) {
        return None;
    }
    super::mark_simple_event_target_slot(scope, target, DEFAULT_LISTENERS_SLOT);
    Some(DEFAULT_LISTENERS_SLOT.to_owned())
}
