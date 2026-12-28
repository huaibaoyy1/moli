use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

use crate::context_bootstrap::window_accessors::bar_prop_visible_getter;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Accelerometer)]
struct AccelerometerSurfaceDeclaration {
    #[webapi(accessor_property, name = "x", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Accelerometer"), enumerable)]
    x: (),
    #[webapi(accessor_property, name = "y", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Accelerometer"), enumerable)]
    y: (),
    #[webapi(accessor_property, name = "z", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Accelerometer"), enumerable)]
    z: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AnimationTrigger)]
struct AnimationTriggerSurfaceDeclaration {
    #[webapi(method, name = "addAnimation", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AnimationTrigger"), enumerable)]
    add_animation: (),
    #[webapi(method, name = "getAnimations", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AnimationTrigger"), enumerable)]
    get_animations: (),
    #[webapi(method, name = "removeAnimation", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AnimationTrigger"), enumerable)]
    remove_animation: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioBufferSourceNode)]
struct AudioBufferSourceNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "buffer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "AudioBufferSourceNode"), enumerable)]
    buffer: (),
    #[webapi(accessor_property, name = "playbackRate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioBufferSourceNode"), enumerable)]
    playback_rate: (),
    #[webapi(accessor_property, name = "detune", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioBufferSourceNode"), enumerable)]
    detune: (),
    #[webapi(accessor_property, name = "loop", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "AudioBufferSourceNode"), enumerable)]
    loop_: (),
    #[webapi(accessor_property, name = "loopStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "AudioBufferSourceNode"), enumerable)]
    loop_start: (),
    #[webapi(accessor_property, name = "loopEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "AudioBufferSourceNode"), enumerable)]
    loop_end: (),
    #[webapi(method, name = "start", length = 0, callback = crate::context_bootstrap::web_audio_runtime::audio_buffer_source_start_callback, enumerable)]
    start: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioData)]
struct AudioDataSurfaceDeclaration {
    #[webapi(accessor_property, name = "format", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    format: (),
    #[webapi(accessor_property, name = "sampleRate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    sample_rate: (),
    #[webapi(accessor_property, name = "numberOfFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    number_of_frames: (),
    #[webapi(accessor_property, name = "numberOfChannels", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    number_of_channels: (),
    #[webapi(accessor_property, name = "duration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    duration: (),
    #[webapi(accessor_property, name = "timestamp", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    timestamp: (),
    #[webapi(method, name = "allocationSize", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    allocation_size: (),
    #[webapi(method, name = "clone", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    clone: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    close: (),
    #[webapi(method, name = "copyTo", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioData"), enumerable)]
    copy_to: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioDecoder)]
struct AudioDecoderSurfaceDeclaration {
    #[webapi(accessor_property, name = "decodeQueueSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioDecoder"), enumerable)]
    decode_queue_size: (),
    #[webapi(accessor_property, name = "ondequeue", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "AudioDecoder"), enumerable)]
    ondequeue: (),
    #[webapi(accessor_property, name = "state", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioDecoder"), enumerable)]
    state: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioDecoder"), enumerable)]
    close: (),
    #[webapi(method, name = "configure", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioDecoder"), enumerable)]
    configure: (),
    #[webapi(method, name = "decode", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioDecoder"), enumerable)]
    decode: (),
    #[webapi(method, name = "flush", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioDecoder"), enumerable, returns_promise)]
    flush: (),
    #[webapi(method, name = "reset", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioDecoder"), enumerable)]
    reset: (),
    #[webapi(static_method, name = "isConfigSupported", length = 1, callback = crate::context_bootstrap::webcodecs_support::is_config_supported_callback, data = crate::util::v8str(scope, "AudioDecoder"), enumerable, returns_promise)]
    is_config_supported: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioEncoder)]
