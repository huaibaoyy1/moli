use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

fn performance_server_timing_name_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::PerformanceServerTiming::is_instance(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(v8::String::new(scope, "").unwrap().into());
}

fn performance_server_timing_duration_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::PerformanceServerTiming::is_instance(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(v8::Number::new(scope, 0.0).into());
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::LaunchParams)]
struct LaunchParamsSurfaceDeclaration {
    #[webapi(accessor_property, name = "targetURL", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LaunchParams"), enumerable)]
    target_url: (),
    #[webapi(accessor_property, name = "files", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LaunchParams"), enumerable)]
    files: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::LaunchQueue)]
struct LaunchQueueSurfaceDeclaration {
    #[webapi(method, name = "setConsumer", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LaunchQueue"), enumerable)]
    set_consumer: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::LayoutShift)]
struct LayoutShiftSurfaceDeclaration {
    #[webapi(accessor_property, name = "value", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LayoutShift"), enumerable)]
    value: (),
    #[webapi(accessor_property, name = "hadRecentInput", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LayoutShift"), enumerable)]
    had_recent_input: (),
    #[webapi(accessor_property, name = "lastInputTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LayoutShift"), enumerable)]
    last_input_time: (),
    #[webapi(accessor_property, name = "sources", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LayoutShift"), enumerable)]
    sources: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LayoutShift"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::LayoutShiftAttribution)]
struct LayoutShiftAttributionSurfaceDeclaration {
    #[webapi(accessor_property, name = "node", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LayoutShiftAttribution"), enumerable)]
    node: (),
    #[webapi(accessor_property, name = "previousRect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LayoutShiftAttribution"), enumerable)]
    previous_rect: (),
    #[webapi(accessor_property, name = "currentRect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "LayoutShiftAttribution"), enumerable)]
    current_rect: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LayoutShiftAttribution"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Lock)]
struct LockSurfaceDeclaration {
    #[webapi(accessor_property, name = "name", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Lock"), enumerable)]
    name: (),
    #[webapi(accessor_property, name = "mode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Lock"), enumerable)]
    mode: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::LockManager)]
struct LockManagerSurfaceDeclaration {
    #[webapi(method, name = "query", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LockManager"), enumerable)]
    query: (),
    #[webapi(method, name = "request", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "LockManager"), enumerable)]
    request: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MIDIConnectionEvent)]
struct MIDIConnectionEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "port", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIConnectionEvent"), enumerable)]
    port: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MIDIMessageEvent)]
struct MIDIMessageEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "data", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIMessageEvent"), enumerable)]
    data: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaElementAudioSourceNode)]
struct MediaElementAudioSourceNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "mediaElement", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaElementAudioSourceNode"), enumerable)]
    media_element: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaEncryptedEvent)]
struct MediaEncryptedEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "initDataType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaEncryptedEvent"), enumerable)]
    init_data_type: (),
    #[webapi(accessor_property, name = "initData", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaEncryptedEvent"), enumerable)]
    init_data: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaKeyMessageEvent)]
struct MediaKeyMessageEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "messageType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaKeyMessageEvent"), enumerable)]
    message_type: (),
    #[webapi(accessor_property, name = "message", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaKeyMessageEvent"), enumerable)]
    message: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaKeySession)]
struct MediaKeySessionSurfaceDeclaration {
    #[webapi(accessor_property, name = "sessionId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    session_id: (),
    #[webapi(accessor_property, name = "expiration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    expiration: (),
    #[webapi(accessor_property, name = "closed", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    closed: (),
    #[webapi(accessor_property, name = "keyStatuses", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    key_statuses: (),
    #[webapi(accessor_property, name = "onkeystatuseschange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    onkeystatuseschange: (),
    #[webapi(accessor_property, name = "onmessage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    onmessage: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    close: (),
    #[webapi(method, name = "generateRequest", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    generate_request: (),
    #[webapi(method, name = "load", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    load: (),
    #[webapi(method, name = "remove", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    remove: (),
    #[webapi(method, name = "update", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeySession"), enumerable)]
    update: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaKeyStatusMap)]
struct MediaKeyStatusMapSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaKeyStatusMap"), enumerable)]
    size: (),
    #[webapi(method, name = "get", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeyStatusMap"), enumerable)]
    get: (),
    #[webapi(method, name = "has", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeyStatusMap"), enumerable)]
    has: (),
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeyStatusMap"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeyStatusMap"), enumerable)]
    for_each: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeyStatusMap"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeyStatusMap"), enumerable)]
    values: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeyStatusMap"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaKeySystemAccess)]
