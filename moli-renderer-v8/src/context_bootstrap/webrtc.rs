use super::*;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_value, set_private_value,
};
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

mod events;
mod gathering;
mod ice_candidate;
mod ice_candidate_parser;
mod configuration;
mod offer;
mod transceiver;
mod session_description;
pub(in crate::context_bootstrap) use events::{
    rtc_data_channel_event_constructor_callback, rtc_peer_connection_ice_event_constructor_callback,
};
pub(in crate::context_bootstrap) use ice_candidate::rtc_ice_candidate_constructor_callback;
pub(in crate::context_bootstrap) use transceiver::{rtc_transceiver_direction_setter, rtc_transceiver_getter};
pub(in crate::context_bootstrap) use session_description::rtc_session_description_constructor_callback;

/// 页面是否已成功设置过远端描述。
const RTC_PEER_CONNECTION_HAS_REMOTE_SLOT: &str = "__moliRtcPeerConnectionHasRemote";
const RTC_PEER_CONNECTION_CONFIGURATION_SLOT: &str = "__moliRtcPeerConnectionConfiguration";
const RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT: &str = "__moliRtcPeerConnectionSignalingState";
const RTC_PEER_CONNECTION_ICE_GATHERING_STATE_SLOT: &str =
    "__moliRtcPeerConnectionIceGatheringState";
const RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT: &str =
    "__moliRtcPeerConnectionIceConnectionState";
const RTC_PEER_CONNECTION_CONNECTION_STATE_SLOT: &str = "__moliRtcPeerConnectionConnectionState";
const RTC_PEER_CONNECTION_LOCAL_DESCRIPTION_SLOT: &str = "__moliRtcPeerConnectionLocalDescription";
const RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT: &str =
    "__moliRtcPeerConnectionCurrentLocalDescription";
const RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT: &str =
    "__moliRtcPeerConnectionPendingLocalDescription";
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

