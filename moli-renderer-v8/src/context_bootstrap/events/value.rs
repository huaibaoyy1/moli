//! Constructible event payloads that do not require an animation or recording backend.

use super::{
    define_event_property, event_private_value, initialize_event_object_with_type,
    initialize_event_wrapper, new_event_state, set_event_private_value,
};
use crate::{
    util::{new_null_prototype_object, throw_type_error, v8str},
    web_api_interfaces, webidl,
};
use moli_webapi_declare::WebApiFunctionTemplate;

const NAME_SLOT: &str = "__moliValueEventName";
const ELAPSED_TIME_SLOT: &str = "__moliValueEventElapsedTime";
const PSEUDO_ELEMENT_SLOT: &str = "__moliValueEventPseudoElement";
const BLOB_SLOT: &str = "__moliValueEventBlob";
const STATUS_MESSAGE_SLOT: &str = "__moliWebGlContextEventStatusMessage";
const TIMECODE_SLOT: &str = "__moliValueEventTimecode";
const TOOL_NAME_SLOT: &str = "__moliToolEventName";

#[derive(Clone, Copy)]
pub(in crate::context_bootstrap) enum ValueEventKind {
    Animation,
    Transition,
    Blob,
    WebGlContext,
    ToolActivated,
    ToolCancel,
    TaskPriorityChange,
}

impl ValueEventKind {
    /// 构造参数所用的 IDL 字典名。
    fn init_name(self) -> &'static str {
        match self {
            Self::Animation => "AnimationEventInit",
            Self::Transition => "TransitionEventInit",
            Self::Blob => "BlobEventInit",
            Self::WebGlContext => "WebGLContextEventInit",
            Self::ToolActivated => "ToolActivatedEventInit",
            Self::ToolCancel => "ToolCancelEventInit",
            Self::TaskPriorityChange => "TaskPriorityChangeEventInit",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Animation => "AnimationEvent",
            Self::Transition => "TransitionEvent",
            Self::Blob => "BlobEvent",
            Self::WebGlContext => "WebGLContextEvent",
            Self::ToolActivated => "ToolActivatedEvent",
            Self::ToolCancel => "ToolCancelEvent",
            Self::TaskPriorityChange => "TaskPriorityChangeEvent",
        }
    }

    fn length(self) -> i32 {
        match self {
            Self::Blob | Self::TaskPriorityChange => 2,
            _ => 1,
        }
    }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AnimationEvent, enumerable, receiver)]
struct AnimationEventPrototypeDeclaration {
    #[webapi(accessor_property = "animationName", getter = payload_getter, data = v8str(scope, NAME_SLOT))]
    animation_name: (),
    #[webapi(accessor_property = "elapsedTime", getter = payload_getter, data = v8str(scope, ELAPSED_TIME_SLOT))]
    elapsed_time: (),
    #[webapi(accessor_property = "pseudoElement", getter = payload_getter, data = v8str(scope, PSEUDO_ELEMENT_SLOT))]
    pseudo_element: (),
    #[webapi(accessor_property = "animation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "AnimationEvent"))]
    animation: (),
    #[webapi(accessor_property = "pseudoTarget", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "AnimationEvent"))]
    pseudo_target: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TransitionEvent, enumerable, receiver)]
struct TransitionEventPrototypeDeclaration {
    #[webapi(accessor_property = "propertyName", getter = payload_getter, data = v8str(scope, NAME_SLOT))]
    property_name: (),
    #[webapi(accessor_property = "elapsedTime", getter = payload_getter, data = v8str(scope, ELAPSED_TIME_SLOT))]
    elapsed_time: (),
    #[webapi(accessor_property = "pseudoElement", getter = payload_getter, data = v8str(scope, PSEUDO_ELEMENT_SLOT))]
    pseudo_element: (),
    #[webapi(accessor_property = "animation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "TransitionEvent"))]
    animation: (),
    #[webapi(accessor_property = "pseudoTarget", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "TransitionEvent"))]
    pseudo_target: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BlobEvent, enumerable, receiver)]
struct BlobEventPrototypeDeclaration {
    #[webapi(accessor_property, getter = payload_getter, data = v8str(scope, BLOB_SLOT))]
    data: (),
    #[webapi(accessor_property, getter = payload_getter, data = v8str(scope, TIMECODE_SLOT))]
    timecode: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebGLContextEvent, enumerable, receiver)]
