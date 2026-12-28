//! 收发器、发送端、接收端与轨道方法，以及连接的协商会话存取。

use super::*;
use super::offer::{Session, direction_of, receives, sends};
use crate::context_bootstrap::bulk_surface::{bulk_value, set_bulk_value};
use crate::context_bootstrap::constructors::data_objects::{media, new_instance, new_interface_object};

const SESSION_SLOT: &str = "__moliRtcOfferSession";
const TRANSCEIVERS_SLOT: &str = "__moliRtcTransceivers";
/// 收发器、发送端与接收端所属的连接。
const OWNER_SLOT: &str = "__moliRtcOwner";
/// 发送端关联的媒体流数组。
const STREAMS_SLOT: &str = "__moliRtcSenderStreams";
/// 已为该收发器派发过 `track`，且对端仍在发送。
const RECEIVING_SLOT: &str = "__moliRtcReceiving";
const REMOTE_STREAMS_SLOT: &str = "__moliRtcRemoteStreams";
const DIRECTIONS: [&str; 5] = ["sendrecv", "sendonly", "recvonly", "inactive", "stopped"];
const SENDER_TRACK: &str = "RTCRtpSender::track";
const RECEIVER_TRACK: &str = "RTCRtpReceiver::track";

/// 收发器属性对应的私有槽。
fn member_slot(name: &str) -> String { format!("__moliRtcTransceiver:{name}") }

/// 读取收发器属性；回调数据为属性名，非法 receiver 抛 TypeError。
pub(in crate::context_bootstrap) fn rtc_transceiver_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::RTCRtpTransceiver::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let slot = member_slot(&args.data().to_rust_string_lossy(scope));
    rv.set(get_private_value(scope, args.this(), &slot).unwrap_or_else(|| v8::null(scope).into()));
}

/// 设置收发方向；未知枚举值按 WebIDL 规则忽略，`stopped` 与已关闭的连接报错。
pub(in crate::context_bootstrap) fn rtc_transceiver_direction_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::RTCRtpTransceiver::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(value) = args.get(0).to_string(scope) else { return; };
    let direction = value.to_rust_string_lossy(scope);
    if !DIRECTIONS.contains(&direction.as_str()) { return; }
    let Some(peer) = get_private_object(scope, args.this(), OWNER_SLOT) else { return };
    if is_closed(scope, peer) { throw_dom_exception_value(scope, "The peer connection is closed.", "InvalidStateError"); return; }
    if direction == "stopped" { throw_type_error(scope, "Invalid RTCRtpTransceiverDirection."); return; }
    set_private_value(scope, args.this(), &member_slot("direction"), value.into());
    negotiation::update_negotiation_needed(scope, peer);
}

/// 读取会话并执行修改，成功后写回；随机源不可用等失败返回 None，状态保持不变。
pub(super) fn with_session<'s, T>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, change: impl FnOnce(&mut Session) -> Option<T>) -> Option<T> {
    let mut session = match serde_json::from_str(&slot_text(scope, peer, SESSION_SLOT)).ok() {
        Some(session) => session,
        None => Session::new(moli_v8_platform::current_clock().map_or_else(moli_time::unix_epoch_millis, |clock| clock.now_epoch_millis()))?,
    };
    for (media, object) in session.media.iter_mut().zip(all_transceivers(scope, peer)) {
        media.direction = slot_text(scope, object, &member_slot("direction"));
        let Some(sender) = get_private_object(scope, object, &member_slot("sender")) else { continue };
        if let Some(track) = sender_track(scope, sender) { media.track = bulk_text(scope, track, "MediaStreamTrack::id"); }
        media.stream = object_list(scope, sender, STREAMS_SLOT).first().map_or_else(|| "-".to_owned(), |stream| bulk_text(scope, *stream, "MediaStream::id"));
    }
    let result = change(&mut session)?;
    let text = v8_string(scope, &serde_json::to_string(&session).ok()?)?;
    set_private_value(scope, peer, SESSION_SLOT, text.into());
    Some(result)
}

fn bulk_text<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, key: &str) -> String {
    bulk_value(scope, object, key).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default()
}

