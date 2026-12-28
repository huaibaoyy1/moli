//! Source-owned declarations for interfaces that previously fell through bulk surface installation.

use crate::{util::{throw_type_error, v8str}, web_api_interfaces};
use moli_webapi_declare::{implements_interface, v8, WebApiFunctionTemplate};

/// 为尚未实现业务语义的接口提供 receiver-safe 的空 method。
/// 参数：scope 为 V8 作用域，args 包含 receiver 和调用参数，rv 为返回槽。
/// 返回：合法 receiver 返回 undefined。
/// 异常：receiver 不符合接口品牌时抛出 TypeError。
/// 调用注意：callback data 必须为接口名，原 DOM owner 迁移占位成员时共用此回调。
pub(crate) fn remaining_surface_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !remaining_surface_receiver_ok(scope, &args) { return; }
    rv.set(v8::undefined(scope).into());
}

fn remaining_surface_static_method<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    rv.set(v8::undefined(scope).into());
}

fn remaining_surface_receiver_ok<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> bool {
    let interface = args.data().to_rust_string_lossy(scope);
    if implements_interface(scope, args.this(), &interface) { return true; }
    throw_type_error(scope, "Illegal invocation");
    false
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebkitMediaStream, enumerable)]
struct WebkitMediaStreamPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    id: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    active: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    onaddtrack: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    onremovetrack: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    onactive: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    oninactive: (),
    #[webapi(method, name = "addTrack", length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    add_track: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    clone: (),
    #[webapi(method, name = "getAudioTracks", length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    get_audio_tracks: (),
    #[webapi(method, name = "getTrackById", length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    get_track_by_id: (),
    #[webapi(method, name = "getTracks", length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    get_tracks: (),
    #[webapi(method, name = "getVideoTracks", length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    get_video_tracks: (),
    #[webapi(method, name = "removeTrack", length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "webkitMediaStream"), enumerable)]
    remove_track: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::VideoPlaybackQuality, enumerable)]
struct VideoPlaybackQualityPrototypeDeclaration {
    #[webapi(accessor_property, name = "creationTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoPlaybackQuality"), enumerable)]
    creation_time: (),
    #[webapi(accessor_property, name = "totalVideoFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoPlaybackQuality"), enumerable)]
    total_video_frames: (),
    #[webapi(accessor_property, name = "droppedVideoFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoPlaybackQuality"), enumerable)]
    dropped_video_frames: (),
    #[webapi(accessor_property, name = "corruptedVideoFrames", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoPlaybackQuality"), enumerable)]
    corrupted_video_frames: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Path2D, enumerable)]
struct Path2DPrototypeDeclaration {
    #[webapi(method = "addPath", length = 1, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "addPath"), enumerable)]
    add_path: (),
    #[webapi(method = "roundRect", length = 4, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "roundRect"), enumerable)]
    round_rect: (),
    #[webapi(method = "arc", length = 5, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "arc"), enumerable)]
    arc: (),
    #[webapi(method = "arcTo", length = 5, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "arcTo"), enumerable)]
    arc_to: (),
    #[webapi(method = "bezierCurveTo", length = 6, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "bezierCurveTo"), enumerable)]
    bezier_curve_to: (),
    #[webapi(method = "closePath", length = 0, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "closePath"), enumerable)]
    close_path: (),
    #[webapi(method = "ellipse", length = 7, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "ellipse"), enumerable)]
    ellipse: (),
    #[webapi(method = "lineTo", length = 2, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "lineTo"), enumerable)]
    line_to: (),
    #[webapi(method = "moveTo", length = 2, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "moveTo"), enumerable)]
    move_to: (),
    #[webapi(method = "quadraticCurveTo", length = 4, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "quadraticCurveTo"), enumerable)]
    quadratic_curve_to: (),
    #[webapi(method = "rect", length = 4, callback = crate::context_bootstrap::canvas::path_2d_method_callback, data = crate::util::v8str(scope, "rect"), enumerable)]
    rect: (),
}