struct AudioEncoderSurfaceDeclaration {
    #[webapi(accessor_property, name = "encodeQueueSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioEncoder"), enumerable)]
    encode_queue_size: (),
    #[webapi(accessor_property, name = "ondequeue", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "AudioEncoder"), enumerable)]
    ondequeue: (),
    #[webapi(accessor_property, name = "state", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioEncoder"), enumerable)]
    state: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioEncoder"), enumerable)]
    close: (),
    #[webapi(method, name = "configure", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioEncoder"), enumerable)]
    configure: (),
    #[webapi(method, name = "encode", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioEncoder"), enumerable)]
    encode: (),
    #[webapi(method, name = "flush", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioEncoder"), enumerable, returns_promise)]
    flush: (),
    #[webapi(method, name = "reset", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioEncoder"), enumerable)]
    reset: (),
    #[webapi(static_method, name = "isConfigSupported", length = 1, callback = crate::context_bootstrap::webcodecs_support::is_config_supported_callback, data = crate::util::v8str(scope, "AudioEncoder"), enumerable, returns_promise)]
    is_config_supported: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioListener)]
struct AudioListenerSurfaceDeclaration {
    #[webapi(accessor_property, name = "positionX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    position_x: (),
    #[webapi(accessor_property, name = "positionY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    position_y: (),
    #[webapi(accessor_property, name = "positionZ", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    position_z: (),
    #[webapi(accessor_property, name = "forwardX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    forward_x: (),
    #[webapi(accessor_property, name = "forwardY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    forward_y: (),
    #[webapi(accessor_property, name = "forwardZ", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    forward_z: (),
    #[webapi(accessor_property, name = "upX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    up_x: (),
    #[webapi(accessor_property, name = "upY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    up_y: (),
    #[webapi(accessor_property, name = "upZ", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    up_z: (),
    #[webapi(method, name = "setOrientation", length = 6, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    set_orientation: (),
    #[webapi(method, name = "setPosition", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioListener"), enumerable)]
    set_position: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioParamMap)]
struct AudioParamMapSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioParamMap"), enumerable)]
    size: (),
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioParamMap"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioParamMap"), enumerable)]
    for_each: (),
    #[webapi(method, name = "get", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioParamMap"), enumerable)]
    get: (),
    #[webapi(method, name = "has", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioParamMap"), enumerable)]
    has: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioParamMap"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioParamMap"), enumerable)]
    values: (),
    #[webapi(alias = "entries", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioPlaybackStats)]
struct AudioPlaybackStatsSurfaceDeclaration {
    #[webapi(accessor_property, name = "underrunDuration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioPlaybackStats"), enumerable)]
    underrun_duration: (),
    #[webapi(accessor_property, name = "underrunEvents", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioPlaybackStats"), enumerable)]
    underrun_events: (),
    #[webapi(accessor_property, name = "totalDuration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioPlaybackStats"), enumerable)]
    total_duration: (),
    #[webapi(accessor_property, name = "averageLatency", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioPlaybackStats"), enumerable)]
    average_latency: (),
    #[webapi(accessor_property, name = "minimumLatency", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioPlaybackStats"), enumerable)]
    minimum_latency: (),
    #[webapi(accessor_property, name = "maximumLatency", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AudioPlaybackStats"), enumerable)]
    maximum_latency: (),
    #[webapi(method, name = "resetLatency", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioPlaybackStats"), enumerable)]
    reset_latency: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AudioPlaybackStats"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioScheduledSourceNode)]
struct AudioScheduledSourceNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "onended", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "AudioScheduledSourceNode"), enumerable)]
    onended: (),
    #[webapi(method, name = "start", length = 0, callback = crate::context_bootstrap::web_audio_runtime::audio_scheduled_source_start_callback, enumerable)]
    start: (),
    #[webapi(method, name = "stop", length = 0, callback = crate::context_bootstrap::web_audio_runtime::audio_scheduled_source_stop_callback, enumerable)]
    stop: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AuthenticatorAssertionResponse)]
struct AuthenticatorAssertionResponseSurfaceDeclaration {
    #[webapi(accessor_property, name = "authenticatorData", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AuthenticatorAssertionResponse"), enumerable)]
    authenticator_data: (),
    #[webapi(accessor_property, name = "signature", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AuthenticatorAssertionResponse"), enumerable)]
    signature: (),
    #[webapi(accessor_property, name = "userHandle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AuthenticatorAssertionResponse"), enumerable)]
    user_handle: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AuthenticatorAttestationResponse)]
struct AuthenticatorAttestationResponseSurfaceDeclaration {
    #[webapi(accessor_property, name = "attestationObject", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AuthenticatorAttestationResponse"), enumerable)]
    attestation_object: (),
    #[webapi(method, name = "getAuthenticatorData", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AuthenticatorAttestationResponse"), enumerable)]
    get_authenticator_data: (),
    #[webapi(method, name = "getPublicKey", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AuthenticatorAttestationResponse"), enumerable)]
    get_public_key: (),
    #[webapi(method, name = "getPublicKeyAlgorithm", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AuthenticatorAttestationResponse"), enumerable)]
    get_public_key_algorithm: (),
    #[webapi(method, name = "getTransports", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "AuthenticatorAttestationResponse"), enumerable)]
    get_transports: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AuthenticatorResponse)]
struct AuthenticatorResponseSurfaceDeclaration {
    #[webapi(accessor_property, name = "clientDataJSON", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AuthenticatorResponse"), enumerable)]
    client_data_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BackgroundFetchManager)]
struct BackgroundFetchManagerSurfaceDeclaration {
    #[webapi(method, name = "fetch", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BackgroundFetchManager"), enumerable, returns_promise)]
    fetch: (),
    #[webapi(method, name = "get", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BackgroundFetchManager"), enumerable, returns_promise)]
    get: (),
    #[webapi(method, name = "getIds", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BackgroundFetchManager"), enumerable, returns_promise)]
    get_ids: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BackgroundFetchRecord)]
struct BackgroundFetchRecordSurfaceDeclaration {
    #[webapi(accessor_property, name = "request", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRecord"), enumerable)]
    request: (),
    #[webapi(accessor_property, name = "responseReady", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRecord"), enumerable, returns_promise)]
    response_ready: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BackgroundFetchRegistration)]
struct BackgroundFetchRegistrationSurfaceDeclaration {
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "uploadTotal", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable)]
    upload_total: (),
    #[webapi(accessor_property, name = "uploaded", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable)]
    uploaded: (),
    #[webapi(accessor_property, name = "downloadTotal", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable)]
    download_total: (),
    #[webapi(accessor_property, name = "downloaded", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable)]
    downloaded: (),
    #[webapi(accessor_property, name = "result", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable)]
    result: (),
    #[webapi(accessor_property, name = "failureReason", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable)]
    failure_reason: (),
    #[webapi(accessor_property, name = "recordsAvailable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable)]
    records_available: (),
    #[webapi(accessor_property, name = "onprogress", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable)]
    onprogress: (),
    #[webapi(method, name = "abort", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable, returns_promise)]
    abort: (),
    #[webapi(method, name = "match", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable, returns_promise)]
    match_: (),
    #[webapi(method, name = "matchAll", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BackgroundFetchRegistration"), enumerable, returns_promise)]
    match_all: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BarProp)]
struct BarPropSurfaceDeclaration {
    #[webapi(accessor_property, name = "visible", getter = bar_prop_visible_getter, enumerable)]
    visible: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BeforeInstallPromptEvent)]
struct BeforeInstallPromptEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "platforms", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BeforeInstallPromptEvent"), enumerable)]
    platforms: (),
    #[webapi(accessor_property, name = "userChoice", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BeforeInstallPromptEvent"), enumerable, returns_promise)]
    user_choice: (),
    #[webapi(method, name = "prompt", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BeforeInstallPromptEvent"), enumerable, returns_promise)]
    prompt: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Bluetooth)]
struct BluetoothSurfaceDeclaration {
    #[webapi(method, name = "getAvailability", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Bluetooth"), enumerable)]
    get_availability: (),
    #[webapi(method, name = "requestDevice", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Bluetooth"), enumerable)]
    request_device: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BluetoothCharacteristicProperties)]
