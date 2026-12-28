//! `RTCDataChannel`：同一窗口内的两个连接接通后，消息经任务队列直接送到对端通道。

use super::*;
use super::transceiver::{object_list, set_object_list, with_session};
use crate::context_bootstrap::bulk_surface::set_bulk_value;
use crate::context_bootstrap::constructors::data_objects::new_interface_object;
use crate::webidl::WebIdlConverter;

const CHANNELS: &str = "__moliRtcDataChannels";
const OWNER: &str = "__moliRtcDataChannelOwner";
/// 对端的同一条通道。
const PAIR: &str = "__moliRtcDataChannelPair";
/// 已发送、尚未投递的消息：序号到内容的映射，页面改写数组原型不影响它。
const QUEUE: &str = "__moliRtcDataChannelQueue";
/// 关闭任务是否由对端断开引起。
const ABORTED: &str = "__moliRtcDataChannelAborted";
const STATISTICS_ID: &str = "__moliRtcDataChannelStatisticsId";
/// 窗口内下一个统计编号。
const NEXT_STATISTICS_ID: &str = "__moliRtcNextDataChannelStatisticsId";
/// 四个累计值的槽：发送字节、发送条数、接收字节、接收条数。
const TRAFFIC: [&str; 4] = ["__moliRtcDataChannelBytesSent", "__moliRtcDataChannelMessagesSent", "__moliRtcDataChannelBytesReceived", "__moliRtcDataChannelMessagesReceived"];
/// 连接打开过、关闭过的通道数。
pub(super) const OPENED: &str = "__moliRtcDataChannelsOpened";
pub(super) const CLOSED: &str = "__moliRtcDataChannelsClosed";
const LOW_THRESHOLD: &str = "__moliRtcBufferedAmountLowThreshold";
const HANDLERS: &[(&str, &str)] = &[
    ("__moliRtcChannelOnOpen", "open"),
    ("__moliRtcChannelOnBufferedAmountLow", "bufferedamountlow"),
    ("__moliRtcChannelOnError", "error"),
    ("__moliRtcChannelOnClosing", "closing"),
    ("__moliRtcChannelOnClose", "close"),
    ("__moliRtcChannelOnMessage", "message"),
];

/// 读取事件处理属性；回调数据为 [`HANDLERS`] 下标。
pub(super) fn handler_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some((slot, _)) = callback_data_item(scope, &args, HANDLERS, "RTC data channel handler") else { return };
    rv.set(get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::null(scope).into()));
}

/// 替换或清空事件处理属性；与 `addEventListener()` 共用同一顺序。
pub(super) fn handler_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some((slot, event)) = callback_data_item(scope, &args, HANDLERS, "RTC data channel handler") else { return };
    let value = if args.get(0).is_object() { args.get(0) } else { v8::null(scope).into() };
    set_private_value(scope, args.this(), slot, value);
    simple_object_event_set_ordered_handler(scope, args.this(), RTC_DATA_CHANNEL_LISTENERS_SLOT, event, slot, value.is_object());
}

fn notify<'s>(scope: &mut v8::PinScope<'s, '_>, channel: v8::Local<'s, v8::Object>, event: &'static str) { fire(scope, channel, RTC_DATA_CHANNEL_LISTENERS_SLOT, event); }

/// 私有槽里的数值；没有写入过时为 0。
pub(super) fn count<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, slot: &str) -> f64 { get_private_value(scope, object, slot).and_then(|value| value.number_value(scope)).unwrap_or(0.0) }

fn add<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, slot: &str, amount: f64) {
    let total = count(scope, object, slot) + amount;
    let value = v8::Number::new(scope, total).into();
    set_private_value(scope, object, slot, value);
}

fn ready_state<'s>(scope: &mut v8::PinScope<'s, '_>, channel: v8::Local<'s, v8::Object>) -> String { slot_text(scope, channel, RTC_DATA_CHANNEL_READY_STATE_SLOT) }

fn identifier<'s>(scope: &mut v8::PinScope<'s, '_>, channel: v8::Local<'s, v8::Object>) -> Option<u32> { get_private_value(scope, channel, RTC_DATA_CHANNEL_ID_SLOT).filter(|value| value.is_number()).and_then(|value| value.uint32_value(scope)) }

