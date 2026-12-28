//! 同一窗口内两个连接的接通与断开。
//!
//! 双方以 ICE 凭据互相认领，接通过程只在内存里推进状态并派发事件，不打开套接字。
//! shortcut: 只能接通同一窗口内的连接，对端在 iframe、其他页面或服务器上时按“不可达”处理；需要跨窗口互连时把登记表提到页面级。

use super::*;
use super::offer::Remote;
use super::transceiver::with_session;
use super::transports::Layer;

/// 窗口内等待接通的连接：键为“用户名片段:口令”。
const WAITING: &str = "__moliRtcWaitingPeers";
/// 已接通的对端连接。
const PARTNER: &str = "__moliRtcPartner";
const LINK_OFFERER: &str = "__moliRtcLinkOfferer";
const LINK_ANSWERER: &str = "__moliRtcLinkAnswerer";
const LINK_STEP: &str = "__moliRtcLinkStep";
/// 收不到回应时判定失败的时间，与 Chrome 相同。
const UNREACHABLE_MS: u64 = 15_000;
/// 对端消失后，先断开、再失败的时间。
const DISCONNECTED_MS: u64 = 5_000;
const FAILED_AFTER_DISCONNECT_MS: u64 = 10_000;

/// 已接通的对端；未接通时返回 `None`。
pub(super) fn partner<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> { get_private_object(scope, peer, PARTNER) }

fn waiting<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Map> {
    let global = scope.get_current_context().global(scope);
    if let Some(map) = get_private_value(scope, global, WAITING).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok()) { return map; }
    let map = v8::Map::new(scope);
    set_private_value(scope, global, WAITING, map.into());
    map
}

/// 撤销连接的等待登记。
fn forget<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    let Some(ice) = with_session(scope, peer, |session| session.ice.clone()) else { return };
    let map = waiting(scope);
    if let Some(key) = v8_string(scope, &format!("{}:{}", ice.0, ice.1)) { let _ = map.delete(scope, key.into()); }
}

/// 对端描述中的凭据与指纹，以及其中有没有能尝试的候选。
struct Expected { ice: (String, String), fingerprint: String, reachable: bool }

fn expected<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Option<Expected> {
    let remote = sdp::parse(&negotiation::current_sdp(scope, peer, false)?).ok()?;
    let section = remote.sections.iter().find(|section| section.port != 0)?;
    let fingerprint = remote.inherited(section, "fingerprint")?.split(' ').nth(1)?.to_uppercase();
    // Chrome 忽略 1024 以下端口的候选。
    let reachable = remote.candidates().any(|text| ice_candidate_parser::parse_ice_candidate(&format!("candidate:{text}")).is_some_and(|candidate| candidate.port >= 1024));
    Some(Expected { ice: remote.credentials()?, fingerprint, reachable })
}

/// 检查连接是否具备接通条件；每次应用描述、收到或产生候选后调用。
pub(super) fn evaluate<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    if is_closed(scope, peer) { return; }
    if let Some(other) = partner(scope, peer) {
        // 接通后新协商出的数据段：双方等待中的通道一起打开。
        for target in [peer, other] { data_channel::open_pending(scope, target); }
        return;
    }
    let Some((ice, fingerprint, offerer)) = with_session(scope, peer, |session| Some((session.ice.clone()?, session.fingerprint.clone(), session.offerer?))) else { return };
    let Some(remote) = expected(scope, peer) else { return };
    let map = waiting(scope);
    if let Some(key) = v8_string(scope, &format!("{}:{}", ice.0, ice.1)) { map.set(scope, key.into(), peer.into()); }
    if remote.reachable { check(scope, peer); }
    let Some(key) = v8_string(scope, &format!("{}:{}", remote.ice.0, remote.ice.1)) else { return };
    let Some(other) = map.get(scope, key.into()).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()).filter(|other| !other.strict_equals(peer.into())) else { return };
    let Some(back) = expected(scope, other) else { return };
    let Some(other_fingerprint) = with_session(scope, other, |session| Some(session.fingerprint.clone())) else { return };
    if back.ice != ice || back.fingerprint != fingerprint || remote.fingerprint != other_fingerprint || !(remote.reachable || back.reachable) { return; }
    // 双方各自记下对端的证书与候选；候选还没收集到时等收集后再来。
    let (Some(seen_by_peer), Some(seen_by_other)) = (describe(scope, other), describe(scope, peer)) else { return };
    for (target, remote) in [(peer, seen_by_peer), (other, seen_by_other)] {
        if with_session(scope, target, |session| { session.remote = Some(remote); Some(()) }).is_none() { return; }
    }
    set_private_value(scope, peer, PARTNER, other.into());
    set_private_value(scope, other, PARTNER, peer.into());
    let link = v8::Object::new(scope);
    let (first, second) = if offerer { (peer, other) } else { (other, peer) };
    set_private_value(scope, link, LINK_OFFERER, first.into());
    set_private_value(scope, link, LINK_ANSWERER, second.into());
    if !later(scope, peer, advance, link, 0) { tracing::warn!("RTC link owner is unavailable"); }
}