struct MediaKeySystemAccessSurfaceDeclaration {
    #[webapi(accessor_property, name = "keySystem", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaKeySystemAccess"), enumerable)]
    key_system: (),
    #[webapi(method, name = "createMediaKeys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeySystemAccess"), enumerable)]
    create_media_keys: (),
    #[webapi(method, name = "getConfiguration", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeySystemAccess"), enumerable)]
    get_configuration: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaKeys)]
struct MediaKeysSurfaceDeclaration {
    #[webapi(method, name = "createSession", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeys"), enumerable)]
    create_session: (),
    #[webapi(method, name = "setServerCertificate", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeys"), enumerable)]
    set_server_certificate: (),
    #[webapi(method, name = "getStatusForPolicy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaKeys"), enumerable)]
    get_status_for_policy: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaMetadata)]
struct MediaMetadataSurfaceDeclaration {
    #[webapi(accessor_property, name = "title", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaMetadata"), enumerable)]
    title: (),
    #[webapi(accessor_property, name = "artist", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaMetadata"), enumerable)]
    artist: (),
    #[webapi(accessor_property, name = "album", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaMetadata"), enumerable)]
    album: (),
    #[webapi(accessor_property, name = "artwork", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaMetadata"), enumerable)]
    artwork: (),
    #[webapi(accessor_property, name = "chapterInfo", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaMetadata"), enumerable)]
    chapter_info: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStream)]
struct MediaStreamSurfaceDeclaration {
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "active", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    active: (),
    #[webapi(accessor_property, name = "onaddtrack", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    onaddtrack: (),
    #[webapi(accessor_property, name = "onremovetrack", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    onremovetrack: (),
    #[webapi(accessor_property, name = "onactive", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    onactive: (),
    #[webapi(accessor_property, name = "oninactive", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    oninactive: (),
    #[webapi(method, name = "addTrack", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    add_track: (),
    #[webapi(method, name = "clone", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    clone: (),
    #[webapi(method, name = "getAudioTracks", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    get_audio_tracks: (),
    #[webapi(method, name = "getTrackById", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    get_track_by_id: (),
    #[webapi(method, name = "getTracks", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    get_tracks: (),
    #[webapi(method, name = "getVideoTracks", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    get_video_tracks: (),
    #[webapi(method, name = "removeTrack", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStream"), enumerable)]
    remove_track: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamAudioDestinationNode)]
struct MediaStreamAudioDestinationNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "stream", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamAudioDestinationNode"), enumerable)]
    stream: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamAudioSourceNode)]
struct MediaStreamAudioSourceNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "mediaStream", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamAudioSourceNode"), enumerable)]
    media_stream: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamTrackAudioStats)]
struct MediaStreamTrackAudioStatsSurfaceDeclaration {
    #[webapi(accessor_property, name = "deliveredFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    delivered_frames: (),
    #[webapi(accessor_property, name = "deliveredFramesDuration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    delivered_frames_duration: (),
    #[webapi(accessor_property, name = "totalFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    total_frames: (),
    #[webapi(accessor_property, name = "totalFramesDuration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    total_frames_duration: (),
    #[webapi(accessor_property, name = "latency", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    latency: (),
    #[webapi(accessor_property, name = "averageLatency", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    average_latency: (),
    #[webapi(accessor_property, name = "minimumLatency", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    minimum_latency: (),
    #[webapi(accessor_property, name = "maximumLatency", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    maximum_latency: (),
    #[webapi(method, name = "resetLatency", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    reset_latency: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrackAudioStats"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamTrackEvent)]
struct MediaStreamTrackEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "track", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackEvent"), enumerable)]
    track: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamTrackGenerator)]
struct MediaStreamTrackGeneratorSurfaceDeclaration {
    #[webapi(accessor_property, name = "writable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackGenerator"), enumerable)]
    writable: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamTrackProcessor)]
struct MediaStreamTrackProcessorSurfaceDeclaration {
    #[webapi(accessor_property, name = "readable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackProcessor"), enumerable)]
    readable: (),
    #[webapi(accessor_property, name = "totalFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackProcessor"), enumerable)]
    total_frames: (),
    #[webapi(accessor_property, name = "discardedFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackProcessor"), enumerable)]
    discarded_frames: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamTrackVideoStats)]
