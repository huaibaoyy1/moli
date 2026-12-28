use super::*;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_object, get_private_value, set_private_value,
};
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

mod certificate;
mod configuration;
mod data_channel;
mod events;
mod gathering;
mod ice_candidate;
mod ice_candidate_parser;
mod link;
mod negotiation;
mod offer;
mod sdp;
mod session_description;
mod stats;
mod transceiver;
mod transports;
pub(in crate::context_bootstrap) use events::{
    rtc_data_channel_event_constructor_callback, rtc_peer_connection_ice_event_constructor_callback,
};
pub(in crate::context_bootstrap) use ice_candidate::rtc_ice_candidate_constructor_callback;
pub(in crate::context_bootstrap) use transceiver::{rtc_transceiver_direction_setter, rtc_transceiver_getter};
pub(in crate::context_bootstrap) use session_description::rtc_session_description_constructor_callback;
pub(in crate::context_bootstrap) use transports::{
    rtc_dtls_transport_ice_transport_getter, rtc_dtls_transport_state_getter, rtc_ice_transport_gathering_state_getter,
    rtc_ice_transport_state_getter, rtc_sctp_transport_max_message_size_getter, rtc_sctp_transport_state_getter,
    rtc_sctp_transport_transport_getter,
};

const RTC_PEER_CONNECTION_CONFIGURATION_SLOT: &str = "__moliRtcPeerConnectionConfiguration";
const RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT: &str = "__moliRtcPeerConnectionSignalingState";
const RTC_PEER_CONNECTION_ICE_GATHERING_STATE_SLOT: &str =
    "__moliRtcPeerConnectionIceGatheringState";
const RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT: &str =
    "__moliRtcPeerConnectionIceConnectionState";
const RTC_PEER_CONNECTION_CONNECTION_STATE_SLOT: &str = "__moliRtcPeerConnectionConnectionState";
const RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT: &str =
    "__moliRtcPeerConnectionCurrentLocalDescription";
const RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT: &str =
    "__moliRtcPeerConnectionPendingLocalDescription";
const RTC_PEER_CONNECTION_CURRENT_REMOTE_DESCRIPTION_SLOT: &str = "__moliRtcPeerConnectionCurrentRemoteDescription";
const RTC_PEER_CONNECTION_PENDING_REMOTE_DESCRIPTION_SLOT: &str = "__moliRtcPeerConnectionPendingRemoteDescription";
const RTC_PEER_CONNECTION_HAS_DATA_CHANNEL_SLOT: &str = "__moliRtcPeerConnectionHasDataChannel";
const RTC_PEER_CONNECTION_LISTENERS_SLOT: &str = "__moliRtcPeerConnectionListeners";

const RTC_DATA_CHANNEL_LABEL_SLOT: &str = "__moliRtcDataChannelLabel";
const RTC_DATA_CHANNEL_ORDERED_SLOT: &str = "__moliRtcDataChannelOrdered";
const RTC_DATA_CHANNEL_MAX_PACKET_LIFETIME_SLOT: &str = "__moliRtcDataChannelMaxPacketLifetime";
const RTC_DATA_CHANNEL_MAX_RETRANSMITS_SLOT: &str = "__moliRtcDataChannelMaxRetransmits";
const RTC_DATA_CHANNEL_PROTOCOL_SLOT: &str = "__moliRtcDataChannelProtocol";
const RTC_DATA_CHANNEL_NEGOTIATED_SLOT: &str = "__moliRtcDataChannelNegotiated";
const RTC_DATA_CHANNEL_ID_SLOT: &str = "__moliRtcDataChannelId";
const RTC_DATA_CHANNEL_READY_STATE_SLOT: &str = "__moliRtcDataChannelReadyState";
const RTC_DATA_CHANNEL_BUFFERED_AMOUNT_SLOT: &str = "__moliRtcDataChannelBufferedAmount";
const RTC_DATA_CHANNEL_BINARY_TYPE_SLOT: &str = "__moliRtcDataChannelBinaryType";
const RTC_DATA_CHANNEL_LISTENERS_SLOT: &str = "__moliRtcDataChannelListeners";