struct BluetoothCharacteristicPropertiesSurfaceDeclaration {
    #[webapi(accessor_property, name = "broadcast", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothCharacteristicProperties"), enumerable)]
    broadcast: (),
    #[webapi(accessor_property, name = "read", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothCharacteristicProperties"), enumerable)]
    read: (),
    #[webapi(accessor_property, name = "writeWithoutResponse", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothCharacteristicProperties"), enumerable)]
    write_without_response: (),
    #[webapi(accessor_property, name = "write", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothCharacteristicProperties"), enumerable)]
    write: (),
    #[webapi(accessor_property, name = "notify", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothCharacteristicProperties"), enumerable)]
    notify: (),
    #[webapi(accessor_property, name = "indicate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothCharacteristicProperties"), enumerable)]
    indicate: (),
    #[webapi(accessor_property, name = "authenticatedSignedWrites", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothCharacteristicProperties"), enumerable)]
    authenticated_signed_writes: (),
    #[webapi(accessor_property, name = "reliableWrite", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothCharacteristicProperties"), enumerable)]
    reliable_write: (),
    #[webapi(accessor_property, name = "writableAuxiliaries", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothCharacteristicProperties"), enumerable)]
    writable_auxiliaries: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BluetoothDevice)]
struct BluetoothDeviceSurfaceDeclaration {
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothDevice"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "name", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothDevice"), enumerable)]
    name: (),
    #[webapi(accessor_property, name = "gatt", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothDevice"), enumerable)]
    gatt: (),
    #[webapi(accessor_property, name = "ongattserverdisconnected", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "BluetoothDevice"), enumerable)]
    ongattserverdisconnected: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BluetoothRemoteGATTCharacteristic)]
struct BluetoothRemoteGATTCharacteristicSurfaceDeclaration {
    #[webapi(accessor_property, name = "service", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    service: (),
    #[webapi(accessor_property, name = "uuid", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    uuid: (),
    #[webapi(accessor_property, name = "properties", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    properties: (),
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    value: (),
    #[webapi(accessor_property, name = "oncharacteristicvaluechanged", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    oncharacteristicvaluechanged: (),
    #[webapi(method, name = "getDescriptor", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    get_descriptor: (),
    #[webapi(method, name = "getDescriptors", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    get_descriptors: (),
    #[webapi(method, name = "readValue", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    read_value: (),
    #[webapi(method, name = "startNotifications", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    start_notifications: (),
    #[webapi(method, name = "stopNotifications", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    stop_notifications: (),
    #[webapi(method, name = "writeValue", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    write_value: (),
    #[webapi(method, name = "writeValueWithResponse", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    write_value_with_response: (),
    #[webapi(method, name = "writeValueWithoutResponse", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTCharacteristic"), enumerable)]
    write_value_without_response: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BluetoothRemoteGATTDescriptor)]
struct BluetoothRemoteGATTDescriptorSurfaceDeclaration {
    #[webapi(accessor_property, name = "characteristic", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTDescriptor"), enumerable)]
    characteristic: (),
    #[webapi(accessor_property, name = "uuid", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTDescriptor"), enumerable)]
    uuid: (),
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTDescriptor"), enumerable)]
    value: (),
    #[webapi(method, name = "readValue", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTDescriptor"), enumerable)]
    read_value: (),
    #[webapi(method, name = "writeValue", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTDescriptor"), enumerable)]
    write_value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BluetoothRemoteGATTServer)]
struct BluetoothRemoteGATTServerSurfaceDeclaration {
    #[webapi(accessor_property, name = "device", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTServer"), enumerable)]
    device: (),
    #[webapi(accessor_property, name = "connected", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTServer"), enumerable)]
    connected: (),
    #[webapi(method, name = "connect", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTServer"), enumerable)]
    connect: (),
    #[webapi(method, name = "disconnect", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTServer"), enumerable)]
    disconnect: (),
    #[webapi(method, name = "getPrimaryService", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTServer"), enumerable)]
    get_primary_service: (),
    #[webapi(method, name = "getPrimaryServices", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTServer"), enumerable)]
    get_primary_services: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BluetoothRemoteGATTService)]