/// 通道的创建选项；数值为 `None` 时对应属性为 null。
struct Options<'s> { label: v8::Local<'s, v8::String>, protocol: v8::Local<'s, v8::String>, ordered: bool, negotiated: bool, id: Option<u16>, lifetime: Option<u16>, retransmits: Option<u16> }

/// 按 WebIDL 顺序读取选项；转换失败时异常已抛出。
fn read_options<'s>(scope: &mut v8::PinScope<'s, '_>, label: v8::Local<'s, v8::String>, value: v8::Local<'s, v8::Value>) -> Option<Options<'s>> {
    let dictionary = match webidl::dictionary_value(value, "RTCDataChannelInit", webidl::Context::argument("", 2)) {
        Ok(dictionary) => dictionary,
        Err(error) => { webidl::throw_error(scope, &error); return None; }
    };
    let mut options = Options { label, protocol: v8::String::empty(scope), ordered: true, negotiated: false, id: None, lifetime: None, retransmits: None };
    let Some(dictionary) = dictionary else { return Some(options) };
    for name in ["id", "maxPacketLifeTime", "maxRetransmits", "negotiated", "ordered", "protocol"] {
        let value = dictionary.get(scope, v8str(scope, name).into())?;
        if value.is_undefined() { continue; }
        match name {
            "negotiated" => options.negotiated = value.boolean_value(scope),
            "ordered" => options.ordered = value.boolean_value(scope),
            "protocol" => options.protocol = value.to_string(scope)?,
            _ => {
                let number = match webidl::UnsignedShort::convert(scope, value, webidl::Context::member("RTCDataChannelInit", name), &()) {
                    Ok(number) => number.0,
                    Err(error) => { webidl::throw_error(scope, &error); return None; }
                };
                *match name { "id" => &mut options.id, "maxPacketLifeTime" => &mut options.lifetime, _ => &mut options.retransmits } = Some(number);
            }
        }
    }
    Some(options)
}

/// `createDataChannel(label, options)`。
pub(super) fn create_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let peer = args.this();
    if !rtc_peer_connection_receiver_branded(scope, peer) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return; }
    let Some(label) = args.get(0).to_string(scope) else { return };
    let Some(mut options) = read_options(scope, label, args.get(1)) else { return };
    if is_closed(scope, peer) { throw_dom_exception_value(scope, "The RTCPeerConnection's signalingState is 'closed'.", "InvalidStateError"); return; }
    let problem = if options.lifetime.is_some() && options.retransmits.is_some() { Some("RTCDataChannel cannot have both max retransmits and max lifetime") }
        else if label.utf8_length(scope) > 65_535 { Some("RTCDataChannel label too long") }
        else if options.protocol.utf8_length(scope) > 65_535 { Some("RTCDataChannel protocol too long") }
        else if options.negotiated && options.id.is_none() { Some("RTCDataChannel must have id set if negotiated is true") }
        else if options.negotiated && options.id == Some(65_535) { Some("RTCDataChannel cannot have id > 65534") }
        else { None };
    if let Some(problem) = problem { throw_type_error(scope, problem); return; }
    // 未预先约定时编号由连接分配，传入的值不生效。
    if !options.negotiated { options.id = None; }
    let channels = object_list(scope, peer, CHANNELS);
    if let Some(id) = options.id && channels.iter().any(|channel| identifier(scope, *channel) == Some(id.into())) { throw_dom_exception_value(scope, "RTCDataChannel creation failed", "OperationError"); return; }
    let Some(channel) = build(scope, peer, &options, "connecting") else { return };
    set_private_value(scope, peer, RTC_PEER_CONNECTION_HAS_DATA_CHANNEL_SLOT, v8::Boolean::new(scope, true).into());
    rv.set(channel.into());
    // SCTP 接通过之后，编号在创建时就已确定。
    if transports::sctp(scope, peer).is_some_and(|sctp| transports::state(scope, sctp) != "connecting") {
        assign_identifier(scope, peer, channel);
        let _ = later(scope, peer, open_task, peer, 0);
    }
    negotiation::update_negotiation_needed(scope, peer);
}