const RTC_PEER_CONNECTION_STATE_SLOTS: &[&str] = &[
    RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT,
    RTC_PEER_CONNECTION_ICE_GATHERING_STATE_SLOT,
    RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT,
    RTC_PEER_CONNECTION_CONNECTION_STATE_SLOT,
];

/// 描述属性读取的槽，按顺序取第一个非空的：`localDescription` 先看待定的，再看已生效的。
const RTC_PEER_CONNECTION_DESCRIPTION_SLOTS: &[&[&str]] = &[
    &[RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT],
    &[RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT],
    &[RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT],
    &[RTC_PEER_CONNECTION_PENDING_REMOTE_DESCRIPTION_SLOT, RTC_PEER_CONNECTION_CURRENT_REMOTE_DESCRIPTION_SLOT],
    &[RTC_PEER_CONNECTION_CURRENT_REMOTE_DESCRIPTION_SLOT],
    &[RTC_PEER_CONNECTION_PENDING_REMOTE_DESCRIPTION_SLOT],
];

const RTC_DATA_CHANNEL_VALUE_SLOTS: &[&str] = &[
    RTC_DATA_CHANNEL_LABEL_SLOT,
    RTC_DATA_CHANNEL_ORDERED_SLOT,
    RTC_DATA_CHANNEL_MAX_PACKET_LIFETIME_SLOT,
    RTC_DATA_CHANNEL_MAX_RETRANSMITS_SLOT,
    RTC_DATA_CHANNEL_PROTOCOL_SLOT,
    RTC_DATA_CHANNEL_NEGOTIATED_SLOT,
    RTC_DATA_CHANNEL_ID_SLOT,
    RTC_DATA_CHANNEL_READY_STATE_SLOT,
    RTC_DATA_CHANNEL_BUFFERED_AMOUNT_SLOT,
    RTC_DATA_CHANNEL_BINARY_TYPE_SLOT,
];

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::RTCPeerConnection)]
struct RtcPeerConnectionObjectDeclaration<'scope> {
    #[webapi(slot = RTC_PEER_CONNECTION_CONFIGURATION_SLOT)]
    configuration: v8::Local<'scope, v8::String>,
    #[webapi(slot = RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT)]
    signaling_state: v8::Local<'scope, v8::String>,
    #[webapi(slot = RTC_PEER_CONNECTION_ICE_GATHERING_STATE_SLOT)]
    ice_gathering_state: v8::Local<'scope, v8::String>,
    #[webapi(slot = RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT)]
    ice_connection_state: v8::Local<'scope, v8::String>,
    #[webapi(slot = RTC_PEER_CONNECTION_CONNECTION_STATE_SLOT)]
    connection_state: v8::Local<'scope, v8::String>,
    #[webapi(slot = RTC_PEER_CONNECTION_HAS_DATA_CHANNEL_SLOT, init = false)]
    has_data_channel: (),
    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = RTC_PEER_CONNECTION_LISTENERS_SLOT)]
    event_target_slot: (),
    #[webapi(slot = SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::RTCDataChannel)]