struct WebGlContextEventPrototypeDeclaration {
    #[webapi(accessor_property, getter = payload_getter, data = v8str(scope, STATUS_MESSAGE_SLOT))]
    status_message: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ToolActivatedEvent, enumerable, receiver)]
struct ToolActivatedEventPrototypeDeclaration {
    #[webapi(accessor_property = "toolName", getter = payload_getter, data = v8str(scope, TOOL_NAME_SLOT))]
    tool_name: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ToolCancelEvent, enumerable, receiver)]
struct ToolCancelEventPrototypeDeclaration {
    #[webapi(accessor_property = "toolName", getter = payload_getter, data = v8str(scope, TOOL_NAME_SLOT))]
    tool_name: (),
}

/// 只含 Event 基础成员的初始化字典。
#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "EventInit")]
struct PlainEventInit {
    #[webidl(default = false)]
    bubbles: bool,
    #[webidl(default = false)]
    cancelable: bool,
    #[webidl(default = false)]
    composed: bool,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "ToolEventInit")]
struct ToolEventInit<'s> {
    #[webidl(default = false)]
    bubbles: bool,
    #[webidl(default = false)]
    cancelable: bool,
    #[webidl(default = false)]
    composed: bool,
    #[webidl(name = "toolName", with = tool_text)]
    tool_name: v8::Local<'s, v8::String>,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "WebGLContextEventInit")]
struct WebGlContextEventInit<'s> {
    #[webidl(default = false)]
    bubbles: bool,
    #[webidl(default = false)]
    cancelable: bool,
    #[webidl(default = false)]
    composed: bool,
    #[webidl(with = webgl_context_text)]
    status_message: v8::Local<'s, v8::String>,
}

// Inherited dictionary members precede derived members, whose declaration order
// follows Web IDL's lexicographic conversion order. Preserve DOMString code units.
#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "AnimationEventInit")]
struct AnimationEventInit<'s> {
    #[webidl(default = false)]
    bubbles: bool,
    #[webidl(default = false)]
    cancelable: bool,
    #[webidl(default = false)]
    composed: bool,
    #[webidl(nullable, interface = web_api_interfaces::Animation)]
    animation: Option<v8::Local<'s, v8::Object>>,
    #[webidl(name = "animationName", with = animation_text)]
    animation_name: v8::Local<'s, v8::String>,
    #[webidl(name = "elapsedTime", converter = "double", default = 0.0)]
    elapsed_time: f64,
    #[webidl(name = "pseudoElement", with = animation_text)]
    pseudo_element: v8::Local<'s, v8::String>,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "TransitionEventInit")]
struct TransitionEventInit<'s> {
    #[webidl(default = false)]
    bubbles: bool,
    #[webidl(default = false)]
    cancelable: bool,
    #[webidl(default = false)]
    composed: bool,
    #[webidl(nullable, interface = web_api_interfaces::Animation)]
    animation: Option<v8::Local<'s, v8::Object>>,
    #[webidl(name = "elapsedTime", converter = "double", default = 0.0)]
    elapsed_time: f64,
    #[webidl(name = "propertyName", with = transition_text)]
    property_name: v8::Local<'s, v8::String>,
    #[webidl(name = "pseudoElement", with = transition_text)]
    pseudo_element: v8::Local<'s, v8::String>,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "BlobEventInit")]
struct BlobEventInit<'s> {
    #[webidl(default = false)]
    bubbles: bool,
    #[webidl(default = false)]
    cancelable: bool,
    #[webidl(default = false)]
    composed: bool,
    #[webidl(required, interface = web_api_interfaces::Blob)]
    data: v8::Local<'s, v8::Object>,
    #[webidl(converter = "double")]
    timecode: Option<f64>,
}

/// 字典转换函数只收到成员名，报错却要写字典名，因此每个字典各有一个入口。
macro_rules! string_member_of {
    ($($function:ident => $dictionary:literal),* $(,)?) => {$(
        fn $function<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &'static str) -> Result<v8::Local<'s, v8::String>, webidl::WebIdlError> {
            string_member(scope, object, name, $dictionary)
        }
    )*};
}
string_member_of! { animation_text => "AnimationEventInit", transition_text => "TransitionEventInit", webgl_context_text => "WebGLContextEventInit", tool_text => "ToolEventInit" }

