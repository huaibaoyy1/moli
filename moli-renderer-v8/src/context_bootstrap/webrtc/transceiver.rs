//! `RTCRtpTransceiver` 对象与连接的协商会话。

use super::*;
use super::offer::Session;

const SESSION_SLOT: &str = "__moliRtcOfferSession";
const TRANSCEIVERS_SLOT: &str = "__moliRtcTransceivers";
const DIRECTIONS: [&str; 5] = ["sendrecv", "sendonly", "recvonly", "inactive", "stopped"];

/// 收发器属性对应的私有槽。
fn member_slot(name: &str) -> String { format!("__moliRtcTransceiver:{name}") }

/// 读取收发器属性；回调数据为属性名，非法 receiver 抛 TypeError。
pub(in crate::context_bootstrap) fn rtc_transceiver_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::RTCRtpTransceiver::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let slot = member_slot(&args.data().to_rust_string_lossy(scope));
    rv.set(get_private_value(scope, args.this(), &slot).unwrap_or_else(|| v8::null(scope).into()));
}

/// 设置收发方向；非法枚举值按 WebIDL 规则忽略。
pub(in crate::context_bootstrap) fn rtc_transceiver_direction_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::RTCRtpTransceiver::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(value) = args.get(0).to_string(scope) else { return; };
    if DIRECTIONS[..4].contains(&value.to_rust_string_lossy(scope).as_str()) { set_private_value(scope, args.this(), &member_slot("direction"), value.into()); }
}

/// 读取会话并执行修改，成功后写回；随机源不可用等失败返回 None，状态保持不变。
fn with_session<'s, T>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, change: impl FnOnce(&mut Session) -> Option<T>) -> Option<T> {
    let stored = get_private_value(scope, peer, SESSION_SLOT).and_then(|value| serde_json::from_str(&value.to_rust_string_lossy(scope)).ok());
    let mut session = match stored { Some(session) => session, None => Session::new()? };
    let transceivers = transceiver_objects(scope, peer);
    for (media, object) in session.media.iter_mut().zip(transceivers) {
        if let Some(direction) = get_private_value(scope, object, &member_slot("direction")) { media.direction = direction.to_rust_string_lossy(scope); }
    }
    let result = change(&mut session)?;
    let text = v8_string(scope, &serde_json::to_string(&session).ok()?)?;
    set_private_value(scope, peer, SESSION_SLOT, text.into());
    Some(result)
}

/// 连接当前的收发器对象，按创建顺序。
fn transceiver_objects<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Vec<v8::Local<'s, v8::Object>> {
    let Some(list) = get_private_value(scope, peer, TRANSCEIVERS_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) else { return Vec::new(); };
    (0..list.length()).filter_map(|index| list.get_index(scope, index).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())).collect()
}

/// 创建带原生品牌的对象；原型或品牌不可用时返回 None。
fn branded<'s>(scope: &mut v8::PinScope<'s, '_>, interface: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = crate::context_bootstrap::ensure_intrinsic_interface_prototype(scope, interface).ok()?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, prototype.into())?;
    web_api_interfaces::initialize(scope, object, interface).ok()?;
    Some(object)
}

/// 新增一个收发器并登记媒体段。
///
/// shortcut: sender/receiver 是没有轨道的空对象；页面读取 `receiver.track` 时再创建 MediaStreamTrack。
fn add<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, video: bool, direction: &str) -> Option<v8::Local<'s, v8::Object>> {
    let object = branded(scope, "RTCRtpTransceiver")?;
    let (sender, receiver) = (branded(scope, "RTCRtpSender")?, branded(scope, "RTCRtpReceiver")?);
    let direction_value = v8_string(scope, direction)?;
    let stopped = v8::Boolean::new(scope, false);
    for (name, value) in [("sender", sender.into()), ("receiver", receiver.into()), ("stopped", stopped.into()), ("direction", direction_value.into())] { set_private_value(scope, object, &member_slot(name), value); }
    with_session(scope, peer, |session| session.add_media(video, direction))?;
    let list = match get_private_value(scope, peer, TRANSCEIVERS_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) {
        Some(list) => list,
        None => { let list = v8::Array::new(scope, 0); set_private_value(scope, peer, TRANSCEIVERS_SLOT, list.into()); list }
    };
    let length = list.length();
    list.set_index(scope, length, object.into())?;
    Some(object)
}