struct RtcDataChannelObjectDeclaration<'scope> {
    #[webapi(slot = RTC_DATA_CHANNEL_LABEL_SLOT)]
    label: v8::Local<'scope, v8::String>,
    #[webapi(slot = RTC_DATA_CHANNEL_ORDERED_SLOT, init = true)]
    ordered: (),
    #[webapi(slot = RTC_DATA_CHANNEL_MAX_PACKET_LIFETIME_SLOT, init = "null")]
    max_packet_lifetime: (),
    #[webapi(slot = RTC_DATA_CHANNEL_MAX_RETRANSMITS_SLOT, init = "null")]
    max_retransmits: (),
    #[webapi(slot = RTC_DATA_CHANNEL_PROTOCOL_SLOT, init = "")]
    protocol: (),
    #[webapi(slot = RTC_DATA_CHANNEL_NEGOTIATED_SLOT, init = false)]
    negotiated: (),
    #[webapi(slot = RTC_DATA_CHANNEL_ID_SLOT, init = "null")]
    id: (),
    #[webapi(slot = RTC_DATA_CHANNEL_READY_STATE_SLOT, init = string("connecting"))]
    ready_state: (),
    #[webapi(slot = RTC_DATA_CHANNEL_BUFFERED_AMOUNT_SLOT, init = 0)]
    buffered_amount: (),
    #[webapi(slot = RTC_DATA_CHANNEL_BINARY_TYPE_SLOT, init = string("arraybuffer"))]
    binary_type: (),
    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = RTC_DATA_CHANNEL_LISTENERS_SLOT)]
    event_target_slot: (),
    #[webapi(slot = SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct RtcSessionDescriptionInitDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    sdp: v8::Local<'scope, v8::String>,
    #[webapi(data_property, enumerable)]
    r#type: v8::Local<'scope, v8::String>,
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCPeerConnection, enumerable)]
struct RtcPeerConnectionPrototypeDeclaration {
    #[webapi(accessor_property = "localDescription", getter = rtc_peer_connection_description_getter, data = callback_data_index_value(scope, 0))]
    local_description: (),
    #[webapi(accessor_property = "currentLocalDescription", getter = rtc_peer_connection_description_getter, data = callback_data_index_value(scope, 1))]
    current_local_description: (),
    #[webapi(accessor_property = "pendingLocalDescription", getter = rtc_peer_connection_description_getter, data = callback_data_index_value(scope, 2))]
    pending_local_description: (),
    #[webapi(accessor_property = "remoteDescription", getter = rtc_peer_connection_description_getter, data = callback_data_index_value(scope, 3))]
    remote_description: (),
    #[webapi(accessor_property = "currentRemoteDescription", getter = rtc_peer_connection_description_getter, data = callback_data_index_value(scope, 4))]
    current_remote_description: (),
    #[webapi(accessor_property = "pendingRemoteDescription", getter = rtc_peer_connection_description_getter, data = callback_data_index_value(scope, 5))]
    pending_remote_description: (),

    #[webapi(accessor_property, getter = rtc_peer_connection_state_getter, data = callback_data_index_value(scope, 0))]
    signaling_state: (),
    #[webapi(accessor_property = "iceGatheringState", getter = rtc_peer_connection_state_getter, data = callback_data_index_value(scope, 1))]
    ice_gathering_state: (),
    #[webapi(accessor_property = "iceConnectionState", getter = rtc_peer_connection_state_getter, data = callback_data_index_value(scope, 2))]
    ice_connection_state: (),
    #[webapi(accessor_property = "connectionState", getter = rtc_peer_connection_state_getter, data = callback_data_index_value(scope, 3))]
    connection_state: (),
    #[webapi(accessor_property = "canTrickleIceCandidates", getter = rtc_peer_connection_can_trickle_getter)]
    can_trickle_ice_candidates: (),
    #[webapi(accessor_property = "onnegotiationneeded", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 2))]
    onnegotiationneeded: (),
    #[webapi(accessor_property = "onicecandidate", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 0))]
    onicecandidate: (),
    #[webapi(accessor_property = "onsignalingstatechange", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 3))]
    onsignalingstatechange: (),
    #[webapi(accessor_property = "oniceconnectionstatechange", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 4))]
    oniceconnectionstatechange: (),
    #[webapi(accessor_property = "onconnectionstatechange", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 5))]
    onconnectionstatechange: (),
    #[webapi(accessor_property = "onicegatheringstatechange", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 1))]
    onicegatheringstatechange: (),
    #[webapi(accessor_property = "onicecandidateerror", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 6))]
    onicecandidateerror: (),
    #[webapi(accessor_property = "ontrack", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 7))]
    ontrack: (),
    #[webapi(accessor_property = "sctp", getter = rtc_peer_connection_sctp_getter)]
    sctp: (),
    #[webapi(accessor_property = "ondatachannel", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 8))]
    ondatachannel: (),
    #[webapi(accessor_property = "onaddstream", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 9))]
    onaddstream: (),
    #[webapi(accessor_property = "onremovestream", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 10))]
    onremovestream: (),