#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamTrack, enumerable)]
struct MediaStreamTrackPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    kind: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    id: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    label: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    enabled: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    muted: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    onmute: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    onunmute: (),
    #[webapi(accessor_property, name = "readyState", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    ready_state: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    onended: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    stats: (),
    #[webapi(accessor_property, name = "contentHint", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    content_hint: (),
    #[webapi(method, name = "applyConstraints", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable, returns_promise)]
    apply_constraints: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    clone: (),
    #[webapi(method, name = "getCapabilities", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    get_capabilities: (),
    #[webapi(method, name = "getConstraints", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    get_constraints: (),
    #[webapi(method, name = "getSettings", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    get_settings: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    stop: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    oncapturehandlechange: (),
    #[webapi(method, name = "getCaptureHandle", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaStreamTrack"), enumerable)]
    get_capture_handle: (),
}


#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBCursorWithValue, enumerable)]
struct IDBCursorWithValuePrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::indexed_db::idb_cursor_with_value_getter_callback, enumerable)]
    value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLMapElement, enumerable)]
struct HTMLMapElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::native_bridge::element::map_areas_getter, enumerable)]
    areas: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::EncodedVideoChunk, enumerable)]
struct EncodedVideoChunkPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EncodedVideoChunk"), enumerable)]
    type_: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EncodedVideoChunk"), enumerable)]
    timestamp: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EncodedVideoChunk"), enumerable)]
    duration: (),
    #[webapi(accessor_property, name = "byteLength", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "EncodedVideoChunk"), enumerable)]
    byte_length: (),
    #[webapi(method, name = "copyTo", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "EncodedVideoChunk"), enumerable)]
    copy_to: (),
}


#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMQuad, enumerable)]
struct DOMQuadConstructorDeclaration {
    #[webapi(static_method, name = "fromQuad", length = 0, callback = crate::context_bootstrap::constructors::data_objects::dom_quad_static_callback, data = crate::util::v8str(scope, "fromQuad"), enumerable)]
    from_quad: (),
    #[webapi(static_method, name = "fromRect", length = 0, callback = crate::context_bootstrap::constructors::data_objects::dom_quad_static_callback, data = crate::util::v8str(scope, "fromRect"), enumerable)]
    from_rect: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMQuad, enumerable)]
struct DOMQuadPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DOMQuad"), enumerable)]
    p1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DOMQuad"), enumerable)]
    p2: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DOMQuad"), enumerable)]
    p3: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "DOMQuad"), enumerable)]
    p4: (),
    #[webapi(method, name = "getBounds", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "DOMQuad"), enumerable)]
    get_bounds: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "DOMQuad"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ContentVisibilityAutoStateChangeEvent, enumerable)]
struct ContentVisibilityAutoStateChangeEventPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ContentVisibilityAutoStateChangeEvent"), enumerable)]
    skipped: (),
}


#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CanvasPattern, enumerable, receiver)]
struct CanvasPatternPrototypeDeclaration {
    #[webapi(method, name = "setTransform", length = 0, callback = crate::context_bootstrap::canvas::canvas_pattern_set_transform_callback, enumerable)]
    set_transform: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CanvasCaptureMediaStreamTrack, enumerable)]
struct CanvasCaptureMediaStreamTrackPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "CanvasCaptureMediaStreamTrack"), enumerable)]
    canvas: (),
    #[webapi(method, name = "requestFrame", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "CanvasCaptureMediaStreamTrack"), enumerable)]
    request_frame: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSNumericValue, enumerable)]
struct CSSNumericValueConstructorDeclaration {
    #[webapi(static_method, length = 1, callback = remaining_surface_static_method, enumerable)]
    parse: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSNumericValue, enumerable)]
struct CSSNumericValuePrototypeDeclaration {
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "CSSNumericValue"), enumerable)]
    add: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "CSSNumericValue"), enumerable)]
    div: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "CSSNumericValue"), enumerable)]
    equals: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "CSSNumericValue"), enumerable)]
    max: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "CSSNumericValue"), enumerable)]
    min: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "CSSNumericValue"), enumerable)]
    mul: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "CSSNumericValue"), enumerable)]
    sub: (),
    #[webapi(method, length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "CSSNumericValue"), enumerable)]
    to: (),
    #[webapi(method, name = "toSum", length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "CSSNumericValue"), enumerable)]
    to_sum: (),
    #[webapi(method, name = "type", length = 0, callback = crate::context_bootstrap::css_runtime::typed_om::math::css_numeric_value_type_callback, enumerable)]
    type_: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BeforeUnloadEvent, enumerable)]