const RTC_PEER_CONNECTION_DESCRIPTION_SLOTS: &[&str] = &[
    RTC_PEER_CONNECTION_LOCAL_DESCRIPTION_SLOT,
    RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT,
    RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT,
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
    #[webapi(slot = RTC_PEER_CONNECTION_LOCAL_DESCRIPTION_SLOT, init = "null")]
    local_description: (),
    #[webapi(slot = RTC_PEER_CONNECTION_CURRENT_LOCAL_DESCRIPTION_SLOT, init = "null")]
    current_local_description: (),
    #[webapi(slot = RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT, init = "null")]
    pending_local_description: (),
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
    #[webapi(accessor_property = "remoteDescription", getter = rtc_unimplemented_getter)]
    remote_description: (),
    #[webapi(accessor_property = "currentRemoteDescription", getter = rtc_unimplemented_getter)]
    current_remote_description: (),
    #[webapi(accessor_property = "pendingRemoteDescription", getter = rtc_unimplemented_getter)]
    pending_remote_description: (),

    #[webapi(accessor_property, getter = rtc_peer_connection_state_getter, data = callback_data_index_value(scope, 0))]
    signaling_state: (),
    #[webapi(accessor_property = "iceGatheringState", getter = rtc_peer_connection_state_getter, data = callback_data_index_value(scope, 1))]
    ice_gathering_state: (),
    #[webapi(accessor_property = "iceConnectionState", getter = rtc_peer_connection_state_getter, data = callback_data_index_value(scope, 2))]
    ice_connection_state: (),
    #[webapi(accessor_property = "connectionState", getter = rtc_peer_connection_state_getter, data = callback_data_index_value(scope, 3))]
    connection_state: (),
    #[webapi(accessor_property = "canTrickleIceCandidates", getter = rtc_unimplemented_getter)]
    can_trickle_ice_candidates: (),
    #[webapi(accessor_property = "onnegotiationneeded", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCPeerConnection"))]
    onnegotiationneeded: (),
    #[webapi(accessor_property = "onicecandidate", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 0))]
    onicecandidate: (),
    #[webapi(accessor_property = "onsignalingstatechange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCPeerConnection"))]
    onsignalingstatechange: (),
    #[webapi(accessor_property = "oniceconnectionstatechange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCPeerConnection"))]
    oniceconnectionstatechange: (),
    #[webapi(accessor_property = "onconnectionstatechange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCPeerConnection"))]
    onconnectionstatechange: (),
    #[webapi(accessor_property = "onicegatheringstatechange", getter = gathering::handler_getter, setter = gathering::handler_setter, data = callback_data_index_value(scope, 1))]
    onicegatheringstatechange: (),
    #[webapi(accessor_property = "onicecandidateerror", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCPeerConnection"))]
    onicecandidateerror: (),
    #[webapi(accessor_property = "ontrack", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCPeerConnection"))]
    ontrack: (),
    #[webapi(accessor_property = "sctp", getter = rtc_unimplemented_getter)]
    sctp: (),
    #[webapi(accessor_property = "ondatachannel", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCPeerConnection"))]
    ondatachannel: (),
    #[webapi(accessor_property = "onaddstream", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCPeerConnection"))]
    onaddstream: (),
    #[webapi(accessor_property = "onremovestream", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCPeerConnection"))]
    onremovestream: (),

    #[webapi(method = "addIceCandidate", length = 0, callback = rtc_add_ice_candidate_callback, returns_promise)]
    add_ice_candidate: (),
    #[webapi(method = "addStream", length = 1, callback = rtc_unimplemented_method)]
    add_stream: (),
    #[webapi(method = "addTrack", length = 1, callback = rtc_unimplemented_method)]
    add_track: (),
    #[webapi(method = "addTransceiver", length = 1, callback = transceiver::add_transceiver_callback)]
    add_transceiver: (),
    #[webapi(method, length = 0, callback = rtc_peer_connection_close_callback)]
    close: (),
    #[webapi(method = "createAnswer", length = 0, callback = rtc_unimplemented_method, returns_promise)]
    create_answer: (),
    #[webapi(method = "createDTMFSender", length = 1, callback = rtc_unimplemented_method)]
    create_dtmf_sender: (),
    #[webapi(method = "createDataChannel", length = 1, callback = rtc_peer_connection_create_data_channel_callback)]
    create_data_channel: (),
    #[webapi(method = "createOffer", length = 0, callback = rtc_peer_connection_create_offer_callback, returns_promise)]
    create_offer: (),
    #[webapi(method = "getConfiguration", length = 0, callback = rtc_peer_connection_get_configuration_callback)]
    get_configuration: (),
    #[webapi(method = "getLocalStreams", length = 0, callback = rtc_unimplemented_method)]
    get_local_streams: (),
    #[webapi(method = "getReceivers", length = 0, callback = transceiver::list_callback, data = v8str(scope, "receiver"))]
    get_receivers: (),
    #[webapi(method = "getRemoteStreams", length = 0, callback = rtc_unimplemented_method)]
    get_remote_streams: (),
    #[webapi(method = "getSenders", length = 0, callback = transceiver::list_callback, data = v8str(scope, "sender"))]
    get_senders: (),
    #[webapi(method = "getStats", length = 0, callback = rtc_unimplemented_method, returns_promise)]
    get_stats: (),
    #[webapi(method = "getTransceivers", length = 0, callback = transceiver::list_callback, data = v8str(scope, ""))]
    get_transceivers: (),
    #[webapi(method = "removeStream", length = 1, callback = rtc_unimplemented_method)]
    remove_stream: (),
    #[webapi(method = "removeTrack", length = 1, callback = rtc_unimplemented_method)]
    remove_track: (),
    #[webapi(method = "restartIce", length = 0, callback = rtc_unimplemented_method)]
    restart_ice: (),
    #[webapi(method = "setConfiguration", length = 0, callback = rtc_unimplemented_method)]
    set_configuration: (),
    #[webapi(method = "setLocalDescription", length = 0, callback = rtc_peer_connection_set_local_description_callback, returns_promise)]
    set_local_description: (),
    #[webapi(method = "setRemoteDescription", length = 1, callback = rtc_set_remote_description_callback, returns_promise)]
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
    #[webapi(accessor_property = "bufferedAmountLowThreshold", getter = rtc_low_threshold_getter, setter = rtc_low_threshold_setter)]
    buffered_amount_low_threshold: (),
    #[webapi(accessor_property = "onopen", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCDataChannel"))]
    onopen: (),
    #[webapi(accessor_property = "onbufferedamountlow", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCDataChannel"))]
    onbufferedamountlow: (),
    #[webapi(accessor_property = "onerror", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCDataChannel"))]
    onerror: (),
    #[webapi(accessor_property = "onclosing", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCDataChannel"))]
    onclosing: (),
    #[webapi(accessor_property = "onclose", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCDataChannel"))]
    onclose: (),
    #[webapi(accessor_property = "onmessage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCDataChannel"))]
    onmessage: (),
    #[webapi(accessor_property = "binaryType", getter = rtc_data_channel_value_getter, setter = rtc_data_channel_binary_type_setter, data = callback_data_index_value(scope, 9))]
    binary_type: (),
    #[webapi(accessor_property, getter = rtc_data_channel_reliable_getter)]
    reliable: (),
    #[webapi(method, length = 0, callback = rtc_data_channel_close_callback)]
    close: (),
    #[webapi(method, length = 1, callback = rtc_data_channel_send_callback)]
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

fn rtc_unimplemented_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let valid = web_api_interfaces::RTCPeerConnection::is_instance(scope, args.this())
        || web_api_interfaces::RTCDataChannel::is_instance(scope, args.this());
    if !valid {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    // 尚未协商，Chrome 中这些只读属性都是 null。
    rv.set_null();
}

const RTC_LOW_THRESHOLD_SLOT: &str = "__moliRtcBufferedAmountLowThreshold";

fn rtc_low_threshold_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    match get_private_value(scope, args.this(), RTC_LOW_THRESHOLD_SLOT) { Some(value) => rv.set(value), None => rv.set_uint32(0) }
}