    #[webapi(method = "addIceCandidate", length = 0, callback = negotiation::add_ice_candidate_callback, returns_promise)]
    add_ice_candidate: (),
    #[webapi(method = "addStream", length = 1, callback = transceiver::legacy_stream_callback, data = v8str(scope, "add"))]
    add_stream: (),
    #[webapi(method = "addTrack", length = 1, callback = transceiver::add_track_callback)]
    add_track: (),
    #[webapi(method = "addTransceiver", length = 1, callback = transceiver::add_transceiver_callback)]
    add_transceiver: (),
    #[webapi(method, length = 0, callback = rtc_peer_connection_close_callback)]
    close: (),
    #[webapi(method = "createAnswer", length = 0, callback = negotiation::create_answer_callback, returns_promise)]
    create_answer: (),
    #[webapi(method = "createDTMFSender", length = 1, callback = transceiver::create_dtmf_sender_callback)]
    create_dtmf_sender: (),
    #[webapi(method = "createDataChannel", length = 1, callback = data_channel::create_callback)]
    create_data_channel: (),
    #[webapi(method = "createOffer", length = 0, callback = negotiation::create_offer_callback, returns_promise)]
    create_offer: (),
    #[webapi(method = "getConfiguration", length = 0, callback = rtc_peer_connection_get_configuration_callback)]
    get_configuration: (),
    #[webapi(method = "getLocalStreams", length = 0, callback = transceiver::stream_list_callback, data = v8str(scope, "local"))]
    get_local_streams: (),
    #[webapi(method = "getReceivers", length = 0, callback = transceiver::list_callback, data = v8str(scope, "receiver"))]
    get_receivers: (),
    #[webapi(method = "getRemoteStreams", length = 0, callback = transceiver::stream_list_callback, data = v8str(scope, "remote"))]
    get_remote_streams: (),
    #[webapi(method = "getSenders", length = 0, callback = transceiver::list_callback, data = v8str(scope, "sender"))]
    get_senders: (),
    #[webapi(method = "getStats", length = 0, callback = stats::get_stats_callback, returns_promise)]
    get_stats: (),
    #[webapi(method = "getTransceivers", length = 0, callback = transceiver::list_callback, data = v8str(scope, ""))]
    get_transceivers: (),
    #[webapi(method = "removeStream", length = 1, callback = transceiver::legacy_stream_callback, data = v8str(scope, "remove"))]
    remove_stream: (),
    #[webapi(method = "removeTrack", length = 1, callback = transceiver::remove_track_callback)]
    remove_track: (),
    #[webapi(method = "restartIce", length = 0, callback = negotiation::restart_ice_callback)]
    restart_ice: (),
    #[webapi(method = "setConfiguration", length = 0, callback = negotiation::set_configuration_callback)]
    set_configuration: (),
    #[webapi(method = "setLocalDescription", length = 0, callback = negotiation::set_local_description_callback, returns_promise)]
    set_local_description: (),
    #[webapi(method = "setRemoteDescription", length = 1, callback = negotiation::set_remote_description_callback, returns_promise)]
    set_remote_description: (),
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCPeerConnection)]
struct RtcPeerConnectionConstructorDeclaration {
    #[webapi(static_method = "generateCertificate", enumerable, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "RTCPeerConnection::generateCertificate"), returns_promise)]
    generate_certificate: (),
    #[webapi(static_method = "cancelDiagnosticLogging", enumerable, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "RTCPeerConnection::cancelDiagnosticLogging"))]
    cancel_diagnostic_logging: (),
    #[webapi(static_method = "startDiagnosticLogging", enumerable, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "RTCPeerConnection::startDiagnosticLogging"))]
    start_diagnostic_logging: (),
    #[webapi(static_method = "stopDiagnosticLogging", enumerable, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "RTCPeerConnection::stopDiagnosticLogging"))]
    stop_diagnostic_logging: (),
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCRtpReceiver)]
struct RtcRtpReceiverConstructorDeclaration {
    #[webapi(static_method = "getCapabilities", enumerable, length = 1, callback = rtc_rtp_receiver_get_capabilities_callback)]
    get_capabilities: (),
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCDataChannel, enumerable)]
struct RtcDataChannelPrototypeDeclaration {
    #[webapi(accessor_property, getter = rtc_data_channel_value_getter, data = callback_data_index_value(scope, 0))]
    label: (),
    #[webapi(accessor_property, getter = rtc_data_channel_value_getter, data = callback_data_index_value(scope, 1))]
    ordered: (),
    #[webapi(accessor_property = "maxPacketLifeTime", getter = rtc_data_channel_value_getter, data = callback_data_index_value(scope, 2))]
    max_packet_lifetime: (),
    #[webapi(accessor_property = "maxRetransmits", getter = rtc_data_channel_value_getter, data = callback_data_index_value(scope, 3))]
    max_retransmits: (),
    #[webapi(accessor_property, getter = rtc_data_channel_value_getter, data = callback_data_index_value(scope, 4))]
    protocol: (),
    #[webapi(accessor_property, getter = rtc_data_channel_value_getter, data = callback_data_index_value(scope, 5))]
    negotiated: (),
    #[webapi(accessor_property, getter = rtc_data_channel_value_getter, data = callback_data_index_value(scope, 6))]
    id: (),
    #[webapi(accessor_property = "readyState", getter = rtc_data_channel_value_getter, data = callback_data_index_value(scope, 7))]
    ready_state: (),
    #[webapi(accessor_property = "bufferedAmount", getter = rtc_data_channel_value_getter, data = callback_data_index_value(scope, 8))]
    buffered_amount: (),
    #[webapi(accessor_property = "bufferedAmountLowThreshold", getter = data_channel::low_threshold_getter, setter = data_channel::low_threshold_setter)]
    buffered_amount_low_threshold: (),
    #[webapi(accessor_property = "onopen", getter = data_channel::handler_getter, setter = data_channel::handler_setter, data = callback_data_index_value(scope, 0))]
    onopen: (),
    #[webapi(accessor_property = "onbufferedamountlow", getter = data_channel::handler_getter, setter = data_channel::handler_setter, data = callback_data_index_value(scope, 1))]
    onbufferedamountlow: (),
    #[webapi(accessor_property = "onerror", getter = data_channel::handler_getter, setter = data_channel::handler_setter, data = callback_data_index_value(scope, 2))]
    onerror: (),
    #[webapi(accessor_property = "onclosing", getter = data_channel::handler_getter, setter = data_channel::handler_setter, data = callback_data_index_value(scope, 3))]
    onclosing: (),
    #[webapi(accessor_property = "onclose", getter = data_channel::handler_getter, setter = data_channel::handler_setter, data = callback_data_index_value(scope, 4))]
    onclose: (),
    #[webapi(accessor_property = "onmessage", getter = data_channel::handler_getter, setter = data_channel::handler_setter, data = callback_data_index_value(scope, 5))]
    onmessage: (),
    #[webapi(accessor_property = "binaryType", getter = rtc_data_channel_value_getter, setter = rtc_data_channel_binary_type_setter, data = callback_data_index_value(scope, 9))]
    binary_type: (),
    #[webapi(accessor_property, getter = rtc_data_channel_reliable_getter)]
    reliable: (),
    #[webapi(method, length = 0, callback = data_channel::close_callback)]
    close: (),
    #[webapi(method, length = 1, callback = data_channel::send_callback)]
    send: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCRtpReceiver, enumerable)]
