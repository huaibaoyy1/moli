//! `RTCSctpTransport`、`RTCDtlsTransport` 与 `RTCIceTransport`：只反映模拟连接的状态。

use base64::Engine as _;

use super::*;
use super::transceiver::{endpoints, object_list, set_object_list, with_session};
use crate::context_bootstrap::bulk_surface::set_bulk_value;
use crate::context_bootstrap::constructors::data_objects::{LISTENERS_SLOT, new_instance};

/// 连接的 SCTP 传输；没有数据段时为空。
const SCTP: &str = "__moliRtcSctpTransport";
/// 各段的 DTLS 传输，与 [`MIDS`] 一一对应；合并后各段指向同一个。
const DTLS_LIST: &str = "__moliRtcDtlsTransports";
const MIDS: &str = "__moliRtcTransportMids";
const STATE: &str = "__moliRtcTransportState";
const GATHERING: &str = "__moliRtcTransportGathering";
const INNER: &str = "__moliRtcTransportInner";
const OWNER: &str = "__moliRtcTransportOwner";
const LOCAL_CANDIDATES: &str = "__moliRtcTransportCandidates";
const REMOTE_CANDIDATE: &str = "__moliRtcTransportRemoteCandidate";
/// Chrome 能发送的最大消息字节数。
const MAX_MESSAGE_SIZE: f64 = 262_144.0;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Layer { Ice, Dtls, Sctp }

/// 连接的 `sctp` 属性值。
pub(super) fn sctp<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> { get_private_object(scope, peer, SCTP) }

/// 某一层的状态文字；对象不存在时为空串。
pub(super) fn state<'s>(scope: &mut v8::PinScope<'s, '_>, transport: v8::Local<'s, v8::Object>) -> String { slot_text(scope, transport, STATE) }

/// 单条消息允许的最大字节数；尚未协商时返回 `None`。
pub(super) fn max_message_size<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Option<f64> {
    if !with_session(scope, peer, |session| Some(session.offerer.is_some()))? { return None; }
    let remote = sdp::parse(&negotiation::current_sdp(scope, peer, false)?).ok()?;
    Some(remote.max_message_size()?.min(MAX_MESSAGE_SIZE))
}

fn new_dtls<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    let (dtls, ice) = (new_instance(scope, "RTCDtlsTransport")?, new_instance(scope, "RTCIceTransport")?);
    for object in [dtls, ice] {
        set_string_slot(scope, object, STATE, "new");
        set_private_value(scope, object, OWNER, peer.into());
    }
    set_string_slot(scope, ice, GATHERING, "new");
    set_private_value(scope, dtls, INNER, ice.into());
    Some(dtls)
}

/// 按当前描述建立或合并传输对象，并挂到发送端、接收端与 SCTP 上。
pub(super) fn refresh<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    let local = negotiation::current_sdp(scope, peer, true);
    let has_local = local.is_some();
    let description = match local { Some(local) => Some(local), None => negotiation::current_sdp(scope, peer, false) }.and_then(|text| sdp::parse(&text).ok()).unwrap_or_default();
    let Some((bundled, data, media)) = with_session(scope, peer, |session| Some((session.bundled, session.data_mid.clone(), session.media.iter().map(|media| media.mid.clone()).collect::<Vec<_>>()))) else { return };
    let known = slot_text(scope, peer, MIDS).split('\n').map(str::to_owned).zip(object_list(scope, peer, DTLS_LIST)).collect::<Vec<_>>();
    let mut list: Vec<(String, v8::Local<v8::Object>)> = Vec::new();
    for (index, _) in description.sections.iter().enumerate().filter(|(_, section)| section.port != 0) {
        let mid = description.sections[index].mid(index);
        let shared = list.first().filter(|_| bundled).map(|(_, dtls)| *dtls);
        let existing = known.iter().find(|(known, _)| *known == mid).map(|(_, dtls)| *dtls);
        let Some(dtls) = shared.or(existing).or_else(|| new_dtls(scope, peer)) else { return };
        list.push((mid, dtls));
    }
    let mids = list.iter().map(|(mid, _)| mid.as_str()).collect::<Vec<_>>().join("\n");
    if let Some(mids) = v8_string(scope, &mids) { set_private_value(scope, peer, MIDS, mids.into()); }
    set_object_list(scope, peer, DTLS_LIST, &list.iter().map(|(_, dtls)| *dtls).collect::<Vec<_>>());
    let find = |mid: Option<&String>| mid.and_then(|mid| list.iter().find(|(known, _)| known == mid)).map(|(_, dtls)| *dtls);
    let none: v8::Local<'s, v8::Value> = v8::null(scope).into();
    // 设置过本地描述后，收发两端才有传输对象。
    for (mid, [sender, receiver]) in media.iter().zip(endpoints(scope, peer)) {
        let transport = find(mid.as_ref()).filter(|_| has_local).map_or(none, Into::into);
        set_bulk_value(scope, sender, "RTCRtpSender::transport", transport);
        set_bulk_value(scope, receiver, "RTCRtpReceiver::transport", transport);
    }
    let Some(dtls) = find(data.as_ref()) else { set_private_value(scope, peer, SCTP, none); return };
    let sctp = match sctp(scope, peer) {
        Some(sctp) => sctp,
        None => {
            let Some(sctp) = new_instance(scope, "RTCSctpTransport") else { return };
            set_string_slot(scope, sctp, STATE, "connecting");
            set_private_value(scope, sctp, OWNER, peer.into());
            set_private_value(scope, peer, SCTP, sctp.into());
            sctp
        }
    };
    set_private_value(scope, sctp, INNER, dtls.into());
    // 接通之后才协商出的数据段直接可用。
    if link::partner(scope, peer).is_some() && state(scope, dtls) == "connected" { set_state(scope, peer, Layer::Sctp, "connected"); }
}

