//! 事件构造函数初始化字典的成员表：先父字典后子字典，同一字典内按字母序，与 Chrome 的读取顺序一致。

use super::*;
use crate::context_bootstrap::constructors::data_objects::{Type, convert};

/// 成员缺省与空值的处理方式。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rule { Optional, Nullable, Required }

use Rule::*;

/// 一个字典：字典名与成员（名字、类型、规则）。
type Dictionary = (&'static str, &'static [(&'static str, Type, Rule)]);

const UI: Dictionary = ("UIEventInit", &[
    ("detail", Type::Long, Optional), ("sourceCapabilities", Type::Instance("InputDeviceCapabilities"), Nullable), ("view", Type::Instance("Window"), Nullable),
]);
const MODIFIERS: Dictionary = ("EventModifierInit", &[
    ("altKey", Type::Boolean, Optional), ("ctrlKey", Type::Boolean, Optional), ("metaKey", Type::Boolean, Optional), ("modifierAltGraph", Type::Boolean, Optional),
    ("modifierCapsLock", Type::Boolean, Optional), ("modifierFn", Type::Boolean, Optional), ("modifierNumLock", Type::Boolean, Optional),
    ("modifierScrollLock", Type::Boolean, Optional), ("modifierSymbol", Type::Boolean, Optional), ("shiftKey", Type::Boolean, Optional),
]);
const MOUSE: Dictionary = ("MouseEventInit", &[
    ("button", Type::Short, Optional), ("buttons", Type::UnsignedShort, Optional), ("clientX", Type::Double, Optional), ("clientY", Type::Double, Optional),
    ("movementX", Type::Long, Optional), ("movementY", Type::Long, Optional), ("region", Type::Text, Nullable), ("relatedTarget", Type::Instance("EventTarget"), Nullable),
    ("screenX", Type::Double, Optional), ("screenY", Type::Double, Optional),
]);

/// 需要按表转换的事件；其余事件由各自的字典声明完成转换，返回空表。
fn dictionaries(kind: EventSubclassKind) -> &'static [Dictionary] {
    use EventSubclassKind as Kind;
    use Type::*;
    match kind {
        Kind::UiEvent => &[UI],
        Kind::FocusEvent => &[UI, ("FocusEventInit", &[("relatedTarget", Instance("EventTarget"), Nullable)])],
        Kind::CompositionEvent => &[UI, ("CompositionEventInit", &[("data", Text, Optional)])],
        Kind::MouseEvent => &[UI, MODIFIERS, MOUSE],
        Kind::DragEvent => &[UI, MODIFIERS, MOUSE, ("DragEventInit", &[("dataTransfer", Instance("DataTransfer"), Nullable)])],
        Kind::WheelEvent => &[UI, MODIFIERS, MOUSE, ("WheelEventInit", &[
            ("deltaMode", UnsignedLong, Optional), ("deltaX", Double, Optional), ("deltaY", Double, Optional), ("deltaZ", Double, Optional),
            ("momentum", Boolean, Optional), ("wheelDeltaX", Long, Optional), ("wheelDeltaY", Long, Optional),
        ])],
        Kind::PointerEvent => &[UI, MODIFIERS, MOUSE, ("PointerEventInit", &[
            ("altitudeAngle", Double, Optional), ("azimuthAngle", Double, Optional), ("coalescedEvents", SequenceOf("PointerEvent"), Optional), ("height", Double, Optional),
            ("isPrimary", Boolean, Optional), ("persistentDeviceId", Long, Optional), ("pointerId", Long, Optional), ("pointerType", Text, Optional),
            ("predictedEvents", SequenceOf("PointerEvent"), Optional), ("pressure", Float, Optional), ("tangentialPressure", Float, Optional), ("tiltX", Long, Optional),
            ("tiltY", Long, Optional), ("twist", Long, Optional), ("width", Double, Optional),
        ])],
        Kind::KeyboardEvent => &[UI, MODIFIERS, ("KeyboardEventInit", &[
            ("charCode", Long, Optional), ("code", Text, Optional), ("isComposing", Boolean, Optional), ("key", Text, Optional), ("keyCode", Long, Optional),
            ("location", UnsignedLong, Optional), ("repeat", Boolean, Optional),
        ])],
        Kind::InputEvent => &[UI, ("InputEventInit", &[
            ("data", Text, Nullable), ("dataTransfer", Instance("DataTransfer"), Nullable), ("inputType", Text, Optional), ("isComposing", Boolean, Optional),
            ("targetRanges", SequenceOf("StaticRange"), Optional),
        ])],
        Kind::TouchEvent => &[UI, MODIFIERS, ("TouchEventInit", &[
            ("changedTouches", SequenceOf("Touch"), Optional), ("targetTouches", SequenceOf("Touch"), Optional), ("touches", SequenceOf("Touch"), Optional),
        ])],
        Kind::ClipboardEvent => &[("ClipboardEventInit", &[("clipboardData", Instance("DataTransfer"), Nullable)])],
        Kind::NavigationCurrentEntryChangeEvent => &[("NavigationCurrentEntryChangeEventInit", &[
            ("from", Instance("NavigationHistoryEntry"), Required), ("navigationType", Enum("NavigationType", NAVIGATION_TYPES), Nullable),
        ])],
        Kind::NavigateEvent => &[("NavigateEventInit", &[
            ("canIntercept", Boolean, Optional), ("destination", Instance("NavigationDestination"), Required), ("downloadRequest", Text, Nullable),
            ("formData", Instance("FormData"), Nullable), ("hasUAVisualTransition", Boolean, Optional), ("hashChange", Boolean, Optional), ("info", Any, Optional),
            ("navigationType", Enum("NavigationType", NAVIGATION_TYPES), Optional), ("signal", Instance("AbortSignal"), Required),
            ("sourceElement", Instance("Element"), Nullable), ("userInitiated", Boolean, Optional),
        ])],
        Kind::CloseEvent => &[("CloseEventInit", &[("code", UnsignedShort, Optional), ("reason", UsvText, Optional), ("wasClean", Boolean, Optional)])],
        Kind::CommandEvent => &[("CommandEventInit", &[("command", Text, Optional), ("source", Instance("Element"), Nullable)])],
        Kind::ToggleEvent => &[("ToggleEventInit", &[("newState", Text, Optional), ("oldState", Text, Optional), ("source", Instance("Element"), Nullable)])],
        Kind::InterestEvent => &[("InterestEventInit", &[("source", Instance("Element"), Nullable)])],
        Kind::PopStateEvent => &[("PopStateEventInit", &[("hasUAVisualTransition", Boolean, Optional), ("state", Any, Optional)])],
        Kind::TrackEvent => &[("TrackEventInit", &[("track", Track, Nullable)])],
        _ => &[],
    }
}

/// 事件的初始化字典是否继承 `UIEventInit`。
pub(super) fn has_ui_members(kind: EventSubclassKind) -> bool {
    dictionaries(kind).first().is_some_and(|(name, _)| *name == UI.0)
}

const NAVIGATION_TYPES: &[&str] = &["push", "replace", "reload", "traverse"];

/// 依次读取并转换成员，返回只含已给出成员的新字典；后续初始化读它，不会再次触发网页的 getter。
///
/// 不在表里的事件原样返回；已抛出异常时返回 `None`。
pub(super) fn normalize<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    kind: EventSubclassKind,
    init: Option<v8::Local<'s, v8::Object>>,
) -> Option<Option<v8::Local<'s, v8::Object>>> {
    let dictionaries = dictionaries(kind);
    let Some(init) = init.filter(|_| !dictionaries.is_empty()) else { return Some(init) };
    let members = crate::util::new_null_prototype_object(scope);
    for (dictionary, entries) in dictionaries {
        for (name, kind, rule) in *entries {
            let key = v8str(scope, name);
            let value = init.get(scope, key.into())?;
            if value.is_undefined() {
                if *rule == Required {
                    throw_type_error(scope, &format!("Failed to read the '{name}' property from '{dictionary}': Required member is undefined."));
                    return None;
                }
                continue;
            }
            let value = if *rule == Nullable && value.is_null() { value } else { convert(scope, value, *kind, &format!("Failed to read the '{name}' property from '{dictionary}': "), None)? };
            members.create_data_property(scope, key.into(), value)?;
        }
    }
    Some(Some(members))
}

/// 读取已转换的字符串成员，保留孤立代理项；缺省为空串。
pub(super) fn text<'s>(scope: &mut v8::PinScope<'s, '_>, init: Option<v8::Local<'s, v8::Object>>, key: &'static str) -> v8::Local<'s, v8::String> {
    init_value_property(scope, init, key).and_then(|value| v8::Local::<v8::String>::try_from(value).ok()).unwrap_or_else(|| v8::String::empty(scope))
}

/// 读取已转换的序列成员；按序号取值，不经过网页可改写的迭代器。
pub(super) fn sequence<'s>(scope: &mut v8::PinScope<'s, '_>, init: Option<v8::Local<'s, v8::Object>>, key: &'static str) -> Vec<v8::Local<'s, v8::Object>> {
    let Some(array) = init_value_property(scope, init, key).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) else { return Vec::new() };
    (0..array.length()).filter_map(|index| array.get_index(scope, index).and_then(|value| value.try_into().ok())).collect()
}