struct RtcRtpReceiverPrototypeDeclaration {
    #[webapi(accessor_property = "track", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#track: (),
    #[webapi(accessor_property = "transport", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#transport: (),
    #[webapi(accessor_property = "rtcpTransport", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#rtcp_transport: (),
    #[webapi(accessor_property = "playoutDelayHint", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#playout_delay_hint: (),
    #[webapi(method = "createEncodedStreams", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#create_encoded_streams: (),
    #[webapi(method = "getContributingSources", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#get_contributing_sources: (),
    #[webapi(method = "getParameters", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#get_parameters: (),
    #[webapi(method = "getStats", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"), returns_promise)]
    r#get_stats: (),
    #[webapi(method = "getSynchronizationSources", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#get_synchronization_sources: (),
    #[webapi(accessor_property = "jitterBufferTarget", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#jitter_buffer_target: (),
    #[webapi(accessor_property = "transform", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCRtpReceiver"))]
    r#transform: (),
}

pub(in crate::context_bootstrap) fn install_webrtc_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "RTCPeerConnectionIceEvent" | "RTCDataChannelEvent" => {
            events::install_event_template_bindings(scope, template, interface_name)
        }
        "RTCIceCandidate" => {
            ice_candidate::install_ice_candidate_template_bindings(scope, template)
        }
        "RTCSessionDescription" => {
            session_description::install_session_description_template_bindings(scope, template)
        }
        "RTCPeerConnection" => {
            RtcPeerConnectionConstructorDeclaration::initialize_template(scope, template);
            RtcPeerConnectionPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCRtpReceiver" => {
            RtcRtpReceiverConstructorDeclaration::initialize_template(scope, template);
            RtcRtpReceiverPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCDataChannel" => {
            RtcDataChannelPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}

