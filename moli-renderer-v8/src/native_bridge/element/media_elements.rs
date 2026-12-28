use super::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLHtmlElement, enumerable)]
pub(super) struct HtmlHtmlElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = html_version_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::HtmlVersion
    )]
    version: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLMediaElement, enumerable, receiver)]
pub(super) struct HtmlMediaElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = media_error_getter_function)]
    error: (),
    #[webapi(accessor_property, getter = media_src_getter_function, setter = media_src_setter_function)]
    src: (),
    #[webapi(accessor_property, getter = media_current_src_getter_function)]
    current_src: (),
    #[webapi(
        accessor_property = "crossOrigin",
        getter = media_cross_origin_getter_function,
        setter = media_cross_origin_setter_function
    )]
    cross_origin: (),
    #[webapi(accessor_property = "networkState", getter = media_network_state_getter_function)]
    network_state: (),
    #[webapi(
        accessor_property,
        getter = media_preload_getter_function,
        setter = media_preload_setter_function
    )]
    preload: (),
    #[webapi(accessor_property, getter = media_buffered_getter_function)]
    buffered: (),
    #[webapi(accessor_property = "readyState", getter = media_ready_state_getter_function)]
    ready_state: (),
    #[webapi(accessor_property, getter = media_seeking_getter_function)]
    seeking: (),
    #[webapi(accessor_property = "currentTime", getter = media_current_time_getter_function, setter = media_current_time_setter_function)]
    current_time: (),
    #[webapi(accessor_property, getter = media_duration_getter_function)]
    duration: (),
    #[webapi(accessor_property, getter = media_paused_getter_function)]
    paused: (),
    #[webapi(accessor_property = "defaultPlaybackRate", getter = media_playback_rate_getter_function, setter = media_playback_rate_setter_function)]
    default_playback_rate: (),
    #[webapi(
        accessor_property = "playbackRate",
        getter = media_playback_rate_getter_function,
        setter = media_playback_rate_setter_function
    )]
    playback_rate: (),
    #[webapi(accessor_property, getter = media_played_getter_function)]
    played: (),
    #[webapi(accessor_property, getter = media_seekable_getter_function)]
    seekable: (),
    #[webapi(accessor_property, getter = media_ended_getter_function)]
    ended: (),
    #[webapi(accessor_property, getter = media_autoplay_getter_function, setter = media_autoplay_setter_function)]
    autoplay: (),
    #[webapi(accessor_property = "loop", getter = media_loop_getter_function, setter = media_loop_setter_function)]
    loop_: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = v8str(scope, "HTMLMediaElement"))]
    preserves_pitch: (),
    #[webapi(accessor_property, getter = media_controls_getter_function, setter = media_controls_setter_function)]
    controls: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLMediaElement.controlsList"))]
    controls_list: (),
    #[webapi(accessor_property, getter = media_volume_getter_function, setter = media_volume_setter_function)]
    volume: (),
    #[webapi(
        accessor_property,
        getter = media_muted_getter_function,
        setter = media_muted_setter_function
    )]
    muted: (),
    #[webapi(
        accessor_property = "defaultMuted",
        getter = media_default_muted_getter_function,
        setter = media_default_muted_setter_function
    )]
    default_muted: (),
    #[webapi(accessor_property = "textTracks", getter = media_text_tracks_getter_function)]
    text_tracks: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "HTMLMediaElement"))]
    webkit_audio_decoded_byte_count: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "HTMLMediaElement"))]
    webkit_video_decoded_byte_count: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = v8str(scope, "onencrypted"))]
    onencrypted: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwaitingforkey"))]
    onwaitingforkey: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = v8str(scope, "HTMLMediaElement"))]
    src_object: (),
    #[webapi(constant = "NETWORK_EMPTY", value = 0u32)]
    _network_empty: (),
    #[webapi(constant = "NETWORK_IDLE", value = 1u32)]
    _network_idle: (),
    #[webapi(constant = "NETWORK_LOADING", value = 2u32)]
    _network_loading: (),
    #[webapi(constant = "NETWORK_NO_SOURCE", value = 3u32)]
    _network_no_source: (),
    #[webapi(constant = "HAVE_NOTHING", value = 0u32)]
    _have_nothing: (),
    #[webapi(constant = "HAVE_METADATA", value = 1u32)]
    _have_metadata: (),
    #[webapi(constant = "HAVE_CURRENT_DATA", value = 2u32)]
    _have_current_data: (),
    #[webapi(constant = "HAVE_FUTURE_DATA", value = 3u32)]
    _have_future_data: (),
    #[webapi(constant = "HAVE_ENOUGH_DATA", value = 4u32)]
    _have_enough_data: (),
    #[webapi(method, length = 1, callback = media_add_text_track_callback)]
    add_text_track: (),
    #[webapi(method, length = 1, callback = profile_media_can_play_type_callback)]
    can_play_type: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "HTMLMediaElement"))]
    capture_stream: (),
    #[webapi(method, length = 0, callback = media_load_callback)]
    load: (),
    #[webapi(method, length = 0, callback = media_pause_callback)]
    pause: (),
    #[webapi(method, length = 0, callback = media_play_callback, returns_promise)]
    play: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLMediaElement.loading"))]
    loading: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "HTMLMediaElement"))]
    sink_id: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "HTMLMediaElement"))]
    remote: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLMediaElement.disableRemotePlayback"))]
    disable_remote_playback: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "HTMLMediaElement"), returns_promise)]
    set_sink_id: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "HTMLMediaElement"))]
    media_keys: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "HTMLMediaElement"), returns_promise)]
    set_media_keys: (),
}