/// 私有槽里的对象数组。
pub(super) fn object_list<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, slot: &str) -> Vec<v8::Local<'s, v8::Object>> {
    let Some(list) = get_private_value(scope, owner, slot).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) else { return Vec::new(); };
    (0..list.length()).filter_map(|index| list.get_index(scope, index).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())).collect()
}

pub(super) fn set_object_list<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, slot: &str, items: &[v8::Local<'s, v8::Object>]) {
    let list = object_array(scope, items);
    set_private_value(scope, owner, slot, list.into());
}

fn object_array<'s>(scope: &mut v8::PinScope<'s, '_>, items: &[v8::Local<'s, v8::Object>]) -> v8::Local<'s, v8::Array> {
    let items = items.iter().map(|item| (*item).into()).collect::<Vec<v8::Local<v8::Value>>>();
    v8::Array::new_with_elements(scope, &items)
}

/// 连接的全部收发器对象，按创建顺序，与会话中的媒体段一一对应。
fn all_transceivers<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Vec<v8::Local<'s, v8::Object>> { object_list(scope, peer, TRANSCEIVERS_SLOT) }

/// 页面可见的收发器：停用且协商完成的不再列出。连接关闭后仍保留。
fn visible_transceivers<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Vec<v8::Local<'s, v8::Object>> {
    all_transceivers(scope, peer).into_iter().filter(|object| get_private_value(scope, *object, &member_slot("removed")).is_none()).collect()
}

/// 每个收发器的发送端与接收端，按媒体段顺序。
pub(super) fn endpoints<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Vec<[v8::Local<'s, v8::Object>; 2]> {
    all_transceivers(scope, peer).into_iter().filter_map(|object| Some([get_private_object(scope, object, &member_slot("sender"))?, get_private_object(scope, object, &member_slot("receiver"))?])).collect()
}

fn sender_track<'s>(scope: &mut v8::PinScope<'s, '_>, sender: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    bulk_value(scope, sender, SENDER_TRACK).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn track_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Object>> {
    let track = v8::Local::<v8::Object>::try_from(value).ok().filter(|track| web_api_interfaces::MediaStreamTrack::is_instance(scope, *track));
    if track.is_none() { throw_type_error(scope, "parameter 1 is not of type 'MediaStreamTrack'."); }
    track
}

/// 转换媒体流列表；有一项不是 `MediaStream` 时抛出 TypeError 并返回 `None`。
fn stream_arguments<'s>(scope: &mut v8::PinScope<'s, '_>, values: Vec<v8::Local<'s, v8::Value>>, error: impl Fn(usize) -> String) -> Option<Vec<v8::Local<'s, v8::Object>>> {
    let mut streams = Vec::with_capacity(values.len());
    for (index, value) in values.into_iter().enumerate() {
        let Some(stream) = v8::Local::<v8::Object>::try_from(value).ok().filter(|stream| web_api_interfaces::MediaStream::is_instance(scope, *stream)) else { throw_type_error(scope, &error(index)); return None };
        streams.push(stream);
    }
    Some(streams)
}

/// 新增一个收发器并登记媒体段。
fn add<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, video: bool, direction: &str, track: Option<v8::Local<'s, v8::Object>>, streams: &[v8::Local<'s, v8::Object>]) -> Option<v8::Local<'s, v8::Object>> {
    with_session(scope, peer, |session| session.add_media(video, direction, None))?;
    attach(scope, peer, video, direction, track, streams, None)
}

