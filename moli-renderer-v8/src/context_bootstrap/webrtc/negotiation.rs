//! 协商方法：生成描述、应用本地与远端描述、加入候选。
//!
//! 各操作按调用顺序排进连接所属 Realm 的任务队列依次执行，与标准的“操作链”一致；全程不访问网络。

use super::*;
use super::transceiver::with_session;

const JOB_PEER: &str = "__moliRtcJobPeer";
const JOB_KIND: &str = "__moliRtcJobKind";
const JOB_RESOLVER: &str = "__moliRtcJobResolver";
const JOB_VALUE: &str = "__moliRtcJobValue";
const JOB_TEXT: &str = "__moliRtcJobText";
const JOB_LEGACY: &str = "__moliRtcJobLegacy";
/// 本端生成过的描述种类；`setLocalDescription()` 只接受生成过的描述。
const CREATED: &str = "__moliRtcCreatedDescriptions";
/// 应用 offer 之前的会话，回滚时恢复。
const SNAPSHOT: &str = "__moliRtcSessionSnapshot";
const NEGOTIATION_QUEUED: &str = "__moliRtcNegotiationQueued";
const CLOSED: &str = "The RTCPeerConnection's signalingState is 'closed'.";

/// 操作失败时的异常名与正文；名称为 `TypeError` 或 DOMException 名称。
type Failure = (&'static str, String);

fn failure<T>(name: &'static str, message: impl Into<String>) -> Result<T, Failure> { Err((name, message.into())) }

/// 建立一个操作并返回 Promise；`callbacks` 为旧式的成功、失败回调，传入时返回兑现为 undefined 的 Promise。
fn enqueue<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'_, v8::Value>, kind: &'static str, value: v8::Local<'s, v8::Value>, text: v8::Local<'s, v8::Value>, callbacks: Option<[v8::Local<'s, v8::Function>; 2]>) {
    let peer = args.this();
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
    let mut promise = resolver.get_promise(scope);
    let job = v8::Object::new(scope);
    let kind = v8str(scope, kind);
    let legacy = v8::Boolean::new(scope, callbacks.is_some());
    for (slot, value) in [(JOB_PEER, peer.into()), (JOB_KIND, kind.into()), (JOB_RESOLVER, resolver.into()), (JOB_VALUE, value), (JOB_TEXT, text), (JOB_LEGACY, legacy.into())] { set_private_value(scope, job, slot, value); }
    if is_closed(scope, peer) {
        reject(scope, job, "InvalidStateError", CLOSED);
    } else if !later(scope, peer, run, job, 0) {
        reject(scope, job, "OperationError", "The connection's owner is unavailable.");
    }
    if let Some([success, error]) = callbacks && let Some(chained) = promise.then2(scope, success, error) { promise = chained; }
    rv.set(promise.into());
}

/// 参数以两个回调结尾的旧式调用；第 `start` 个参数不是函数时返回 `None`。
fn legacy_callbacks<'s>(args: &v8::FunctionCallbackArguments<'s>, start: i32) -> Option<[v8::Local<'s, v8::Function>; 2]> {
    Some([v8::Local::<v8::Function>::try_from(args.get(start)).ok()?, v8::Local::<v8::Function>::try_from(args.get(start + 1)).ok()?])
}

/// 检查带回调的旧式重载：参数个数达到 `length` 时从 `start` 起必须是函数；否则已抛出 TypeError。
fn legacy_overload_is_valid<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, start: i32, length: i32) -> bool {
    if args.length() < length { return true; }
    let invalid = (start..length).find(|index| !args.get(*index).is_function());
    if let Some(index) = invalid { throw_type_error(scope, &format!("parameter {} is not of type 'Function'.", index + 1)); }
    invalid.is_none()
}