fn rtc_low_threshold_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(value) = args.get(0).uint32_value(scope) else { return };
    let value = v8::Integer::new_from_unsigned(scope, value).into();
    set_private_value(scope, args.this(), RTC_LOW_THRESHOLD_SLOT, value);
}

/// 旧属性 `reliable`：没有限制重传次数和存活时间时为 true。
fn rtc_data_channel_reliable_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let limited = [RTC_DATA_CHANNEL_VALUE_SLOTS[2], RTC_DATA_CHANNEL_VALUE_SLOTS[3]].into_iter().any(|slot| get_private_value(scope, args.this(), slot).is_some_and(|value| value.is_number()));
    rv.set_bool(!limited);
}

/// `setRemoteDescription()`：只记下“已有远端描述”，不解析 SDP，也不访问网络。
///
/// shortcut: `remoteDescription` 仍为 null、信令状态不变；补全应答一侧的模拟时改为保存描述。
fn rtc_set_remote_description_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Err(error) = webidl::dictionary_value(args.get(0), "RTCSessionDescriptionInit", webidl::Context::argument("", 1)) { webidl::throw_error(scope, &error); return; }
    set_private_value(scope, args.this(), RTC_PEER_CONNECTION_HAS_REMOTE_SLOT, v8::Boolean::new(scope, true).into());
}

/// `addIceCandidate()`：没有远端描述时与 Chrome 一样拒绝；有远端描述时接受候选，不发起连接。
fn rtc_add_ice_candidate_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Err(error) = webidl::dictionary_value(args.get(0), "RTCIceCandidateInit", webidl::Context::argument("", 1)) { webidl::throw_error(scope, &error); return; }
    let message = if gathering::is_closed(scope, args.this()) { "The RTCPeerConnection's signalingState is 'closed'." }
        else if get_private_value(scope, args.this(), RTC_PEER_CONNECTION_HAS_REMOTE_SLOT).is_some_and(|value| value.is_true()) { return }
        else { "The remote description was null" };
    crate::context_bootstrap::throw_dom_exception_value(scope, message, "InvalidStateError");
}