/// 为会话里已登记的媒体段创建对应对象；`receiver_id` 为对端声明的轨道标识，缺省时随机生成。
fn attach<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, video: bool, direction: &str, track: Option<v8::Local<'s, v8::Object>>, streams: &[v8::Local<'s, v8::Object>], receiver_id: Option<&str>) -> Option<v8::Local<'s, v8::Object>> {
    let object = new_interface_object(scope, "RTCRtpTransceiver")?;
    let (sender, receiver) = (new_interface_object(scope, "RTCRtpSender")?, new_interface_object(scope, "RTCRtpReceiver")?);
    let remote_track = media::new_remote_track(scope, video, receiver_id)?;
    set_bulk_value(scope, receiver, RECEIVER_TRACK, remote_track.into());
    if let Some(track) = track { set_bulk_value(scope, sender, SENDER_TRACK, track.into()); }
    if !video {
        let tones = new_instance(scope, "RTCDTMFSender")?;
        let (disabled, empty) = (v8::Boolean::new(scope, false).into(), v8::String::empty(scope).into());
        set_bulk_value(scope, tones, "RTCDTMFSender::canInsertDTMF", disabled);
        set_bulk_value(scope, tones, "RTCDTMFSender::toneBuffer", empty);
        set_bulk_value(scope, sender, "RTCRtpSender::dtmf", tones.into());
    }
    set_object_list(scope, sender, STREAMS_SLOT, streams);
    for item in [object, sender, receiver] { set_private_value(scope, item, OWNER_SLOT, peer.into()); }
    let direction = v8_string(scope, direction)?;
    let stopped = v8::Boolean::new(scope, false);
    for (name, value) in [("sender", sender.into()), ("receiver", receiver.into()), ("stopped", stopped.into()), ("direction", direction.into())] { set_private_value(scope, object, &member_slot(name), value); }
    let mut list = all_transceivers(scope, peer);
    list.push(object);
    set_object_list(scope, peer, TRANSCEIVERS_SLOT, &list);
    Some(object)
}

/// `addTransceiver(trackOrKind, init)`。
pub(super) fn add_transceiver_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return; }
    let track = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|track| web_api_interfaces::MediaStreamTrack::is_instance(scope, *track));
    let kind = match track {
        Some(track) => bulk_text(scope, track, "MediaStreamTrack::kind"),
        None => { let Some(kind) = args.get(0).to_string(scope) else { return }; kind.to_rust_string_lossy(scope) }
    };
    let mut direction = "sendrecv".to_owned();
    let mut streams = Vec::new();
    if let Ok(init) = v8::Local::<v8::Object>::try_from(args.get(1)) {
        let Some(value) = init.get(scope, v8str(scope, "direction").into()) else { return; };
        if !value.is_undefined() {
            let Some(value) = value.to_string(scope) else { return; };
            direction = value.to_rust_string_lossy(scope);
            if !DIRECTIONS.contains(&direction.as_str()) { throw_type_error(scope, &format!("Failed to read the 'direction' property from 'RTCRtpTransceiverInit': The provided value '{direction}' is not a valid enum value of type RTCRtpTransceiverDirection.")); return; }
        }
        let Some(value) = init.get(scope, v8str(scope, "streams").into()) else { return; };
        if !value.is_undefined() {
            let Some(values) = crate::context_bootstrap::constructors::data_objects::iterable_values(scope, value, "") else { return };
            let Some(values) = stream_arguments(scope, values, |_| "Failed to read the 'streams' property from 'RTCRtpTransceiverInit': Failed to convert value to 'MediaStream'.".to_owned()) else { return };
            streams = values;
        }
    }
    let video = match kind.as_str() {
        "audio" => false,
        "video" => true,
        _ => { throw_type_error(scope, "The argument provided as parameter 1 is not a valid MediaStreamTrack kind ('audio' or 'video')."); return; }
    };
    if is_closed(scope, args.this()) { throw_dom_exception_value(scope, "The RTCPeerConnection's signalingState is 'closed'.", "InvalidStateError"); return; }
    if let Some(object) = add(scope, args.this(), video, &direction, track, &streams) {
        rv.set(object.into());
        negotiation::update_negotiation_needed(scope, args.this());
    }
}

/// `addTrack(track, ...streams)`：优先复用同类且从未发送过的收发器。
pub(super) fn add_track_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let peer = args.this();
    if !rtc_peer_connection_receiver_branded(scope, peer) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return; }
    let Some(track) = track_argument(scope, args.get(0)) else { return };
    let values = (1..args.length()).map(|index| args.get(index)).collect();
    let Some(streams) = stream_arguments(scope, values, |index| format!("parameter {} is not of type 'MediaStream'.", index + 2)) else { return };
    if is_closed(scope, peer) { throw_dom_exception_value(scope, "The RTCPeerConnection's signalingState is 'closed'.", "InvalidStateError"); return; }
    if let Some(sender) = add_local_track(scope, peer, track, &streams) { rv.set(sender.into()); }
}