/// 取出排队操作的 Promise 控制器；不是本模块创建的操作对象时返回 `None`。
fn job_resolver<'s>(scope: &mut v8::PinScope<'s, '_>, job: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    let resolver = get_private_value(scope, job, JOB_RESOLVER).filter(|value| value.is_object())?;
    // SAFETY: 该私有槽只由本模块写入，值来自 `PromiseResolver::new`。
    Some(unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(resolver) })
}

fn reject<'s>(scope: &mut v8::PinScope<'s, '_>, job: v8::Local<'s, v8::Object>, name: &'static str, message: &str) {
    let Some(resolver) = job_resolver(scope, job) else { return };
    // 旧式回调收到的错误不带方法前缀。
    let message = if get_private_value(scope, job, JOB_LEGACY).is_some_and(|value| value.is_true()) { message.to_owned() } else { format!("Failed to execute '{}' on 'RTCPeerConnection': {message}", slot_text(scope, job, JOB_KIND)) };
    let error = if name == "TypeError" {
        let text = v8_string(scope, &message).unwrap_or_else(|| v8::String::empty(scope));
        moli_v8_util::type_error(scope, text)
    } else { new_dom_exception_value(scope, &message, name) };
    let _ = resolver.reject(scope, error);
}

/// 执行一个排队的操作；连接已关闭时 Promise 保持未决，与标准一致。
fn run<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(job) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    let Some(peer) = get_private_object(scope, job, JOB_PEER) else { return };
    if is_closed(scope, peer) { return; }
    let kind = slot_text(scope, job, JOB_KIND);
    let value = get_private_value(scope, job, JOB_VALUE).unwrap_or_else(|| v8::undefined(scope).into());
    let text = slot_text(scope, job, JOB_TEXT);
    let description = value.is_string().then(|| value.to_rust_string_lossy(scope));
    let result = match kind.as_str() {
        "createOffer" => create_offer(scope, peer, value.uint32_value(scope).unwrap_or(0)),
        "createAnswer" => create_answer(scope, peer),
        "setLocalDescription" => set_description(scope, peer, true, description, text),
        "setRemoteDescription" => set_description(scope, peer, false, description, text),
        _ => add_candidate(scope, peer, value, &text),
    };
    match result {
        Ok(value) => {
            if is_closed(scope, peer) { return; }
            if let Some(resolver) = job_resolver(scope, job) { let _ = resolver.resolve(scope, value); }
            if kind.starts_with("set") { settle(scope, peer, kind == "setLocalDescription"); }
            if kind == "addIceCandidate" { link::evaluate(scope, peer); }
        }
        Err((name, message)) => reject(scope, job, name, &message),
    }
}

/// 描述生效后的后续工作：收集候选、更新传输对象、尝试接通、检查是否需要再次协商。
fn settle<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, local: bool) {
    if local && !gathering::start(scope, peer) { tracing::warn!("RTC gathering owner is unavailable"); }
    transports::refresh(scope, peer);
    link::evaluate(scope, peer);
    if slot_text(scope, peer, RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT) == "stable" { update_negotiation_needed(scope, peer); }
}

fn has_data<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> bool { get_private_value(scope, peer, RTC_PEER_CONNECTION_HAS_DATA_CHANNEL_SLOT).is_some_and(|value| value.is_true()) }

/// 排队检查是否要派发 `negotiationneeded`；同一轮改动只派发一次。
pub(super) fn update_negotiation_needed<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    if is_closed(scope, peer) || get_private_value(scope, peer, NEGOTIATION_QUEUED).is_some_and(|value| value.is_true()) { return; }
    let queued = v8::Boolean::new(scope, true).into();
    set_private_value(scope, peer, NEGOTIATION_QUEUED, queued);
    let _ = later(scope, peer, negotiation_task, peer, 0);
}

fn negotiation_task<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(peer) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    let needed = !is_closed(scope, peer) && slot_text(scope, peer, RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT) == "stable" && {
        let data = has_data(scope, peer);
        with_session(scope, peer, |session| Some(session.needs_negotiation(data))).unwrap_or(false)
    };
    // 已派发过的保留标记，直到协商回到 stable 才重新检查。
    if needed { fire(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "negotiationneeded"); } else { clear_negotiation_mark(scope, peer); }
}