fn profile_media_can_play_type_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((_, _)) = html_media_element_method_receiver(scope, args.this(), "canPlayType") else {
        rv.set_empty_string();
        return;
    };
    let Some(media_type) = args.get(0).to_string(scope) else {
        rv.set_empty_string();
        return;
    };
    let Some(profile) = crate::fingerprint_profile::profile(scope) else {
        return super::media_can_play_type_callback(scope, args, rv);
    };
    let media_type = media_type.to_rust_string_lossy(scope);
    let Some(can_play) = profile
        .section("video")
        .and_then(|section| section.get("canPlay"))
        .and_then(|value| value.get(media_type.as_str()))
        .and_then(|value| value.as_str())
    else {
        return super::media_can_play_type_callback(scope, args, rv);
    };
    if let Some(result) = crate::util::v8_string(scope, can_play) {
        rv.set(result.into());
    } else {
        rv.set_empty_string();
    }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLVideoElement, enumerable, receiver)]
pub(super) struct HtmlVideoElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = media_width_getter_function,
        setter = media_width_setter_function
    )]
    width: (),
    #[webapi(
        accessor_property,
        getter = media_height_getter_function,
        setter = media_height_setter_function
    )]
    height: (),
    #[webapi(accessor_property = "videoWidth", getter = media_video_width_getter_function)]
    video_width: (),
    #[webapi(accessor_property = "videoHeight", getter = media_video_height_getter_function)]
    video_height: (),
    #[webapi(accessor_property, getter = media_poster_getter_function, setter = media_poster_setter_function)]
    poster: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "HTMLVideoElement"))]
    webkit_decoded_frame_count: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "HTMLVideoElement"))]
    webkit_dropped_frame_count: (),
    #[webapi(accessor_property = "playsInline", getter = media_plays_inline_getter_function, setter = media_plays_inline_setter_function)]
    plays_inline: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = v8str(scope, "onenterpictureinpicture"))]
    onenterpictureinpicture: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = v8str(scope, "onleavepictureinpicture"))]
    onleavepictureinpicture: (),
    #[webapi(accessor_property = "disablePictureInPicture", getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLVideoElement.disablePictureInPicture"))]
    disable_picture_in_picture: (),
    #[webapi(method = "cancelVideoFrameCallback", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "HTMLVideoElement"))]
    cancel_video_frame_callback: (),
    #[webapi(method = "getVideoPlaybackQuality", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "HTMLVideoElement"))]
    get_video_playback_quality: (),
    #[webapi(method = "requestPictureInPicture", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "HTMLVideoElement"), returns_promise)]
    request_picture_in_picture: (),
    #[webapi(method = "requestVideoFrameCallback", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "HTMLVideoElement"))]
    request_video_frame_callback: (),
}