fn add_local_track<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, track: v8::Local<'s, v8::Object>, streams: &[v8::Local<'s, v8::Object>]) -> Option<v8::Local<'s, v8::Object>> {
    let video = bulk_text(scope, track, "MediaStreamTrack::kind") == "video";
    let senders = endpoints(scope, peer);
    if senders.iter().any(|[sender, _]| sender_track(scope, *sender).is_some_and(|known| known.strict_equals(track.into()))) {
        throw_dom_exception_value(scope, "A sender already exists for the track.", "InvalidAccessError");
        return None;
    }
    let reusable = with_session(scope, peer, |session| Some(session.media.iter().map(|media| media.video == video && media.direction != "stopped" && !media.current.as_deref().is_some_and(sends)).collect::<Vec<_>>()))?;
    let position = reusable.iter().zip(&senders).position(|(reusable, [sender, _])| *reusable && sender_track(scope, *sender).is_none());
    let sender = match position {
        Some(position) => {
            let object = all_transceivers(scope, peer)[position];
            let sender = senders[position][0];
            set_bulk_value(scope, sender, SENDER_TRACK, track.into());
            set_object_list(scope, sender, STREAMS_SLOT, streams);
            set_sending(scope, object, true);
            sender
        }
        None => {
            let object = add(scope, peer, video, "sendrecv", Some(track), streams)?;
            get_private_object(scope, object, &member_slot("sender"))?
        }
    };
    with_session(scope, peer, |session| { let index = position.unwrap_or(session.media.len() - 1); session.media[index].from_track = true; Some(()) })?;
    negotiation::update_negotiation_needed(scope, peer);
    Some(sender)
}

/// 打开或关闭收发器方向中的发送部分。
fn set_sending<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, send: bool) {
    let direction = slot_text(scope, object, &member_slot("direction"));
    if direction == "stopped" { return; }
    let direction = v8str(scope, direction_of(send, receives(&direction)));
    set_private_value(scope, object, &member_slot("direction"), direction.into());
}

/// 清空发送端的轨道并停止发送。
fn stop_sending<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, sender: v8::Local<'s, v8::Object>) {
    if sender_track(scope, sender).is_none() { return; }
    let none = v8::null(scope).into();
    set_bulk_value(scope, sender, SENDER_TRACK, none);
    set_object_list(scope, sender, STREAMS_SLOT, &[]);
    let position = endpoints(scope, peer).iter().position(|[known, _]| known.strict_equals(sender.into()));
    if let Some(object) = position.and_then(|position| all_transceivers(scope, peer).get(position).copied()) { set_sending(scope, object, false); }
    negotiation::update_negotiation_needed(scope, peer);
}

/// `removeTrack(sender)`。
pub(super) fn remove_track_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let peer = args.this();
    if !rtc_peer_connection_receiver_branded(scope, peer) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return; }
    let Some(sender) = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|sender| web_api_interfaces::RTCRtpSender::is_instance(scope, *sender)) else { throw_type_error(scope, "parameter 1 is not of type 'RTCRtpSender'."); return };
    if is_closed(scope, peer) { throw_dom_exception_value(scope, "The RTCPeerConnection's signalingState is 'closed'.", "InvalidStateError"); return; }
    if !get_private_object(scope, sender, OWNER_SLOT).is_some_and(|owner| owner.strict_equals(peer.into())) { throw_dom_exception_value(scope, "The sender was not created by this peer connection.", "InvalidAccessError"); return; }
    stop_sending(scope, peer, sender);
}