struct MediaStreamTrackVideoStatsSurfaceDeclaration {
    #[webapi(accessor_property, name = "deliveredFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackVideoStats"), enumerable)]
    delivered_frames: (),
    #[webapi(accessor_property, name = "discardedFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackVideoStats"), enumerable)]
    discarded_frames: (),
    #[webapi(accessor_property, name = "totalFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrackVideoStats"), enumerable)]
    total_frames: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrackVideoStats"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NavigatorLogin)]
struct NavigatorLoginSurfaceDeclaration {
    #[webapi(method, name = "setStatus", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "NavigatorLogin"), enumerable)]
    set_status: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NavigatorManagedData)]
struct NavigatorManagedDataSurfaceDeclaration {
    #[webapi(accessor_property, name = "onmanagedconfigurationchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "NavigatorManagedData::onmanagedconfigurationchange"), enumerable)]
    onmanagedconfigurationchange: (),
    #[webapi(method, name = "getManagedConfiguration", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "NavigatorManagedData"), enumerable)]
    get_managed_configuration: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NodeRange)]
struct NodeRangeSurfaceDeclaration {
    #[webapi(accessor_property, name = "startContainer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "NodeRange"), enumerable)]
    start_container: (),
    #[webapi(accessor_property, name = "endContainer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "NodeRange"), enumerable)]
    end_container: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NotRestoredReasonDetails)]
struct NotRestoredReasonDetailsSurfaceDeclaration {
    #[webapi(accessor_property, name = "reason", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "NotRestoredReasonDetails"), enumerable)]
    reason: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "NotRestoredReasonDetails"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NotRestoredReasons)]
struct NotRestoredReasonsSurfaceDeclaration {
    #[webapi(accessor_property, name = "src", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "NotRestoredReasons"), enumerable)]
    src: (),
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "NotRestoredReasons"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "name", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "NotRestoredReasons"), enumerable)]
    name: (),
    #[webapi(accessor_property, name = "url", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "NotRestoredReasons"), enumerable)]
    url: (),
    #[webapi(accessor_property, name = "reasons", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "NotRestoredReasons"), enumerable)]
    reasons: (),
    #[webapi(accessor_property, name = "children", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "NotRestoredReasons"), enumerable)]
    children: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "NotRestoredReasons"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::OTPCredential)]
struct OTPCredentialSurfaceDeclaration {
    #[webapi(accessor_property, name = "code", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "OTPCredential"), enumerable)]
    code: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Observable)]
struct ObservableSurfaceDeclaration {
    #[webapi(method, name = "catch", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    catch: (),
    #[webapi(method, name = "drop", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    drop: (),
    #[webapi(method, name = "every", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    every: (),
    #[webapi(method, name = "filter", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    filter: (),
    #[webapi(method, name = "finally", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    finally: (),
    #[webapi(method, name = "find", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    find: (),
    #[webapi(method, name = "first", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    first: (),
    #[webapi(method, name = "flatMap", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    flat_map: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    for_each: (),
    #[webapi(method, name = "inspect", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    inspect: (),
    #[webapi(method, name = "last", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    last: (),
    #[webapi(method, name = "map", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    map: (),
    #[webapi(method, name = "reduce", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    reduce: (),
    #[webapi(method, name = "some", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    some: (),
    #[webapi(method, name = "subscribe", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    subscribe: (),
    #[webapi(method, name = "switchMap", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    switch_map: (),
    #[webapi(method, name = "take", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    take: (),
    #[webapi(method, name = "takeUntil", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    take_until: (),
    #[webapi(method, name = "toArray", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    to_array: (),
    #[webapi(static_method, name = "from", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Observable"), enumerable)]
    from: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::OpaqueRange)]
struct OpaqueRangeSurfaceDeclaration {
    #[webapi(method, name = "disconnect", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "OpaqueRange"), enumerable)]
    disconnect: (),
    #[webapi(method, name = "getBoundingClientRect", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "OpaqueRange"), enumerable)]
    get_bounding_client_rect: (),
    #[webapi(method, name = "getClientRects", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "OpaqueRange"), enumerable)]
    get_client_rects: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::OrientationSensor)]
struct OrientationSensorSurfaceDeclaration {
    #[webapi(accessor_property, name = "quaternion", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "OrientationSensor"), enumerable)]
    quaternion: (),
    #[webapi(method, name = "populateMatrix", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "OrientationSensor"), enumerable)]
    populate_matrix: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::OverconstrainedError)]
