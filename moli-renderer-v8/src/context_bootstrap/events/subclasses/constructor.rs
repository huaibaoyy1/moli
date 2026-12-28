use super::super::message;
use super::*;
use crate::web_api_interfaces;

fn event_subclass_kind_from_callback_data(
    data: v8::Local<'_, v8::Value>,
) -> Option<EventSubclassKind> {
    let value = i32::try_from(v8::Local::<v8::Integer>::try_from(data).ok()?.value()).ok()?;
    EventSubclassKind::from_i32(value)
}

fn event_subclass_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(kind) = event_subclass_kind_from_callback_data(args.data()) else {
        throw_type_error(scope, "Invalid event subclass constructor.");
        return;
    };
    moli_webapi_declare::__private::invoke_traced_web_api_callback(
        scope, args, rv, kind.constructor_name(), "constructor", "event_subclass_constructor_callback",
        |scope, args, rv| construct_event_subclass(scope, args, rv, kind),
    );
}

/// 依既有事件子类元数据初始化实例，参数和调用错误维持各事件合同。
fn construct_event_subclass<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    kind: EventSubclassKind,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, kind.constructor_name()) { return; }

    let wrapper = args.this();
    let event = new_event_state(scope);
    let Some(event_type) = event_type_argument(scope, &args, kind.constructor_name()) else {
        return;
    };
    let init = {
        let init_arg = args.get(1);
        if !init_arg.is_null_or_undefined() && !init_arg.is_object() {
            throw_type_error(scope, &format!("The provided value is not of type '{}Init'.", kind.constructor_name()));
            return;
        }
        if init_arg.is_null_or_undefined() {
            // 含必填成员的字典不接受空值；缺少整个参数时前面已按参数个数抛错。
            if matches!(kind, EventSubclassKind::PromiseRejectionEvent | EventSubclassKind::NavigationCurrentEntryChangeEvent | EventSubclassKind::NavigateEvent | EventSubclassKind::FormDataEvent) {
                throw_type_error(scope, &format!("The provided value is not of type '{}Init'.", kind.constructor_name()));
                return;
            }
            None
        } else {
            init_arg.to_object(scope)
        }
    };
    let storage_event_init = if kind == EventSubclassKind::StorageEvent {
        let Some(init) = data::parse_storage_event_init(scope, &args) else {
            return;
        };
        Some(init)
    } else {
        None
    };
    let security_policy_init = if kind == EventSubclassKind::SecurityPolicyViolationEvent {
        let Some(init) = security_policy::parse_security_policy_violation_event_init(scope, &args)
        else {
            return;
        };
        Some(init)
    } else {
        None
    };
    let message_event_init = if kind == EventSubclassKind::MessageEvent {
        let Some(init) = message::parse_message_event_init(scope, &args) else {
            return;
        };
        Some(init)
    } else {
        None
    };
    let error_init = if kind == EventSubclassKind::ErrorEvent {
        let Some(init) = error::parse_error_event_init(scope, &args) else {
            return;
        };
        Some(init)
    } else {
        None
    };
    let Ok((bubbles, cancelable, composed)) = security_policy_init
        .as_ref()
        .map(security_policy::SecurityPolicyViolationEventInit::event_flags)
        .or_else(|| error_init.as_ref().map(error::ErrorEventInit::event_flags))
        .or_else(|| {
            storage_event_init
                .as_ref()
                .map(data::StorageEventInitMembers::event_flags)
        })
        .or_else(|| {
            message_event_init
                .as_ref()
                .map(message::MessageEventInit::event_flags)
        })
        .map_or_else(|| super::super::init::parse_event_init(scope, init), Ok)
        .map_err(|error| crate::webidl::throw_error(scope, &error)) else { return };
    let Some(init) = members::normalize(scope, kind, init) else { return };

    initialize_event_object_with_type(scope, event, event_type, bubbles, cancelable);
    define_event_property(
        scope,
        event,
        "composed",
        v8::Boolean::new(scope, composed).into(),
    );
    // 只有 `UIEventInit` 及其子字典有这个成员；其他字典不能读它。
    if members::has_ui_members(kind) && let Some(capabilities) = init_value_property(scope, init, "sourceCapabilities") { define_event_property(scope, event, "sourceCapabilities", capabilities); }

    match kind {
        EventSubclassKind::UiEvent => {
            if !basic::initialize_ui_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::FocusEvent => {
            if !basic::initialize_focus_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::TextEvent => {
            if !basic::initialize_text_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::CompositionEvent => {
            if !basic::initialize_composition_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::CustomEvent => basic::initialize_custom_event(scope, event, init),
        EventSubclassKind::MouseEvent => {
            if !pointer::initialize_mouse_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::DragEvent => {
            if !data::initialize_drag_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::ClipboardEvent => {
            data::initialize_clipboard_event(scope, event, init);
        }
        EventSubclassKind::CapturedMouseEvent => {
            if !data::initialize_captured_mouse_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::KeyboardEvent => {
            if !keyboard::initialize_keyboard_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::InputEvent => data::initialize_input_event(scope, event, init),
        EventSubclassKind::WheelEvent => {
            if !pointer::initialize_wheel_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::PointerEvent => {
            if !pointer::initialize_pointer_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::TouchEvent => {
            crate::context_bootstrap::touch_runtime::initialize_touch_event(scope, event, init);
        }
        EventSubclassKind::MessageEvent => message::initialize_message_event(
            scope,
            event,
            message_event_init.expect("MessageEvent init should be parsed"),
        ),
        EventSubclassKind::StorageEvent => {
            data::initialize_storage_event(
                scope,
                event,
                storage_event_init.expect("StorageEvent init should be parsed"),
            );
        }
        EventSubclassKind::ErrorEvent => error_init
            .expect("ErrorEvent init is parsed")
            .initialize(scope, event),
        EventSubclassKind::PromiseRejectionEvent => {
            if !data::initialize_promise_rejection_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::SecurityPolicyViolationEvent => {
            security_policy_init
                .expect("SecurityPolicyViolationEvent init is parsed")
                .initialize(scope, event);
        }
        EventSubclassKind::NavigationCurrentEntryChangeEvent => {
            if !data::initialize_navigation_current_entry_change_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::NavigateEvent => {
            if !data::initialize_navigate_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::CloseEvent => data::initialize_close_event(scope, event, init),
        EventSubclassKind::SubmitEvent => {
            if !data::initialize_submit_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::FormDataEvent => {
            if !data::initialize_form_data_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::CommandEvent => data::initialize_command_event(scope, event, init),
        EventSubclassKind::ToggleEvent => {
            if !data::initialize_toggle_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::InterestEvent => data::initialize_interest_event(scope, event, init),
        EventSubclassKind::PopStateEvent => data::initialize_pop_state_event(scope, event, init),
        EventSubclassKind::HashChangeEvent => {
            if !data::initialize_hash_change_event(scope, event, init) {
                return;
            }
        }
        EventSubclassKind::PageTransitionEvent => {
            data::initialize_page_transition_event(scope, event, init);
        }
        EventSubclassKind::TrackEvent => data::initialize_track_event(scope, event, init),
        EventSubclassKind::FontFaceSetLoadEvent => {
            if !crate::context_bootstrap::css_fontface_runtime::initialize_font_face_set_load_event(
                scope, event, init,
            ) {
                return;
            }
        }
    }

    web_api_interfaces::initialize(scope, event, kind.constructor_name())
        .expect("event primary interface should initialize");
    set_private_value(
        scope,
        event,
        EVENT_SUBCLASS_KIND_SLOT,
        v8::Integer::new(scope, kind as i32).into(),
    );
    if initialize_event_wrapper(scope, wrapper, event).is_some() {
        rv.set(wrapper.into());
    }
}

pub(in crate::context_bootstrap) fn build_event_subclass_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    kind: EventSubclassKind,
) -> v8::Local<'s, v8::FunctionTemplate> {
    let data: v8::Local<'s, v8::Value> = v8::Integer::new(scope, kind as i32).into();
    let length = if matches!(kind, EventSubclassKind::NavigateEvent) {
        2
    } else {
        1
    };
    v8::FunctionTemplate::builder(event_subclass_constructor_callback)
        .data(data)
        .length(length)
        .build(scope)
}
