use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceSoftNavigation)]
struct PerformanceSoftNavigationSurfaceDeclaration {
    #[webapi(accessor_property, name = "navigationType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceSoftNavigation"), enumerable)]
    navigation_type: (),
    #[webapi(accessor_property, name = "interactionId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceSoftNavigation"), enumerable)]
    interaction_id: (),
    #[webapi(method, name = "getLargestInteractionContentfulPaint", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PerformanceSoftNavigation"), enumerable)]
    get_largest_interaction_contentful_paint: (),
    #[webapi(accessor_property, name = "paintTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceSoftNavigation"), enumerable)]
    paint_time: (),
    #[webapi(accessor_property, name = "presentationTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceSoftNavigation"), enumerable)]
    presentation_time: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceTimingConfidence)]
struct PerformanceTimingConfidenceSurfaceDeclaration {
    #[webapi(accessor_property, name = "randomizedTriggerRate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceTimingConfidence"), enumerable)]
    randomized_trigger_rate: (),
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceTimingConfidence"), enumerable)]
    value: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::performance_runtime::timing_confidence_to_json_callback, enumerable)]
    to_json: (),
}

use crate::context_bootstrap::feature_policy_profile::{allowed_features as feature_policy_allowed_features_callback, all_features as feature_policy_features_callback, allows_feature as feature_policy_allows_callback, get_allowlist as feature_policy_get_allowlist_callback};
#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PermissionsPolicy)]
struct PermissionsPolicySurfaceDeclaration {
    #[webapi(method, name = "allowedFeatures", length = 0, callback = feature_policy_allowed_features_callback, enumerable)]
    allowed_features: (),
    #[webapi(method, name = "allowsFeature", length = 1, callback = feature_policy_allows_callback, enumerable)]
    allows_feature: (),
    #[webapi(method, name = "features", length = 0, callback = feature_policy_features_callback, enumerable)]
    features: (),
    #[webapi(method, name = "getAllowlistForFeature", length = 1, callback = feature_policy_get_allowlist_callback, enumerable)]
    get_allowlist_for_feature: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PictureInPictureWindow)]
struct PictureInPictureWindowSurfaceDeclaration {
    #[webapi(accessor_property, name = "width", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PictureInPictureWindow"), enumerable)]
    width: (),
    #[webapi(accessor_property, name = "height", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PictureInPictureWindow"), enumerable)]
    height: (),
    #[webapi(accessor_property, name = "onresize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PictureInPictureWindow"), enumerable)]
    onresize: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Presentation)]
struct PresentationSurfaceDeclaration {
    #[webapi(accessor_property, name = "defaultRequest", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "Presentation::defaultRequest"), enumerable)]
    default_request: (),
    #[webapi(accessor_property, name = "receiver", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Presentation::receiver"), enumerable)]
    receiver: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PresentationAvailability)]
struct PresentationAvailabilitySurfaceDeclaration {
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PresentationAvailability"), enumerable)]
    value: (),
    #[webapi(accessor_property, name = "onchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PresentationAvailability"), enumerable)]
    onchange: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PresentationConnection)]
struct PresentationConnectionSurfaceDeclaration {
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "url", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    url: (),
    #[webapi(accessor_property, name = "state", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    state: (),
    #[webapi(accessor_property, name = "onconnect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    onconnect: (),
    #[webapi(accessor_property, name = "onclose", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    onclose: (),
    #[webapi(accessor_property, name = "onterminate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    onterminate: (),
    #[webapi(accessor_property, name = "binaryType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    binary_type: (),
    #[webapi(accessor_property, name = "onmessage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    onmessage: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    close: (),
    #[webapi(method, name = "send", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    send: (),
    #[webapi(method, name = "terminate", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PresentationConnection"), enumerable)]
    terminate: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PresentationConnectionAvailableEvent)]
struct PresentationConnectionAvailableEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "connection", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PresentationConnectionAvailableEvent"), enumerable)]
    connection: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PresentationConnectionCloseEvent)]
struct PresentationConnectionCloseEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "reason", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PresentationConnectionCloseEvent"), enumerable)]
    reason: (),
    #[webapi(accessor_property, name = "message", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PresentationConnectionCloseEvent"), enumerable)]
    message: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PresentationConnectionList)]
struct PresentationConnectionListSurfaceDeclaration {
    #[webapi(accessor_property, name = "connections", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PresentationConnectionList"), enumerable)]
    connections: (),
    #[webapi(accessor_property, name = "onconnectionavailable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PresentationConnectionList"), enumerable)]
    onconnectionavailable: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PresentationReceiver)]