fn clear_negotiation_mark<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    let idle = v8::Boolean::new(scope, false).into();
    set_private_value(scope, peer, NEGOTIATION_QUEUED, idle);
}

/// `createOffer(options)` 与旧式 `createOffer(success, failure, options)`。
pub(super) fn create_offer_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() < 2 && !crate::util::is_dictionary_argument(scope, args.get(0), "RTCOfferOptions") || !legacy_overload_is_valid(scope, &args, 0, 2) { return; }
    let callbacks = legacy_callbacks(&args, 0);
    let options = v8::Local::<v8::Object>::try_from(args.get(if callbacks.is_some() { 2 } else { 0 })).ok();
    let mut flags = 0;
    for (bit, name) in ["iceRestart", "offerToReceiveAudio", "offerToReceiveVideo"].into_iter().enumerate() {
        let Some(options) = options else { break };
        let Some(value) = options.get(scope, v8str(scope, name).into()) else { return };
        if value.boolean_value(scope) { flags |= 1 << bit; }
    }
    let (flags, none) = (v8::Integer::new_from_unsigned(scope, flags).into(), v8::null(scope).into());
    enqueue(scope, &args, &mut rv, "createOffer", flags, none, callbacks);
}

/// `createAnswer(options)` 与旧式 `createAnswer(success, failure)`。
pub(super) fn create_answer_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() < 2 && !crate::util::is_dictionary_argument(scope, args.get(0), "RTCAnswerOptions") || !legacy_overload_is_valid(scope, &args, 0, 2) { return; }
    let none = v8::null(scope).into();
    enqueue(scope, &args, &mut rv, "createAnswer", none, none, legacy_callbacks(&args, 0));
}

fn set_description_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s, v8::Value>, kind: &'static str) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if kind == "setRemoteDescription" && args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return; }
    let Some((description, sdp)) = session_description::read_init(scope, args.get(0)) else { return };
    if !legacy_overload_is_valid(scope, args, 1, 2) { return; }
    enqueue(scope, args, rv, kind, description, sdp, legacy_callbacks(args, 1));
}

pub(super) fn set_local_description_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { set_description_callback(scope, &args, &mut rv, "setLocalDescription"); }

pub(super) fn set_remote_description_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { set_description_callback(scope, &args, &mut rv, "setRemoteDescription"); }

/// `addIceCandidate(candidate)`；缺省、null 与空候选表示候选结束。
pub(super) fn add_ice_candidate_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let dictionary = match webidl::dictionary_value(args.get(0), "RTCIceCandidateInit", webidl::Context::argument("", 1)) {
        Ok(dictionary) => dictionary,
        Err(error) => { webidl::throw_error(scope, &error); return; }
    };
    let Some(values) = ice_candidate::parse_candidate_init(scope, dictionary) else { return };
    if !legacy_overload_is_valid(scope, &args, 1, 3) { return; }
    let text = values[0].to_rust_string_lossy(scope);
    if !text.is_empty() && values[1].is_null() && values[2].is_null() { throw_type_error(scope, "Candidate missing values for both sdpMid and sdpMLineIndex"); return; }
    // mid 优先于段序号。
    let target = if values[1].is_null() { values[2] } else { values[1] };
    enqueue(scope, &args, &mut rv, "addIceCandidate", target, values[0], legacy_callbacks(&args, 1));
}

fn description_init<'s>(scope: &mut v8::PinScope<'s, '_>, kind: &'static str, sdp: &str) -> Option<v8::Local<'s, v8::Value>> {
    let sdp = v8_string(scope, sdp)?;
    RtcSessionDescriptionInitDeclaration::new(sdp, v8str(scope, kind)).bind(scope).ok().map(Into::into)
}