struct BluetoothRemoteGATTServiceSurfaceDeclaration {
    #[webapi(accessor_property, name = "device", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTService"), enumerable)]
    device: (),
    #[webapi(accessor_property, name = "uuid", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTService"), enumerable)]
    uuid: (),
    #[webapi(accessor_property, name = "isPrimary", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTService"), enumerable)]
    is_primary: (),
    #[webapi(method, name = "getCharacteristic", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTService"), enumerable)]
    get_characteristic: (),
    #[webapi(method, name = "getCharacteristics", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BluetoothRemoteGATTService"), enumerable)]
    get_characteristics: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BluetoothUUID)]
struct BluetoothUUIDSurfaceDeclaration {
    #[webapi(static_method, name = "canonicalUUID", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "BluetoothUUID::canonicalUUID"), enumerable)]
    canonical_uuid: (),
    #[webapi(static_method, name = "getCharacteristic", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "BluetoothUUID::getCharacteristic"), enumerable)]
    get_characteristic: (),
    #[webapi(static_method, name = "getDescriptor", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "BluetoothUUID::getDescriptor"), enumerable)]
    get_descriptor: (),
    #[webapi(static_method, name = "getService", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "BluetoothUUID::getService"), enumerable)]
    get_service: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BrowserCaptureMediaStreamTrack)]
struct BrowserCaptureMediaStreamTrackSurfaceDeclaration {
    #[webapi(method, name = "cropTo", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BrowserCaptureMediaStreamTrack"), enumerable, returns_promise)]
    crop_to: (),
    #[webapi(method, name = "restrictTo", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "BrowserCaptureMediaStreamTrack"), enumerable, returns_promise)]
    restrict_to: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSPViolationReportBody)]
struct CSPViolationReportBodySurfaceDeclaration {
    #[webapi(accessor_property, name = "documentURL", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    document_url: (),
    #[webapi(accessor_property, name = "referrer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    referrer: (),
    #[webapi(accessor_property, name = "blockedURL", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    blocked_url: (),
    #[webapi(accessor_property, name = "effectiveDirective", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    effective_directive: (),
    #[webapi(accessor_property, name = "originalPolicy", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    original_policy: (),
    #[webapi(accessor_property, name = "sourceFile", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    source_file: (),
    #[webapi(accessor_property, name = "sample", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    sample: (),
    #[webapi(accessor_property, name = "disposition", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    disposition: (),
    #[webapi(accessor_property, name = "statusCode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    status_code: (),
    #[webapi(accessor_property, name = "lineNumber", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    line_number: (),
    #[webapi(accessor_property, name = "columnNumber", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    column_number: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSPViolationReportBody"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSAnimation)]
struct CSSAnimationSurfaceDeclaration {
    #[webapi(accessor_property, name = "animationName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSAnimation"), enumerable)]
    animation_name: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSFunctionDeclarations)]
struct CSSFunctionDeclarationsSurfaceDeclaration {
    #[webapi(accessor_property, name = "style", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSFunctionDeclarations"), enumerable)]
    style: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSFunctionDescriptors)]
struct CSSFunctionDescriptorsSurfaceDeclaration {
    #[webapi(accessor_property, name = "result", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSFunctionDescriptors"), enumerable)]
    result: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSFunctionRule)]
struct CSSFunctionRuleSurfaceDeclaration {
    #[webapi(accessor_property, name = "name", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSFunctionRule"), enumerable)]
    name: (),
    #[webapi(accessor_property, name = "returnType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSFunctionRule"), enumerable)]
    return_type: (),
    #[webapi(method, name = "getParameters", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSFunctionRule"), enumerable)]
    get_parameters: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSMathClamp)]
struct CSSMathClampSurfaceDeclaration {
    #[webapi(accessor_property, name = "lower", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathClamp"), enumerable)]
    lower: (),
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathClamp"), enumerable)]
    value: (),
    #[webapi(accessor_property, name = "upper", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathClamp"), enumerable)]
    upper: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSMathInvert)]
struct CSSMathInvertSurfaceDeclaration {
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathInvert"), enumerable)]
    value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSMathMax)]
struct CSSMathMaxSurfaceDeclaration {
    #[webapi(accessor_property, name = "values", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathMax"), enumerable)]
    values: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSMathMin)]