struct PresentationReceiverSurfaceDeclaration {
    #[webapi(accessor_property, name = "connectionList", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PresentationReceiver"), enumerable, returns_promise)]
    connection_list: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PresentationRequest)]
struct PresentationRequestSurfaceDeclaration {
    #[webapi(accessor_property, name = "onconnectionavailable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PresentationRequest"), enumerable)]
    onconnectionavailable: (),
    #[webapi(method, name = "getAvailability", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PresentationRequest"), enumerable, returns_promise)]
    get_availability: (),
    #[webapi(method, name = "reconnect", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PresentationRequest"), enumerable, returns_promise)]
    reconnect: (),
    #[webapi(method, name = "start", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PresentationRequest"), enumerable, returns_promise)]
    start: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PressureRecord)]
struct PressureRecordSurfaceDeclaration {
    #[webapi(accessor_property, name = "source", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PressureRecord"), enumerable)]
    source: (),
    #[webapi(accessor_property, name = "state", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PressureRecord"), enumerable)]
    state: (),
    #[webapi(accessor_property, name = "time", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PressureRecord"), enumerable)]
    time: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PressureRecord"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Profiler)]
struct ProfilerSurfaceDeclaration {
    #[webapi(accessor_property, name = "sampleInterval", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Profiler"), enumerable)]
    sample_interval: (),
    #[webapi(accessor_property, name = "stopped", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Profiler"), enumerable)]
    stopped: (),
    #[webapi(method, name = "stop", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Profiler"), enumerable, returns_promise)]
    stop: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ProtectedAudience)]
struct ProtectedAudienceSurfaceDeclaration {
    #[webapi(method, name = "queryFeatureSupport", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ProtectedAudience"), enumerable)]
    query_feature_support: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PublicKeyCredential)]
struct PublicKeyCredentialSurfaceDeclaration {
    #[webapi(accessor_property, name = "rawId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PublicKeyCredential::rawId"), enumerable)]
    raw_id: (),
    #[webapi(accessor_property, name = "response", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PublicKeyCredential::response"), enumerable)]
    response: (),
    #[webapi(accessor_property, name = "authenticatorAttachment", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PublicKeyCredential::authenticatorAttachment"), enumerable)]
    authenticator_attachment: (),
    #[webapi(method, name = "getClientExtensionResults", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::getClientExtensionResults"), enumerable)]
    get_client_extension_results: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::toJSON"), enumerable)]
    to_json: (),
    #[webapi(static_method, name = "getClientCapabilities", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::getClientCapabilities"), enumerable, returns_promise)]
    get_client_capabilities: (),
    #[webapi(static_method, name = "isConditionalMediationAvailable", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::isConditionalMediationAvailable"), enumerable, returns_promise)]
    is_conditional_mediation_available: (),
    #[webapi(static_method, name = "isUserVerifyingPlatformAuthenticatorAvailable", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::isUserVerifyingPlatformAuthenticatorAvailable"), enumerable, returns_promise)]
    is_user_verifying_platform_authenticator_available: (),
    #[webapi(static_method, name = "parseCreationOptionsFromJSON", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::parseCreationOptionsFromJSON"), enumerable)]
    parse_creation_options_from_json: (),
    #[webapi(static_method, name = "parseRequestOptionsFromJSON", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::parseRequestOptionsFromJSON"), enumerable)]
    parse_request_options_from_json: (),
    #[webapi(static_method, name = "signalAllAcceptedCredentials", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::signalAllAcceptedCredentials"), enumerable, returns_promise)]
    signal_all_accepted_credentials: (),
    #[webapi(static_method, name = "signalCurrentUserDetails", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::signalCurrentUserDetails"), enumerable, returns_promise)]
    signal_current_user_details: (),
    #[webapi(static_method, name = "signalUnknownCredential", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "PublicKeyCredential::signalUnknownCredential"), enumerable, returns_promise)]
    signal_unknown_credential: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCCertificate)]
struct RTCCertificateSurfaceDeclaration {
    #[webapi(accessor_property, name = "expires", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCCertificate"), enumerable)]
    expires: (),
    #[webapi(method, name = "getFingerprints", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCCertificate"), enumerable)]
    get_fingerprints: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCDTMFSender)]
struct RTCDTMFSenderSurfaceDeclaration {
    #[webapi(accessor_property, name = "ontonechange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCDTMFSender"), enumerable)]
    ontonechange: (),
    #[webapi(accessor_property, name = "canInsertDTMF", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCDTMFSender"), enumerable)]
    can_insert_dtmf: (),
    #[webapi(accessor_property, name = "toneBuffer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCDTMFSender"), enumerable)]
    tone_buffer: (),
    #[webapi(method, name = "insertDTMF", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCDTMFSender"), enumerable)]
    insert_dtmf: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCDTMFToneChangeEvent)]
struct RTCDTMFToneChangeEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "tone", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCDTMFToneChangeEvent"), enumerable)]
    tone: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCDtlsTransport)]
struct RTCDtlsTransportSurfaceDeclaration {
    #[webapi(accessor_property, name = "iceTransport", getter = crate::context_bootstrap::webrtc::rtc_dtls_transport_ice_transport_getter, enumerable)]
    ice_transport: (),
    #[webapi(accessor_property, name = "state", getter = crate::context_bootstrap::webrtc::rtc_dtls_transport_state_getter, enumerable)]
    state: (),
    #[webapi(accessor_property, name = "onstatechange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCDtlsTransport::onstatechange"), enumerable)]
    onstatechange: (),
    #[webapi(accessor_property, name = "onerror", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCDtlsTransport::onerror"), enumerable)]
    onerror: (),
    #[webapi(method, name = "getRemoteCertificates", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCDtlsTransport"), enumerable)]
    get_remote_certificates: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCEncodedAudioFrame)]
struct RTCEncodedAudioFrameSurfaceDeclaration {
    #[webapi(accessor_property, name = "timestamp", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCEncodedAudioFrame"), enumerable)]
    timestamp: (),
    #[webapi(accessor_property, name = "data", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCEncodedAudioFrame"), enumerable)]
    data: (),
    #[webapi(method, name = "getMetadata", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCEncodedAudioFrame"), enumerable)]
    get_metadata: (),
    #[webapi(method, name = "toString", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCEncodedAudioFrame"), enumerable)]
    to_string: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCEncodedVideoFrame)]
struct RTCEncodedVideoFrameSurfaceDeclaration {
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCEncodedVideoFrame"), enumerable)]
    type_: (),
    #[webapi(accessor_property, name = "timestamp", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCEncodedVideoFrame"), enumerable)]
    timestamp: (),
    #[webapi(accessor_property, name = "data", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCEncodedVideoFrame"), enumerable)]
    data: (),
    #[webapi(method, name = "getMetadata", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCEncodedVideoFrame"), enumerable)]
    get_metadata: (),
    #[webapi(method, name = "toString", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCEncodedVideoFrame"), enumerable)]
    to_string: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCTransformEvent)]
struct RTCTransformEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "transformer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCTransformEvent"), enumerable)]
    transformer: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCRtpScriptTransformer)]
struct RTCRtpScriptTransformerSurfaceDeclaration {
    #[webapi(accessor_property, name = "readable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpScriptTransformer"), enumerable)]
    readable: (),
    #[webapi(accessor_property, name = "writable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpScriptTransformer"), enumerable)]
    writable: (),
    #[webapi(accessor_property, name = "options", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpScriptTransformer"), enumerable)]
    options: (),
    #[webapi(method, name = "sendKeyFrameRequest", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpScriptTransformer"), enumerable, returns_promise)]
    send_key_frame_request: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCError)]
struct RTCErrorSurfaceDeclaration {
    #[webapi(accessor_property, name = "errorDetail", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCError"), enumerable)]
    error_detail: (),
    #[webapi(accessor_property, name = "sdpLineNumber", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCError"), enumerable)]
    sdp_line_number: (),
    #[webapi(accessor_property, name = "httpRequestStatusCode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCError"), enumerable)]
    http_request_status_code: (),
    #[webapi(accessor_property, name = "sctpCauseCode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCError"), enumerable)]
    sctp_cause_code: (),
    #[webapi(accessor_property, name = "receivedAlert", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCError"), enumerable)]
    received_alert: (),
    #[webapi(accessor_property, name = "sentAlert", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCError"), enumerable)]
    sent_alert: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCErrorEvent)]
struct RTCErrorEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "error", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCErrorEvent"), enumerable)]
    error: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCIceTransport)]