/// `sctp`：没有协商数据段时为 null。
fn rtc_peer_connection_sctp_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(transports::sctp(scope, args.this()).map_or_else(|| v8::null(scope).into(), Into::into));
}

/// `canTrickleIceCandidates`：没有远端描述时为 null，否则看对端是否声明 `trickle`。
fn rtc_peer_connection_can_trickle_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    match negotiation::current_sdp(scope, args.this(), false) {
        Some(sdp) => rv.set_bool(sdp.lines().any(|line| line.strip_prefix("a=ice-options:").is_some_and(|options| options.split(' ').any(|option| option == "trickle")))),
        None => rv.set_null(),
    }
}

/// 旧属性 `reliable`：没有限制重传次数和存活时间时为 true。
fn rtc_data_channel_reliable_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let limited = [RTC_DATA_CHANNEL_VALUE_SLOTS[2], RTC_DATA_CHANNEL_VALUE_SLOTS[3]].into_iter().any(|slot| get_private_value(scope, args.this(), slot).is_some_and(|value| value.is_number()));
    rv.set_bool(!limited);
}

pub(in crate::context_bootstrap) fn rtc_peer_connection_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(configuration) = configuration::parse(scope, args.get(0)).and_then(|json| v8_string(scope, &json)) else {
        return;
    };
    let declaration = RtcPeerConnectionObjectDeclaration {
        configuration,
        signaling_state: v8str(scope, "stable"),
        ice_gathering_state: v8str(scope, "new"),
        ice_connection_state: v8str(scope, "new"),
        connection_state: v8str(scope, "new"),
        has_data_channel: (),
        event_target_slot: (),
        ordered_handlers: (),
    };
    if declaration.initialize(scope, args.this()).is_err() {
        rv.set_undefined();
        return;
    }
    rv.set(args.this().into());
}

fn rtc_peer_connection_state_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(slot) = callback_data_item(
        scope,
        &args,
        RTC_PEER_CONNECTION_STATE_SLOTS,
        "RTCPeerConnection state slots",
    ) else {
        rv.set_undefined();
        return;
    };
    rv.set(
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

fn rtc_peer_connection_description_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(slots) = callback_data_item(
        scope,
        &args,
        RTC_PEER_CONNECTION_DESCRIPTION_SLOTS,
        "RTCPeerConnection description slots",
    ) else {
        rv.set_null();
        return;
    };
    let description = slots.iter().find_map(|slot| get_private_object(scope, args.this(), slot));
    rv.set(description.map_or_else(|| v8::null(scope).into(), Into::into));
}

fn rtc_peer_connection_get_configuration_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    // 每次返回新对象，与 Chrome 相同。
    let configuration = get_private_value(scope, args.this(), RTC_PEER_CONNECTION_CONFIGURATION_SLOT)
        .and_then(|value| v8::Local::<v8::String>::try_from(value).ok())
        .and_then(|json| v8::json::parse(scope, json));
    if let Some(configuration) = configuration { rv.set(configuration); }
}

fn rtc_peer_connection_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if is_closed(scope, args.this()) { return; }
    for (slot, state) in [
        (RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT, "closed"),
        (RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT, "closed"),
        (RTC_PEER_CONNECTION_CONNECTION_STATE_SLOT, "closed"),
    ] {
        set_string_slot(scope, args.this(), slot, state);
    }
    transceiver::stop_all(scope, args.this());
    link::close(scope, args.this());
    rv.set_undefined();
}

