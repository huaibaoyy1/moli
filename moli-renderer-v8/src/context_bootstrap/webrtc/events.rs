use super::{ice_candidate::ice_candidate_receiver_branded, rtc_data_channel_receiver_branded};
use crate::web_api_interfaces;
use crate::{
    context_bootstrap::events::{
        initialize_event_object_with_type, initialize_event_wrapper, new_event_state,
        parse_event_init,
    },
    util::{
        apply_webidl_constructor_prototype_fallback, callback_data_index_value, callback_data_item,
        get_private_value, throw_type_error, v8str,
    },
    webidl,
};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const ICE_EVENT_CANDIDATE_SLOT: &str = "__moliRtcIceEventCandidate";
const DATA_CHANNEL_EVENT_CHANNEL_SLOT: &str = "__moliRtcDataChannelEventChannel";
const EVENT_MEMBER_SLOTS: &[&str] = &[ICE_EVENT_CANDIDATE_SLOT, DATA_CHANNEL_EVENT_CHANNEL_SLOT];

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::RTCPeerConnectionIceEvent)]
struct IceEventObjectDeclaration<'scope> {
    #[webapi(slot = ICE_EVENT_CANDIDATE_SLOT)]
    candidate: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::RTCDataChannelEvent)]
struct DataChannelEventObjectDeclaration<'scope> {
    #[webapi(slot = DATA_CHANNEL_EVENT_CHANNEL_SLOT)]
    channel: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCPeerConnectionIceEvent, receiver)]
struct IceEventPrototypeDeclaration {
    #[webapi(accessor_property, enumerable, getter = event_member_getter, data = callback_data_index_value(scope, 0))]
    candidate: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCDataChannelEvent, receiver, enumerable)]
struct DataChannelEventPrototypeDeclaration {
    #[webapi(accessor_property, getter = event_member_getter, data = callback_data_index_value(scope, 1))]
    channel: (),
}

pub(super) fn install_event_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "RTCPeerConnectionIceEvent" => {
            IceEventPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "RTCDataChannelEvent" => {
            DataChannelEventPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        _ => unreachable!("unsupported WebRTC event interface"),
    }
}

pub(in crate::context_bootstrap) fn rtc_peer_connection_ice_event_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    construct_event(scope, args, rv, false);
}

pub(in crate::context_bootstrap) fn rtc_data_channel_event_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    construct_event(scope, args, rv, true);
}