/// 某一层的全部对象，去掉合并后的重复项。
fn layer<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, layer: Layer) -> Vec<v8::Local<'s, v8::Object>> {
    if layer == Layer::Sctp { return sctp(scope, peer).into_iter().collect(); }
    let mut items: Vec<v8::Local<v8::Object>> = Vec::new();
    for dtls in object_list(scope, peer, DTLS_LIST) { if !items.iter().any(|known| known.strict_equals(dtls.into())) { items.push(dtls); } }
    if layer == Layer::Ice { items = items.into_iter().filter_map(|dtls| get_private_object(scope, dtls, INNER)).collect(); }
    items
}

/// 切换一层的状态并派发 `statechange`；状态未变或已关闭时不动。
pub(super) fn set_state<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, target: Layer, value: &'static str) {
    for transport in layer(scope, peer, target) {
        let current = state(scope, transport);
        if current == value || current == "closed" { continue; }
        if target == Layer::Sctp && value == "connected" { let channels = v8::Integer::new(scope, 65_535).into(); set_bulk_value(scope, transport, "RTCSctpTransport::maxChannels", channels); }
        set_string_slot(scope, transport, STATE, value);
        fire(scope, transport, LISTENERS_SLOT, "statechange");
    }
}

/// 收集进度同步到 ICE 传输。
pub(super) fn set_gathering<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, value: &'static str) {
    for ice in layer(scope, peer, Layer::Ice) {
        if slot_text(scope, ice, GATHERING) == value { continue; }
        set_string_slot(scope, ice, GATHERING, value);
        fire(scope, ice, LISTENERS_SLOT, "gatheringstatechange");
    }
}

/// 连接关闭：各层直接进入终态，只有 SCTP 派发事件。
pub(super) fn close<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    for target in [Layer::Ice, Layer::Dtls] { for transport in layer(scope, peer, target) { set_string_slot(scope, transport, STATE, "closed"); } }
    set_state(scope, peer, Layer::Sctp, "closed");
}

/// 登记该段收集到的候选。
pub(super) fn add_candidate<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, mid: &str, text: &str, ufrag: &str) {
    let position = slot_text(scope, peer, MIDS).split('\n').position(|known| known == mid);
    let Some(ice) = position.and_then(|position| object_list(scope, peer, DTLS_LIST).get(position).copied()).and_then(|dtls| get_private_object(scope, dtls, INNER)) else { return };
    // Chrome 从传输对象读出的候选不带段标识。
    let Some(candidate) = ice_candidate::new_native_candidate(scope, text, "", 0, ufrag) else { return };
    let mut list = object_list(scope, ice, LOCAL_CANDIDATES);
    list.push(candidate);
    set_object_list(scope, ice, LOCAL_CANDIDATES, &list);
}

/// 记录选中的对端候选并派发 `selectedcandidatepairchange`。
pub(super) fn select_pair<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    let Some(remote) = with_session(scope, peer, |session| session.remote.clone()) else { return };
    let Some(host) = gathering::host_name(scope) else { return };
    let text = format!("candidate:{} 1 udp 2113937151 {host} {} typ host generation 0 ufrag {} network-cost 999", remote.foundation, remote.port, remote.ufrag);
    let Some(candidate) = ice_candidate::new_native_candidate(scope, &text, "", 0, &remote.ufrag) else { return };
    for ice in layer(scope, peer, Layer::Ice) {
        set_private_value(scope, ice, REMOTE_CANDIDATE, candidate.into());
        fire(scope, ice, LISTENERS_SLOT, "selectedcandidatepairchange");
    }
}

