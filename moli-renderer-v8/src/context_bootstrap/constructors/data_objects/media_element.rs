//! 没有真实播放流水线时，`HTMLMediaElement`、`HTMLVideoElement` 及其附属对象的取值与方法。

use super::*;

const NEXT_FRAME_CALLBACK: &str = "HTMLVideoElement::nextFrameCallback";
const NEXT_WATCH: &str = "RemotePlayback::nextWatch";

/// 未写入过的批量属性的初始值；不属于本模块的成员返回 `None`。
pub(in crate::context_bootstrap) fn initial_media_value<'s>(scope: &mut v8::PinScope<'s, '_>, this: v8::Local<'s, v8::Object>, key: &str) -> Option<v8::Local<'s, v8::Value>> {
    Some(match key {
        "HTMLMediaElement::preservesPitch" => v8::Boolean::new(scope, true).into(),
        "HTMLMediaElement::sinkId" => v8::String::empty(scope).into(),
        "HTMLMediaElement::webkitAudioDecodedByteCount" | "HTMLMediaElement::webkitVideoDecodedByteCount" | "HTMLVideoElement::webkitDecodedFrameCount" | "HTMLVideoElement::webkitDroppedFrameCount" => v8::Integer::new(scope, 0).into(),
        "VideoPlaybackQuality::creationTime" | "VideoPlaybackQuality::totalVideoFrames" | "VideoPlaybackQuality::droppedVideoFrames" | "VideoPlaybackQuality::corruptedVideoFrames" => v8::Integer::new(scope, 0).into(),
        "HTMLMediaElement::remote" => {
            let remote = new_instance(scope, "RemotePlayback")?;
            set_bulk_value(scope, this, key, remote.into());
            remote.into()
        }
        "MediaStream::active" => { let active = media::stream_is_active(scope, this); v8::Boolean::new(scope, active).into() }
        "MediaSession::playbackState" => v8str(scope, "none").into(),
        "RemotePlayback::state" => v8str(scope, "disconnected").into(),
        "HTMLInputElement::webkitEntries" => {
            let entries = v8::Array::new(scope, 0);
            let _ = entries.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
            entries.into()
        }
        "ServiceWorkerRegistration::paymentManager" | "ServiceWorkerRegistration::backgroundFetch" | "ServiceWorkerRegistration::cookies" => {
            let interface = match key.rsplit("::").next()? { "paymentManager" => "PaymentManager", "backgroundFetch" => "BackgroundFetchManager", _ => "CookieStoreManager" };
            let manager = new_instance(scope, interface)?;
            set_bulk_value(scope, this, key, manager.into());
            manager.into()
        }
        _ => return crate::context_bootstrap::web_audio_runtime::nodes::initial_value(scope, this, key),
    })
}

/// 从 1 开始递增的编号，保存在 `object` 的 `key` 槽。
fn next_id<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, key: &str) -> v8::Local<'s, v8::Value> {
    let id = bulk_value(scope, object, key).and_then(|id| id.uint32_value(scope)).unwrap_or(0) + 1;
    let id = v8::Integer::new_from_unsigned(scope, id).into();
    set_bulk_value(scope, object, key, id);
    id
}

/// 抛出正文不带“Failed to execute …”前缀的 DOMException。
pub(super) fn throw_plain(scope: &mut v8::PinScope<'_, '_>, message: &str, name: &str) {
    let error = crate::context_bootstrap::new_dom_exception_value(scope, message, name);
    scope.throw_exception(error);
}

/// 要求首个参数是函数，否则抛 TypeError。
fn require_callback(scope: &mut v8::PinScope<'_, '_>, args: &v8::FunctionCallbackArguments<'_>) -> bool {
    if !require_arguments(scope, args, 1) { return false; }
    if !args.get(0).is_function() { throw_type_error(scope, "parameter 1 is not of type 'Function'."); return false; }
    true
}

/// 媒体成员方法；抛错时返回 `None`，返回 Promise 的方法由声明层把结果与异常包成 Promise。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    match method {
        "setSinkId" => {
            if !require_arguments(scope, args, 1) { return None; }
            if !args.get(0).to_string(scope)?.to_rust_string_lossy(scope).is_empty() { throw_plain(scope, "No permission to use requested device", "SecurityError"); return None; }
        }
        "setMediaKeys" => {
            if !require_arguments(scope, args, 1) { return None; }
            let keys = args.get(0);
            if !keys.is_null_or_undefined() && !v8::Local::<v8::Object>::try_from(keys).is_ok_and(|keys| web_api_interfaces::MediaKeys::is_instance(scope, keys)) {
                throw_type_error(scope, "parameter 1 is not of type 'MediaKeys'.");
                return None;
            }
            let keys = if keys.is_undefined() { v8::null(scope).into() } else { keys };
            set_bulk_value(scope, this, "HTMLMediaElement::mediaKeys", keys);
        }
        "captureStream" => return media::new_stream(scope).map(Into::into),
        "getVideoPlaybackQuality" => {
            let quality = new_instance(scope, "VideoPlaybackQuality")?;
            let global = scope.get_current_context().global(scope);
            let now = crate::context_bootstrap::bound_dom_time_millis(scope, global).unwrap_or(0.0);
            let now = v8::Number::new(scope, now).into();
            set_bulk_value(scope, quality, "VideoPlaybackQuality::creationTime", now);
            return Some(quality.into());
        }
        "requestPictureInPicture" => { throw_dom_exception_value(scope, "Metadata for the video element are not loaded yet.", "InvalidStateError"); return None; }
        // 没有解码出的帧，回调永远不会触发，只需给出编号。
        "requestVideoFrameCallback" => return require_callback(scope, args).then(|| next_id(scope, this, NEXT_FRAME_CALLBACK)),
        "cancelVideoFrameCallback" => { if !require_arguments(scope, args, 1) { return None; } }
        "prompt" => { throw_dom_exception_value(scope, "RemotePlayback::prompt() requires user gesture.", "InvalidAccessError"); return None; }
        "watchAvailability" => return require_callback(scope, args).then(|| next_id(scope, this, NEXT_WATCH)),
        _ => {}
    }
    Some(v8::undefined(scope).into())
}

/// `srcObject` 写入前的校验：null 清空，只接受 `MediaStream` 与 `MediaSourceHandle`。
pub(super) fn source_object<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Value>> {
    if value.is_null_or_undefined() { return Some(v8::null(scope).into()); }
    let valid = v8::Local::<v8::Object>::try_from(value).is_ok_and(|value| web_api_interfaces::MediaStream::is_instance(scope, value) || web_api_interfaces::MediaSourceHandle::is_instance(scope, value));
    if !valid { throw_type_error(scope, "The provided value is not of type '(MediaSourceHandle or MediaStream)'."); }
    valid.then_some(value)
}