struct OverconstrainedErrorSurfaceDeclaration {
    #[webapi(accessor_property, name = "constraint", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "OverconstrainedError"), enumerable)]
    constraint: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PageRevealEvent)]
struct PageRevealEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "viewTransition", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PageRevealEvent"), enumerable)]
    view_transition: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PageSwapEvent)]
struct PageSwapEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "viewTransition", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PageSwapEvent"), enumerable)]
    view_transition: (),
    #[webapi(accessor_property, name = "activation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PageSwapEvent"), enumerable)]
    activation: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PannerNode)]
struct PannerNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "panningModel", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    panning_model: (),
    #[webapi(accessor_property, name = "positionX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    position_x: (),
    #[webapi(accessor_property, name = "positionY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    position_y: (),
    #[webapi(accessor_property, name = "positionZ", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    position_z: (),
    #[webapi(accessor_property, name = "orientationX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    orientation_x: (),
    #[webapi(accessor_property, name = "orientationY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    orientation_y: (),
    #[webapi(accessor_property, name = "orientationZ", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    orientation_z: (),
    #[webapi(accessor_property, name = "distanceModel", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    distance_model: (),
    #[webapi(accessor_property, name = "refDistance", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    ref_distance: (),
    #[webapi(accessor_property, name = "maxDistance", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    max_distance: (),
    #[webapi(accessor_property, name = "rolloffFactor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    rolloff_factor: (),
    #[webapi(accessor_property, name = "coneInnerAngle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    cone_inner_angle: (),
    #[webapi(accessor_property, name = "coneOuterAngle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    cone_outer_angle: (),
    #[webapi(accessor_property, name = "coneOuterGain", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    cone_outer_gain: (),
    #[webapi(method, name = "setOrientation", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    set_orientation: (),
    #[webapi(method, name = "setPosition", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PannerNode"), enumerable)]
    set_position: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PasswordCredential)]
struct PasswordCredentialSurfaceDeclaration {
    #[webapi(accessor_property, name = "password", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PasswordCredential"), enumerable)]
    password: (),
    #[webapi(accessor_property, name = "name", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PasswordCredential"), enumerable)]
    name: (),
    #[webapi(accessor_property, name = "iconURL", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PasswordCredential"), enumerable)]
    icon_url: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PaymentAddress)]
struct PaymentAddressSurfaceDeclaration {
    #[webapi(accessor_property, name = "city", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    city: (),
    #[webapi(accessor_property, name = "country", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    country: (),
    #[webapi(accessor_property, name = "dependentLocality", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    dependent_locality: (),
    #[webapi(accessor_property, name = "organization", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    organization: (),
    #[webapi(accessor_property, name = "phone", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    phone: (),
    #[webapi(accessor_property, name = "postalCode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    postal_code: (),
    #[webapi(accessor_property, name = "recipient", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    recipient: (),
    #[webapi(accessor_property, name = "region", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    region: (),
    #[webapi(accessor_property, name = "sortingCode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    sorting_code: (),
    #[webapi(accessor_property, name = "addressLine", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    address_line: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PaymentAddress"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PaymentManager)]
struct PaymentManagerSurfaceDeclaration {
    #[webapi(accessor_property, name = "userHint", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PaymentManager"), enumerable)]
    user_hint: (),
    #[webapi(method, name = "enableDelegations", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PaymentManager"), enumerable)]
    enable_delegations: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PaymentMethodChangeEvent)]
struct PaymentMethodChangeEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "methodName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentMethodChangeEvent"), enumerable)]
    method_name: (),
    #[webapi(accessor_property, name = "methodDetails", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentMethodChangeEvent"), enumerable)]
    method_details: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PaymentRequest)]
struct PaymentRequestSurfaceDeclaration {
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "shippingAddress", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    shipping_address: (),
    #[webapi(accessor_property, name = "shippingOption", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    shipping_option: (),
    #[webapi(accessor_property, name = "shippingType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    shipping_type: (),
    #[webapi(accessor_property, name = "onshippingaddresschange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    onshippingaddresschange: (),
    #[webapi(accessor_property, name = "onshippingoptionchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    onshippingoptionchange: (),
    #[webapi(method, name = "abort", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    abort: (),
    #[webapi(method, name = "canMakePayment", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    can_make_payment: (),
    #[webapi(method, name = "hasEnrolledInstrument", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    has_enrolled_instrument: (),
    #[webapi(method, name = "show", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    show: (),
    #[webapi(accessor_property, name = "onpaymentmethodchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    onpaymentmethodchange: (),
    #[webapi(static_method, name = "getSecurePaymentConfirmationCapabilities", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    get_secure_payment_confirmation_capabilities: (),
    #[webapi(static_method, name = "securePaymentConfirmationAvailability", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PaymentRequest"), enumerable)]
    secure_payment_confirmation_availability: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PaymentRequestUpdateEvent)]