fn rtc_rtp_receiver_get_capabilities_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(kind) = args.get(0).to_string(scope) else {
        rv.set_null();
        return;
    };
    let source = match kind.to_rust_string_lossy(scope).as_str() {
        "audio" => RTC_AUDIO_CAPABILITIES_JSON,
        "video" => RTC_VIDEO_CAPABILITIES_JSON,
        _ => {
            rv.set_null();
            return;
        }
    };
    let value =
        v8::json::parse(scope, v8str(scope, source)).unwrap_or_else(|| v8::null(scope).into());
    rv.set(value);
}

/// 参数为 V8 作用域、调用参数和返回槽；复用接收端能力实现，直接传递其返回值与错误，不额外修改返回槽。
pub(in crate::context_bootstrap) fn rtc_rtp_sender_get_capabilities_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) {
    rtc_rtp_receiver_get_capabilities_callback(scope, args, rv);
}

fn rtc_data_channel_value_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(slot) = callback_data_item(
        scope,
        &args,
        RTC_DATA_CHANNEL_VALUE_SLOTS,
        "RTCDataChannel value slots",
    ) else {
        rv.set_undefined();
        return;
    };
    rv.set(
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

/// `binaryType`：非法枚举值静默忽略。
fn rtc_data_channel_binary_type_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(slot) = callback_data_item(scope, &args, RTC_DATA_CHANNEL_VALUE_SLOTS, "RTCDataChannel value slots") else { return };
    let Some(value) = args.get(0).to_string(scope) else { return };
    if matches!(value.to_rust_string_lossy(scope).as_str(), "blob" | "arraybuffer") {
        set_private_value(scope, args.this(), slot, value.into());
    }
}

fn set_string_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
    value: &'static str,
) {
    set_private_value(scope, object, slot, v8str(scope, value).into());
}

/// 私有槽里的文本；没有写入过或为 null 时为空串。
fn slot_text<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, slot: &str) -> String {
    get_private_value(scope, object, slot).filter(|value| value.is_string()).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default()
}

/// 连接是否已关闭。
fn is_closed<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>) -> bool { slot_text(scope, peer, RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT) == "closed" }

/// 在连接所属 Realm 排入一个内部任务，`data` 作为回调数据；窗口已销毁时返回 `false`。页面看不到计时器编号。
fn later<'s>(scope: &mut v8::PinScope<'s, '_>, peer: v8::Local<'s, v8::Object>, task: impl v8::MapFnTo<v8::FunctionCallback>, data: v8::Local<'s, v8::Object>, delay_ms: u64) -> bool {
    let Some(context) = peer.get_creation_context(scope) else { return false };
    let scope = &mut v8::ContextScope::new(scope, context);
    let Some(callback) = v8::Function::builder(task).data(data.into()).build(scope) else { return false };
    let Some(host) = context_host_ptr_from_global_bridge(scope) else { return false };
    unsafe { &mut *host }.queue_internal_task_after(scope, callback, delay_ms)
}

/// 派发一个受信的普通事件。
fn fire<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>, listeners: &'static str, event_type: &'static str) {
    let Some(event) = construct_original_event(scope, event_type) else { return };
    mark_event_trusted(scope, event);
    dispatch_simple_event_target_event(scope, target, listeners, event_type, event);
}

/// 派发带成员的受信事件；`members` 的键为“接口::属性”。
fn fire_with<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>, listeners: &'static str, interface: &'static str, event_type: &'static str, members: &[(&str, v8::Local<'s, v8::Value>)]) {
    let Some(event) = events::native_event(scope, interface, event_type, |scope, state| web_api_interfaces::initialize(scope, state, interface).is_ok()) else { return };
    for (key, value) in members { crate::context_bootstrap::bulk_surface::set_bulk_value(scope, event, key, *value); }
    dispatch_simple_event_target_event(scope, target, listeners, event_type, event);
}

/// 已兑现的 Promise。
fn resolved<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Value>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    resolver.resolve(scope, value)?;
    Some(resolver.get_promise(scope).into())
}

/// 收发端、传输对象与统计报告的方法；抛错时返回 `None`。
pub(in crate::context_bootstrap) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    match interface {
        "RTCStatsReport" => stats::call(scope, args, method),
        "RTCIceTransport" | "RTCDtlsTransport" => transports::call(scope, args, method),
        _ => transceiver::call(scope, args, method),
    }
}

fn rtc_peer_connection_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::RTCPeerConnection::is_instance(scope, receiver)
}