struct CSSMathMinSurfaceDeclaration {
    #[webapi(accessor_property, name = "values", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathMin"), enumerable)]
    values: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSMathNegate)]
struct CSSMathNegateSurfaceDeclaration {
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathNegate"), enumerable)]
    value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSMathProduct)]
struct CSSMathProductSurfaceDeclaration {
    #[webapi(accessor_property, name = "values", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathProduct"), enumerable)]
    values: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSMathSum)]
struct CSSMathSumSurfaceDeclaration {
    #[webapi(accessor_property, name = "values", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathSum"), enumerable)]
    values: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSMathValue)]
struct CSSMathValueSurfaceDeclaration {
    #[webapi(accessor_property, name = "operator", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSMathValue"), enumerable)]
    operator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSMatrixComponent)]
struct CSSMatrixComponentSurfaceDeclaration {
    #[webapi(accessor_property, name = "matrix", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSMatrixComponent"), enumerable)]
    matrix: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSNumericArray)]
struct CSSNumericArraySurfaceDeclaration {
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoEntries, name = "entries", enumerable)]
    entries: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoKeys, name = "keys", enumerable)]
    keys: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, name = "values", enumerable)]
    values: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoForEach, name = "forEach", enumerable)]
    for_each: (),
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSNumericArray"), enumerable)]
    length: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSPerspective)]
struct CSSPerspectiveSurfaceDeclaration {
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPerspective"), enumerable)]
    length: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSPositionTryRule)]
struct CSSPositionTryRuleSurfaceDeclaration {
    #[webapi(accessor_property, name = "name", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSPositionTryRule"), enumerable)]
    name: (),
    #[webapi(accessor_property, name = "style", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryRule"), enumerable)]
    style: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSPositionValue)]
struct CSSPositionValueSurfaceDeclaration {
    #[webapi(accessor_property, name = "x", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionValue"), enumerable)]
    x: (),
    #[webapi(accessor_property, name = "y", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionValue"), enumerable)]
    y: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSPseudoElement)]
struct CSSPseudoElementSurfaceDeclaration {
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSPseudoElement"), enumerable)]
    type_: (),
    #[webapi(accessor_property, name = "element", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSPseudoElement"), enumerable)]
    element: (),
    #[webapi(accessor_property, name = "parent", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CSSPseudoElement"), enumerable)]
    parent: (),
    #[webapi(method, name = "pseudo", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSPseudoElement"), enumerable)]
    pseudo: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSRotate)]
struct CSSRotateSurfaceDeclaration {
    #[webapi(accessor_property, name = "angle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSRotate"), enumerable)]
    angle: (),
    #[webapi(accessor_property, name = "x", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSRotate"), enumerable)]
    x: (),
    #[webapi(accessor_property, name = "y", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSRotate"), enumerable)]
    y: (),
    #[webapi(accessor_property, name = "z", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSRotate"), enumerable)]
    z: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSScale)]
struct CSSScaleSurfaceDeclaration {
    #[webapi(accessor_property, name = "x", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSScale"), enumerable)]
    x: (),
    #[webapi(accessor_property, name = "y", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSScale"), enumerable)]
    y: (),
    #[webapi(accessor_property, name = "z", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSScale"), enumerable)]
    z: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSSkew)]
struct CSSSkewSurfaceDeclaration {
    #[webapi(accessor_property, name = "ax", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSSkew"), enumerable)]
    ax: (),
    #[webapi(accessor_property, name = "ay", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSSkew"), enumerable)]
    ay: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSSkewX)]
struct CSSSkewXSurfaceDeclaration {
    #[webapi(accessor_property, name = "ax", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSSkewX"), enumerable)]
    ax: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSSkewY)]
struct CSSSkewYSurfaceDeclaration {
    #[webapi(accessor_property, name = "ay", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSSkewY"), enumerable)]
    ay: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSTransformComponent)]
