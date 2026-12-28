use super::events::{
    new_uninitialized_before_unload_event, new_uninitialized_text_event, set_event_initialized,
};
use super::*;
use crate::webidl;
use std::str::FromStr;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Document.createEvent")]
struct DocumentCreateEventArgs {
    #[webidl(required)]
    interface: String,
}

/// `document.createEvent` 接受的接口名（大小写不敏感）。
/// 集合按服务器无头 Chromium 130 实测（2026-12-17，`ce-probe`）：比 DOM 规范表多出 Chromium 的遗留支持项，
/// 不含 Chromium 拒绝的 SubmitEvent、TouchEvent。DeviceMotionEvent/DeviceOrientationEvent 只在安全上下文暴露，由下方暴露检查处理。
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::EnumString)]
#[strum(serialize_all = "lowercase", ascii_case_insensitive)]
enum DocumentCreateEventKind {
    AnimationEvent,
    BeforeUnloadEvent,
    CloseEvent,
    CompositionEvent,
    CustomEvent,
    DeviceMotionEvent,
    DeviceOrientationEvent,
    DragEvent,
    ErrorEvent,
    #[strum(
        serialize = "event",
        serialize = "events",
        serialize = "htmlevents",
        serialize = "svgevents"
    )]
    Event,
    FocusEvent,
    HashChangeEvent,
    IdbVersionChangeEvent,
    KeyboardEvent,
    MessageEvent,
    #[strum(serialize = "mouseevent", serialize = "mouseevents")]
    MouseEvent,
    PageTransitionEvent,
    PopStateEvent,
    StorageEvent,
    TextEvent,
    TrackEvent,
    TransitionEvent,
    #[strum(serialize = "uievent", serialize = "uievents")]
    UiEvent,
    WebGlContextEvent,
    WheelEvent,
}

impl DocumentCreateEventKind {
    fn constructor_name(self) -> &'static str {
        match self {
            DocumentCreateEventKind::AnimationEvent => "AnimationEvent",
            DocumentCreateEventKind::BeforeUnloadEvent => "BeforeUnloadEvent",
            DocumentCreateEventKind::CloseEvent => "CloseEvent",
            DocumentCreateEventKind::CompositionEvent => "CompositionEvent",
            DocumentCreateEventKind::CustomEvent => "CustomEvent",
            DocumentCreateEventKind::DeviceMotionEvent => "DeviceMotionEvent",
            DocumentCreateEventKind::DeviceOrientationEvent => "DeviceOrientationEvent",
            DocumentCreateEventKind::DragEvent => "DragEvent",
            DocumentCreateEventKind::ErrorEvent => "ErrorEvent",
            DocumentCreateEventKind::Event => "Event",
            DocumentCreateEventKind::FocusEvent => "FocusEvent",
            DocumentCreateEventKind::HashChangeEvent => "HashChangeEvent",
            DocumentCreateEventKind::IdbVersionChangeEvent => "IDBVersionChangeEvent",
            DocumentCreateEventKind::KeyboardEvent => "KeyboardEvent",
            DocumentCreateEventKind::MessageEvent => "MessageEvent",
            DocumentCreateEventKind::MouseEvent => "MouseEvent",
            DocumentCreateEventKind::PageTransitionEvent => "PageTransitionEvent",
            DocumentCreateEventKind::PopStateEvent => "PopStateEvent",
            DocumentCreateEventKind::StorageEvent => "StorageEvent",
            DocumentCreateEventKind::TextEvent => "TextEvent",
            DocumentCreateEventKind::TrackEvent => "TrackEvent",
            DocumentCreateEventKind::TransitionEvent => "TransitionEvent",
            DocumentCreateEventKind::UiEvent => "UIEvent",
            DocumentCreateEventKind::WebGlContextEvent => "WebGLContextEvent",
            DocumentCreateEventKind::WheelEvent => "WheelEvent",
        }
    }
}

fn throw_not_supported_dom_exception(scope: &mut v8::PinScope<'_, '_>, message: &str) {
    crate::context_bootstrap::throw_dom_exception_value(scope, message, "NotSupportedError");
}