fn rtc_data_channel_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::RTCDataChannel::is_instance(scope, receiver)
}

const RTC_AUDIO_CAPABILITIES_JSON: &str = r#"{
  "codecs": [
    {"mimeType":"audio/opus","clockRate":48000,"channels":2,"sdpFmtpLine":"minptime=10;useinbandfec=1"},
    {"mimeType":"audio/red","clockRate":48000,"channels":2},
    {"mimeType":"audio/G722","clockRate":8000,"channels":1},
    {"mimeType":"audio/PCMU","clockRate":8000,"channels":1},
    {"mimeType":"audio/PCMA","clockRate":8000,"channels":1},
    {"mimeType":"audio/CN","clockRate":8000,"channels":1},
    {"mimeType":"audio/telephone-event","clockRate":48000,"channels":1},
    {"mimeType":"audio/telephone-event","clockRate":8000,"channels":1}
  ],
  "headerExtensions": [
    {"uri":"urn:ietf:params:rtp-hdrext:ssrc-audio-level"},
    {"uri":"http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time"},
    {"uri":"http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01"},
    {"uri":"urn:ietf:params:rtp-hdrext:sdes:mid"}
  ]
}"#;

const RTC_VIDEO_CAPABILITIES_JSON: &str = r#"{
  "codecs": [
    {"mimeType":"video/VP8","clockRate":90000},
    {"mimeType":"video/rtx","clockRate":90000},
    {"mimeType":"video/VP9","clockRate":90000,"sdpFmtpLine":"profile-id=0"},
    {"mimeType":"video/VP9","clockRate":90000,"sdpFmtpLine":"profile-id=2"},
    {"mimeType":"video/VP9","clockRate":90000,"sdpFmtpLine":"profile-id=1"},
    {"mimeType":"video/VP9","clockRate":90000,"sdpFmtpLine":"profile-id=3"},
    {"mimeType":"video/H264","clockRate":90000,"sdpFmtpLine":"level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=42001f"},
    {"mimeType":"video/H264","clockRate":90000,"sdpFmtpLine":"level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=42001f"},
    {"mimeType":"video/H264","clockRate":90000,"sdpFmtpLine":"level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=42e01f"},
    {"mimeType":"video/H264","clockRate":90000,"sdpFmtpLine":"level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=42e01f"},
    {"mimeType":"video/H264","clockRate":90000,"sdpFmtpLine":"level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=4d001f"},
    {"mimeType":"video/H264","clockRate":90000,"sdpFmtpLine":"level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=4d001f"},
    {"mimeType":"video/H264","clockRate":90000,"sdpFmtpLine":"level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=f4001f"},
    {"mimeType":"video/H264","clockRate":90000,"sdpFmtpLine":"level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=f4001f"},
    {"mimeType":"video/AV1","clockRate":90000,"sdpFmtpLine":"level-idx=5;profile=0;tier=0"},
    {"mimeType":"video/AV1","clockRate":90000,"sdpFmtpLine":"level-idx=5;profile=1;tier=0"},
    {"mimeType":"video/red","clockRate":90000},
    {"mimeType":"video/ulpfec","clockRate":90000},
    {"mimeType":"video/flexfec-03","clockRate":90000,"sdpFmtpLine":"repair-window=10000000"}
  ],
  "headerExtensions": [
    {"uri":"urn:ietf:params:rtp-hdrext:toffset"},
    {"uri":"http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time"},
    {"uri":"urn:3gpp:video-orientation"},
    {"uri":"http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01"},
    {"uri":"http://www.webrtc.org/experiments/rtp-hdrext/playout-delay"},
    {"uri":"http://www.webrtc.org/experiments/rtp-hdrext/video-content-type"},
    {"uri":"http://www.webrtc.org/experiments/rtp-hdrext/video-timing"},
    {"uri":"http://www.webrtc.org/experiments/rtp-hdrext/color-space"},
    {"uri":"urn:ietf:params:rtp-hdrext:sdes:mid"},
    {"uri":"urn:ietf:params:rtp-hdrext:sdes:rtp-stream-id"},
    {"uri":"urn:ietf:params:rtp-hdrext:sdes:repaired-rtp-stream-id"}
  ]
}"#;
