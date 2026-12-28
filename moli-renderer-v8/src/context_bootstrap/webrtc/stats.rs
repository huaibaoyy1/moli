//! `getStats()` 与 `RTCStatsReport`；条目、字段与顺序取自 Chrome 156。
//!
//! 字节数、包数与往返时间是固定的合成值加上数据通道的实际流量，不来自真实网络。

use std::collections::BTreeMap;

use super::*;
use super::offer::{Session, sends, receives};
use super::transceiver::with_session;
use crate::context_bootstrap::bulk_surface::set_bulk_value;
use crate::context_bootstrap::constructors::data_objects::new_interface_object;
use crate::util::materialize_hidden_function_template_prototype;
use crate::webidl_iterator::{NativeCollectionIteratorStep, SetlikeWebIdlIteratorMethod, advance_native_collection_iterator, invoke_webidl_collection_for_each_callback, new_native_set_iterator, prepare_webidl_collection_for_each_callback};

/// 报告的编号集合与“编号 → JSON 文本”映射。
const NAMES: &str = "__moliRtcStatsNames";
const ENTRIES: &str = "__moliRtcStatsEntries";
const ITERATOR_SOURCE: &str = "__moliRtcStatsIteratorSource";
const ITERATOR_NEXT: &str = "__moliRtcStatsIteratorNext";
const ITERATOR_KIND: &str = "__moliRtcStatsIteratorKind";
const ITERATOR_PROTOTYPE: &str = "__moliRtcStatsIteratorPrototype";
/// 建立连接阶段发起方与应答方各自发出的字节数。
const HANDSHAKE_BYTES: [f64; 2] = [2181.0, 2331.0];

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::RTCStatsReportIterator,
    intrinsic_prototype_parent = v8::Intrinsic::MapIteratorPrototype,
    prototype_to_string_tag = "RTCStatsReport Iterator",
    readonly_prototype,
    enumerable
)]
struct StatsIteratorPrototypeDeclaration {
    #[webapi(method, length = 0, callback = iterator_next_callback)]
    next: (),
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct IteratorResultDeclaration<'s> {
    value: v8::Local<'s, v8::Value>,
    done: bool,
}

/// `RTCPeerConnection.getStats(selector)`。
pub(super) fn get_stats_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let peer = args.this();
    if !rtc_peer_connection_receiver_branded(scope, peer) { throw_type_error(scope, "Illegal invocation"); return; }
    let selector = if args.get(0).is_null_or_undefined() { None } else {
        let Some(track) = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|track| web_api_interfaces::MediaStreamTrack::is_instance(scope, *track)) else { throw_type_error(scope, "parameter 1 is not of type 'MediaStreamTrack'."); return };
        let Some(selected) = transceiver::endpoint_for_track(scope, peer, track) else { throw_dom_exception_value(scope, "There is no sender or receiver for the track.", "InvalidAccessError"); return };
        Some(selected)
    };
    if let Some(promise) = report(scope, peer, selector).and_then(|report| resolved(scope, report)) { rv.set(promise); }
}

