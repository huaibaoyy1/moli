use super::super::v8_string;

pub(crate) fn set_object_slot(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    name: &str,
    value: v8::Local<'_, v8::Value>,
) {
    let Some(key) = v8_string(scope, name) else {
        return;
    };
    let _ = object.define_own_property(scope, key.into(), value, v8::PropertyAttribute::DONT_ENUM);
}

pub(crate) fn set_object_value(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    name: &str,
    value: v8::Local<'_, v8::Value>,
) {
    let Some(key) = v8_string(scope, name) else {
        return;
    };
    let _ = object.set(scope, key.into(), value);
}

pub(crate) fn object_has_own_named_property(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    name: &str,
) -> bool {
    let Some(key) = v8_string(scope, name) else {
        return false;
    };
    object.has_own_property(scope, key.into()).unwrap_or(false)
}

const SCRIPT_HANDLE_SLOT: &str = "__moliHandle";

/// 脚本元素已登记的宿主句柄。存在私有槽里，网页看不到。
pub(crate) fn script_handle<'s>(scope: &mut v8::PinScope<'s, '_>, script: v8::Local<'s, v8::Object>) -> Option<String> {
    crate::util::get_private_value(scope, script, SCRIPT_HANDLE_SLOT).map(|value| value.to_rust_string_lossy(scope))
}

/// 登记脚本元素的宿主句柄；字符串分配失败时不登记，下次重新生成。
pub(crate) fn set_script_handle(scope: &mut v8::PinScope<'_, '_>, script: v8::Local<'_, v8::Object>, handle: &str) {
    if let Some(value) = v8_string(scope, handle) {
        crate::util::set_private_value(scope, script, SCRIPT_HANDLE_SLOT, value.into());
    }
}