/// 创建通道对象并登记到连接。
fn build<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, options: &Options<'s>, state: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    let channel = new_interface_object(scope, "RTCDataChannel")?;
    RtcDataChannelObjectDeclaration::new(options.label).initialize(scope, channel).ok()?;
    let number = |scope: &mut v8::PinScope<'s, '_>, value: Option<u16>| -> v8::Local<'s, v8::Value> { match value { Some(value) => v8::Integer::new(scope, value.into()).into(), None => v8::null(scope).into() } };
    let (id, lifetime, retransmits) = (number(scope, options.id), number(scope, options.lifetime), number(scope, options.retransmits));
    let (ordered, negotiated) = (v8::Boolean::new(scope, options.ordered), v8::Boolean::new(scope, options.negotiated));
    let global = scope.get_current_context().global(scope);
    add(scope, global, NEXT_STATISTICS_ID, 1.0);
    let statistics = format!("D{}", count(scope, global, NEXT_STATISTICS_ID));
    let statistics = v8_string(scope, &statistics)?;
    for (slot, value) in [
        (RTC_DATA_CHANNEL_ID_SLOT, id), (RTC_DATA_CHANNEL_MAX_PACKET_LIFETIME_SLOT, lifetime), (RTC_DATA_CHANNEL_MAX_RETRANSMITS_SLOT, retransmits),
        (RTC_DATA_CHANNEL_ORDERED_SLOT, ordered.into()), (RTC_DATA_CHANNEL_NEGOTIATED_SLOT, negotiated.into()), (RTC_DATA_CHANNEL_PROTOCOL_SLOT, options.protocol.into()),
        (RTC_DATA_CHANNEL_READY_STATE_SLOT, v8str(scope, state).into()), (OWNER, peer.into()), (STATISTICS_ID, statistics.into()),
    ] { set_private_value(scope, channel, slot, value); }
    let mut channels = object_list(scope, peer, CHANNELS);
    channels.push(channel);
    set_object_list(scope, peer, CHANNELS, &channels);
    Some(channel)
}

/// 分配未使用的最小编号：DTLS 服务端（发起方）用奇数，客户端用偶数。
fn assign_identifier<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, channel: v8::Local<'s, v8::Object>) {
    if identifier(scope, channel).is_some() { return; }
    let Some(offerer) = with_session(scope, peer, |session| session.offerer) else { return };
    let used = object_list(scope, peer, CHANNELS).into_iter().filter_map(|known| identifier(scope, known)).collect::<Vec<_>>();
    if let Some(id) = (u32::from(offerer)..65_535).step_by(2).find(|id| !used.contains(id)) { let id = v8::Integer::new_from_unsigned(scope, id).into(); set_private_value(scope, channel, RTC_DATA_CHANNEL_ID_SLOT, id); }
}

fn open_task<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if let Ok(peer) = v8::Local::<v8::Object>::try_from(args.data()) { open_pending(scope, peer); }
}

/// 打开本端等待中的通道，并在对端建立对应的通道；数据段尚未协商时不动。
pub(super) fn open_pending<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) {
    let Some(other) = link::partner(scope, peer) else { return };
    for target in [peer, other] { if !transports::sctp(scope, target).is_some_and(|sctp| transports::state(scope, sctp) == "connected") { return; } }
    for channel in object_list(scope, peer, CHANNELS) {
        if is_closed(scope, peer) || is_closed(scope, other) { return; }
        if ready_state(scope, channel) != "connecting" { continue; }
        assign_identifier(scope, peer, channel);
        set_string_slot(scope, channel, RTC_DATA_CHANNEL_READY_STATE_SLOT, "open");
        add(scope, peer, OPENED, 1.0);
        let Some(id) = identifier(scope, channel) else { continue };
        if get_private_value(scope, channel, RTC_DATA_CHANNEL_NEGOTIATED_SLOT).is_some_and(|value| value.is_true()) {
            // 双方约定的通道各自打开，编号相同的互为对端。
            let pair = object_list(scope, other, CHANNELS).into_iter().find(|known| identifier(scope, *known) == Some(id));
            if let Some(pair) = pair { join(scope, channel, pair); }
            notify(scope, channel, "open");
            continue;
        }
        // 先排入对端的交付任务：页面在 `open` 里立即发送的消息必须晚于对端的 `datachannel` 事件。
        if let Some(remote) = mirror(scope, other, channel) { join(scope, channel, remote); let _ = later(scope, other, announce, remote, 0); }
        notify(scope, channel, "open");
    }
}