struct BeforeUnloadEventPrototypeDeclaration {
    #[webapi(accessor_property, name = "returnValue", getter = crate::context_bootstrap::events::before_unload_event_return_value_getter, setter = crate::context_bootstrap::events::before_unload_event_return_value_setter, enumerable)]
    return_value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AnimationTimeline, enumerable)]
struct AnimationTimelinePrototypeDeclaration {
    #[webapi(accessor_property, name = "currentTime", getter = crate::context_bootstrap::constructors::data_objects::animation_timeline_getter, data = crate::util::v8str(scope, "currentTime"), enumerable)]
    current_time: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::constructors::data_objects::animation_timeline_getter, data = crate::util::v8str(scope, "duration"), enumerable)]
    duration: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AnimationPlaybackEvent, enumerable)]
struct AnimationPlaybackEventPrototypeDeclaration {
    #[webapi(accessor_property, name = "currentTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AnimationPlaybackEvent"), enumerable)]
    current_time: (),
    #[webapi(accessor_property, name = "timelineTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "AnimationPlaybackEvent"), enumerable)]
    timeline_time: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AnimationEffect, enumerable)]
struct AnimationEffectPrototypeDeclaration {
    #[webapi(method, name = "getComputedTiming", length = 0, callback = crate::context_bootstrap::animation_effect_get_computed_timing, enumerable)]
    get_computed_timing: (),
    #[webapi(method, name = "getTiming", length = 0, callback = crate::context_bootstrap::animation_effect_get_timing, enumerable)]
    get_timing: (),
    #[webapi(method, name = "updateTiming", length = 0, callback = crate::context_bootstrap::animation_effect_update_timing, enumerable)]
    update_timing: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MIDIAccess, enumerable)]
struct MIDIAccessPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIAccess"), enumerable)]
    inputs: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIAccess"), enumerable)]
    outputs: (),
    #[webapi(accessor_property, name = "sysexEnabled", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIAccess"), enumerable)]
    sysex_enabled: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MIDIAccess"), enumerable)]
    onstatechange: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MIDIInput, enumerable)]
struct MIDIInputPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MIDIInput"), enumerable)]
    onmidimessage: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MIDIInputMap, enumerable)]
struct MIDIInputMapPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIInputMap"), enumerable)]
    size: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIInputMap"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIInputMap"), enumerable)]
    for_each: (),
    #[webapi(method, length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIInputMap"), enumerable)]
    get: (),
    #[webapi(method, length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIInputMap"), enumerable)]
    has: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIInputMap"), enumerable)]
    keys: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIInputMap"), enumerable)]
    values: (),
    #[webapi(alias = "entries", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MIDIOutput, enumerable)]
struct MIDIOutputPrototypeDeclaration {
    #[webapi(method, length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIOutput"), enumerable)]
    send: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MIDIOutputMap, enumerable)]
struct MIDIOutputMapPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIOutputMap"), enumerable)]
    size: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIOutputMap"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIOutputMap"), enumerable)]
    for_each: (),
    #[webapi(method, length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIOutputMap"), enumerable)]
    get: (),
    #[webapi(method, length = 1, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIOutputMap"), enumerable)]
    has: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIOutputMap"), enumerable)]
    keys: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIOutputMap"), enumerable)]
    values: (),
    #[webapi(alias = "entries", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MIDIPort, enumerable)]
struct MIDIPortPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIPort"), enumerable)]
    connection: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIPort"), enumerable)]
    id: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIPort"), enumerable)]
    manufacturer: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIPort"), enumerable)]
    name: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIPort"), enumerable)]
    state: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIPort"), enumerable)]
    type_: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MIDIPort"), enumerable)]
    version: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MIDIPort"), enumerable)]
    onstatechange: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIPort"), enumerable, returns_promise)]
    close: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "MIDIPort"), enumerable, returns_promise)]
    open: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PaymentResponse, enumerable)]