/// 旧式 `addStream(stream)` 与 `removeStream(stream)`；回调数据为 `add` 或 `remove`。
pub(super) fn legacy_stream_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let peer = args.this();
    if !rtc_peer_connection_receiver_branded(scope, peer) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return; }
    let Some(stream) = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|stream| web_api_interfaces::MediaStream::is_instance(scope, *stream)) else { throw_type_error(scope, "parameter 1 is not of type 'MediaStream'."); return };
    if is_closed(scope, peer) { throw_dom_exception_value(scope, "The RTCPeerConnection's signalingState is 'closed'.", "InvalidStateError"); return; }
    let adding = args.data().to_rust_string_lossy(scope) == "add";
    for track in media::stream_tracks(scope, stream) {
        let sender = endpoints(scope, peer).into_iter().map(|[sender, _]| sender).find(|sender| sender_track(scope, *sender).is_some_and(|known| known.strict_equals(track.into())));
        match (adding, sender) {
            (true, None) => { let _ = add_local_track(scope, peer, track, &[stream]); }
            (false, Some(sender)) => stop_sending(scope, peer, sender),
            _ => {}
        }
    }
}

/// 旧式 `getLocalStreams()` 与 `getRemoteStreams()`；回调数据为 `local` 或 `remote`。
pub(super) fn stream_list_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let peer = args.this();
    if !rtc_peer_connection_receiver_branded(scope, peer) { throw_type_error(scope, "Illegal invocation"); return; }
    let mut streams: Vec<v8::Local<v8::Object>> = Vec::new();
    if args.data().to_rust_string_lossy(scope) == "remote" { streams = object_list(scope, peer, REMOTE_STREAMS_SLOT); } else {
        for [sender, _] in endpoints(scope, peer) {
            for stream in object_list(scope, sender, STREAMS_SLOT) { if !streams.iter().any(|known| known.strict_equals(stream.into())) { streams.push(stream); } }
        }
    }
    rv.set(object_array(scope, &streams).into());
}

/// `createDTMFSender(track)`：返回发送该轨道的发送端所带的拨号音对象。
pub(super) fn create_dtmf_sender_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return; }
    let Some(track) = track_argument(scope, args.get(0)) else { return };
    let sender = endpoints(scope, args.this()).into_iter().map(|[sender, _]| sender).find(|sender| sender_track(scope, *sender).is_some_and(|known| known.strict_equals(track.into())));
    match sender.and_then(|sender| bulk_value(scope, sender, "RTCRtpSender::dtmf")) {
        Some(tones) => rv.set(tones),
        None => { throw_dom_exception_value(scope, "No local stream is available for the track provided.", "SyntaxError"); }
    }
}

/// `getTransceivers()` / `getSenders()` / `getReceivers()`：每次返回新数组；回调数据为空或收发器成员名。
pub(super) fn list_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let name = args.data().to_rust_string_lossy(scope);
    let mut items = Vec::new();
    for object in visible_transceivers(scope, args.this()) {
        let item = if name.is_empty() { Some(object.into()) } else { get_private_value(scope, object, &member_slot(&name)) };
        items.extend(item);
    }
    rv.set(v8::Array::new_with_elements(scope, &items).into());
}

/// 生成 offer；`audio`/`video` 对应旧式 `offerToReceive*`，没有可接收的同类收发器时补一个只收的。
pub(super) fn create_offer<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, audio: bool, video: bool, data: bool, restart: bool) -> Option<String> {
    for (wanted, video) in [(audio, false), (video, true)] {
        if !wanted { continue; }
        let present = with_session(scope, peer, |session| Some(session.media.iter().any(|media| media.video == video && receives(&media.direction))))?;
        if !present { add(scope, peer, video, "recvonly", None, &[])?; }
    }
    with_session(scope, peer, |session| session.offer(data, restart))
}

/// 应用对端 offer，并为新建的媒体段创建收发器；轨道标识取对端声明的。
pub(super) fn apply_remote_offer<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, description: &sdp::Description) -> Option<()> {
    let created = with_session(scope, peer, |session| {
        let created = session.apply_remote_offer(description)?;
        Some(created.into_iter().map(|index| (session.media[index].video, session.media[index].mid.clone().unwrap_or_default())).collect::<Vec<_>>())
    })?;
    for (video, mid) in created {
        let section = description.sections.iter().enumerate().find(|(index, section)| section.mid(*index) == mid).map(|(_, section)| section);
        let track = section.and_then(|section| section.attribute("msid")).and_then(|msid| msid.split(' ').nth(1));
        attach(scope, peer, video, "recvonly", None, &[], track)?;
    }
    Some(())
}