/// 记下已生成过 `kind`。
fn mark_created<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, kind: &str) {
    let created = slot_text(scope, peer, CREATED);
    if !created.contains(kind) && let Some(text) = v8_string(scope, &(created + kind + ",")) { set_private_value(scope, peer, CREATED, text.into()); }
}

fn offer_text<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, flags: u32) -> Result<String, Failure> {
    let data = has_data(scope, peer);
    mark_created(scope, peer, "offer");
    transceiver::create_offer(scope, peer, flags & 2 != 0, flags & 4 != 0, data, flags & 1 != 0).ok_or_else(|| ("OperationError", "Failed to create the offer.".to_owned()))
}

fn create_offer<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, flags: u32) -> Result<v8::Local<'s, v8::Value>, Failure> {
    let sdp = offer_text(scope, peer, flags)?;
    description_init(scope, "offer", &sdp).ok_or_else(|| ("OperationError", "Failed to create the offer.".to_owned()))
}

fn answer_text<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Result<String, Failure> {
    let state = slot_text(scope, peer, RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT);
    if !matches!(state.as_str(), "have-remote-offer" | "have-local-pranswer") { return failure("InvalidStateError", "PeerConnection cannot create an answer in a state other than have-remote-offer or have-local-pranswer."); }
    let offer = current_sdp(scope, peer, false).and_then(|sdp| sdp::parse(&sdp).ok());
    let answer = offer.and_then(|offer| with_session(scope, peer, |session| session.answer(&offer)));
    mark_created(scope, peer, "answer");
    answer.ok_or_else(|| ("OperationError", "Failed to create the answer.".to_owned()))
}

fn create_answer<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Result<v8::Local<'s, v8::Value>, Failure> {
    let sdp = answer_text(scope, peer)?;
    description_init(scope, "answer", &sdp).ok_or_else(|| ("OperationError", "Failed to create the answer.".to_owned()))
}

/// 本端或对端当前可见的描述文本：待定的优先于已生效的。
pub(super) fn current_sdp<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, local: bool) -> Option<String> {
    let slots = if local { [RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT] } else { [RTC_PEER_CONNECTION_PENDING_REMOTE_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_REMOTE_DESCRIPTION_SLOT] };
    let description = slots.into_iter().find_map(|slot| get_private_object(scope, peer, slot))?;
    Some(session_description::description_sdp(scope, description))
}

/// 在可见的描述里插入一行候选；与 Chrome 一样换成新的描述对象，页面手里的旧对象不变。
pub(super) fn append_candidate<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, local: bool, index: usize, candidate: &str) {
    let slots = if local { [RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT] } else { [RTC_PEER_CONNECTION_PENDING_REMOTE_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_REMOTE_DESCRIPTION_SLOT] };
    for slot in slots {
        let Some(description) = get_private_object(scope, peer, slot) else { continue };
        let kind = session_description::description_type(scope, description);
        let sdp = sdp::with_candidate(&session_description::description_sdp(scope, description), index, candidate);
        if let Some(updated) = session_description::new_description(scope, &kind, &sdp) { set_private_value(scope, peer, slot, updated.into()); }
        return;
    }
}

fn add_candidate<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, target: v8::Local<'s, v8::Value>, text: &str) -> Result<v8::Local<'s, v8::Value>, Failure> {
    let done = v8::undefined(scope).into();
    let Some(remote) = current_sdp(scope, peer, false) else {
        // 空候选只表示收集结束，还没有远端描述时也直接完成。
        return if text.is_empty() { Ok(done) } else { failure("InvalidStateError", "The remote description was null") };
    };
    if text.is_empty() { return Ok(done); }
    let invalid = || failure("OperationError", "Error processing ICE candidate");
    let Ok(remote) = sdp::parse(&remote) else { return invalid() };
    let index = if target.is_string() {
        let mid = target.to_rust_string_lossy(scope);
        remote.sections.iter().enumerate().position(|(index, section)| section.mid(index) == mid)
    } else { target.uint32_value(scope).map(|index| index as usize).filter(|index| *index < remote.sections.len()) };
    let line = text.strip_prefix("a=").unwrap_or(text);
    let (Some(index), Some(_)) = (index, ice_candidate_parser::parse_ice_candidate(line)) else { return invalid() };
    append_candidate(scope, peer, false, index, line);
    Ok(done)
}