fn string_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &'static str,
    dictionary: &'static str,
) -> Result<v8::Local<'s, v8::String>, webidl::WebIdlError> {
    let context = webidl::Context::member(dictionary, name);
    let value = webidl::property_result(scope, object, name, context)?;
    match value.filter(|value| !value.is_undefined()) {
        Some(value) if value.is_symbol() => Err(webidl::WebIdlError::cannot_convert(context, "DOMString")),
        Some(value) => value
            .to_string(scope)
            .ok_or_else(|| webidl::WebIdlError::pending_exception(context)),
        None => Ok(v8str(scope, "")),
    }
}

pub(in crate::context_bootstrap) fn install_value_event_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "AnimationEvent" => {
            AnimationEventPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "TransitionEvent" => {
            TransitionEventPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "WebGLContextEvent" => {
            WebGlContextEventPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "BlobEvent" => {
            BlobEventPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "ToolActivatedEvent" => {
            ToolActivatedEventPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "ToolCancelEvent" => {
            ToolCancelEventPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        _ => {}
    }
}

fn payload_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let key = args.data().to_rust_string_lossy(scope);
    if let Some(value) = event_private_value(scope, args.this(), &key) {
        rv.set(value);
    }
}

pub(in crate::context_bootstrap) fn build_value_event_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    kind: ValueEventKind,
) -> v8::Local<'s, v8::FunctionTemplate> {
    v8::FunctionTemplate::builder(value_event_constructor)
        .data(v8::Integer::new(scope, kind as i32).into())
        .length(kind.length())
        .build(scope)
}

fn value_event_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let kind = match args.data().int32_value(scope) {
        Some(0) => ValueEventKind::Animation,
        Some(1) => ValueEventKind::Transition,
        Some(2) => ValueEventKind::Blob,
        Some(3) => ValueEventKind::WebGlContext,
        Some(4) => ValueEventKind::ToolActivated,
        Some(5) => ValueEventKind::ToolCancel,
        Some(6) => ValueEventKind::TaskPriorityChange,
        _ => return,
    };
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, kind.name()) { return; }
    if args.length() < kind.length() {
        throw_type_error(scope, &format!("Failed to construct '{}': 1 argument required, but only 0 present.", kind.name()));
        return;
    }
    let Some(event_type) = args.get(0).to_string(scope) else {
        return;
    };
    let state = new_event_state(scope);
    let mut animation = None;
    let result = (|| -> Result<(), webidl::WebIdlError> {
        let dictionary =
            webidl::dictionary_arg(&args, 1, kind.init_name(), webidl::Context::argument(kind.name(), 2))?
                .unwrap_or_else(|| new_null_prototype_object(scope));
        let (bubbles, cancelable, composed) = match kind {
            ValueEventKind::Animation => {
                let parsed =
                    webidl::parse_dictionary_object::<AnimationEventInit>(scope, dictionary)?;
                animation = parsed.animation;
                set_event_private_value(scope, state, NAME_SLOT, parsed.animation_name.into());
                set_event_private_value(
                    scope,
                    state,
                    ELAPSED_TIME_SLOT,
                    v8::Number::new(scope, parsed.elapsed_time).into(),
                );
                set_event_private_value(
                    scope,
                    state,
                    PSEUDO_ELEMENT_SLOT,
                    parsed.pseudo_element.into(),
                );
                (parsed.bubbles, parsed.cancelable, parsed.composed)
            }
            ValueEventKind::Transition => {
                let parsed =
                    webidl::parse_dictionary_object::<TransitionEventInit>(scope, dictionary)?;
                animation = parsed.animation;
                set_event_private_value(scope, state, NAME_SLOT, parsed.property_name.into());
                set_event_private_value(
                    scope,
                    state,
                    ELAPSED_TIME_SLOT,
                    v8::Number::new(scope, parsed.elapsed_time).into(),
                );
                set_event_private_value(
                    scope,
                    state,
                    PSEUDO_ELEMENT_SLOT,
                    parsed.pseudo_element.into(),
                );
                (parsed.bubbles, parsed.cancelable, parsed.composed)
            }
            ValueEventKind::WebGlContext => {
                let parsed =
                    webidl::parse_dictionary_object::<WebGlContextEventInit>(scope, dictionary)?;
                set_event_private_value(
                    scope,
                    state,
                    STATUS_MESSAGE_SLOT,
                    parsed.status_message.into(),
                );
                (parsed.bubbles, parsed.cancelable, parsed.composed)
            }
            ValueEventKind::Blob => {
                let parsed = webidl::parse_dictionary_object::<BlobEventInit>(scope, dictionary)?;
                set_event_private_value(scope, state, BLOB_SLOT, parsed.data.into());
                set_event_private_value(
                    scope,
                    state,
                    TIMECODE_SLOT,
                    v8::Number::new(scope, parsed.timecode.unwrap_or(f64::NAN)).into(),
                );
                (parsed.bubbles, parsed.cancelable, parsed.composed)
            }
            ValueEventKind::TaskPriorityChange => {
                let parsed = webidl::parse_dictionary_object::<PlainEventInit>(scope, dictionary)?;
                crate::context_bootstrap::window_members::task_signal::initialize_priority_change_event(scope, state, dictionary)?;
                (parsed.bubbles, parsed.cancelable, parsed.composed)
            }
            ValueEventKind::ToolActivated | ValueEventKind::ToolCancel => {
                let parsed = webidl::parse_dictionary_object::<ToolEventInit>(scope, dictionary)?;
                set_event_private_value(scope, state, TOOL_NAME_SLOT, parsed.tool_name.into());
                (parsed.bubbles, parsed.cancelable, parsed.composed)
            }
        };
        initialize_event_object_with_type(scope, state, event_type, bubbles, cancelable);
        define_event_property(
            scope,
            state,
            "composed",
            v8::Boolean::new(scope, composed).into(),
        );
        Ok(())
    })();
    if let Err(error) = result {
        webidl::throw_error(scope, &error);
        return;
    }
    web_api_interfaces::initialize(scope, state, kind.name())
        .expect("value event brand should initialize");
    if initialize_event_wrapper(scope, args.this(), state).is_some() {
        if let Some(animation) = animation {
            let key = if matches!(kind, ValueEventKind::Animation) { "AnimationEvent::animation" } else { "TransitionEvent::animation" };
            crate::context_bootstrap::bulk_surface::set_bulk_value(scope, args.this(), key, animation.into());
        }
        rv.set(args.this().into());
    }
}