/// 构造 RTC 事件包装对象并将子类数据写入 backing 私有槽。
///
/// # 参数
/// - `scope`：当前 Realm 的 V8 作用域。
/// - `args`：构造参数、new.target 和目标 wrapper。
/// - `rv`：构造结果返回槽。
/// - `is_data_channel_event`：选择 RTCDataChannelEvent 或 RTCPeerConnectionIceEvent。
/// # 返回
/// 成功时返回带有原生 Event backing 的目标实例。
/// # 错误
/// 保留原有构造用法、required 参数、字典转换、USVString 转换及品牌错误。
/// # 调用注意事项
/// 先初始化 backing 再关联 wrapper，防止标准 Event/RTC 属性被重复写到实例。
fn construct_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    is_data_channel_event: bool,
) {
    let (name, member) = if is_data_channel_event { ("RTCDataChannelEvent", "channel") } else { ("RTCPeerConnectionIceEvent", "candidate") };
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, name) { return; }
    if args.get(0).is_symbol() {
        throw_type_error(scope, "Cannot convert a Symbol value to a string");
        return;
    }
    // Retain the DOMString in V8 instead of replacing lone UTF-16 surrogates.
    let Some(event_type) = args.get(0).to_string(scope) else {
        return;
    };
    let init = match webidl::dictionary_arg(&args, 1, if is_data_channel_event { "RTCDataChannelEventInit" } else { "RTCPeerConnectionIceEventInit" }, webidl::Context::argument(name, 2)) {
        Ok(init) => init,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    // Convert inherited EventInit members before the subclass's own members.
    let (bubbles, cancelable, composed) = match parse_event_init(scope, init) {
        Ok(flags) => flags,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let value = if let Some(init) = init {
        let Some(value) = init.get(scope, v8str(scope, member).into()) else {
            return;
        };
        value
    } else {
        v8::undefined(scope).into()
    };
    let value = if !is_data_channel_event && value.is_null_or_undefined() {
        v8::null(scope).into()
    } else {
        let branded = v8::Local::<v8::Object>::try_from(value)
            .ok()
            .is_some_and(|object| {
                if is_data_channel_event {
                    rtc_data_channel_receiver_branded(scope, object)
                } else {
                    ice_candidate_receiver_branded(scope, object)
                }
            });
        if !branded {
            let reason = if value.is_undefined() { "Required member is undefined.".to_owned() }
                else { format!("Failed to convert value to '{}'.", if is_data_channel_event { "RTCDataChannel" } else { "RTCIceCandidate" }) };
            throw_type_error(scope, &format!("Failed to read the '{member}' property from '{name}Init': {reason}"));
            return;
        }
        value
    };
    let event = args.this();
    let state = new_event_state(scope);
    initialize_event_object_with_type(scope, state, event_type, bubbles, cancelable);
    let composed_key = v8str(scope, "composed");
    let composed_value = v8::Boolean::new(scope, composed);
    let _ = state.set(scope, composed_key.into(), composed_value.into());
    let initialized = if is_data_channel_event {
        DataChannelEventObjectDeclaration::new(value).initialize(scope, state)
    } else {
        IceEventObjectDeclaration::new(value).initialize(scope, state)
    };
    if initialized.is_err() {
        return;
    }
    if initialize_event_wrapper(scope, event, state).is_none() {
        rv.set_undefined();
        return;
    }
    apply_webidl_constructor_prototype_fallback(scope, event, args.new_target(), name);
    rv.set(event.into());
}

/// 构造当前Realm的原生候选事件；scope为PC所属Realm，candidate为原生候选或结束None，返回受信RTC事件；分配/品牌失败返回None，不调用页面可替换构造器。
pub(super) fn new_native_ice_event<'s>(scope: &mut v8::PinScope<'s, '_>, candidate: Option<v8::Local<'s, v8::Object>>) -> Option<v8::Local<'s, v8::Object>> {
    let candidate = candidate.map(Into::into).unwrap_or_else(|| v8::null(scope).into());
    native_event(scope, "RTCPeerConnectionIceEvent", "icecandidate", |scope, state| IceEventObjectDeclaration::new(candidate).initialize(scope, state).is_ok())
}

/// 构造交付对端通道的 `datachannel` 事件。
pub(super) fn new_native_channel_event<'s>(scope: &mut v8::PinScope<'s, '_>, channel: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    native_event(scope, "RTCDataChannelEvent", "datachannel", |scope, state| DataChannelEventObjectDeclaration::new(channel.into()).initialize(scope, state).is_ok())
}

/// 构造受信事件，不经过页面可替换的构造函数；`initialize` 负责给事件状态写入接口品牌与成员。
pub(super) fn native_event<'s, 'p>(scope: &mut v8::PinScope<'s, 'p>, interface: &'static str, event_type: &'static str, initialize: impl FnOnce(&mut v8::PinScope<'s, 'p>, v8::Local<'s, v8::Object>) -> bool) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = crate::context_bootstrap::exposed_interfaces::ensure_intrinsic_interface_prototype(scope, interface).ok()?;
    let state = new_event_state(scope);
    crate::context_bootstrap::events::initialize_event_object(scope, state, event_type, false, false);
    if !initialize(scope, state) { return None; }
    let event = v8::Object::new(scope);
    if event.set_prototype(scope, prototype.into()) != Some(true) { return None; }
    initialize_event_wrapper(scope, event, state)?;
    crate::context_bootstrap::events::mark_event_trusted(scope, event);
    Some(event)
}

fn event_member_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(slot) = callback_data_item(scope, &args, EVENT_MEMBER_SLOTS, "WebRTC event attribute")
    else {
        return;
    };
    let state = crate::context_bootstrap::event_backing(scope, args.this());
    if let Some(value) = get_private_value(scope, state, slot) {
        rv.set(value);
    } else {
        throw_type_error(scope, "Illegal invocation");
    }
}