fn join<'s>(scope: &mut v8::PinScope<'s, '_>, first: v8::Local<'s, v8::Object>, second: v8::Local<'s, v8::Object>) {
    set_private_value(scope, first, PAIR, second.into());
    set_private_value(scope, second, PAIR, first.into());
}

/// 在对端建立参数相同的通道。
fn mirror<'s>(scope: &mut v8::PinScope<'s, '_>, other: v8::Local<'s, v8::Object>, channel: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    let mut number = |slot: &str| get_private_value(scope, channel, slot).filter(|value| value.is_number()).and_then(|value| value.uint32_value(scope)).map(|value| value as u16);
    let (id, lifetime, retransmits) = (number(RTC_DATA_CHANNEL_ID_SLOT), number(RTC_DATA_CHANNEL_MAX_PACKET_LIFETIME_SLOT), number(RTC_DATA_CHANNEL_MAX_RETRANSMITS_SLOT));
    let label = get_private_value(scope, channel, RTC_DATA_CHANNEL_LABEL_SLOT)?.to_string(scope)?;
    let protocol = get_private_value(scope, channel, RTC_DATA_CHANNEL_PROTOCOL_SLOT)?.to_string(scope)?;
    let ordered = get_private_value(scope, channel, RTC_DATA_CHANNEL_ORDERED_SLOT).is_some_and(|value| value.is_true());
    let remote = build(scope, other, &Options { label, protocol, ordered, negotiated: false, id, lifetime, retransmits }, "open")?;
    add(scope, other, OPENED, 1.0);
    Some(remote)
}

/// 向页面交付对端建立的通道：先 `datachannel`，再在通道上派发 `open`。
fn announce<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(channel) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    let Some(peer) = get_private_object(scope, channel, OWNER) else { return };
    if is_closed(scope, peer) { return; }
    if let Some(event) = events::new_native_channel_event(scope, channel) { dispatch_simple_event_target_event(scope, peer, RTC_PEER_CONNECTION_LISTENERS_SLOT, "datachannel", event); }
    if ready_state(scope, channel) == "open" { notify(scope, channel, "open"); }
}

/// 取出二进制内容；不是缓冲区也不是 `Blob` 时返回 `None`，按文本发送。
fn binary<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<Vec<u8>> {
    let view = if let Ok(view) = v8::Local::<v8::ArrayBufferView>::try_from(value) { view } else if let Ok(buffer) = v8::Local::<v8::ArrayBuffer>::try_from(value) {
        v8::Uint8Array::new(scope, buffer, 0, buffer.byte_length())?.into()
    } else { return crate::blob::blob_bytes_from_object(scope, v8::Local::<v8::Object>::try_from(value).ok()?) };
    let mut bytes = vec![0; view.byte_length()];
    let written = view.copy_contents(&mut bytes);
    bytes.truncate(written);
    Some(bytes)
}

/// `send(data)`：计入缓冲量，稍后的任务里投递。
pub(super) fn send_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let channel = args.this();
    if !rtc_data_channel_receiver_branded(scope, channel) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return; }
    let (message, size): (v8::Local<v8::Value>, usize) = match binary(scope, args.get(0)) {
        Some(bytes) => { let size = bytes.len(); let Some(buffer) = crate::blob::array_buffer_from_bytes(scope, bytes) else { return }; (buffer.into(), size) }
        None => { let Some(text) = args.get(0).to_string(scope) else { return }; (text.into(), text.utf8_length(scope)) }
    };
    let Some(peer) = get_private_object(scope, channel, OWNER).filter(|_| ready_state(scope, channel) == "open") else { throw_dom_exception_value(scope, "RTCDataChannel.readyState is not 'open'", "InvalidStateError"); return };
    let size = size as f64;
    if transports::max_message_size(scope, peer).is_some_and(|limit| size > limit) { throw_type_error(scope, "Trying to send message larger than max-message-size"); return; }
    let queue = match get_private_value(scope, channel, QUEUE).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok()) {
        Some(queue) => queue,
        None => {
            let queue = v8::Map::new(scope);
            set_private_value(scope, channel, QUEUE, queue.into());
            let _ = later(scope, peer, deliver, channel, 0);
            queue
        }
    };
    let position = v8::Number::new(scope, queue.size() as f64);
    queue.set(scope, position.into(), message);
    add(scope, channel, RTC_DATA_CHANNEL_BUFFERED_AMOUNT_SLOT, size);
    add(scope, channel, TRAFFIC[0], size);
    add(scope, channel, TRAFFIC[1], 1.0);
}