fn rtc_unimplemented_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let valid = web_api_interfaces::RTCPeerConnection::is_instance(scope, args.this())
        || web_api_interfaces::RTCDataChannel::is_instance(scope, args.this());
    if !valid {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(v8::undefined(scope).into());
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
        local_description: (),
        current_local_description: (),
        pending_local_description: (),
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
    let Some(slot) = callback_data_item(
        scope,
        &args,
        RTC_PEER_CONNECTION_DESCRIPTION_SLOTS,
        "RTCPeerConnection description slots",
    ) else {
        rv.set_null();
        return;
    };
    rv.set(get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::null(scope).into()));
}

fn rtc_peer_connection_create_data_channel_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if args.length() == 0 {
        throw_type_error(
            scope,
            "Failed to execute 'createDataChannel' on 'RTCPeerConnection': 1 argument required, but only 0 present.",
        );
        return;
    }
    let Some(label) = args.get(0).to_string(scope) else {
        return;
    };
    let Some(channel) = build_rtc_data_channel(scope, label) else {
        rv.set_undefined();
        return;
    };
    set_private_value(
        scope,
        args.this(),
        RTC_PEER_CONNECTION_HAS_DATA_CHANNEL_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    rv.set(channel.into());
}

fn rtc_peer_connection_create_offer_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let options = v8::Local::<v8::Object>::try_from(args.get(0)).ok();
    let audio = options
        .and_then(|options| options.get(scope, v8str(scope, "offerToReceiveAudio").into()))
        .is_some_and(|value| value.boolean_value(scope));
    let video = options
        .and_then(|options| options.get(scope, v8str(scope, "offerToReceiveVideo").into()))
        .is_some_and(|value| value.boolean_value(scope));
    let data = get_private_value(
        scope,
        args.this(),
        RTC_PEER_CONNECTION_HAS_DATA_CHANNEL_SLOT,
    )
    .is_some_and(|value| value.boolean_value(scope));
    if gathering::is_closed(scope, args.this()) {
        let error = new_dom_exception_value(scope, "Failed to execute 'createOffer' on 'RTCPeerConnection': The RTCPeerConnection's signalingState is 'closed'.", "InvalidStateError");
        set_rejected_promise(scope, &mut rv, error);
        return;
    }
    let sdp = transceiver::create_offer(scope, args.this(), audio, video, data);
    let Some(sdp) = sdp.and_then(|sdp| v8_string(scope, &sdp)) else {
        let error = new_dom_exception_value(scope, "Failed to create the offer.", "OperationError");
        set_rejected_promise(scope, &mut rv, error);
        return;
    };
    let offer = RtcSessionDescriptionInitDeclaration::new(sdp, v8str(scope, "offer"))
        .bind(scope)
        .expect("RTC offer declaration should bind");
    set_resolved_promise(scope, &mut rv, offer.into());
}