struct RTCIceTransportSurfaceDeclaration {
    #[webapi(accessor_property, name = "role", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCIceTransport::role"), enumerable)]
    role: (),
    #[webapi(accessor_property, name = "state", getter = crate::context_bootstrap::webrtc::rtc_ice_transport_state_getter, enumerable)]
    state: (),
    #[webapi(accessor_property, name = "gatheringState", getter = crate::context_bootstrap::webrtc::rtc_ice_transport_gathering_state_getter, enumerable)]
    gathering_state: (),
    #[webapi(accessor_property, name = "onstatechange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCIceTransport::onstatechange"), enumerable)]
    onstatechange: (),
    #[webapi(accessor_property, name = "ongatheringstatechange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCIceTransport::ongatheringstatechange"), enumerable)]
    ongatheringstatechange: (),
    #[webapi(accessor_property, name = "onselectedcandidatepairchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCIceTransport::onselectedcandidatepairchange"), enumerable)]
    onselectedcandidatepairchange: (),
    #[webapi(method, name = "getLocalCandidates", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCIceTransport"), enumerable)]
    get_local_candidates: (),
    #[webapi(method, name = "getLocalParameters", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCIceTransport"), enumerable)]
    get_local_parameters: (),
    #[webapi(method, name = "getRemoteCandidates", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCIceTransport"), enumerable)]
    get_remote_candidates: (),
    #[webapi(method, name = "getRemoteParameters", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCIceTransport"), enumerable)]
    get_remote_parameters: (),
    #[webapi(method, name = "getSelectedCandidatePair", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCIceTransport"), enumerable)]
    get_selected_candidate_pair: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCPeerConnectionIceErrorEvent)]
struct RTCPeerConnectionIceErrorEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "address", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCPeerConnectionIceErrorEvent"), enumerable)]
    address: (),
    #[webapi(accessor_property, name = "port", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCPeerConnectionIceErrorEvent"), enumerable)]
    port: (),
    #[webapi(accessor_property, name = "hostCandidate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCPeerConnectionIceErrorEvent"), enumerable)]
    host_candidate: (),
    #[webapi(accessor_property, name = "url", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCPeerConnectionIceErrorEvent"), enumerable)]
    url: (),
    #[webapi(accessor_property, name = "errorCode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCPeerConnectionIceErrorEvent"), enumerable)]
    error_code: (),
    #[webapi(accessor_property, name = "errorText", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCPeerConnectionIceErrorEvent"), enumerable)]
    error_text: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCRtpSender)]
struct RTCRtpSenderSurfaceDeclaration {
    #[webapi(accessor_property, name = "track", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable)]
    track: (),
    #[webapi(accessor_property, name = "transport", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable)]
    transport: (),
    #[webapi(accessor_property, name = "rtcpTransport", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable)]
    rtcp_transport: (),
    #[webapi(accessor_property, name = "dtmf", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable)]
    dtmf: (),
    #[webapi(method, name = "createEncodedStreams", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable)]
    create_encoded_streams: (),
    #[webapi(method, name = "getParameters", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable)]
    get_parameters: (),
    #[webapi(method, name = "getStats", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable, returns_promise)]
    get_stats: (),
    #[webapi(method, name = "replaceTrack", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable, returns_promise)]
    replace_track: (),
    #[webapi(method, name = "setParameters", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable, returns_promise)]
    set_parameters: (),
    #[webapi(method, name = "setStreams", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable)]
    set_streams: (),
    #[webapi(accessor_property, name = "transform", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCRtpSender"), enumerable)]
    transform: (),
    #[webapi(static_method, name = "getCapabilities", length = 1, callback = crate::context_bootstrap::webrtc::rtc_rtp_sender_get_capabilities_callback, enumerable)]
    get_capabilities: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCRtpTransceiver)]
struct RTCRtpTransceiverSurfaceDeclaration {
    #[webapi(accessor_property, name = "mid", getter = crate::context_bootstrap::webrtc::rtc_transceiver_getter, data = crate::util::v8str(scope, "mid"), enumerable)]
    mid: (),
    #[webapi(accessor_property, name = "sender", getter = crate::context_bootstrap::webrtc::rtc_transceiver_getter, data = crate::util::v8str(scope, "sender"), enumerable)]
    sender: (),
    #[webapi(accessor_property, name = "receiver", getter = crate::context_bootstrap::webrtc::rtc_transceiver_getter, data = crate::util::v8str(scope, "receiver"), enumerable)]
    receiver: (),
    #[webapi(accessor_property, name = "stopped", getter = crate::context_bootstrap::webrtc::rtc_transceiver_getter, data = crate::util::v8str(scope, "stopped"), enumerable)]
    stopped: (),
    #[webapi(accessor_property, name = "direction", getter = crate::context_bootstrap::webrtc::rtc_transceiver_getter, setter = crate::context_bootstrap::webrtc::rtc_transceiver_direction_setter, data = crate::util::v8str(scope, "direction"), enumerable)]
    direction: (),
    #[webapi(accessor_property, name = "currentDirection", getter = crate::context_bootstrap::webrtc::rtc_transceiver_getter, data = crate::util::v8str(scope, "currentDirection"), enumerable)]
    current_direction: (),
    #[webapi(method, name = "getHeaderExtensionsToNegotiate", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpTransceiver"), enumerable)]
    get_header_extensions_to_negotiate: (),
    #[webapi(method, name = "getNegotiatedHeaderExtensions", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpTransceiver"), enumerable)]
    get_negotiated_header_extensions: (),
    #[webapi(method, name = "setCodecPreferences", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpTransceiver"), enumerable)]
    set_codec_preferences: (),
    #[webapi(method, name = "setHeaderExtensionsToNegotiate", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpTransceiver"), enumerable)]
    set_header_extensions_to_negotiate: (),
    #[webapi(method, name = "stop", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCRtpTransceiver"), enumerable)]
    stop: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCSctpTransport)]