/// 创建可信的 `BlobEvent`；`timecode` 为毫秒。
pub(in crate::context_bootstrap) fn new_trusted_blob_event<'s>(scope: &mut v8::PinScope<'s, '_>, event_type: &'static str, blob: v8::Local<'s, v8::Object>, timecode: f64) -> Option<v8::Local<'s, v8::Object>> {
    let constructor = crate::context_bootstrap::exposed_interfaces::ensure_intrinsic_interface_constructor(scope, "BlobEvent").ok()?;
    let options = new_null_prototype_object(scope);
    options.set(scope, v8str(scope, "data").into(), blob.into())?;
    let timecode = v8::Number::new(scope, timecode).into();
    options.set(scope, v8str(scope, "timecode").into(), timecode)?;
    let event = constructor.new_instance(scope, &[v8str(scope, event_type).into(), options.into()])?;
    crate::context_bootstrap::events::mark_event_trusted(scope, event);
    Some(event)
}

/// 建立浏览器派发的 `WebGLContextEvent`；`cancelable` 仅 `webglcontextlost` 为真，不冒泡。初始化失败返回 None。
pub(in crate::context_bootstrap) fn new_trusted_webgl_context_event<'s>(scope: &mut v8::PinScope<'s, '_>, event_type: &'static str, cancelable: bool) -> Option<v8::Local<'s, v8::Object>> {
    let constructor = crate::context_bootstrap::exposed_interfaces::ensure_intrinsic_interface_constructor(scope, "WebGLContextEvent").ok()?;
    let options = new_null_prototype_object(scope);
    let cancelable = v8::Boolean::new(scope, cancelable).into();
    options.set(scope, v8str(scope, "cancelable").into(), cancelable)?;
    constructor.new_instance(scope, &[v8str(scope, event_type).into(), options.into()])
}