/// 从对端视角看到的本连接。
fn describe<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Option<Remote> {
    with_session(scope, peer, |session| {
        let candidate = session.candidates.first()?;
        Some(Remote { certificate: session.certificate.clone(), fingerprint: session.fingerprint.clone(), foundation: session.foundation.to_string(), ufrag: session.ice.as_ref()?.0.clone(), port: candidate.port, id: format!("I{}", offer::random_text::<6>(8)?) })
    })
}

/// 开始检查候选；到时仍未接通则判定失败。
fn check<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    if slot_text(scope, peer, RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT) != "new" { return; }
    transports::set_state(scope, peer, Layer::Ice, "checking");
    set_ice_state(scope, peer, "checking");
    transports::set_state(scope, peer, Layer::Dtls, "connecting");
    set_connection_state(scope, peer, "connecting");
    if !is_closed(scope, peer) { let _ = later(scope, peer, give_up, peer, UNREACHABLE_MS); }
}

fn set_ice_state<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, state: &'static str) {
    if is_closed(scope, peer) || slot_text(scope, peer, RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT) == state { return; }
    set_string_slot(scope, peer, RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT, state);
    fire(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "iceconnectionstatechange");
}

fn set_connection_state<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, state: &'static str) {
    if is_closed(scope, peer) || slot_text(scope, peer, RTC_PEER_CONNECTION_CONNECTION_STATE_SLOT) == state { return; }
    set_string_slot(scope, peer, RTC_PEER_CONNECTION_CONNECTION_STATE_SLOT, state);
    fire(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "connectionstatechange");
}

fn give_up<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(peer) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    if is_closed(scope, peer) || partner(scope, peer).is_some() || slot_text(scope, peer, RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT) != "checking" { return; }
    transports::set_state(scope, peer, Layer::Ice, "disconnected");
    set_ice_state(scope, peer, "disconnected");
    set_connection_state(scope, peer, "failed");
}

/// 按 Chrome 的先后顺序推进一步；任一方中途关闭就停止，由 [`close`] 负责善后。
fn advance<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(link) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    let (Some(offerer), Some(answerer)) = (get_private_object(scope, link, LINK_OFFERER), get_private_object(scope, link, LINK_ANSWERER)) else { return };
    if is_closed(scope, offerer) || is_closed(scope, answerer) { return; }
    let step = get_private_value(scope, link, LINK_STEP).and_then(|value| value.uint32_value(scope)).unwrap_or(0);
    match step {
        0 => check(scope, answerer),
        1 => check(scope, offerer),
        2 | 3 => {
            let peer = if step == 2 { answerer } else { offerer };
            transports::set_state(scope, peer, Layer::Ice, "connected");
            transports::select_pair(scope, peer);
            set_ice_state(scope, peer, "connected");
        }
        4 => {
            transports::set_state(scope, answerer, Layer::Dtls, "connected");
            set_connection_state(scope, answerer, "connected");
            transports::set_state(scope, answerer, Layer::Sctp, "connected");
        }
        5 => {
            transports::set_state(scope, offerer, Layer::Dtls, "connected");
            transports::set_state(scope, offerer, Layer::Sctp, "connected");
            data_channel::open_pending(scope, offerer);
            data_channel::open_pending(scope, answerer);
        }
        _ => { set_connection_state(scope, offerer, "connected"); return; }
    }
    if is_closed(scope, offerer) || is_closed(scope, answerer) { return; }
    let next = v8::Integer::new_from_unsigned(scope, step + 1).into();
    set_private_value(scope, link, LINK_STEP, next);
    if !later(scope, offerer, advance, link, 0) { tracing::warn!("RTC link owner is unavailable"); }
}

/// 连接关闭：本端立即进入终态，对端先失去数据通道，再依次断开、失败。
pub(super) fn close<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    forget(scope, peer);
    transports::close(scope, peer);
    data_channel::close_all(scope, peer, false);
    let Some(other) = partner(scope, peer) else { return };
    let none = v8::null(scope).into();
    for target in [peer, other] { set_private_value(scope, target, PARTNER, none); }
    // 对端不再参与认领，除非重新协商出新凭据。
    forget(scope, other);
    let _ = later(scope, other, lose_partner, other, 0);
}

fn lose_partner<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(peer) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    if is_closed(scope, peer) { return; }
    data_channel::close_all(scope, peer, true);
    let _ = later(scope, peer, close_transports, peer, 1);
    let _ = later(scope, peer, disconnect, peer, DISCONNECTED_MS);
}

fn close_transports<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(peer) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    if is_closed(scope, peer) { return; }
    transports::set_state(scope, peer, Layer::Sctp, "closed");
    transports::set_state(scope, peer, Layer::Dtls, "closed");
}

/// 对端消失后的两次状态变化共用此任务：先断开，再失败。
fn disconnect<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(peer) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    if is_closed(scope, peer) || partner(scope, peer).is_some() { return; }
    if slot_text(scope, peer, RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT) == "disconnected" { set_connection_state(scope, peer, "failed"); return; }
    transports::set_state(scope, peer, Layer::Ice, "disconnected");
    set_ice_state(scope, peer, "disconnected");
    set_connection_state(scope, peer, "disconnected");
    let _ = later(scope, peer, disconnect, peer, FAILED_AFTER_DISCONNECT_MS);
}