/// 把会话里的 mid、方向与停用状态写到收发器对象上。
pub(super) fn publish<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    let Some(media) = with_session(scope, peer, |session| Some(session.media.clone())) else { return };
    for (object, media) in all_transceivers(scope, peer).into_iter().zip(media) {
        for (name, text) in [("mid", media.mid), ("currentDirection", media.current)] {
            let value = text.and_then(|text| v8_string(scope, &text)).map_or_else(|| v8::null(scope).into(), Into::into);
            set_private_value(scope, object, &member_slot(name), value);
        }
        if media.removed { mark_stopped(scope, object); let removed = v8::Boolean::new(scope, true).into(); set_private_value(scope, object, &member_slot("removed"), removed); }
    }
}

fn mark_stopped<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) {
    let (text, stopped) = (v8str(scope, "stopped").into(), v8::Boolean::new(scope, true).into());
    for (name, value) in [("direction", text), ("currentDirection", text), ("stopped", stopped)] { set_private_value(scope, object, &member_slot(name), value); }
}

/// 连接关闭时停用全部收发器。
pub(super) fn stop_all<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) { for object in all_transceivers(scope, peer) { mark_stopped(scope, object); } }

/// 应用 offer 之前的会话文本，供 [`restore`] 使用。
pub(super) fn snapshot<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Option<String> {
    with_session(scope, peer, |_| Some(()))?;
    Some(slot_text(scope, peer, SESSION_SLOT))
}

/// 恢复到快照：撤掉因对端 offer 新建的收发器；页面自己建的保留。快照无效时不改动。
pub(super) fn restore<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, snapshot: &str) {
    let (Ok(mut session), Ok(current)) = (serde_json::from_str::<Session>(snapshot), serde_json::from_str::<Session>(&slot_text(scope, peer, SESSION_SLOT))) else { return };
    let mut kept = Vec::new();
    let known = session.media.len();
    for (index, object) in all_transceivers(scope, peer).into_iter().enumerate() {
        if index < known { kept.push(object); continue; }
        let Some(mut media) = current.media.get(index).cloned() else { continue };
        // 快照之后由页面新增的收发器不属于本次 offer，去掉协商结果后保留。
        if media.from_track || media.mid.is_none() { media.mid = None; session.media.push(media); kept.push(object); } else { mark_stopped(scope, object); let none = v8::null(scope).into(); set_private_value(scope, object, &member_slot("mid"), none); }
    }
    let Some(text) = serde_json::to_string(&session).ok().and_then(|text| v8_string(scope, &text)) else { return };
    set_private_value(scope, peer, SESSION_SLOT, text.into());
    set_object_list(scope, peer, TRANSCEIVERS_SLOT, &kept);
    publish(scope, peer);
}

/// 远端轨道的一次变化，状态切换之后再派发事件。
pub(super) struct TrackChange<'s> {
    transceiver: v8::Local<'s, v8::Object>,
    receiver: v8::Local<'s, v8::Object>,
    track: v8::Local<'s, v8::Object>,
    streams: Vec<v8::Local<'s, v8::Object>>,
    /// 本次新出现的媒体流。
    created: Vec<v8::Local<'s, v8::Object>>,
}