struct PaymentRequestUpdateEventSurfaceDeclaration {
    #[webapi(method, name = "updateWith", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PaymentRequestUpdateEvent"), enumerable)]
    update_with: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceElementTiming)]
struct PerformanceElementTimingSurfaceDeclaration {
    #[webapi(accessor_property, name = "renderTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    render_time: (),
    #[webapi(accessor_property, name = "loadTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    load_time: (),
    #[webapi(accessor_property, name = "intersectionRect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    intersection_rect: (),
    #[webapi(accessor_property, name = "identifier", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    identifier: (),
    #[webapi(accessor_property, name = "naturalWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    natural_width: (),
    #[webapi(accessor_property, name = "naturalHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    natural_height: (),
    #[webapi(accessor_property, name = "id", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    id: (),
    #[webapi(accessor_property, name = "element", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    element: (),
    #[webapi(accessor_property, name = "url", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    url: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    to_json: (),
    #[webapi(accessor_property, name = "paintTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    paint_time: (),
    #[webapi(accessor_property, name = "presentationTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceElementTiming"), enumerable)]
    presentation_time: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceEventTiming)]
struct PerformanceEventTimingSurfaceDeclaration {
    #[webapi(accessor_property, name = "processingStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceEventTiming"), enumerable)]
    processing_start: (),
    #[webapi(accessor_property, name = "processingEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceEventTiming"), enumerable)]
    processing_end: (),
    #[webapi(accessor_property, name = "cancelable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceEventTiming"), enumerable)]
    cancelable: (),
    #[webapi(accessor_property, name = "target", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceEventTiming"), enumerable)]
    target: (),
    #[webapi(accessor_property, name = "interactionId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceEventTiming"), enumerable)]
    interaction_id: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PerformanceEventTiming"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceLongAnimationFrameTiming)]
struct PerformanceLongAnimationFrameTimingSurfaceDeclaration {
    #[webapi(accessor_property, name = "renderStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceLongAnimationFrameTiming"), enumerable)]
    render_start: (),
    #[webapi(accessor_property, name = "styleAndLayoutStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceLongAnimationFrameTiming"), enumerable)]
    style_and_layout_start: (),
    #[webapi(accessor_property, name = "firstUIEventTimestamp", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceLongAnimationFrameTiming"), enumerable)]
    first_uievent_timestamp: (),
    #[webapi(accessor_property, name = "blockingDuration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceLongAnimationFrameTiming"), enumerable)]
    blocking_duration: (),
    #[webapi(accessor_property, name = "scripts", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceLongAnimationFrameTiming"), enumerable)]
    scripts: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PerformanceLongAnimationFrameTiming"), enumerable)]
    to_json: (),
    #[webapi(accessor_property, name = "paintTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceLongAnimationFrameTiming"), enumerable)]
    paint_time: (),
    #[webapi(accessor_property, name = "presentationTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceLongAnimationFrameTiming"), enumerable)]
    presentation_time: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceLongTaskTiming)]
struct PerformanceLongTaskTimingSurfaceDeclaration {
    #[webapi(accessor_property, name = "attribution", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceLongTaskTiming"), enumerable)]
    attribution: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PerformanceLongTaskTiming"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformancePaintTiming)]
struct PerformancePaintTimingSurfaceDeclaration {
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PerformancePaintTiming"), enumerable)]
    to_json: (),
    #[webapi(accessor_property, name = "paintTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformancePaintTiming"), enumerable)]
    paint_time: (),
    #[webapi(accessor_property, name = "presentationTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformancePaintTiming"), enumerable)]
    presentation_time: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceScriptTiming)]
