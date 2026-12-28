//! 事件处理属性与候选收集。
//!
//! 候选全部合成：随机的 `UUID.local` 地址与端口，不读取网卡、真实 IP，也不发 STUN。

use super::*;
use super::offer::{Candidate, random_port, random_text, random_uuid};
use super::transceiver::with_session;

const ROUND: &str = "__moliRtcGatheringRound";
const PEER: &str = "__moliRtcGatheringPeer";
const QUEUE: &str = "__moliRtcGatheringQueue";
/// 同一页面内所有连接共用的 mDNS 主机名。
const HOST_NAME: &str = "__moliRtcMdnsHostName";
const HANDLERS: &[(&str, &str)] = &[
    ("__moliRtcOnIceCandidate", "icecandidate"),
    ("__moliRtcOnGatheringChange", "icegatheringstatechange"),
    ("__moliRtcOnNegotiationNeeded", "negotiationneeded"),
    ("__moliRtcOnSignalingChange", "signalingstatechange"),
    ("__moliRtcOnIceConnectionChange", "iceconnectionstatechange"),
    ("__moliRtcOnConnectionChange", "connectionstatechange"),
    ("__moliRtcOnIceCandidateError", "icecandidateerror"),
    ("__moliRtcOnTrack", "track"),
    ("__moliRtcOnDataChannel", "datachannel"),
    ("__moliRtcOnAddStream", "addstream"),
    ("__moliRtcOnRemoveStream", "removestream"),
];

/// 读取PC事件handler；scope/args为原生访问器调用，rv返回handler或null；非法receiver抛TypeError；共享私有EventTarget存储，不添加公开自有键。
pub(super) fn handler_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some((slot, _)) = callback_data_item(scope, &args, HANDLERS, "RTC event handler") else { return; };
    rv.set(get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::null(scope).into()));
}

/// 替换/清空PC事件handler；scope/args含receiver与值，无返回值；非法receiver抛TypeError；复用有序handler注册，保留与addEventListener的顺序。
pub(super) fn handler_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some((slot, event)) = callback_data_item(scope, &args, HANDLERS, "RTC event handler") else { return; };
    let value = if args.get(0).is_object() { args.get(0) } else { v8::null(scope).into() };
    set_private_value(scope, args.this(), slot, value);
    simple_object_event_set_ordered_handler(scope, args.this(), RTC_PEER_CONNECTION_LISTENERS_SLOT, event, slot, value.is_object());
}

/// 页面的 mDNS 主机名，首次使用时随机生成。
pub(super) fn host_name<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<String> {
    let global = scope.get_current_context().global(scope);
    let known = slot_text(scope, global, HOST_NAME);
    if !known.is_empty() { return Some(known); }
    let name = format!("{}.local", random_uuid()?);
    let value = v8_string(scope, &name)?;
    set_private_value(scope, global, HOST_NAME, value.into());
    Some(name)
}

/// 为本地描述中还没有候选的段开始一轮收集；没有新段时直接返回 `true`，随机源或任务队列不可用时返回 `false`。
pub(super) fn start<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> bool {
    let Some(description) = negotiation::current_sdp(scope, peer, true).and_then(|sdp| sdp::parse(&sdp).ok()) else { return true };
    let active = description.sections.iter().enumerate().filter(|(_, section)| section.port != 0).map(|(index, section)| (index as u32, section.mid(index))).collect::<Vec<_>>();
    let Some(targets) = with_session(scope, peer, |session| {
        // 合并后所有段共用第一段的传输，只为它收集。
        let targets = if session.bundled { active.iter().take(1) } else { active.iter().take(active.len()) };
        Some(targets.filter(|(_, mid)| !session.candidates.iter().any(|candidate| candidate.mid == *mid)).cloned().collect::<Vec<_>>())
    }) else { return false };
    if targets.is_empty() || get_private_object(scope, peer, ROUND).is_some() { return true; }
    let round = v8::Object::new(scope);
    let mut queue = Vec::with_capacity(targets.len());
    for (index, mid) in &targets {
        let Some(mid) = v8_string(scope, mid) else { return false };
        let entry = v8::Integer::new_from_unsigned(scope, *index).into();
        let entry = v8::Array::new_with_elements(scope, &[entry, mid.into()]);
        queue.push(entry.into());
    }
    let queue = v8::Array::new_with_elements(scope, &queue);
    set_private_value(scope, round, PEER, peer.into());
    set_private_value(scope, round, QUEUE, queue.into());
    if !later(scope, peer, begin, round, 0) { return false; }
    set_private_value(scope, peer, ROUND, round.into());
    true
}