/// `RTCIceTransport` 与 `RTCDtlsTransport` 的方法。
///
/// 对端候选列表与双方参数在 Chrome 中也始终为空：这些候选经 mDNS 隐藏，连接又不是由 `start()` 建立的。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    Some(match method {
        "getLocalCandidates" => {
            let list = object_list(scope, this, LOCAL_CANDIDATES).into_iter().map(Into::into).collect::<Vec<v8::Local<v8::Value>>>();
            v8::Array::new_with_elements(scope, &list).into()
        }
        "getRemoteCandidates" => v8::Array::new(scope, 0).into(),
        "getSelectedCandidatePair" => {
            let (Some(local), Some(remote)) = (object_list(scope, this, LOCAL_CANDIDATES).first().copied(), get_private_object(scope, this, REMOTE_CANDIDATE)) else { return Some(v8::null(scope).into()) };
            let pair = v8::Object::new(scope);
            for (name, value) in [("local", local), ("remote", remote)] { let _ = pair.create_data_property(scope, v8str(scope, name).into(), value.into()); }
            pair.into()
        }
        "getRemoteCertificates" => {
            let owner = get_private_object(scope, this, OWNER).filter(|_| state(scope, this) == "connected");
            let certificate = owner.and_then(|peer| with_session(scope, peer, |session| session.remote.as_ref().map(|remote| remote.certificate.clone())));
            let bytes = certificate.and_then(|text| base64::engine::general_purpose::STANDARD.decode(text).ok());
            let items = bytes.and_then(|bytes| crate::blob::array_buffer_from_bytes(scope, bytes)).into_iter().map(Into::into).collect::<Vec<v8::Local<v8::Value>>>();
            v8::Array::new_with_elements(scope, &items).into()
        }
        _ => v8::null(scope).into(),
    })
}

/// 三种传输的只读属性；非法 receiver 抛 TypeError。
fn read<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'_, v8::Value>, branded: bool, slot: &str) {
    if !branded { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::null(scope).into()));
}

/// `RTCDtlsTransport.iceTransport`。
pub(in crate::context_bootstrap) fn rtc_dtls_transport_ice_transport_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let branded = web_api_interfaces::RTCDtlsTransport::is_instance(scope, args.this());
    read(scope, &args, &mut rv, branded, INNER);
}

/// `RTCDtlsTransport.state`。
pub(in crate::context_bootstrap) fn rtc_dtls_transport_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let branded = web_api_interfaces::RTCDtlsTransport::is_instance(scope, args.this());
    read(scope, &args, &mut rv, branded, STATE);
}

/// `RTCIceTransport.state`。
pub(in crate::context_bootstrap) fn rtc_ice_transport_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let branded = web_api_interfaces::RTCIceTransport::is_instance(scope, args.this());
    read(scope, &args, &mut rv, branded, STATE);
}

/// `RTCIceTransport.gatheringState`。
pub(in crate::context_bootstrap) fn rtc_ice_transport_gathering_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let branded = web_api_interfaces::RTCIceTransport::is_instance(scope, args.this());
    read(scope, &args, &mut rv, branded, GATHERING);
}

/// `RTCSctpTransport.state`。
pub(in crate::context_bootstrap) fn rtc_sctp_transport_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let branded = web_api_interfaces::RTCSctpTransport::is_instance(scope, args.this());
    read(scope, &args, &mut rv, branded, STATE);
}

/// `RTCSctpTransport.transport`。
pub(in crate::context_bootstrap) fn rtc_sctp_transport_transport_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let branded = web_api_interfaces::RTCSctpTransport::is_instance(scope, args.this());
    read(scope, &args, &mut rv, branded, INNER);
}

/// `RTCSctpTransport.maxMessageSize`：协商完成前为 `Infinity`。
pub(in crate::context_bootstrap) fn rtc_sctp_transport_max_message_size_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::RTCSctpTransport::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let owner = get_private_object(scope, args.this(), OWNER);
    let size = owner.and_then(|peer| max_message_size(scope, peer)).unwrap_or(f64::INFINITY);
    rv.set(v8::Number::new(scope, size).into());
}