struct RTCSctpTransportSurfaceDeclaration {
    #[webapi(accessor_property, name = "transport", getter = crate::context_bootstrap::webrtc::rtc_sctp_transport_transport_getter, enumerable)]
    transport: (),
    #[webapi(accessor_property, name = "state", getter = crate::context_bootstrap::webrtc::rtc_sctp_transport_state_getter, enumerable)]
    state: (),
    #[webapi(accessor_property, name = "maxMessageSize", getter = crate::context_bootstrap::webrtc::rtc_sctp_transport_max_message_size_getter, enumerable)]
    max_message_size: (),
    #[webapi(accessor_property, name = "maxChannels", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCSctpTransport::maxChannels"), enumerable)]
    max_channels: (),
    #[webapi(accessor_property, name = "onstatechange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RTCSctpTransport::onstatechange"), enumerable)]
    onstatechange: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCStatsReport)]
struct RTCStatsReportSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCStatsReport"), enumerable)]
    size: (),
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCStatsReport"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCStatsReport"), enumerable)]
    for_each: (),
    #[webapi(method, name = "get", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCStatsReport"), enumerable)]
    get: (),
    #[webapi(method, name = "has", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCStatsReport"), enumerable)]
    has: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCStatsReport"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RTCStatsReport"), enumerable)]
    values: (),
    #[webapi(alias = "entries", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RTCTrackEvent)]
struct RTCTrackEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "receiver", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCTrackEvent"), enumerable)]
    receiver: (),
    #[webapi(accessor_property, name = "track", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCTrackEvent"), enumerable)]
    track: (),
    #[webapi(accessor_property, name = "streams", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCTrackEvent"), enumerable)]
    streams: (),
    #[webapi(accessor_property, name = "transceiver", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RTCTrackEvent"), enumerable)]
    transceiver: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ReportBody)]
struct ReportBodySurfaceDeclaration {
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ReportBody"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ReportingObserver)]
struct ReportingObserverSurfaceDeclaration {
    #[webapi(method, name = "disconnect", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ReportingObserver"), enumerable)]
    disconnect: (),
    #[webapi(method, name = "observe", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ReportingObserver"), enumerable)]
    observe: (),
    #[webapi(method, name = "takeRecords", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "ReportingObserver"), enumerable)]
    take_records: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RestrictionTarget)]
struct RestrictionTargetSurfaceDeclaration {
    #[webapi(static_method, name = "fromElement", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "RestrictionTarget::fromElement"), enumerable, returns_promise)]
    from_element: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Sanitizer)]
struct SanitizerSurfaceDeclaration {
    #[webapi(method, name = "allowAttribute", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    allow_attribute: (),
    #[webapi(method, name = "allowElement", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    allow_element: (),
    #[webapi(method, name = "get", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    get: (),
    #[webapi(method, name = "removeAttribute", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    remove_attribute: (),
    #[webapi(method, name = "removeElement", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    remove_element: (),
    #[webapi(method, name = "removeUnsafe", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    remove_unsafe: (),
    #[webapi(method, name = "replaceElementWithChildren", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    replace_element_with_children: (),
    #[webapi(method, name = "setComments", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    set_comments: (),
    #[webapi(method, name = "setDataAttributes", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    set_data_attributes: (),
    #[webapi(method, name = "allowProcessingInstruction", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    allow_processing_instruction: (),
    #[webapi(method, name = "removeProcessingInstruction", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sanitizer"), enumerable)]
    remove_processing_instruction: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Scheduler)]
struct SchedulerSurfaceDeclaration {
    #[webapi(method, name = "postTask", length = 1, callback = crate::context_bootstrap::window_members::scheduler::post_task_callback, enumerable, returns_promise)]
    post_task: (),
    #[webapi(method, name = "yield", length = 0, callback = crate::context_bootstrap::window_members::scheduler::yield_callback, enumerable, returns_promise)]
    r#yield: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Scheduling)]
struct SchedulingSurfaceDeclaration {
    #[webapi(method, name = "isInputPending", length = 0, callback = crate::context_bootstrap::bulk_surface::is_input_pending_callback, data = crate::util::v8str(scope, "Scheduling"), enumerable)]
    is_input_pending: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ScreenDetailed)]