struct PaymentResponsePrototypeDeclaration {
    #[webapi(accessor_property, name = "requestId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    request_id: (),
    #[webapi(accessor_property, name = "methodName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    method_name: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    details: (),
    #[webapi(accessor_property, name = "shippingAddress", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    shipping_address: (),
    #[webapi(accessor_property, name = "shippingOption", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    shipping_option: (),
    #[webapi(accessor_property, name = "payerName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    payer_name: (),
    #[webapi(accessor_property, name = "payerEmail", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    payer_email: (),
    #[webapi(accessor_property, name = "payerPhone", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    payer_phone: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    onpayerdetailchange: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "PaymentResponse"), enumerable, returns_promise)]
    complete: (),
    #[webapi(method, length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "PaymentResponse"), enumerable, returns_promise)]
    retry: (),
    #[webapi(method, name = "toJSON", length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "PaymentResponse"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PressureObserver, enumerable)]
struct PressureObserverPrototypeDeclaration {
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PressureObserver"), enumerable)]
    disconnect: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PressureObserver"), enumerable, returns_promise)]
    observe: (),
    #[webapi(method, name = "takeRecords", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PressureObserver"), enumerable)]
    take_records: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "PressureObserver"), enumerable)]
    unobserve: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLFencedFrameElement, enumerable)]
struct HTMLFencedFrameElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLFencedFrameElement"), enumerable)]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLFencedFrameElement"), enumerable)]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLFencedFrameElement"), enumerable)]
    sandbox: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLFencedFrameElement"), enumerable)]
    config: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLFencedFrameElement"), enumerable)]
    allow: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLCameraElement, enumerable)]
struct HTMLCameraElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLCameraElement"), enumerable)]
    error: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLCameraElement"), enumerable)]
    oncancel: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLCameraElement"), enumerable)]
    onerror: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLCameraElement"), enumerable)]
    ontrack: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLCameraElement"), enumerable)]
    track: (),
    #[webapi(method, name = "setConstraints", length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "HTMLCameraElement"), enumerable)]
    set_constraints: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLMicrophoneElement, enumerable)]
struct HTMLMicrophoneElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLMicrophoneElement"), enumerable)]
    error: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLMicrophoneElement"), enumerable)]
    oncancel: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLMicrophoneElement"), enumerable)]
    onerror: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLMicrophoneElement"), enumerable)]
    ontrack: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLMicrophoneElement"), enumerable)]
    track: (),
    #[webapi(method, name = "setConstraints", length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "HTMLMicrophoneElement"), enumerable)]
    set_constraints: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLGeolocationElement, enumerable)]
struct HTMLGeolocationElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    onlocation: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    position: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    error: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    accuracymode: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    autolocate: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    watch: (),
    #[webapi(accessor_property, name = "isValid", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    is_valid: (),
    #[webapi(accessor_property, name = "invalidReason", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    invalid_reason: (),
    #[webapi(accessor_property, name = "initialPermissionStatus", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    initial_permission_status: (),
    #[webapi(accessor_property, name = "permissionStatus", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    permission_status: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    onpromptaction: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    onpromptdismiss: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLGeolocationElement"), enumerable)]
    onvalidationstatuschange: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLUserMediaElement, enumerable)]
struct HTMLUserMediaElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLUserMediaElement"), enumerable)]
    onstream: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLUserMediaElement"), enumerable)]
    stream: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "HTMLUserMediaElement"), enumerable)]
    error: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLUserMediaElement"), enumerable)]
    oncancel: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "HTMLUserMediaElement"), enumerable)]
    onerror: (),
    #[webapi(method, name = "setConstraints", length = 0, callback = remaining_surface_method, data = crate::util::v8str(scope, "HTMLUserMediaElement"), enumerable)]
    set_constraints: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaSession, enumerable)]
struct MediaSessionPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaSession"), enumerable)]
    metadata: (),
    #[webapi(accessor_property, name = "playbackState", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaSession"), enumerable)]
    playback_state: (),
    #[webapi(method, name = "setActionHandler", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaSession"), enumerable)]
    set_action_handler: (),
    #[webapi(method, name = "setCameraActive", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaSession"), enumerable)]
    set_camera_active: (),
    #[webapi(method, name = "setMicrophoneActive", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaSession"), enumerable)]
    set_microphone_active: (),
    #[webapi(method, name = "setPositionState", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaSession"), enumerable)]
    set_position_state: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Origin, enumerable)]