struct PerformanceScriptTimingSurfaceDeclaration {
    #[webapi(accessor_property, name = "invokerType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    invoker_type: (),
    #[webapi(accessor_property, name = "invoker", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    invoker: (),
    #[webapi(accessor_property, name = "executionStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    execution_start: (),
    #[webapi(accessor_property, name = "forcedStyleAndLayoutDuration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    forced_style_and_layout_duration: (),
    #[webapi(accessor_property, name = "pauseDuration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    pause_duration: (),
    #[webapi(accessor_property, name = "sourceURL", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    source_url: (),
    #[webapi(accessor_property, name = "sourceFunctionName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    source_function_name: (),
    #[webapi(accessor_property, name = "sourceCharPosition", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    source_char_position: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    to_json: (),
    #[webapi(accessor_property, name = "windowAttribution", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    window_attribution: (),
    #[webapi(accessor_property, name = "window", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceScriptTiming"), enumerable)]
    window: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PerformanceServerTiming)]
struct PerformanceServerTimingSurfaceDeclaration {
    #[webapi(accessor_property, name = "name", getter = performance_server_timing_name_getter, enumerable)]
    name: (),
    #[webapi(accessor_property, name = "duration", getter = performance_server_timing_duration_getter, enumerable)]
    duration: (),
    #[webapi(accessor_property, name = "description", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PerformanceServerTiming::description"), enumerable)]
    description: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PerformanceServerTiming"), enumerable)]
    to_json: (),
}