fn new_uninitialized_document_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    kind: DocumentCreateEventKind,
) -> Option<v8::Local<'s, v8::Object>> {
    let name = kind.constructor_name();
    let constructor =
        super::exposed_interfaces::ensure_intrinsic_interface_constructor(scope, name).ok()?;
    // TextEvent 与 BeforeUnloadEvent 不可构造，走各自的原生创建路径。
    match kind {
        DocumentCreateEventKind::TextEvent => return new_uninitialized_text_event(scope),
        DocumentCreateEventKind::BeforeUnloadEvent => {
            return new_uninitialized_before_unload_event(scope);
        }
        _ => {}
    }
    let empty_type = v8str(scope, "");
    let event = constructor.new_instance(scope, &[empty_type.into()])?;
    set_event_initialized(scope, event, false);
    Some(event)
}

pub(crate) fn document_create_event_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<DocumentCreateEventArgs>(scope, &args) else {
        return;
    };
    let Ok(kind) = DocumentCreateEventKind::from_str(&parsed.interface) else {
        throw_not_supported_dom_exception(scope, &format!("The provided event type ('{}') is invalid.", parsed.interface));
        return;
    };
    let relevant_context = crate::native_bridge::node_relevant_context(scope, args.this())
        .unwrap_or_else(|| scope.get_current_context());
    // Exposure follows the Document's realm, while an operation's exception
    // belongs to the callee realm even when its receiver is from another one.
    let exposed = {
        let target_scope = &mut v8::ContextScope::new(scope, relevant_context);
        super::exposed_interfaces::is_realm_interface_exposed(target_scope, kind.constructor_name())
    };
    if !exposed {
        throw_not_supported_dom_exception(
            scope,
            "The provided event type is not exposed in this realm.",
        );
        return;
    }
    let target_scope = &mut v8::ContextScope::new(scope, relevant_context);
    match new_uninitialized_document_event(target_scope, kind) {
        Some(event) => rv.set(event.into()),
        None => rv.set_undefined(),
    }
}

pub(crate) fn document_has_focus_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(document) = native_bridge::callback_value_dom_handle(scope, args.this().into()).filter(|_| crate::native_bridge::document::document_window(scope, args.this()).is_some()) else {
        rv.set_bool(false);
        return;
    };
    let focused = context_host_ptr_from_global_bridge(scope).is_some_and(|host_ptr| {
        // SAFETY: bridge 在当前回调期间持有 host。
        let host = unsafe { &*host_ptr };
        // 子框架的文档只有在焦点元素位于其中（或就是承载它的 iframe）时才算有焦点。
        let frame_focused = host.child_browsing_context_host_for_document_handle(document).is_none_or(|frame| {
            std::iter::successors(host.active_element_handle(), |active| {
                host.child_browsing_context_host_for_document_handle(host.dom_host().owner_document_handle(*active)?)
            })
            .any(|active| active == frame)
        });
        frame_focused && host.document_activity().focused
    });
    rv.set_bool(focused);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_create_event_kind_parses_legacy_aliases() {
        assert_eq!(
            DocumentCreateEventKind::from_str("Events"),
            Ok(DocumentCreateEventKind::Event)
        );
        assert_eq!(
            DocumentCreateEventKind::from_str("UIEvents")
                .map(DocumentCreateEventKind::constructor_name),
            Ok("UIEvent")
        );
        assert_eq!(
            DocumentCreateEventKind::from_str("MouseEvents")
                .map(DocumentCreateEventKind::constructor_name),
            Ok("MouseEvent")
        );
        for (input, name) in [
            ("WheelEvent", "WheelEvent"),
            ("idbversionchangeevent", "IDBVersionChangeEvent"),
            ("WebGLContextEvent", "WebGLContextEvent"),
            ("beforeunloadevent", "BeforeUnloadEvent"),
            ("HashChangeEvent", "HashChangeEvent"),
        ] {
            assert_eq!(
                DocumentCreateEventKind::from_str(input).map(DocumentCreateEventKind::constructor_name),
                Ok(name)
            );
        }
        for rejected in ["PointerEvent", "SubmitEvent", "TouchEvent", "KeyEvents"] {
            assert!(DocumentCreateEventKind::from_str(rejected).is_err(), "{rejected}");
        }
    }
}