struct OriginConstructorDeclaration {
    #[webapi(static_method, length = 1, callback = crate::context_bootstrap::constructors::data_objects::origin_from_callback, enumerable)]
    from: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Origin, enumerable)]
struct OriginPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Origin"), enumerable)]
    opaque: (),
    #[webapi(method, name = "isSameOrigin", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Origin"), enumerable)]
    is_same_origin: (),
    #[webapi(method, name = "isSameSite", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Origin"), enumerable)]
    is_same_site: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RemotePlayback, enumerable)]
struct RemotePlaybackPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "RemotePlayback"), enumerable)]
    state: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RemotePlayback"), enumerable)]
    onconnecting: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RemotePlayback"), enumerable)]
    onconnect: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "RemotePlayback"), enumerable)]
    ondisconnect: (),
    #[webapi(method, name = "cancelWatchAvailability", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RemotePlayback"), enumerable, returns_promise)]
    cancel_watch_availability: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RemotePlayback"), enumerable, returns_promise)]
    prompt: (),
    #[webapi(method, name = "watchAvailability", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "RemotePlayback"), enumerable, returns_promise)]
    watch_availability: (),
}
/// 将每个接口的源码声明直接写入其 constructor/prototype 模板。
pub(crate) fn install_remaining_surface_bindings<'s>(scope: &mut v8::PinScope<'s, '_, ()>, template: v8::Local<'s, v8::FunctionTemplate>, interface: &str) {
    let prototype = template.prototype_template(scope);
    match interface {
        "webkitMediaStream" => WebkitMediaStreamPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "VideoPlaybackQuality" => VideoPlaybackQualityPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "Path2D" => Path2DPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "MediaStreamTrack" => MediaStreamTrackPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "IDBCursorWithValue" => IDBCursorWithValuePrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "HTMLMapElement" => HTMLMapElementPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "EncodedVideoChunk" => EncodedVideoChunkPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "DOMQuad" => DOMQuadPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "ContentVisibilityAutoStateChangeEvent" => ContentVisibilityAutoStateChangeEventPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "CanvasPattern" => CanvasPatternPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "CanvasCaptureMediaStreamTrack" => CanvasCaptureMediaStreamTrackPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "CSSNumericValue" => CSSNumericValuePrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "BeforeUnloadEvent" => BeforeUnloadEventPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "AnimationTimeline" => AnimationTimelinePrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "AnimationPlaybackEvent" => AnimationPlaybackEventPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "AnimationEffect" => AnimationEffectPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "MIDIAccess" => MIDIAccessPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "MIDIInput" => MIDIInputPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "MIDIInputMap" => MIDIInputMapPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "MIDIOutput" => MIDIOutputPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "MIDIOutputMap" => MIDIOutputMapPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "MIDIPort" => MIDIPortPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "PaymentResponse" => PaymentResponsePrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "PressureObserver" => PressureObserverPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "HTMLFencedFrameElement" => HTMLFencedFrameElementPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "HTMLCameraElement" => HTMLCameraElementPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "HTMLMicrophoneElement" => HTMLMicrophoneElementPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "HTMLGeolocationElement" => HTMLGeolocationElementPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "HTMLUserMediaElement" => HTMLUserMediaElementPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "MediaSession" => MediaSessionPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "Origin" => OriginPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "RemotePlayback" => RemotePlaybackPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        _ => {}
    }
    match interface {
        "DOMQuad" => DOMQuadConstructorDeclaration::initialize_template(scope, template),
        "CSSNumericValue" => CSSNumericValueConstructorDeclaration::initialize_template(scope, template),
        "Origin" => OriginConstructorDeclaration::initialize_template(scope, template),
        _ => {}
    }
    if interface == "PressureObserver" {
        let getter = v8::FunctionTemplate::builder(crate::context_bootstrap::bulk_surface::frozen_strings_getter_callback).data(v8str(scope, "cpu").into()).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope);
        getter.set_class_name(v8str(scope, "get knownSources"));
        template.set_accessor_property(v8str(scope, "knownSources").into(), Some(getter), None, v8::PropertyAttribute::NONE);
    }
}