/// 当前任务对应的轮次；连接已关闭或轮次过期时返回 `None`。
fn current<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<(v8::Local<'s, v8::Object>, v8::Local<'s, v8::Object>)> {
    let round = v8::Local::<v8::Object>::try_from(args.data()).ok()?;
    let peer = get_private_object(scope, round, PEER)?;
    let valid = !is_closed(scope, peer) && get_private_object(scope, peer, ROUND).is_some_and(|current| current.strict_equals(round.into()));
    valid.then_some((round, peer))
}

fn set_gathering_state<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, state: &'static str) {
    set_string_slot(scope, peer, RTC_PEER_CONNECTION_ICE_GATHERING_STATE_SLOT, state);
    transports::set_gathering(scope, peer, state);
    fire(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "icegatheringstatechange");
}

fn begin<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((round, peer)) = current(scope, &args) else { return };
    set_gathering_state(scope, peer, "gathering");
    if !is_closed(scope, peer) && !later(scope, peer, advance, round, 2) { tracing::warn!("RTC gathering completion owner retired"); }
}

/// 每次交付一个候选；全部交付后进入 `complete` 并给出 null 候选。handler 内关闭连接会中止后续事件。
fn advance<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((round, peer)) = current(scope, &args) else { return };
    let queue = get_private_value(scope, round, QUEUE).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok());
    let next = queue.filter(|queue| queue.length() > 0).and_then(|queue| {
        let entry = v8::Local::<v8::Array>::try_from(queue.get_index(scope, 0)?).ok()?;
        let rest = (1..queue.length()).filter_map(|index| queue.get_index(scope, index)).collect::<Vec<_>>();
        let rest = v8::Array::new_with_elements(scope, &rest);
        set_private_value(scope, round, QUEUE, rest.into());
        let index = entry.get_index(scope, 0)?.uint32_value(scope)?;
        Some((index, entry.get_index(scope, 1)?.to_rust_string_lossy(scope)))
    });
    if let Some((index, mid)) = next {
        if let Some(event) = gather(scope, peer, index, &mid).and_then(|candidate| events::new_native_ice_event(scope, Some(candidate))) {
            dispatch_simple_event_target_event(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "icecandidate", event);
        }
        // 对端可能已经在等本端的候选。
        link::evaluate(scope, peer);
        if !is_closed(scope, peer) && !later(scope, peer, advance, round, 2) { tracing::warn!("RTC gathering completion owner retired"); }
        return;
    }
    let none = v8::null(scope).into();
    set_private_value(scope, peer, ROUND, none);
    set_gathering_state(scope, peer, "complete");
    if is_closed(scope, peer) { return; }
    if let Some(event) = events::new_native_ice_event(scope, None) {
        dispatch_simple_event_target_event(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "icecandidate", event);
    }
}

/// 合成一个候选，写入会话与本地描述后返回候选对象。
fn gather<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, index: u32, mid: &str) -> Option<v8::Local<'s, v8::Object>> {
    let host = host_name(scope)?;
    let (port, id) = (random_port()?, format!("I{}", random_text::<6>(8)?));
    let (text, ufrag) = with_session(scope, peer, |session| {
        let ufrag = session.ice.as_ref()?.0.clone();
        let text = format!("candidate:{} 1 udp 2113937151 {host} {port} typ host generation 0", session.foundation);
        session.candidates.push(Candidate { mid: mid.to_owned(), port, id, text: format!("{text} network-cost 999") });
        Some((text, ufrag))
    })?;
    negotiation::append_candidate(scope, peer, true, index as usize, &format!("{text} network-cost 999"));
    let text = format!("{text} ufrag {ufrag} network-cost 999");
    transports::add_candidate(scope, peer, mid, &text, &ufrag);
    ice_candidate::new_native_candidate(scope, &text, mid, index, &ufrag)
}
