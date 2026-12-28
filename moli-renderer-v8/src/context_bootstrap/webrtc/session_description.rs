use crate::web_api_interfaces;
use crate::util::{
    apply_webidl_constructor_prototype_fallback, callback_data_index_value, callback_data_item,
    get_private_value, throw_type_error, v8str,
};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const DESCRIPTION_TYPE_SLOT: &str = "__moliRtcSessionDescriptionType";
const DESCRIPTION_SDP_SLOT: &str = "__moliRtcSessionDescriptionSdp";
const DESCRIPTION_SLOTS: &[&str] = &[DESCRIPTION_TYPE_SLOT, DESCRIPTION_SDP_SLOT];

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::RTCSessionDescription)]
struct SessionDescriptionObjectDeclaration<'scope> {
    #[webapi(slot = DESCRIPTION_TYPE_SLOT)]
    r#type: v8::Local<'scope, v8::Value>,
    #[webapi(slot = DESCRIPTION_SDP_SLOT)]
    sdp: v8::Local<'scope, v8::Value>,
}

/// `toJSON()` 的返回值；成员顺序与 Chrome 一致，先 `type` 后 `sdp`。
#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct SessionDescriptionJsonDeclaration<'scope> {
    r#type: v8::Local<'scope, v8::Value>,
    sdp: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCSessionDescription, enumerable)]
struct SessionDescriptionPrototypeDeclaration {
    #[webapi(accessor_property, getter = description_attribute_getter, setter = description_attribute_setter, data = callback_data_index_value(scope, 0))]
    r#type: (),
    #[webapi(accessor_property, getter = description_attribute_getter, setter = description_attribute_setter, data = callback_data_index_value(scope, 1))]
    sdp: (),
    #[webapi(method = "toJSON", length = 0, callback = description_to_json_callback)]
    to_json: (),
}

pub(super) fn install_session_description_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    SessionDescriptionPrototypeDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
}

pub(in crate::context_bootstrap) fn rtc_session_description_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let value = args.get(0);
    if !value.is_null_or_undefined() && !value.is_object() {
        throw_type_error(scope, "The provided value is not of type 'RTCSessionDescriptionInit'.");
        return;
    }
    let dictionary = v8::Local::<v8::Object>::try_from(value).ok();
    // WebIDL 按字母序读取成员；SDP 保留 V8 原字符串（含孤立代理项），内容不在构造时校验。
    let Some(sdp) = description_init_member(scope, dictionary, "sdp") else { return };
    let sdp = sdp.unwrap_or_else(|| v8str(scope, "").into());
    let Some(kind) = description_init_member(scope, dictionary, "type") else { return };
    if let Some(kind) = kind.map(|kind| kind.to_rust_string_lossy(scope)).filter(|kind| !matches!(kind.as_str(), "offer" | "pranswer" | "answer" | "rollback")) {
        throw_type_error(scope, &format!("Failed to read the 'type' property from 'RTCSessionDescriptionInit': The provided value '{kind}' is not a valid enum value of type RTCSdpType."));
        return;
    }
    let kind = kind.unwrap_or_else(|| v8::null(scope).into());
    if SessionDescriptionObjectDeclaration::new(kind, sdp)
        .initialize(scope, args.this())
        .is_err()
    {
        return;
    }
    apply_webidl_constructor_prototype_fallback(
        scope,
        args.this(),
        args.new_target(),
        "RTCSessionDescription",
    );
    rv.set(args.this().into());
}

fn description_attribute_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        DESCRIPTION_SLOTS,
        "RTCSessionDescription attribute",
    ) else {
        return;
    };
    if let Some(value) = get_private_value(scope, args.this(), slot) {
        rv.set(value);
    } else {
        throw_type_error(scope, "Illegal invocation");
    }
}