/// 清空发送缓冲并把消息交给对端通道；关闭前发出的消息仍会送达。
fn deliver<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(channel) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    let Some(queue) = get_private_value(scope, channel, QUEUE).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok()) else { return };
    let (none, zero) = (v8::null(scope).into(), v8::Integer::new(scope, 0).into());
    set_private_value(scope, channel, QUEUE, none);
    let buffered = count(scope, channel, RTC_DATA_CHANNEL_BUFFERED_AMOUNT_SLOT);
    set_private_value(scope, channel, RTC_DATA_CHANNEL_BUFFERED_AMOUNT_SLOT, zero);
    let pair = get_private_object(scope, channel, PAIR);
    // 空消息不产生缓冲量，也就不会触发低水位事件。
    if ready_state(scope, channel) == "open" && buffered > count(scope, channel, LOW_THRESHOLD) { notify(scope, channel, "bufferedamountlow"); }
    let Some(pair) = pair else { return };
    for index in 0..queue.size() {
        if ready_state(scope, pair) != "open" { return; }
        let position = v8::Number::new(scope, index as f64);
        let Some(message) = queue.get(scope, position.into()) else { continue };
        receive(scope, pair, message);
    }
}

/// 在接收端派发 `message`；二进制内容按 `binaryType` 交付。
fn receive<'s>(scope: &mut v8::PinScope<'s, '_>, channel: v8::Local<'s, v8::Object>, message: v8::Local<'s, v8::Value>) {
    let mut data = message;
    let size = match v8::Local::<v8::ArrayBuffer>::try_from(message) {
        Ok(buffer) => {
            if slot_text(scope, channel, RTC_DATA_CHANNEL_BINARY_TYPE_SLOT) == "blob" {
                let bytes = binary(scope, message).unwrap_or_default();
                let Some(blob) = crate::blob::build_blob_object(scope, bytes, String::new()) else { return };
                data = blob.into();
            }
            buffer.byte_length()
        }
        Err(_) => message.to_string(scope).map_or(0, |text| text.utf8_length(scope)),
    };
    add(scope, channel, TRAFFIC[2], size as f64);
    add(scope, channel, TRAFFIC[3], 1.0);
    let (source, ports) = (v8::null(scope).into(), v8::Array::new(scope, 0));
    let Some(event) = construct_original_message_event(scope, "message", data, "", &[], source, ports) else { return };
    mark_event_trusted(scope, event);
    dispatch_simple_event_target_event(scope, channel, RTC_DATA_CHANNEL_LISTENERS_SLOT, "message", event);
}

/// `close()`：本端先进入 `closing`；对端随后 `closing`，双方再依次关闭。
pub(super) fn close_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let channel = args.this();
    if !rtc_data_channel_receiver_branded(scope, channel) { throw_type_error(scope, "Illegal invocation"); return; }
    if matches!(ready_state(scope, channel).as_str(), "closing" | "closed") { return; }
    set_string_slot(scope, channel, RTC_DATA_CHANNEL_READY_STATE_SLOT, "closing");
    let Some(peer) = get_private_object(scope, channel, OWNER) else { return };
    let _ = later(scope, peer, shut_down, channel, 0);
}

fn shut_down<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(channel) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    let pair = get_private_object(scope, channel, PAIR).filter(|pair| ready_state(scope, *pair) == "open");
    if let Some(pair) = pair {
        set_string_slot(scope, pair, RTC_DATA_CHANNEL_READY_STATE_SLOT, "closing");
        notify(scope, pair, "closing");
    }
    finish(scope, channel, false);
    if let Some(pair) = pair { finish(scope, pair, false); }
}