/// 保存本地描述并启动所属Realm的有限候选轮次；scope/args为WebIDL调用，rv为Promise；关闭时拒绝InvalidStateError，排队失败拒绝OperationError；不承诺网络传输。
fn rtc_peer_connection_set_local_description_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_peer_connection_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if gathering::is_closed(scope, args.this()) {
        crate::context_bootstrap::throw_dom_exception_value(scope, "The RTCPeerConnection's signalingState is 'closed'.", "InvalidStateError");
        return;
    }
    let description = match webidl::dictionary_value(args.get(0), "RTCSessionDescriptionInit", webidl::Context::argument("", 1)) {
        Ok(Some(description)) => description,
        // 不带参数时由浏览器生成 offer。
        Ok(None) => {
            let data = get_private_value(scope, args.this(), RTC_PEER_CONNECTION_HAS_DATA_CHANNEL_SLOT).is_some_and(|value| value.boolean_value(scope));
            let Some(sdp) = transceiver::create_offer(scope, args.this(), false, false, data).and_then(|sdp| v8_string(scope, &sdp)) else { return };
            RtcSessionDescriptionInitDeclaration::new(sdp, v8str(scope, "offer")).bind(scope).expect("RTC offer declaration should bind")
        }
        Err(error) => { webidl::throw_error(scope, &error); return; }
    };
    let Some(kind) = description.get(scope, v8str(scope, "type").into()) else { return };
    if !kind.is_undefined() {
        let Some(kind) = kind.to_string(scope).map(|kind| kind.to_rust_string_lossy(scope)) else { return };
        if !matches!(kind.as_str(), "offer" | "pranswer" | "answer" | "rollback") {
            throw_type_error(scope, &format!("Failed to read the 'type' property from 'RTCSessionDescriptionInit': The provided value '{kind}' is not a valid enum value of type RTCSdpType."));
            return;
        }
    }
    // 保存为新的 RTCSessionDescription，页面之后改动传入对象不影响连接。
    let Some(description) = session_description::copy_description(scope, description) else { return; };
    let sdp = session_description::description_sdp(scope, description);
    if transceiver::apply_local_description(scope, args.this(), &sdp).is_none() { tracing::warn!("RTC local description state was not updated"); }
    set_private_value(
        scope,
        args.this(),
        RTC_PEER_CONNECTION_LOCAL_DESCRIPTION_SLOT,
        description.into(),
    );
    set_private_value(
        scope,
        args.this(),
        RTC_PEER_CONNECTION_PENDING_LOCAL_DESCRIPTION_SLOT,
        description.into(),
    );
    set_string_slot(
        scope,
        args.this(),
        RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT,
        "have-local-offer",
    );
    if !gathering::start(scope, args.this(), description) {
        let error = new_dom_exception_value(scope, "ICE gathering owner is unavailable.", "OperationError");
        set_rejected_promise(scope, &mut rv, error);
        return;
    }
    set_resolved_promise(scope, &mut rv, v8::undefined(scope).into());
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
    for (slot, state) in [
        (RTC_PEER_CONNECTION_SIGNALING_STATE_SLOT, "closed"),
        (RTC_PEER_CONNECTION_ICE_CONNECTION_STATE_SLOT, "closed"),
        (RTC_PEER_CONNECTION_CONNECTION_STATE_SLOT, "closed"),
    ] {
        set_string_slot(scope, args.this(), slot, state);
    }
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

pub(in crate::context_bootstrap) fn rtc_dtls_transport_ice_transport_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::RTCDtlsTransport::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set_null();
}

pub(in crate::context_bootstrap) fn rtc_dtls_transport_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::RTCDtlsTransport::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8str(scope, "new").into());
}

pub(in crate::context_bootstrap) fn rtc_ice_transport_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::RTCIceTransport::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8str(scope, "new").into());
}

/// 参数为 V8 作用域、调用参数和返回槽；复用状态 getter 的结果及品牌校验，非法接收者抛出 TypeError。
pub(in crate::context_bootstrap) fn rtc_ice_transport_gathering_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) {
    rtc_ice_transport_state_getter(scope, args, rv);
}

pub(in crate::context_bootstrap) fn rtc_sctp_transport_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::RTCSctpTransport::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8str(scope, "new").into());
}

pub(in crate::context_bootstrap) fn rtc_sctp_transport_transport_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::RTCSctpTransport::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set_null();
}

pub(in crate::context_bootstrap) fn rtc_sctp_transport_max_message_size_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::RTCSctpTransport::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8::Integer::new(scope, 262_144).into());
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

fn rtc_data_channel_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    set_string_slot(
        scope,
        args.this(),
        RTC_DATA_CHANNEL_READY_STATE_SLOT,
        "closed",
    );
    rv.set_undefined();
}

fn rtc_data_channel_send_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !rtc_data_channel_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_undefined();
}

fn build_rtc_data_channel<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    label: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = global_constructor_prototype(scope, "RTCDataChannel")?;
    let channel = v8::Object::new(scope);
    if channel.set_prototype(scope, prototype.into()) != Some(true) {
        return None;
    }
    RtcDataChannelObjectDeclaration::new(label)
        .initialize(scope, channel)
        .ok()?;
    Some(channel)
}

fn set_string_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
    value: &'static str,
) {
    set_private_value(scope, object, slot, v8str(scope, value).into());
}

fn set_resolved_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    value: v8::Local<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set_undefined();
        return;
    };
    let promise = resolver.get_promise(scope);
    let _ = resolver.resolve(scope, value);
    rv.set(promise.into());
}

fn set_rejected_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    reason: v8::Local<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set_undefined();
        return;
    };
    let promise = resolver.get_promise(scope);
    let _ = resolver.reject(scope, reason);
    rv.set(promise.into());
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