/// 切换信令状态并派发事件；状态未变时不派发。
fn set_signaling_state<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, state: &'static str) {
    if slot_text(scope, peer, RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT) == state { return; }
    if state == "stable" { clear_negotiation_mark(scope, peer); }
    set_string_slot(scope, peer, RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT, state);
    fire(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "signalingstatechange");
}

/// 撤销尚未完成的 offer：恢复会话与收发器，清掉待定描述。
fn roll_back<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    let snapshot = slot_text(scope, peer, SNAPSHOT);
    transceiver::restore(scope, peer, &snapshot);
    let none: v8::Local<'s, v8::Value> = v8::null(scope).into();
    for slot in [SNAPSHOT, RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_PENDING_REMOTE_DESCRIPTION_SLOT] { set_private_value(scope, peer, slot, none); }
    set_signaling_state(scope, peer, "stable");
}

/// `setLocalDescription` 与 `setRemoteDescription` 的主体；校验全部完成后才改状态。
fn set_description<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, local: bool, kind: Option<String>, mut text: String) -> Result<v8::Local<'s, v8::Value>, Failure> {
    let done = v8::undefined(scope).into();
    let state = slot_text(scope, peer, RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT);
    let kind = match kind {
        Some(kind) => kind,
        None if !local => return failure("OperationError", "Failed to parse SessionDescription.  "),
        None => if matches!(state.as_str(), "stable" | "have-local-offer" | "have-remote-pranswer") { "offer" } else { "answer" }.to_owned(),
    };
    if kind == "rollback" {
        if !matches!(state.as_str(), "have-local-offer" | "have-remote-offer") { return failure("InvalidStateError", format!("Called in wrong signalingState: {state}")); }
        roll_back(scope, peer);
        return Ok(done);
    }
    let offer = kind == "offer";
    if local {
        if text.is_empty() {
            text = if offer { offer_text(scope, peer, 0)? } else if matches!(state.as_str(), "have-remote-offer" | "have-local-pranswer") { answer_text(scope, peer)? } else {
                return failure("InvalidStateError", "The type of the description does not match the expected signaling state.");
            };
        }
    }
    let description = sdp::parse(&text).or_else(|message| failure("OperationError", message))?;
    if local {
        // 只接受由本连接生成的描述；页面可以改写其他内容，但证书指纹必须一致。
        let created = slot_text(scope, peer, CREATED).contains(if offer { "offer" } else { "answer" });
        let fingerprint = with_session(scope, peer, |session| Some(session.fingerprint.clone())).unwrap_or_default();
        if !created || text.lines().filter_map(|line| line.strip_prefix("a=fingerprint:")).any(|line| !line.ends_with(&fingerprint)) { return failure("InvalidModificationError", "The SDP does not match the previously generated SDP for this type"); }
    }
    let allowed: &[&str] = match (local, offer) {
        (true, true) => &["stable", "have-local-offer"],
        (true, false) => &["have-remote-offer", "have-local-pranswer"],
        // 已有本地 offer 时先隐式回滚。
        (false, true) => &["stable", "have-remote-offer", "have-local-offer"],
        (false, false) => &["have-local-offer", "have-remote-pranswer"],
    };
    let side = if local { "local" } else { "remote" };
    if !allowed.contains(&state.as_str()) { return failure("InvalidStateError", format!("Failed to set {side} {kind} sdp: Called in wrong state: {state}")); }
    if let Some(reason) = description.security_error() { return failure("InvalidAccessError", format!("Failed to set {side} {kind} sdp: {reason}")); }
    let Some(object) = session_description::new_description(scope, &kind, &text) else { return failure("OperationError", "Failed to store the description.") };
    if !local && offer && state == "have-local-offer" { roll_back(scope, peer); }
    let tracks = apply(scope, peer, local, &kind, &description, object).ok_or_else(|| ("OperationError", format!("Failed to set {side} {kind} sdp.")))?;
    set_signaling_state(scope, peer, match (kind.as_str(), local) {
        ("offer", true) => "have-local-offer",
        ("offer", false) => "have-remote-offer",
        ("pranswer", true) => "have-local-pranswer",
        ("pranswer", false) => "have-remote-pranswer",
        _ => "stable",
    });
    transceiver::dispatch_tracks(scope, peer, tracks);
    Ok(done)
}