/// 生成报告；`selector` 为媒体段下标与是否发送端，只保留与它相关的条目。
pub(super) fn report<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, selector: Option<(usize, bool)>) -> Option<v8::Local<'s, v8::Value>> {
    let now = moli_v8_platform::current_clock().map_or_else(moli_time::unix_epoch_millis, |clock| clock.now_epoch_millis());
    let channels = data_channel::statistics(scope, peer);
    let [opened, closed] = [data_channel::OPENED, data_channel::CLOSED].map(|slot| data_channel::count(scope, peer, slot));
    let connected = link::partner(scope, peer).is_some() && slot_text(scope, peer, RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT) == "connected";
    let states = [RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT, RTC_PEER_CONNECTION_CONNECTION_STATE_SLOT].map(|slot| slot_text(scope, peer, slot));
    let mut entries = with_session(scope, peer, |session| Some(session_entries(session, connected, &states, now, selector)))?;
    if selector.is_none() {
        entries.extend(channels);
        entries.insert("P".to_owned(), format!(r#""type":"peer-connection","dataChannelsClosed":{closed},"dataChannelsOpened":{opened}"#));
    }
    let object = new_interface_object(scope, "RTCStatsReport")?;
    let (names, map) = (v8::Set::new(scope), v8::Map::new(scope));
    let size = v8::Integer::new_from_unsigned(scope, entries.len() as u32).into();
    for (id, body) in entries {
        let name = v8_string(scope, &id)?;
        let text = v8_string(scope, &format!(r#"{{"id":{},"timestamp":{now},{body}}}"#, serde_json::Value::from(id)))?;
        names.add(scope, name.into());
        map.set(scope, name.into(), text.into());
    }
    set_private_value(scope, object, NAMES, names.into());
    set_private_value(scope, object, ENTRIES, map.into());
    set_bulk_value(scope, object, "RTCStatsReport::size", size);
    Some(object.into())
}

/// 转义成 JSON 字符串的内部文字；段标识与编解码参数可能来自页面改写过的描述。
fn escaped(text: &str) -> String {
    let quoted = serde_json::Value::from(text).to_string();
    quoted[1..quoted.len() - 1].to_owned()
}

/// 与会话有关的条目，按编号排序。
fn session_entries(session: &Session, connected: bool, states: &[String; 2], now: f64, selector: Option<(usize, bool)>) -> BTreeMap<String, String> {
    let mut entries = BTreeMap::new();
    let Some((ufrag, _)) = &session.ice else { return entries };
    let ufrag = escaped(ufrag);
    let remote = session.remote.as_ref().filter(|_| connected);
    let offerer = session.offerer.unwrap_or(true);
    let certificate = |fingerprint: &str, der: &str| (format!("CF{fingerprint}"), format!(r#""type":"certificate","base64Certificate":"{der}","fingerprint":"{fingerprint}","fingerprintAlgorithm":"sha-256""#));
    entries.extend([certificate(&session.fingerprint, &session.certificate)]);
    // 合并后只剩第一段的传输。
    let candidates = if session.bundled { &session.candidates[..session.candidates.len().min(1)] } else { &session.candidates[..] };
    let [sent, received] = if offerer { HANDSHAKE_BYTES } else { [HANDSHAKE_BYTES[1], HANDSHAKE_BYTES[0]] };
    for candidate in candidates {
        let transport = escaped(&format!("T{}1", candidate.mid));
        entries.insert(candidate.id.clone(), format!(r#""type":"local-candidate","address":"","candidateType":"host","foundation":"{}","ip":"","isRemote":false,"networkType":"unknown","port":{},"priority":2113937151,"protocol":"udp","transportId":"{transport}","usernameFragment":"{ufrag}""#, session.foundation, candidate.port));
        let role = if offerer { "controlling" } else { "controlled" };
        let Some(remote) = remote else {
            let dtls = if states[1] == "connecting" { "connecting" } else { "new" };
            entries.insert(transport, format!(r#""type":"transport","bytesReceived":0,"bytesSent":0,"dtlsRole":"unknown","dtlsState":"{dtls}","iceLocalUsernameFragment":"{ufrag}","iceRole":"{role}","iceState":"{}","localCertificateId":"CF{}","packetsReceived":0,"packetsSent":0,"selectedCandidatePairChanges":0"#, states[0], session.fingerprint));
            continue;
        };
        let (local, far) = (candidate.id.trim_start_matches('I'), remote.id.trim_start_matches('I'));
        let pair = format!("CP{local}_{far}");
        let moment = now.floor();
        entries.extend([certificate(&remote.fingerprint, &remote.certificate)]);
        entries.insert(remote.id.clone(), format!(r#""type":"remote-candidate","address":"","candidateType":"host","foundation":"{}","ip":"","isRemote":true,"port":{},"priority":2113937151,"protocol":"udp","transportId":"{transport}","usernameFragment":"{}""#, remote.foundation, remote.port, escaped(&remote.ufrag)));
        entries.insert(pair.clone(), format!(r#""type":"candidate-pair","availableOutgoingBitrate":300000,"bytesDiscardedOnSend":0,"bytesReceived":{received},"bytesSent":{sent},"consentRequestsSent":2,"currentRoundTripTime":0.001,"lastPacketReceivedTimestamp":{moment},"lastPacketSentTimestamp":{moment},"localCandidateId":"{}","nominated":true,"packetsDiscardedOnSend":0,"packetsReceived":9,"packetsSent":9,"priority":9079290933572287000,"remoteCandidateId":"{}","requestsReceived":3,"requestsSent":3,"responsesReceived":3,"responsesSent":3,"state":"succeeded","totalRoundTripTime":0.003,"transportId":"{transport}","writable":true"#, candidate.id, remote.id));
        let role_dtls = if offerer { "server" } else { "client" };
        let srtp = if session.media.is_empty() { "" } else { r#","srtpCipher":"SRTP_AES128_CM_HMAC_SHA1_80""# };
        entries.insert(transport.clone(), format!(r#""type":"transport","bytesReceived":{received},"bytesSent":{sent},"dtlsCipher":"TLS_AES_128_GCM_SHA256","dtlsRole":"{role_dtls}","dtlsState":"connected","iceLocalUsernameFragment":"{ufrag}","iceRole":"{role}","iceState":"connected","localCertificateId":"CF{}","packetsReceived":9,"packetsSent":9,"remoteCertificateId":"CF{}","selectedCandidatePairChanges":1,"selectedCandidatePairId":"{pair}"{srtp},"tlsVersion":"FEFC""#, session.fingerprint, remote.fingerprint));
        media_entries(&mut entries, session, &transport, selector);
    }
    // 选定轨道但没有相关媒体条目时报告为空，与 Chrome 相同。
    if selector.is_some() && !entries.values().any(|body| body.starts_with(r#""type":"outbound-rtp""#)) { entries.clear(); }
    entries
}

/// 正在发送的媒体段的编码与发送条目；没有真实媒体，计数都是 0。
fn media_entries(entries: &mut BTreeMap<String, String>, session: &Session, transport: &str, selector: Option<(usize, bool)>) {
    for (index, media) in session.media.iter().enumerate() {
        let direction = media.current.as_deref().unwrap_or("inactive");
        if selector.is_none() && !media.video && receives(direction) {
            entries.insert("AP".to_owned(), r#""type":"media-playout","kind":"audio","synthesizedSamplesDuration":0,"synthesizedSamplesEvents":0,"totalPlayoutDelay":0,"totalSamplesCount":0,"totalSamplesDuration":0"#.to_owned());
        }
        if !sends(direction) || selector.is_some_and(|selected| selected != (index, true)) { continue; }
        let Some(codec) = media.codecs.first() else { continue };
        let parameters = escaped(&codec.parameters);
        let suffix = if parameters.is_empty() { String::new() } else { format!("_{parameters}") };
        let codec_id = format!("CO{transport}_{}{suffix}", codec.payload);
        let channels = codec.channels.map_or_else(String::new, |channels| format!(r#""channels":{channels},"#));
        let line = if parameters.is_empty() { String::new() } else { format!(r#""sdpFmtpLine":"{parameters}","#) };
        entries.insert(codec_id.clone(), format!(r#""type":"codec",{channels}"clockRate":{},"mimeType":"{}","payloadType":{},{line}"transportId":"{transport}""#, codec.clock, codec.mime, codec.payload));
        let (kind, letter, ssrc, mid) = (if media.video { "video" } else { "audio" }, if media.video { 'V' } else { 'A' }, media.ssrc[0], escaped(media.mid.as_deref().unwrap_or_default()));
        let common = format!(r#""type":"outbound-rtp","codecId":"{codec_id}","kind":"{kind}","mediaType":"{kind}","ssrc":{ssrc},"transportId":"{transport}","bytesSent":0,"packetsSent":0,"active":true,"#);
        let tail = if media.video {
            format!(r#""encodingIndex":0,"firCount":0,"framesEncoded":0,"framesSent":0,"headerBytesSent":0,"hugeFramesSent":0,"keyFramesEncoded":0,"mediaSourceId":"SV0","mid":"{mid}","nackCount":0,"packetsSentWithEct1":0,"pliCount":0,"qualityLimitationDurations":{{"bandwidth":0,"cpu":0,"none":0,"other":0}},"qualityLimitationReason":"none","qualityLimitationResolutionChanges":0,"retransmittedBytesSent":0,"retransmittedPacketsSent":0,"rtxSsrc":{},"totalEncodeTime":0,"totalEncodedBytesTarget":0,"totalPacketSendDelay":0"#, media.ssrc[1])
        } else {
            format!(r#""headerBytesSent":0,"mediaSourceId":"SA0","mid":"{mid}","nackCount":0,"packetsSentWithEct1":0,"retransmittedBytesSent":0,"retransmittedPacketsSent":0,"totalPacketSendDelay":0"#)
        };
        entries.insert(format!("O{transport}{letter}{ssrc}"), common + &tail);
    }
}

struct Collections<'s> { names: v8::Local<'s, v8::Set>, entries: v8::Local<'s, v8::Map> }

fn collections<'s>(scope: &mut v8::PinScope<'s, '_>, report: v8::Local<'s, v8::Object>) -> Option<Collections<'s>> {
    let names = get_private_value(scope, report, NAMES).and_then(|value| v8::Local::<v8::Set>::try_from(value).ok())?;
    let entries = get_private_value(scope, report, ENTRIES).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok())?;
    Some(Collections { names, entries })
}

/// 取一个条目；每次返回新对象，与 Chrome 相同。
fn entry<'s>(scope: &mut v8::PinScope<'s, '_>, entries: v8::Local<'s, v8::Map>, name: v8::Local<'s, v8::Value>) -> v8::Local<'s, v8::Value> {
    let text = entries.get(scope, name).and_then(|value| v8::Local::<v8::String>::try_from(value).ok());
    text.and_then(|text| v8::json::parse(scope, text)).unwrap_or_else(|| v8::undefined(scope).into())
}

/// `RTCStatsReport` 的映射方法；抛错时返回 `None`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let Some(collections) = collections(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return None };
    if matches!(method, "get" | "has" | "forEach") && args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return None; }
    match method {
        "get" => { let name = args.get(0).to_string(scope)?; Some(entry(scope, collections.entries, name.into())) }
        "has" => { let name = args.get(0).to_string(scope)?; let known = collections.names.has(scope, name.into())?; Some(v8::Boolean::new(scope, known).into()) }
        "forEach" => {
            if !v8::Local::<v8::Object>::try_from(args.get(0)).is_ok_and(|callback| callback.is_callable()) { throw_type_error(scope, "parameter 1 is not of type 'Function'."); return None; }
            let callback = prepare_webidl_collection_for_each_callback(scope, args.get(0), "RTCStatsReport.forEach")?;
            let (source, next) = new_native_set_iterator(scope, collections.names, SetlikeWebIdlIteratorMethod::Values)?;
            while let Some(NativeCollectionIteratorStep::Value(name)) = advance_native_collection_iterator(scope, source, next) {
                let value = entry(scope, collections.entries, name);
                invoke_webidl_collection_for_each_callback(scope, &callback, args.get(1), value, name, args.this())?;
            }
            Some(v8::undefined(scope).into())
        }
        _ => iterator(scope, &collections, method),
    }
}

fn iterator<'s>(scope: &mut v8::PinScope<'s, '_>, collections: &Collections<'s>, kind: &str) -> Option<v8::Local<'s, v8::Value>> {
    let (source, next) = new_native_set_iterator(scope, collections.names, SetlikeWebIdlIteratorMethod::Values)?;
    let global = scope.get_current_context().global(scope);
    let prototype = match get_private_object(scope, global, ITERATOR_PROTOTYPE) {
        Some(prototype) => prototype,
        None => {
            let template = StatsIteratorPrototypeDeclaration::build(scope);
            let prototype = materialize_hidden_function_template_prototype(scope, template)?;
            set_private_value(scope, global, ITERATOR_PROTOTYPE, prototype.into());
            prototype
        }
    };
    let iterator = v8::Object::new(scope);
    iterator.set_prototype(scope, prototype.into());
    let kind = v8_string(scope, kind)?;
    for (slot, value) in [(ITERATOR_SOURCE, source.into()), (ITERATOR_NEXT, next.into()), (ENTRIES, collections.entries.into()), (ITERATOR_KIND, kind.into())] { set_private_value(scope, iterator, slot, value); }
    web_api_interfaces::initialize(scope, iterator, "RTCStatsReport Iterator").ok()?;
    Some(iterator.into())
}

/// 前进一步；非法 receiver 抛 TypeError。
fn iterator_next_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let this = args.this();
    let source = get_private_object(scope, this, ITERATOR_SOURCE);
    let next = get_private_value(scope, this, ITERATOR_NEXT).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok());
    let entries = get_private_value(scope, this, ENTRIES).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok());
    let (Some(source), Some(next), Some(entries)) = (source, next, entries) else { throw_type_error(scope, "Illegal invocation"); return };
    let kind = slot_text(scope, this, ITERATOR_KIND);
    let (value, done): (v8::Local<'s, v8::Value>, bool) = match advance_native_collection_iterator(scope, source, next) {
        None => return,
        Some(NativeCollectionIteratorStep::Done) => (v8::undefined(scope).into(), true),
        Some(NativeCollectionIteratorStep::Value(name)) => {
            if kind == "keys" { (name, false) } else {
                let value = entry(scope, entries, name);
                (if kind == "values" { value } else { v8::Array::new_with_elements(scope, &[name, value]).into() }, false)
            }
        }
    };
    if let Ok(result) = IteratorResultDeclaration::new(value, done).bind(scope) { rv.set(result.into()); }
}