/// 参数为作用域、模板和接口名；按固定源码序列安装纯占位成员，无返回值或 Rust 错误；只在模板创建时调用，不排序 Realm 对象。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "LaunchParams" => {
            LaunchParamsSurfaceDeclaration::initialize_template(scope, template);
            LaunchParamsSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "LaunchQueue" => {
            LaunchQueueSurfaceDeclaration::initialize_template(scope, template);
            LaunchQueueSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "LayoutShift" => {
            LayoutShiftSurfaceDeclaration::initialize_template(scope, template);
            LayoutShiftSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "LayoutShiftAttribution" => {
            LayoutShiftAttributionSurfaceDeclaration::initialize_template(scope, template);
            LayoutShiftAttributionSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "Lock" => {
            LockSurfaceDeclaration::initialize_template(scope, template);
            LockSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "LockManager" => {
            LockManagerSurfaceDeclaration::initialize_template(scope, template);
            LockManagerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MIDIConnectionEvent" => {
            MIDIConnectionEventSurfaceDeclaration::initialize_template(scope, template);
            MIDIConnectionEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MIDIMessageEvent" => {
            MIDIMessageEventSurfaceDeclaration::initialize_template(scope, template);
            MIDIMessageEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MediaElementAudioSourceNode" => {
            MediaElementAudioSourceNodeSurfaceDeclaration::initialize_template(scope, template);
            MediaElementAudioSourceNodeSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "MediaEncryptedEvent" => {
            MediaEncryptedEventSurfaceDeclaration::initialize_template(scope, template);
            MediaEncryptedEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MediaKeyMessageEvent" => {
            MediaKeyMessageEventSurfaceDeclaration::initialize_template(scope, template);
            MediaKeyMessageEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MediaKeySession" => {
            MediaKeySessionSurfaceDeclaration::initialize_template(scope, template);
            MediaKeySessionSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MediaKeyStatusMap" => {
            MediaKeyStatusMapSurfaceDeclaration::initialize_template(scope, template);
            MediaKeyStatusMapSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MediaKeySystemAccess" => {
            MediaKeySystemAccessSurfaceDeclaration::initialize_template(scope, template);
            MediaKeySystemAccessSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MediaKeys" => {
            MediaKeysSurfaceDeclaration::initialize_template(scope, template);
            MediaKeysSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MediaMetadata" => {
            MediaMetadataSurfaceDeclaration::initialize_template(scope, template);
            MediaMetadataSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MediaStream" => {
            MediaStreamSurfaceDeclaration::initialize_template(scope, template);
            MediaStreamSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "MediaStreamAudioDestinationNode" => {
            MediaStreamAudioDestinationNodeSurfaceDeclaration::initialize_template(scope, template);
            MediaStreamAudioDestinationNodeSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "MediaStreamAudioSourceNode" => {
            MediaStreamAudioSourceNodeSurfaceDeclaration::initialize_template(scope, template);
            MediaStreamAudioSourceNodeSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "MediaStreamTrackAudioStats" => {
            MediaStreamTrackAudioStatsSurfaceDeclaration::initialize_template(scope, template);
            MediaStreamTrackAudioStatsSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "MediaStreamTrackEvent" => {
            MediaStreamTrackEventSurfaceDeclaration::initialize_template(scope, template);
            MediaStreamTrackEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "MediaStreamTrackGenerator" => {
            MediaStreamTrackGeneratorSurfaceDeclaration::initialize_template(scope, template);
            MediaStreamTrackGeneratorSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "MediaStreamTrackProcessor" => {
            MediaStreamTrackProcessorSurfaceDeclaration::initialize_template(scope, template);
            MediaStreamTrackProcessorSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "MediaStreamTrackVideoStats" => {
            MediaStreamTrackVideoStatsSurfaceDeclaration::initialize_template(scope, template);
            MediaStreamTrackVideoStatsSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "NavigatorLogin" => {
            NavigatorLoginSurfaceDeclaration::initialize_template(scope, template);
            NavigatorLoginSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "NavigatorManagedData" => {
            NavigatorManagedDataSurfaceDeclaration::initialize_template(scope, template);
            NavigatorManagedDataSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "NodeRange" => {
            NodeRangeSurfaceDeclaration::initialize_template(scope, template);
            NodeRangeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "NotRestoredReasonDetails" => {
            NotRestoredReasonDetailsSurfaceDeclaration::initialize_template(scope, template);
            NotRestoredReasonDetailsSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "NotRestoredReasons" => {
            NotRestoredReasonsSurfaceDeclaration::initialize_template(scope, template);
            NotRestoredReasonsSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "OTPCredential" => {
            OTPCredentialSurfaceDeclaration::initialize_template(scope, template);
            OTPCredentialSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Observable" => {
            ObservableSurfaceDeclaration::initialize_template(scope, template);
            ObservableSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "OpaqueRange" => {
            OpaqueRangeSurfaceDeclaration::initialize_template(scope, template);
            OpaqueRangeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "OrientationSensor" => {
            OrientationSensorSurfaceDeclaration::initialize_template(scope, template);
            OrientationSensorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "OverconstrainedError" => {
            OverconstrainedErrorSurfaceDeclaration::initialize_template(scope, template);
            OverconstrainedErrorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PageRevealEvent" => {
            PageRevealEventSurfaceDeclaration::initialize_template(scope, template);
            PageRevealEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PageSwapEvent" => {
            PageSwapEventSurfaceDeclaration::initialize_template(scope, template);
            PageSwapEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PannerNode" => {
            PannerNodeSurfaceDeclaration::initialize_template(scope, template);
            PannerNodeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PasswordCredential" => {
            PasswordCredentialSurfaceDeclaration::initialize_template(scope, template);
            PasswordCredentialSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PaymentAddress" => {
            PaymentAddressSurfaceDeclaration::initialize_template(scope, template);
            PaymentAddressSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PaymentManager" => {
            PaymentManagerSurfaceDeclaration::initialize_template(scope, template);
            PaymentManagerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PaymentMethodChangeEvent" => {
            PaymentMethodChangeEventSurfaceDeclaration::initialize_template(scope, template);
            PaymentMethodChangeEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PaymentRequest" => {
            PaymentRequestSurfaceDeclaration::initialize_template(scope, template);
            PaymentRequestSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PaymentRequestUpdateEvent" => {
            PaymentRequestUpdateEventSurfaceDeclaration::initialize_template(scope, template);
            PaymentRequestUpdateEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceElementTiming" => {
            PerformanceElementTimingSurfaceDeclaration::initialize_template(scope, template);
            PerformanceElementTimingSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceEventTiming" => {
            PerformanceEventTimingSurfaceDeclaration::initialize_template(scope, template);
            PerformanceEventTimingSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceLongAnimationFrameTiming" => {
            PerformanceLongAnimationFrameTimingSurfaceDeclaration::initialize_template(
                scope, template,
            );
            PerformanceLongAnimationFrameTimingSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceLongTaskTiming" => {
            PerformanceLongTaskTimingSurfaceDeclaration::initialize_template(scope, template);
            PerformanceLongTaskTimingSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformancePaintTiming" => {
            PerformancePaintTimingSurfaceDeclaration::initialize_template(scope, template);
            PerformancePaintTimingSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceScriptTiming" => {
            PerformanceScriptTimingSurfaceDeclaration::initialize_template(scope, template);
            PerformanceScriptTimingSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "PerformanceServerTiming" => {
            PerformanceServerTimingSurfaceDeclaration::initialize_template(scope, template);
            PerformanceServerTimingSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}