/// `type`、`sdp` 都可为 null；`type` 不是合法枚举值时抛 `TypeError`，与 Chrome 一致。
fn description_attribute_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(slot) = callback_data_item(scope, &args, DESCRIPTION_SLOTS, "RTCSessionDescription attribute") else { return };
    if get_private_value(scope, args.this(), slot).is_none() {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if args.get(0).is_null_or_undefined() {
        let null = v8::null(scope);
        crate::util::set_private_value(scope, args.this(), slot, null.into());
        return;
    }
    let Some(value) = args.get(0).to_string(scope) else { return };
    let text = value.to_rust_string_lossy(scope);
    if slot == DESCRIPTION_TYPE_SLOT && !matches!(text.as_str(), "offer" | "pranswer" | "answer" | "rollback") {
        throw_type_error(scope, &format!("The provided value '{text}' is not a valid enum value of type RTCSdpType."));
        return;
    }
    crate::util::set_private_value(scope, args.this(), slot, value.into());
}

fn description_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let (Some(kind), Some(sdp)) = (get_private_value(scope, args.this(), DESCRIPTION_TYPE_SLOT), get_private_value(scope, args.this(), DESCRIPTION_SDP_SLOT)) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    if let Ok(json) = SessionDescriptionJsonDeclaration::new(kind, sdp).bind(scope) { rv.set(json.into()); }
}

/// 读取 `RTCSessionDescriptionInit` 的字符串成员：缺省返回 `Some(None)`；取值抛错或传入 Symbol 时异常已抛出，返回 None。
fn description_init_member<'s>(scope: &mut v8::PinScope<'s, '_>, dictionary: Option<v8::Local<'s, v8::Object>>, name: &'static str) -> Option<Option<v8::Local<'s, v8::Value>>> {
    let Some(dictionary) = dictionary else { return Some(None) };
    let value = dictionary.get(scope, v8str(scope, name).into())?;
    if value.is_undefined() { return Some(None); }
    if value.is_symbol() {
        throw_type_error(scope, &format!("Failed to read the '{name}' property from 'RTCSessionDescriptionInit': Cannot convert a Symbol value to a string"));
        return None;
    }
    Some(Some(value.to_string(scope)?.into()))
}

/// 读取 `RTCSessionDescriptionInit` 参数，返回类型（缺省为 undefined）与 SDP；转换失败时异常已抛出。
pub(super) fn read_init<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<(v8::Local<'s, v8::Value>, v8::Local<'s, v8::Value>)> {
    let dictionary = match crate::webidl::dictionary_value(value, "RTCSessionDescriptionInit", crate::webidl::Context::argument("", 1)) {
        Ok(dictionary) => dictionary,
        Err(error) => { crate::webidl::throw_error(scope, &error); return None; }
    };
    let sdp = description_init_member(scope, dictionary, "sdp")?.unwrap_or_else(|| v8::String::empty(scope).into());
    let Some(kind) = description_init_member(scope, dictionary, "type")? else { return Some((v8::undefined(scope).into(), sdp)) };
    let text = kind.to_rust_string_lossy(scope);
    if !matches!(text.as_str(), "offer" | "pranswer" | "answer" | "rollback") {
        throw_type_error(scope, &format!("Failed to read the 'type' property from 'RTCSessionDescriptionInit': The provided value '{text}' is not a valid enum value of type RTCSdpType."));
        return None;
    }
    Some((kind, sdp))
}

/// 创建 `RTCSessionDescription`；原型不可用时返回 `None`。
pub(super) fn new_description<'s>(scope: &mut v8::PinScope<'s, '_>, kind: &str, sdp: &str) -> Option<v8::Local<'s, v8::Object>> {
    let (kind, sdp) = (v8::String::new(scope, kind)?, v8::String::new(scope, sdp)?);
    let prototype = crate::context_bootstrap::ensure_intrinsic_interface_prototype(scope, "RTCSessionDescription").ok()?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, prototype.into())?;
    SessionDescriptionObjectDeclaration::new(kind.into(), sdp.into()).initialize(scope, object).ok()?;
    Some(object)
}

/// 描述对象保存的类型，不经过页面可改写的属性。
pub(super) fn description_type<'s>(scope: &mut v8::PinScope<'s, '_>, description: v8::Local<'s, v8::Object>) -> String {
    get_private_value(scope, description, DESCRIPTION_TYPE_SLOT).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default()
}

/// 读取描述对象保存的 SDP 文本，不经过页面可改写的属性。
pub(super) fn description_sdp<'s>(scope: &mut v8::PinScope<'s, '_>, description: v8::Local<'s, v8::Object>) -> String {
    get_private_value(scope, description, DESCRIPTION_SDP_SLOT).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default()
}