/// 根据对端描述更新远端媒体流，返回需要派发 `track` 的收发器。
pub(super) fn remote_tracks<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, description: &sdp::Description) -> Option<Vec<TrackChange<'s>>> {
    let mut changes = Vec::new();
    for object in all_transceivers(scope, peer) {
        let mid = slot_text(scope, object, &member_slot("mid"));
        let Some((_, section)) = description.sections.iter().enumerate().find(|(index, section)| !mid.is_empty() && section.mid(*index) == mid) else { continue };
        let receiver = get_private_object(scope, object, &member_slot("receiver"))?;
        let track = bulk_value(scope, receiver, RECEIVER_TRACK).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
        let direction = slot_text(scope, object, &member_slot("direction"));
        let receiving = section.port != 0 && sends(section.direction()) && receives(&direction);
        let before = get_private_value(scope, object, RECEIVING_SLOT).is_some_and(|value| value.is_true());
        if receiving == before { continue; }
        let flag = v8::Boolean::new(scope, receiving).into();
        set_private_value(scope, object, RECEIVING_SLOT, flag);
        let mut streams = object_list(scope, peer, REMOTE_STREAMS_SLOT);
        if !receiving {
            // 对端停止发送：从流里移除轨道，空流不再列出。
            streams.retain(|stream| {
                let tracks = media::stream_tracks(scope, *stream).into_iter().filter(|known| !known.strict_equals(track.into())).collect::<Vec<_>>();
                media::set_stream_tracks(scope, *stream, &tracks);
                !tracks.is_empty()
            });
            set_object_list(scope, peer, REMOTE_STREAMS_SLOT, &streams);
            continue;
        }
        let mut change = TrackChange { transceiver: object, receiver, track, streams: Vec::new(), created: Vec::new() };
        for id in section.lines.iter().filter_map(|line| line.strip_prefix("a=msid:")?.split(' ').next()).filter(|id| *id != "-") {
            let known = streams.iter().copied().find(|stream| bulk_text(scope, *stream, "MediaStream::id") == id);
            let stream = match known {
                Some(stream) => stream,
                None => { let stream = media::new_stream_with_id(scope, id)?; streams.push(stream); change.created.push(stream); stream }
            };
            let mut tracks = media::stream_tracks(scope, stream);
            tracks.push(track);
            media::set_stream_tracks(scope, stream, &tracks);
            change.streams.push(stream);
        }
        set_object_list(scope, peer, REMOTE_STREAMS_SLOT, &streams);
        changes.push(change);
    }
    Some(changes)
}

/// 派发 `addstream` 与 `track`；handler 内关闭连接后不再继续。
pub(super) fn dispatch_tracks<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, changes: Vec<TrackChange<'s>>) {
    for stream in changes.iter().flat_map(|change| &change.created) {
        if is_closed(scope, peer) { return; }
        fire_with(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "MediaStreamEvent", "addstream", &[("MediaStreamEvent::stream", (*stream).into())]);
    }
    for change in changes {
        if is_closed(scope, peer) { return; }
        let streams = object_array(scope, &change.streams);
        let _ = streams.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
        fire_with(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "RTCTrackEvent", "track", &[("RTCTrackEvent::receiver", change.receiver.into()), ("RTCTrackEvent::track", change.track.into()), ("RTCTrackEvent::streams", streams.into()), ("RTCTrackEvent::transceiver", change.transceiver.into())]);
    }
}

/// 发送端、接收端或收发器在会话中的下标与所属连接。
fn owner_index<'s>(scope: &mut v8::PinScope<'s, '_>, item: v8::Local<'s, v8::Object>) -> Option<(v8::Local<'s, v8::Object>, usize)> {
    let peer = get_private_object(scope, item, OWNER_SLOT)?;
    let objects = all_transceivers(scope, peer).into_iter().zip(endpoints(scope, peer));
    let index = objects.into_iter().position(|(object, [sender, receiver])| [object, sender, receiver].iter().any(|known| known.strict_equals(item.into())))?;
    Some((peer, index))
}

/// 选择器轨道所在的媒体段下标，以及是否为发送端。
pub(super) fn endpoint_for_track<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, track: v8::Local<'s, v8::Object>) -> Option<(usize, bool)> {
    for (index, [sender, receiver]) in endpoints(scope, peer).into_iter().enumerate() {
        for (endpoint, key) in [(sender, SENDER_TRACK), (receiver, RECEIVER_TRACK)] { if bulk_value(scope, endpoint, key).is_some_and(|known| known.strict_equals(track.into())) { return Some((index, key == SENDER_TRACK)); } }
    }
    None
}