struct ScreenDetailedSurfaceDeclaration {
    #[webapi(accessor_property, name = "left", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScreenDetailed"), enumerable)]
    left: (),
    #[webapi(accessor_property, name = "top", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScreenDetailed"), enumerable)]
    top: (),
    #[webapi(accessor_property, name = "isPrimary", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScreenDetailed"), enumerable)]
    is_primary: (),
    #[webapi(accessor_property, name = "isInternal", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScreenDetailed"), enumerable)]
    is_internal: (),
    #[webapi(accessor_property, name = "devicePixelRatio", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScreenDetailed"), enumerable)]
    device_pixel_ratio: (),
    #[webapi(accessor_property, name = "label", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScreenDetailed"), enumerable)]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ScreenDetails)]
struct ScreenDetailsSurfaceDeclaration {
    #[webapi(accessor_property, name = "screens", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScreenDetails"), enumerable)]
    screens: (),
    #[webapi(accessor_property, name = "currentScreen", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScreenDetails"), enumerable)]
    current_screen: (),
    #[webapi(accessor_property, name = "onscreenschange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "ScreenDetails"), enumerable)]
    onscreenschange: (),
    #[webapi(accessor_property, name = "oncurrentscreenchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "ScreenDetails"), enumerable)]
    oncurrentscreenchange: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ScriptProcessorNode)]
struct ScriptProcessorNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "onaudioprocess", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "ScriptProcessorNode::onaudioprocess"), enumerable)]
    onaudioprocess: (),
    #[webapi(accessor_property, name = "bufferSize", getter = crate::context_bootstrap::web_audio_runtime::script_processor_buffer_size_getter, enumerable)]
    buffer_size: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ScrollTimeline)]
struct ScrollTimelineSurfaceDeclaration {
    #[webapi(accessor_property, name = "source", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScrollTimeline"), enumerable)]
    source: (),
    #[webapi(accessor_property, name = "axis", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ScrollTimeline"), enumerable)]
    axis: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Sensor)]
struct SensorSurfaceDeclaration {
    #[webapi(accessor_property, name = "activated", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Sensor"), enumerable)]
    activated: (),
    #[webapi(accessor_property, name = "hasReading", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Sensor"), enumerable)]
    has_reading: (),
    #[webapi(accessor_property, name = "timestamp", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Sensor"), enumerable)]
    timestamp: (),
    #[webapi(accessor_property, name = "onerror", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "Sensor"), enumerable)]
    onerror: (),
    #[webapi(accessor_property, name = "onreading", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "Sensor"), enumerable)]
    onreading: (),
    #[webapi(accessor_property, name = "onactivate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "Sensor"), enumerable)]
    onactivate: (),
    #[webapi(method, name = "start", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sensor"), enumerable)]
    start: (),
    #[webapi(method, name = "stop", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Sensor"), enumerable)]
    stop: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SensorErrorEvent)]
struct SensorErrorEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "error", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SensorErrorEvent"), enumerable)]
    error: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Serial)]
struct SerialSurfaceDeclaration {
    #[webapi(accessor_property, name = "onconnect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "Serial::onconnect"), enumerable)]
    onconnect: (),
    #[webapi(accessor_property, name = "ondisconnect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "Serial::ondisconnect"), enumerable)]
    ondisconnect: (),
    #[webapi(method, name = "getPorts", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Serial::getPorts"), enumerable, returns_promise)]
    get_ports: (),
    #[webapi(method, name = "requestPort", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Serial::requestPort"), enumerable, returns_promise)]
    request_port: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SerialPort)]
struct SerialPortSurfaceDeclaration {
    #[webapi(accessor_property, name = "onconnect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable)]
    onconnect: (),
    #[webapi(accessor_property, name = "ondisconnect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable)]
    ondisconnect: (),
    #[webapi(accessor_property, name = "readable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable)]
    readable: (),
    #[webapi(accessor_property, name = "writable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable)]
    writable: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable, returns_promise)]
    close: (),
    #[webapi(method, name = "forget", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable, returns_promise)]
    forget: (),
    #[webapi(method, name = "getInfo", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable)]
    get_info: (),
    #[webapi(method, name = "getSignals", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable, returns_promise)]
    get_signals: (),
    #[webapi(method, name = "open", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable, returns_promise)]
    open: (),
    #[webapi(method, name = "setSignals", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable, returns_promise)]
    set_signals: (),
    #[webapi(accessor_property, name = "connected", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SerialPort"), enumerable)]
    connected: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SnapEvent)]