struct CSSTransformComponentSurfaceDeclaration {
    #[webapi(accessor_property, name = "is2D", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSTransformComponent"), enumerable)]
    is2_d: (),
    #[webapi(method, name = "toMatrix", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSTransformComponent"), enumerable)]
    to_matrix: (),
    #[webapi(method, name = "toString", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CSSTransformComponent"), enumerable)]
    to_string: (),
}

/// 参数为作用域、模板和接口名；按固定源码序列安装纯占位成员，无返回值或 Rust 错误；只在模板创建时调用，不排序 Realm 对象。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "Accelerometer" => {
            AccelerometerSurfaceDeclaration::initialize_template(scope, template);
            AccelerometerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "AnimationTrigger" => {
            AnimationTriggerSurfaceDeclaration::initialize_template(scope, template);
            AnimationTriggerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "AudioBufferSourceNode" => {
            AudioBufferSourceNodeSurfaceDeclaration::initialize_template(scope, template);
            AudioBufferSourceNodeSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "AudioData" => {
            AudioDataSurfaceDeclaration::initialize_template(scope, template);
            AudioDataSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "AudioDecoder" => {
            AudioDecoderSurfaceDeclaration::initialize_template(scope, template);
            AudioDecoderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "AudioEncoder" => {
            AudioEncoderSurfaceDeclaration::initialize_template(scope, template);
            AudioEncoderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "AudioListener" => {
            AudioListenerSurfaceDeclaration::initialize_template(scope, template);
            AudioListenerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "AudioParamMap" => {
            AudioParamMapSurfaceDeclaration::initialize_template(scope, template);
            AudioParamMapSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "AudioPlaybackStats" => {
            AudioPlaybackStatsSurfaceDeclaration::initialize_template(scope, template);
            AudioPlaybackStatsSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "AudioScheduledSourceNode" => {
            AudioScheduledSourceNodeSurfaceDeclaration::initialize_template(scope, template);
            AudioScheduledSourceNodeSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "AuthenticatorAssertionResponse" => {
            AuthenticatorAssertionResponseSurfaceDeclaration::initialize_template(scope, template);
            AuthenticatorAssertionResponseSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "AuthenticatorAttestationResponse" => {
            AuthenticatorAttestationResponseSurfaceDeclaration::initialize_template(
                scope, template,
            );
            AuthenticatorAttestationResponseSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "AuthenticatorResponse" => {
            AuthenticatorResponseSurfaceDeclaration::initialize_template(scope, template);
            AuthenticatorResponseSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "BackgroundFetchManager" => {
            BackgroundFetchManagerSurfaceDeclaration::initialize_template(scope, template);
            BackgroundFetchManagerSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "BackgroundFetchRecord" => {
            BackgroundFetchRecordSurfaceDeclaration::initialize_template(scope, template);
            BackgroundFetchRecordSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "BackgroundFetchRegistration" => {
            BackgroundFetchRegistrationSurfaceDeclaration::initialize_template(scope, template);
            BackgroundFetchRegistrationSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "BarProp" => {
            BarPropSurfaceDeclaration::initialize_template(scope, template);
            BarPropSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "BeforeInstallPromptEvent" => {
            BeforeInstallPromptEventSurfaceDeclaration::initialize_template(scope, template);
            BeforeInstallPromptEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "Bluetooth" => {
            BluetoothSurfaceDeclaration::initialize_template(scope, template);
            BluetoothSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "BluetoothCharacteristicProperties" => {
            BluetoothCharacteristicPropertiesSurfaceDeclaration::initialize_template(
                scope, template,
            );
            BluetoothCharacteristicPropertiesSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "BluetoothDevice" => {
            BluetoothDeviceSurfaceDeclaration::initialize_template(scope, template);
            BluetoothDeviceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "BluetoothRemoteGATTCharacteristic" => {
            BluetoothRemoteGATTCharacteristicSurfaceDeclaration::initialize_template(
                scope, template,
            );
            BluetoothRemoteGATTCharacteristicSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "BluetoothRemoteGATTDescriptor" => {
            BluetoothRemoteGATTDescriptorSurfaceDeclaration::initialize_template(scope, template);
            BluetoothRemoteGATTDescriptorSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "BluetoothRemoteGATTServer" => {
            BluetoothRemoteGATTServerSurfaceDeclaration::initialize_template(scope, template);
            BluetoothRemoteGATTServerSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "BluetoothRemoteGATTService" => {
            BluetoothRemoteGATTServiceSurfaceDeclaration::initialize_template(scope, template);
            BluetoothRemoteGATTServiceSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "BluetoothUUID" => {
            BluetoothUUIDSurfaceDeclaration::initialize_template(scope, template);
            BluetoothUUIDSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "BrowserCaptureMediaStreamTrack" => {
            BrowserCaptureMediaStreamTrackSurfaceDeclaration::initialize_template(scope, template);
            BrowserCaptureMediaStreamTrackSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "CSPViolationReportBody" => {
            CSPViolationReportBodySurfaceDeclaration::initialize_template(scope, template);
            CSPViolationReportBodySurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "CSSAnimation" => {
            CSSAnimationSurfaceDeclaration::initialize_template(scope, template);
            CSSAnimationSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSFunctionDeclarations" => {
            CSSFunctionDeclarationsSurfaceDeclaration::initialize_template(scope, template);
            CSSFunctionDeclarationsSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "CSSFunctionDescriptors" => {
            CSSFunctionDescriptorsSurfaceDeclaration::initialize_template(scope, template);
            CSSFunctionDescriptorsSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "CSSFunctionRule" => {
            CSSFunctionRuleSurfaceDeclaration::initialize_template(scope, template);
            CSSFunctionRuleSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSMathClamp" => {
            CSSMathClampSurfaceDeclaration::initialize_template(scope, template);
            CSSMathClampSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSMathInvert" => {
            CSSMathInvertSurfaceDeclaration::initialize_template(scope, template);
            CSSMathInvertSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSMathMax" => {
            CSSMathMaxSurfaceDeclaration::initialize_template(scope, template);
            CSSMathMaxSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSMathMin" => {
            CSSMathMinSurfaceDeclaration::initialize_template(scope, template);
            CSSMathMinSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSMathNegate" => {
            CSSMathNegateSurfaceDeclaration::initialize_template(scope, template);
            CSSMathNegateSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSMathProduct" => {
            CSSMathProductSurfaceDeclaration::initialize_template(scope, template);
            CSSMathProductSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSMathSum" => {
            CSSMathSumSurfaceDeclaration::initialize_template(scope, template);
            CSSMathSumSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSMathValue" => {
            CSSMathValueSurfaceDeclaration::initialize_template(scope, template);
            CSSMathValueSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSMatrixComponent" => {
            CSSMatrixComponentSurfaceDeclaration::initialize_template(scope, template);
            CSSMatrixComponentSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSNumericArray" => {
            CSSNumericArraySurfaceDeclaration::initialize_template(scope, template);
            CSSNumericArraySurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSPerspective" => {
            CSSPerspectiveSurfaceDeclaration::initialize_template(scope, template);
            CSSPerspectiveSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSPositionTryRule" => {
            CSSPositionTryRuleSurfaceDeclaration::initialize_template(scope, template);
            CSSPositionTryRuleSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSPositionValue" => {
            CSSPositionValueSurfaceDeclaration::initialize_template(scope, template);
            CSSPositionValueSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSPseudoElement" => {
            CSSPseudoElementSurfaceDeclaration::initialize_template(scope, template);
            CSSPseudoElementSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSRotate" => {
            CSSRotateSurfaceDeclaration::initialize_template(scope, template);
            CSSRotateSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSScale" => {
            CSSScaleSurfaceDeclaration::initialize_template(scope, template);
            CSSScaleSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSSkew" => {
            CSSSkewSurfaceDeclaration::initialize_template(scope, template);
            CSSSkewSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSSkewX" => {
            CSSSkewXSurfaceDeclaration::initialize_template(scope, template);
            CSSSkewXSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSSkewY" => {
            CSSSkewYSurfaceDeclaration::initialize_template(scope, template);
            CSSSkewYSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "CSSTransformComponent" => {
            CSSTransformComponentSurfaceDeclaration::initialize_template(scope, template);
            CSSTransformComponentSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}
