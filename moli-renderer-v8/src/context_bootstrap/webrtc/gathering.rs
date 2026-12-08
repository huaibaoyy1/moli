use super::*;
use crate::util::context_host_ptr_from_global_bridge;

const ROUND: &str = "__moliRtcGatheringRound";
const PEER: &str = "__moliRtcGatheringPeer";
const CANDIDATE: &str = "__moliRtcGatheringCandidate";
const HANDLERS: &[(&str, &str)] = &[("__moliRtcOnIceCandidate", "icecandidate"), ("__moliRtcOnGatheringChange", "icegatheringstatechange")];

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

/// 检查关闭状态；scope/peer为合法原生PC，返回是否closed；无异常，不读取页面getter，供异步任务和公共入口共用。
pub(super) fn is_closed<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> bool {
    get_private_value(scope, peer, RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT).is_some_and(|value| value.to_rust_string_lossy(scope) == "closed")
}

/// 启动合成mDNS候选的隐私轮次；scope/peer/description为原生PC和本地描述，返回是否受理；缺少Realm/owner、随机源或分配失败返回false，转换异常保留；不访问网卡/IP或UDP/STUN。
pub(super) fn start<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, description: v8::Local<'s, v8::Object>) -> bool {
    let Some(sdp) = description.get(scope, v8str(scope, "sdp").into()).and_then(|value| value.to_string(scope)) else { return false; };
    let sdp = sdp.to_rust_string_lossy(scope);
    let Some(index) = sdp.lines().filter(|line| line.starts_with("m=")).position(|line| line.split_whitespace().nth(1).is_some_and(|port| port != "0")) else { return true; };
    if get_private_value(scope, peer, ROUND).is_some_and(|value| value.is_object()) { return true; }
    let Some(context) = peer.get_creation_context(scope) else { return false; };
    let scope = &mut v8::ContextScope::new(scope, context);
    let mut bytes = [0; 16];
    if moli_crypto::fill_secure_random(&mut bytes).is_err() { return false; }
    let address = format!("{}.local", uuid::Builder::from_random_bytes(bytes).into_uuid());
    let section = sdp.split("m=").skip(index + 1).next().unwrap_or_default();
    let mid = section.lines().find_map(|line| line.strip_prefix("a=mid:")).unwrap_or("0");
    let ufrag = sdp.lines().find_map(|line| line.strip_prefix("a=ice-ufrag:")).unwrap_or("aKCq");
    let text = format!("candidate:3844808115 1 udp 2113937151 {address} 56182 typ host generation 0 ufrag {ufrag}");
    let Some(candidate) = ice_candidate::new_native_candidate(scope, &text, mid, index as u32, ufrag) else { return false; };
    let round = v8::Object::new(scope);
    set_private_value(scope, round, PEER, peer.into());
    set_private_value(scope, round, CANDIDATE, candidate.into());
    if !queue(scope, round) { return false; }
    set_private_value(scope, peer, ROUND, round.into());
    true
}

/// 排入PC所属Realm的原生任务；scope/round为已进入的Realm及私有轮次，返回是否登记成功；owner失效或分配失败返回false，不使用页面setTimeout也不公开timer ID。
fn queue<'s>(scope: &mut v8::PinScope<'s, '_>, round: v8::Local<'s, v8::Object>) -> bool {
    let Some(callback) = v8::Function::builder(advance).data(round.into()).build(scope) else { return false; };
    let Some(host) = context_host_ptr_from_global_bridge(scope) else { return false; };
    unsafe { &mut *host }.queue_internal_task_after(scope, callback, 0)
}

/// 交付一次受信状态事件；scope/peer必须属于当前任务Realm，无返回值；分配失败不派发，用户handler异常沿既有EventTarget通道报告，禁止调用公开构造器。
fn state_event<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    if let Some(event) = construct_original_event(scope, "icegatheringstatechange") {
        mark_event_trusted(scope, event);
        dispatch_simple_event_target_event(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "icegatheringstatechange", event);
    }
}

/// 推进隐私候选轮次；scope/args含私有轮次，无JS返回值；关闭、过期轮次及退休owner不交付；分任务交付gathering、合成候选、complete/null，handler内close中止后续事件。
fn advance<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(round) = v8::Local::<v8::Object>::try_from(args.data()) else { return; };
    let Some(peer) = get_private_value(scope, round, PEER).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) else { return; };
    if is_closed(scope, peer) || !get_private_value(scope, peer, ROUND).is_some_and(|value| value.strict_equals(round.into())) { return; }
    let state = get_private_value(scope, peer, RTC_PEER_CONNECTION_ICE_GATHERING_STATE_SLOT).map(|value| value.to_rust_string_lossy(scope));
    match state.as_deref() {
        Some("new") => {
            // 隐私模式仅生成不可连接的mDNS外观数据，禁止读取真实网络源。
            set_string_slot(scope, peer, RTC_PEER_CONNECTION_ICE_GATHERING_STATE_SLOT, "gathering");
            state_event(scope, peer);
            if !is_closed(scope, peer) && !queue(scope, round) { tracing::warn!("RTC gathering completion owner retired"); }
        }
        Some("gathering") => {
            if let Some(candidate) = get_private_value(scope, round, CANDIDATE).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) {
                set_private_value(scope, round, CANDIDATE, v8::null(scope).into());
                if let Some(event) = events::new_native_ice_event(scope, Some(candidate)) {
                    dispatch_simple_event_target_event(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "icecandidate", event);
                }
                if !is_closed(scope, peer) && !queue(scope, round) { tracing::warn!("RTC gathering completion owner retired"); }
                return;
            }
            set_string_slot(scope, peer, RTC_PEER_CONNECTION_ICE_GATHERING_STATE_SLOT, "complete");
            state_event(scope, peer);
            if is_closed(scope, peer) { return; }
            if let Some(event) = events::new_native_ice_event(scope, None) {
                dispatch_simple_event_target_event(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "icecandidate", event);
            }
        }
        _ => {}
    }
}