struct SnapEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "snapTargetBlock", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SnapEvent"), enumerable)]
    snap_target_block: (),
    #[webapi(accessor_property, name = "snapTargetInline", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SnapEvent"), enumerable)]
    snap_target_inline: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SourceBuffer)]
struct SourceBufferSurfaceDeclaration {
    #[webapi(accessor_property, name = "mode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    mode: (),
    #[webapi(accessor_property, name = "updating", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    updating: (),
    #[webapi(accessor_property, name = "buffered", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    buffered: (),
    #[webapi(accessor_property, name = "timestampOffset", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    timestamp_offset: (),
    #[webapi(accessor_property, name = "appendWindowStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    append_window_start: (),
    #[webapi(accessor_property, name = "appendWindowEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    append_window_end: (),
    #[webapi(accessor_property, name = "onupdatestart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    onupdatestart: (),
    #[webapi(accessor_property, name = "onupdate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    onupdate: (),
    #[webapi(accessor_property, name = "onupdateend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    onupdateend: (),
    #[webapi(accessor_property, name = "onerror", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    onerror: (),
    #[webapi(accessor_property, name = "onabort", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    onabort: (),
    #[webapi(method, name = "abort", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    abort: (),
    #[webapi(method, name = "appendBuffer", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    append_buffer: (),
    #[webapi(method, name = "changeType", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    change_type: (),
    #[webapi(method, name = "remove", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SourceBuffer"), enumerable)]
    remove: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SourceBufferList)]
struct SourceBufferListSurfaceDeclaration {
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SourceBufferList"), enumerable)]
    length: (),
    #[webapi(accessor_property, name = "onaddsourcebuffer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBufferList"), enumerable)]
    onaddsourcebuffer: (),
    #[webapi(accessor_property, name = "onremovesourcebuffer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SourceBufferList"), enumerable)]
    onremovesourcebuffer: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SpeechGrammar)]
struct SpeechGrammarSurfaceDeclaration {
    #[webapi(accessor_property, name = "src", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechGrammar"), enumerable)]
    src: (),
    #[webapi(accessor_property, name = "weight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechGrammar"), enumerable)]
    weight: (),
}