/// 写入会话与描述槽，返回需要派发的轨道事件。
fn apply<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, local: bool, kind: &str, description: &sdp::Description, object: v8::Local<'s, v8::Object>) -> Option<Vec<transceiver::TrackChange<'s>>> {
    let (pending, current, other_pending, other_current) = if local {
        (RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_PENDING_REMOTE_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_REMOTE_DESCRIPTION_SLOT)
    } else {
        (RTC_PEER_CONNECTION_PENDING_REMOTE_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_REMOTE_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT)
    };
    let none: v8::Local<'s, v8::Value> = v8::null(scope).into();
    if kind == "offer" {
        if slot_text(scope, peer, RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT) == "stable" {
            let snapshot = transceiver::snapshot(scope, peer)?;
            let snapshot = v8_string(scope, &snapshot)?;
            set_private_value(scope, peer, SNAPSHOT, snapshot.into());
        }
        if local { with_session(scope, peer, |session| { session.apply_local(description); Some(()) })?; } else { transceiver::apply_remote_offer(scope, peer, description)?; }
        set_private_value(scope, peer, pending, object.into());
    } else {
        let provisional = kind == "pranswer";
        with_session(scope, peer, |session| {
            if local { session.apply_local(description); }
            session.apply_answer(description, local, provisional);
            Some(())
        })?;
        if provisional { set_private_value(scope, peer, pending, object.into()); } else {
            let offer = get_private_value(scope, peer, other_pending).unwrap_or(none);
            for (slot, value) in [(current, object.into()), (pending, none), (other_current, offer), (other_pending, none), (SNAPSHOT, none)] { set_private_value(scope, peer, slot, value); }
        }
    }
    transceiver::publish(scope, peer);
    // 本地描述不带来新的远端轨道。
    if local { Some(Vec::new()) } else { transceiver::remote_tracks(scope, peer, description) }
}

/// `restartIce()`：下一次 offer 换新凭据；尚未协商过时没有效果。
pub(super) fn restart_ice_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if is_closed(scope, args.this()) { return; }
    let restarted = with_session(scope, args.this(), |session| { session.restart = session.ice.is_some(); Some(session.restart) });
    if restarted == Some(true) { update_negotiation_needed(scope, args.this()); }
}

/// `setConfiguration()`：合并策略与复用策略创建后不可改。
pub(super) fn set_configuration_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if is_closed(scope, args.this()) { throw_dom_exception_value(scope, CLOSED, "InvalidStateError"); return; }
    let Some(text) = configuration::parse(scope, args.get(0)) else { return };
    let current = slot_text(scope, args.this(), RTC_PEER_CONNECTION_CONFIGURATION_SLOT);
    let read = |text: &str| serde_json::from_str::<serde_json::Value>(text).unwrap_or_default();
    let (old, new) = (read(&current), read(&text));
    let frozen = |name: &str| old.get(name) != new.get(name);
    if frozen("bundlePolicy") || frozen("rtcpMuxPolicy") { throw_dom_exception_value(scope, "Attempted to modify the PeerConnection's configuration in an unsupported way.", "InvalidModificationError"); return; }
    if let Some(text) = v8_string(scope, &text) { set_private_value(scope, args.this(), RTC_PEER_CONNECTION_CONFIGURATION_SLOT, text.into()); }
}