/// 发送端、接收端与收发器的方法；抛错时返回 `None`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let undefined: v8::Local<'s, v8::Value> = v8::undefined(scope).into();
    let this = args.this();
    let owner = owner_index(scope, this);
    let sender = web_api_interfaces::RTCRtpSender::is_instance(scope, this);
    match method {
        "getParameters" => {
            let text = match owner { Some((peer, index)) => with_session(scope, peer, |session| parameters(session, index, sender))?, None => return Some(undefined) };
            let text = v8_string(scope, &text)?;
            v8::json::parse(scope, text)
        }
        "getContributingSources" | "getSynchronizationSources" => Some(v8::Array::new(scope, 0).into()),
        "getStats" => {
            let report = match owner { Some((peer, index)) => stats::report(scope, peer, Some((index, sender)))?, None => return Some(undefined) };
            resolved(scope, report)
        }
        "replaceTrack" => {
            if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return None; }
            let track: v8::Local<'s, v8::Value> = if args.get(0).is_null_or_undefined() { v8::null(scope).into() } else { track_argument(scope, args.get(0))?.into() };
            let Some((peer, index)) = owner else { return resolved(scope, undefined) };
            if is_closed(scope, peer) { throw_dom_exception_value(scope, "The peer connection is closed.", "InvalidStateError"); return None; }
            let video = with_session(scope, peer, |session| Some(session.media[index].video))?;
            if let Ok(track) = v8::Local::<v8::Object>::try_from(track) && (bulk_text(scope, track, "MediaStreamTrack::kind") == "video") != video { throw_type_error(scope, "Track kind does not match Sender kind"); return None; }
            set_bulk_value(scope, this, SENDER_TRACK, track);
            resolved(scope, undefined)
        }
        "setParameters" => {
            if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return None; }
            let Ok(value) = v8::Local::<v8::Object>::try_from(args.get(0)) else { throw_type_error(scope, "The provided value is not of type 'RTCRtpSendParameters'."); return None };
            for name in ["codecs", "headerExtensions"] {
                if value.get(scope, v8str(scope, name).into())?.is_undefined() { throw_type_error(scope, &format!("Failed to read the '{name}' property from 'RTCRtpParameters': Required member is undefined.")); return None; }
            }
            resolved(scope, undefined)
        }
        "setStreams" => {
            let values = (0..args.length()).map(|index| args.get(index)).collect();
            let streams = stream_arguments(scope, values, |index| format!("parameter {} is not of type 'MediaStream'.", index + 1))?;
            set_object_list(scope, this, STREAMS_SLOT, &streams);
            if let Some((peer, _)) = owner { negotiation::update_negotiation_needed(scope, peer); }
            Some(undefined)
        }
        "stop" => {
            let Some((peer, _)) = owner else { return Some(undefined) };
            if is_closed(scope, peer) { throw_dom_exception_value(scope, "The peer connection is closed.", "InvalidStateError"); return None; }
            let stopped = v8str(scope, "stopped").into();
            set_private_value(scope, this, &member_slot("direction"), stopped);
            negotiation::update_negotiation_needed(scope, peer);
            Some(undefined)
        }
        "getHeaderExtensionsToNegotiate" | "getNegotiatedHeaderExtensions" => Some(v8::Array::new(scope, 0).into()),
        _ => Some(undefined),
    }
}

/// `getParameters()` 的 JSON；协商前编解码与扩展头为空。
fn parameters(session: &Session, index: usize, sender: bool) -> Option<String> {
    let media = session.media.get(index)?;
    let negotiated = media.current.as_deref().is_some_and(|direction| if sender { sends(direction) } else { receives(direction) });
    let (codecs, headers) = if negotiated { session.negotiated_parameters(index) } else { Default::default() };
    if !sender { return Some(format!(r#"{{"codecs":[{codecs}],"headerExtensions":[{headers}],"rtcp":{{"reducedSize":{negotiated}}},"encodings":[]}}"#)); }
    let cname = if negotiated { session.cname.as_str() } else { "" };
    let scale = if media.video { r#","scaleResolutionDownBy":1"# } else { "" };
    let transaction = offer::random_uuid()?;
    Some(format!(r#"{{"codecs":[{codecs}],"headerExtensions":[{headers}],"rtcp":{{"cname":"{cname}","reducedSize":{negotiated}}},"encodings":[{{"active":true,"adaptivePtime":false,"networkPriority":"low","priority":"low"{scale}}}],"transactionId":"{transaction}"}}"#))
}