/// `addTransceiver(kind, init)`；只接受 `audio`/`video` 字符串，其余抛出与 Chrome 相同的 TypeError。
///
/// shortcut: 不接受 MediaStreamTrack 实参；接入媒体采集后再支持。
pub(super) fn add_transceiver_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    const PREFIX: &str = "Failed to execute 'addTransceiver' on 'RTCPeerConnection':";
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, &format!("{PREFIX} 1 argument required, but only 0 present.")); return; }
    let Some(kind) = args.get(0).to_string(scope) else { return; };
    let video = match kind.to_rust_string_lossy(scope).as_str() {
        "audio" => false,
        "video" => true,
        _ => { throw_type_error(scope, &format!("{PREFIX} The argument provided as parameter 1 is not a valid MediaStreamTrack kind ('audio' or 'video').")); return; }
    };
    let mut direction = "sendrecv".to_owned();
    if let Ok(init) = v8::Local::<v8::Object>::try_from(args.get(1)) {
        let Some(value) = init.get(scope, v8str(scope, "direction").into()) else { return; };
        if !value.is_undefined() {
            let Some(value) = value.to_string(scope) else { return; };
            direction = value.to_rust_string_lossy(scope);
            if !DIRECTIONS.contains(&direction.as_str()) { throw_type_error(scope, &format!("{PREFIX} Failed to read the 'direction' property from 'RTCRtpTransceiverInit': The provided value '{direction}' is not a valid enum value of type RTCRtpTransceiverDirection.")); return; }
        }
    }
    if let Some(object) = add(scope, args.this(), video, &direction) { rv.set(object.into()); }
}

/// `getTransceivers()` / `getSenders()` / `getReceivers()`：每次返回新数组；回调数据为空或收发器成员名。
pub(super) fn list_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let name = args.data().to_rust_string_lossy(scope);
    let mut items = Vec::new();
    for object in transceiver_objects(scope, args.this()) {
        let item = if name.is_empty() { Some(object.into()) } else { get_private_value(scope, object, &member_slot(&name)) };
        items.extend(item);
    }
    rv.set(v8::Array::new_with_elements(scope, &items).into());
}

/// 生成 offer；`audio`/`video` 对应旧式 `offerToReceive*`，没有可接收的同类收发器时补一个只收的。
pub(super) fn create_offer<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, audio: bool, video: bool, data: bool) -> Option<String> {
    for (wanted, video) in [(audio, false), (video, true)] {
        if !wanted { continue; }
        let present = with_session(scope, peer, |session| Some(session.media.iter().any(|media| media.video == video && matches!(media.direction.as_str(), "sendrecv" | "recvonly"))))?;
        if !present { add(scope, peer, video, "recvonly")?; }
    }
    with_session(scope, peer, |session| session.offer(data))
}

/// 应用本地描述并把协商出的 mid 写到收发器上。
pub(super) fn apply_local_description<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, sdp: &str) -> Option<()> {
    let mids = with_session(scope, peer, |session| { session.apply_local(sdp); Some(session.media.iter().map(|media| media.mid).collect::<Vec<_>>()) })?;
    for (object, mid) in transceiver_objects(scope, peer).into_iter().zip(mids) {
        if let Some(mid) = mid { let mid = v8_string(scope, &mid.to_string())?; set_private_value(scope, object, &member_slot("mid"), mid.into()); }
    }
    Some(())
}