/// 进入 `closed` 并派发事件；`aborted` 表示对端断开，先派发 `error`。已关闭时不重复派发。
fn finish<'s>(scope: &mut v8::PinScope<'s, '_>, channel: v8::Local<'s, v8::Object>, aborted: bool) {
    if ready_state(scope, channel) == "closed" { return; }
    set_string_slot(scope, channel, RTC_DATA_CHANNEL_READY_STATE_SLOT, "closed");
    if let Some(peer) = get_private_object(scope, channel, OWNER) {
        if get_private_object(scope, channel, PAIR).is_some() { add(scope, peer, CLOSED, 1.0); }
        // 关闭的通道让出编号，也不再出现在统计里。
        let channels = object_list(scope, peer, CHANNELS).into_iter().filter(|known| !known.strict_equals(channel.into())).collect::<Vec<_>>();
        set_object_list(scope, peer, CHANNELS, &channels);
    }
    if aborted && let Some(error) = abort_error(scope) { fire_with(scope, channel, RTC_DATA_CHANNEL_LISTENERS_SLOT, "RTCErrorEvent", "error", &[("RTCErrorEvent::error", error.into())]); }
    notify(scope, channel, "close");
}

/// 对端断开时的 `RTCError`。
fn abort_error<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let error = new_interface_object(scope, "RTCError")?;
    crate::context_bootstrap::constructors::initialize_named_dom_exception(scope, error, "User-Initiated Abort, reason=Close called", "OperationError", "RTCError");
    let (detail, cause) = (v8str(scope, "sctp-failure").into(), v8::Integer::new(scope, 12).into());
    set_bulk_value(scope, error, "RTCError::errorDetail", detail);
    set_bulk_value(scope, error, "RTCError::sctpCauseCode", cause);
    Some(error)
}

/// 连接关闭或对端断开后，在稍后的任务里关闭全部通道。
pub(super) fn close_all<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, aborted: bool) {
    for channel in object_list(scope, peer, CHANNELS) {
        let flag = v8::Boolean::new(scope, aborted).into();
        set_private_value(scope, channel, ABORTED, flag);
        let _ = later(scope, peer, abandon, channel, 0);
    }
}

fn abandon<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(channel) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    let aborted = get_private_value(scope, channel, ABORTED).is_some_and(|value| value.is_true());
    if matches!(ready_state(scope, channel).as_str(), "connecting" | "open") {
        // 对端断开时，还没打开的通道继续等待。
        if aborted && ready_state(scope, channel) == "connecting" { return; }
        set_string_slot(scope, channel, RTC_DATA_CHANNEL_READY_STATE_SLOT, "closing");
        notify(scope, channel, "closing");
    }
    finish(scope, channel, aborted);
}

/// 数据通道的统计条目：编号与除公共字段外的 JSON 内容。
pub(super) fn statistics<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> Vec<(String, String)> {
    object_list(scope, peer, CHANNELS).into_iter().map(|channel| {
        let [sent, messages_sent, received, messages_received] = TRAFFIC.map(|slot| count(scope, channel, slot));
        let id = identifier(scope, channel).map_or_else(String::new, |id| format!(r#""dataChannelIdentifier":{id},"#));
        let mut text = |slot| serde_json::Value::from(slot_text(scope, channel, slot)).to_string();
        let (label, protocol, state) = (text(RTC_DATA_CHANNEL_LABEL_SLOT), text(RTC_DATA_CHANNEL_PROTOCOL_SLOT), text(RTC_DATA_CHANNEL_READY_STATE_SLOT));
        (slot_text(scope, channel, STATISTICS_ID), format!(r#""type":"data-channel","bytesReceived":{received},"bytesSent":{sent},{id}"label":{label},"messagesReceived":{messages_received},"messagesSent":{messages_sent},"protocol":{protocol},"state":{state}"#))
    }).collect()
}

/// `bufferedAmountLowThreshold`。
pub(super) fn low_threshold_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set_double(count(scope, args.this(), LOW_THRESHOLD));
}

/// 设置 `bufferedAmountLowThreshold`，按 `unsigned long` 转换。
pub(super) fn low_threshold_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(value) = args.get(0).uint32_value(scope) else { return };
    let value = v8::Integer::new_from_unsigned(scope, value).into();
    set_private_value(scope, args.this(), LOW_THRESHOLD, value);
}
