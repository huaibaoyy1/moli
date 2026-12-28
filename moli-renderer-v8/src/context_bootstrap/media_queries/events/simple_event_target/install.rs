use super::*;
use crate::util::set_private_value;
use crate::web_api_interfaces;


pub(crate) fn install_simple_event_target_methods<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    slot_name: &'static str,
) {
    mark_simple_event_target_slot(scope, target, slot_name);
    // 三个标准方法由 EventTarget 原型提供，这里只初始化品牌，不遮蔽继承方法。
    web_api_interfaces::initialize(scope, target, "EventTarget").expect("EventTarget brand should initialize");
}

pub(crate) fn mark_simple_event_target_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    slot_name: &'static str,
) {
    set_private_value(
        scope,
        target,
        SIMPLE_EVENT_TARGET_SLOT,
        v8str(scope, slot_name).into(),
    );
}