/// 参数为作用域、模板和接口名；按固定源码序列安装纯占位成员，无返回值或 Rust 错误；只在模板创建时调用，不排序 Realm 对象。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "PerformanceSoftNavigation" => {
            PerformanceSoftNavigationSurfaceDeclaration::initialize_template(scope, template);
            PerformanceSoftNavigationSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceTimingConfidence" => {
            PerformanceTimingConfidenceSurfaceDeclaration::initialize_template(scope, template);
            PerformanceTimingConfidenceSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PermissionsPolicy" => {
            PermissionsPolicySurfaceDeclaration::initialize_template(scope, template);
            PermissionsPolicySurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PictureInPictureWindow" => {
            PictureInPictureWindowSurfaceDeclaration::initialize_template(scope, template);
            PictureInPictureWindowSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "Presentation" => {
            PresentationSurfaceDeclaration::initialize_template(scope, template);
            PresentationSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PresentationAvailability" => {
            PresentationAvailabilitySurfaceDeclaration::initialize_template(scope, template);
            PresentationAvailabilitySurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PresentationConnection" => {
            PresentationConnectionSurfaceDeclaration::initialize_template(scope, template);
            PresentationConnectionSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PresentationConnectionAvailableEvent" => {
            PresentationConnectionAvailableEventSurfaceDeclaration::initialize_template(
                scope, template,
            );
            PresentationConnectionAvailableEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PresentationConnectionCloseEvent" => {
            PresentationConnectionCloseEventSurfaceDeclaration::initialize_template(
                scope, template,
            );
            PresentationConnectionCloseEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PresentationConnectionList" => {
            PresentationConnectionListSurfaceDeclaration::initialize_template(scope, template);
            PresentationConnectionListSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PresentationReceiver" => {
            PresentationReceiverSurfaceDeclaration::initialize_template(scope, template);
            PresentationReceiverSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PresentationRequest" => {
            PresentationRequestSurfaceDeclaration::initialize_template(scope, template);
            PresentationRequestSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PressureRecord" => {
            PressureRecordSurfaceDeclaration::initialize_template(scope, template);
            PressureRecordSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Profiler" => {
            ProfilerSurfaceDeclaration::initialize_template(scope, template);
            ProfilerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ProtectedAudience" => {
            ProtectedAudienceSurfaceDeclaration::initialize_template(scope, template);
            ProtectedAudienceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PublicKeyCredential" => {
            PublicKeyCredentialSurfaceDeclaration::initialize_template(scope, template);
            PublicKeyCredentialSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCCertificate" => {
            RTCCertificateSurfaceDeclaration::initialize_template(scope, template);
            RTCCertificateSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCDTMFSender" => {
            RTCDTMFSenderSurfaceDeclaration::initialize_template(scope, template);
            RTCDTMFSenderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCDTMFToneChangeEvent" => {
            RTCDTMFToneChangeEventSurfaceDeclaration::initialize_template(scope, template);
            RTCDTMFToneChangeEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "RTCDtlsTransport" => {
            RTCDtlsTransportSurfaceDeclaration::initialize_template(scope, template);
            RTCDtlsTransportSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCEncodedAudioFrame" => {
            RTCEncodedAudioFrameSurfaceDeclaration::initialize_template(scope, template);
            RTCEncodedAudioFrameSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCEncodedVideoFrame" => {
            RTCEncodedVideoFrameSurfaceDeclaration::initialize_template(scope, template);
            RTCEncodedVideoFrameSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCTransformEvent" => {
            RTCTransformEventSurfaceDeclaration::initialize_template(scope, template);
            RTCTransformEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCRtpScriptTransformer" => {
            RTCRtpScriptTransformerSurfaceDeclaration::initialize_template(scope, template);
            RTCRtpScriptTransformerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCError" => {
            RTCErrorSurfaceDeclaration::initialize_template(scope, template);
            RTCErrorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCErrorEvent" => {
            RTCErrorEventSurfaceDeclaration::initialize_template(scope, template);
            RTCErrorEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCIceTransport" => {
            RTCIceTransportSurfaceDeclaration::initialize_template(scope, template);
            RTCIceTransportSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCPeerConnectionIceErrorEvent" => {
            RTCPeerConnectionIceErrorEventSurfaceDeclaration::initialize_template(scope, template);
            RTCPeerConnectionIceErrorEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "RTCRtpSender" => {
            RTCRtpSenderSurfaceDeclaration::initialize_template(scope, template);
            RTCRtpSenderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCRtpTransceiver" => {
            RTCRtpTransceiverSurfaceDeclaration::initialize_template(scope, template);
            RTCRtpTransceiverSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCSctpTransport" => {
            RTCSctpTransportSurfaceDeclaration::initialize_template(scope, template);
            RTCSctpTransportSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCStatsReport" => {
            RTCStatsReportSurfaceDeclaration::initialize_template(scope, template);
            RTCStatsReportSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RTCTrackEvent" => {
            RTCTrackEventSurfaceDeclaration::initialize_template(scope, template);
            RTCTrackEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ReportBody" => {
            ReportBodySurfaceDeclaration::initialize_template(scope, template);
            ReportBodySurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ReportingObserver" => {
            ReportingObserverSurfaceDeclaration::initialize_template(scope, template);
            ReportingObserverSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "RestrictionTarget" => {
            RestrictionTargetSurfaceDeclaration::initialize_template(scope, template);
            RestrictionTargetSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Sanitizer" => {
            SanitizerSurfaceDeclaration::initialize_template(scope, template);
            SanitizerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Scheduler" => {
            SchedulerSurfaceDeclaration::initialize_template(scope, template);
            SchedulerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Scheduling" => {
            SchedulingSurfaceDeclaration::initialize_template(scope, template);
            SchedulingSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ScreenDetailed" => {
            ScreenDetailedSurfaceDeclaration::initialize_template(scope, template);
            ScreenDetailedSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ScreenDetails" => {
            ScreenDetailsSurfaceDeclaration::initialize_template(scope, template);
            ScreenDetailsSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ScriptProcessorNode" => {
            ScriptProcessorNodeSurfaceDeclaration::initialize_template(scope, template);
            ScriptProcessorNodeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ScrollTimeline" => {
            ScrollTimelineSurfaceDeclaration::initialize_template(scope, template);
            ScrollTimelineSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Sensor" => {
            SensorSurfaceDeclaration::initialize_template(scope, template);
            SensorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SensorErrorEvent" => {
            SensorErrorEventSurfaceDeclaration::initialize_template(scope, template);
            SensorErrorEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Serial" => {
            SerialSurfaceDeclaration::initialize_template(scope, template);
            SerialSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SerialPort" => {
            SerialPortSurfaceDeclaration::initialize_template(scope, template);
            SerialPortSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SnapEvent" => {
            SnapEventSurfaceDeclaration::initialize_template(scope, template);
            SnapEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SourceBuffer" => {
            SourceBufferSurfaceDeclaration::initialize_template(scope, template);
            SourceBufferSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SourceBufferList" => {
            SourceBufferListSurfaceDeclaration::initialize_template(scope, template);
            SourceBufferListSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SpeechGrammar" => {
            SpeechGrammarSurfaceDeclaration::initialize_template(scope, template);
            SpeechGrammarSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}
