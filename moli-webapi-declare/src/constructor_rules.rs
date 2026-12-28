//! 接口对象被误用时的固定报错：不能构造、缺少 `new`、必填参数不足，三类文案都由 V8 绑定层统一给出。

/// 可以用 `new` 构造的接口及其必填参数个数，按名称升序；取自正式版 Chrome 154.0.8037.92 实测。
///
/// 不含 JS 内建对象和 HTML 元素接口（后者一律可构造但只对自定义元素放行，由元素构造器自行处理）。
const CONSTRUCTIBLE: &[(&str, i32)] = &[
    ("AbortController", 0), ("AbortPaymentEvent", 2), ("AbsoluteOrientationSensor", 0), ("Accelerometer", 0), ("AnalyserNode", 1), ("Animation", 0),
    ("AnimationEvent", 1), ("AnimationPlaybackEvent", 1), ("Audio", 0), ("AudioBuffer", 1), ("AudioBufferSourceNode", 1), ("AudioContext", 0), ("AudioData", 1),
    ("AudioDecoder", 1), ("AudioEncoder", 1), ("AudioProcessingEvent", 2), ("AudioWorkletNode", 2), ("BackgroundFetchEvent", 2), ("BackgroundFetchUpdateUIEvent", 2),
    ("BeforeInstallPromptEvent", 1), ("BiquadFilterNode", 1), ("Blob", 0), ("BlobEvent", 2), ("BroadcastChannel", 1), ("ByteLengthQueuingStrategy", 1),
    ("CSSKeywordValue", 1), ("CSSMathClamp", 3), ("CSSMathInvert", 1), ("CSSMathMax", 0), ("CSSMathMin", 0), ("CSSMathNegate", 1), ("CSSMathProduct", 0),
    ("CSSMathSum", 0), ("CSSMatrixComponent", 1), ("CSSPerspective", 1), ("CSSPositionValue", 2), ("CSSRotate", 1), ("CSSScale", 2), ("CSSSkew", 2), ("CSSSkewX", 1),
    ("CSSSkewY", 1), ("CSSStyleSheet", 0), ("CSSTransformValue", 1), ("CSSTranslate", 2), ("CSSUnitValue", 2), ("CSSUnparsedValue", 1),
    ("CSSVariableReferenceValue", 1), ("CanMakePaymentEvent", 2), ("CaptureController", 0), ("ChannelMergerNode", 1), ("ChannelSplitterNode", 1),
    ("CharacterBoundsUpdateEvent", 1), ("ClipboardChangeEvent", 0), ("ClipboardEvent", 1), ("ClipboardItem", 1), ("CloseEvent", 1), ("CloseWatcher", 0),
    ("CommandEvent", 1), ("Comment", 0), ("CompositionEvent", 1), ("CompressionStream", 1), ("ConstantSourceNode", 1), ("ContentVisibilityAutoStateChangeEvent", 1),
    ("ConvolverNode", 1), ("CookieChangeEvent", 1), ("CountQueuingStrategy", 1), ("CustomElementRegistry", 0), ("CustomEvent", 1), ("DOMError", 1),
    ("DOMException", 0), ("DOMMatrix", 0), ("DOMMatrixReadOnly", 0), ("DOMParser", 0), ("DOMPoint", 0), ("DOMPointReadOnly", 0), ("DOMQuad", 0), ("DOMRect", 0),
    ("DOMRectReadOnly", 0), ("DataTransfer", 0), ("DecompressionStream", 1), ("DelayNode", 1), ("DeviceMotionEvent", 1), ("DeviceOrientationEvent", 1),
    ("Document", 0), ("DocumentFragment", 0), ("DocumentPictureInPictureEvent", 2), ("DocumentTimeline", 0), ("DragEvent", 1), ("DynamicsCompressorNode", 1),
    ("EditContext", 0), ("EncodedAudioChunk", 1), ("EncodedVideoChunk", 1), ("ErrorEvent", 1), ("Event", 1), ("EventSource", 1), ("EventTarget", 0),
    ("ExtendableCookieChangeEvent", 1), ("ExtendableEvent", 1), ("ExtendableMessageEvent", 1), ("EyeDropper", 0), ("FederatedCredential", 1), ("FetchEvent", 2),
    ("File", 2), ("FileReader", 0), ("FileSystemObserver", 1), ("FocusEvent", 1), ("FontFace", 2), ("FontFaceSetLoadEvent", 1), ("FormData", 0),
    ("FormDataEvent", 2), ("GPUInternalError", 1), ("GPUOutOfMemoryError", 1), ("GPUPipelineError", 1), ("GPUUncapturedErrorEvent", 2), ("GPUValidationError", 1),
    ("GainNode", 1), ("GamepadEvent", 1), ("GravitySensor", 0), ("Gyroscope", 0), ("HIDConnectionEvent", 2), ("HashChangeEvent", 1), ("Headers", 0),
    ("Highlight", 0), ("IDBVersionChangeEvent", 1), ("IIRFilterNode", 2), ("IdentityCredentialError", 0), ("IdleDetector", 0), ("Image", 0), ("ImageCapture", 1),
    ("ImageData", 2), ("ImageDecoder", 1), ("InputDeviceCapabilities", 0), ("InputEvent", 1), ("InstallEvent", 1), ("InterestEvent", 1), ("IntersectionObserver", 1),
    ("KeyboardEvent", 1), ("KeyframeEffect", 1), ("LinearAccelerationSensor", 0), ("MIDIConnectionEvent", 1), ("MIDIMessageEvent", 1),
    ("MediaElementAudioSourceNode", 2), ("MediaEncryptedEvent", 1), ("MediaKeyMessageEvent", 2), ("MediaMetadata", 0), ("MediaQueryListEvent", 1),
    ("MediaRecorder", 1), ("MediaSource", 0), ("MediaStream", 0), ("MediaStreamAudioDestinationNode", 1), ("MediaStreamAudioSourceNode", 2), ("MediaStreamEvent", 1),
    ("MediaStreamTrackEvent", 2), ("MediaStreamTrackGenerator", 1), ("MediaStreamTrackProcessor", 1), ("MessageChannel", 0), ("MessageEvent", 1), ("MouseEvent", 1),
    ("MutationObserver", 1), ("NavigateEvent", 2), ("NavigationCurrentEntryChangeEvent", 2), ("Notification", 1), ("NotificationEvent", 2), ("Observable", 1),
    ("OfflineAudioCompletionEvent", 2), ("OfflineAudioContext", 1), ("OffscreenCanvas", 2), ("Option", 0), ("Origin", 0), ("OscillatorNode", 1),
    ("OverconstrainedError", 1), ("PageRevealEvent", 1), ("PageSwapEvent", 1), ("PageTransitionEvent", 1), ("PannerNode", 1), ("PasswordCredential", 1),
    ("Path2D", 0), ("PaymentMethodChangeEvent", 1), ("PaymentRequest", 1), ("PaymentRequestEvent", 2), ("PaymentRequestUpdateEvent", 1), ("PerformanceMark", 1),
    ("PerformanceObserver", 1), ("PeriodicSyncEvent", 2), ("PeriodicWave", 1), ("PictureInPictureEvent", 2), ("PointerEvent", 1), ("PopStateEvent", 1),
    ("PresentationConnectionAvailableEvent", 2), ("PresentationConnectionCloseEvent", 2), ("PresentationRequest", 1), ("PressureObserver", 1), ("Profiler", 1),
    ("ProgressEvent", 1), ("PromiseRejectionEvent", 2), ("PushEvent", 1), ("PushSubscriptionChangeEvent", 1), ("QuotaExceededError", 0),
    ("RTCDTMFToneChangeEvent", 1), ("RTCDataChannelEvent", 2), ("RTCEncodedAudioFrame", 1), ("RTCEncodedVideoFrame", 1), ("RTCError", 1), ("RTCErrorEvent", 2),
    ("RTCIceCandidate", 0), ("RTCPeerConnection", 0), ("RTCPeerConnectionIceErrorEvent", 2), ("RTCPeerConnectionIceEvent", 1), ("RTCRtpScriptTransform", 1),
    ("RTCSessionDescription", 0), ("RTCTrackEvent", 2), ("Range", 0), ("ReadableStream", 0), ("ReadableStreamBYOBReader", 1), ("ReadableStreamDefaultReader", 1),
    ("RelativeOrientationSensor", 0), ("ReportingObserver", 1), ("Request", 1), ("ResizeObserver", 1), ("Response", 0), ("Sanitizer", 0), ("ScrollTimeline", 0),
    ("SecurityPolicyViolationEvent", 1), ("SensorErrorEvent", 2), ("SharedWorker", 1), ("SpeechGrammar", 0), ("SpeechGrammarList", 0), ("SpeechRecognition", 0),
    ("SpeechRecognitionErrorEvent", 1), ("SpeechRecognitionEvent", 1), ("SpeechRecognitionPhrase", 1), ("SpeechSynthesisErrorEvent", 2), ("SpeechSynthesisEvent", 2),
    ("SpeechSynthesisUtterance", 0), ("StaticRange", 1), ("StereoPannerNode", 1), ("StorageEvent", 1), ("SubmitEvent", 1), ("SyncEvent", 2), ("TaskController", 0),
    ("TaskPriorityChangeEvent", 2), ("Text", 0), ("TextDecoder", 0), ("TextDecoderStream", 0), ("TextEncoder", 0), ("TextEncoderStream", 0), ("TextFormat", 0),
    ("TextFormatUpdateEvent", 1), ("TextUpdateEvent", 1), ("TimelineTrigger", 0), ("ToggleEvent", 1), ("Touch", 1), ("TouchEvent", 1), ("TrackEvent", 1),
    ("TransformStream", 0), ("TransitionEvent", 1), ("UIEvent", 1), ("URL", 1), ("URLPattern", 0), ("URLSearchParams", 0), ("USBAlternateInterface", 2),
    ("USBConfiguration", 2), ("USBConnectionEvent", 2), ("USBEndpoint", 3), ("USBInTransferResult", 1), ("USBInterface", 2), ("USBIsochronousInTransferPacket", 1),
    ("USBIsochronousInTransferResult", 1), ("USBIsochronousOutTransferPacket", 1), ("USBIsochronousOutTransferResult", 1), ("USBOutTransferResult", 1),
    ("VTTCue", 3), ("VideoColorSpace", 0), ("VideoDecoder", 1), ("VideoEncoder", 1), ("VideoFrame", 1), ("ViewTimeline", 0),
    ("VirtualKeyboardGeometryChangeEvent", 1), ("WaveShaperNode", 1), ("WebGLContextEvent", 1), ("WebSocket", 1), ("WebSocketError", 0), ("WebSocketStream", 1),
    ("WebTransport", 1), ("WebTransportError", 0), ("WheelEvent", 1), ("WindowControlsOverlayGeometryChangeEvent", 2), ("Worker", 1), ("WritableStream", 0),
    ("WritableStreamDefaultWriter", 1), ("XMLHttpRequest", 0), ("XMLSerializer", 0), ("XPathEvaluator", 0), ("XRInputSourceEvent", 2),
    ("XRInputSourcesChangeEvent", 2), ("XRLayerEvent", 2), ("XRRay", 0), ("XRReferenceSpaceEvent", 2), ("XRRigidTransform", 0), ("XRSessionEvent", 2),
    ("XRVisibilityMaskChangeEvent", 2), ("XRWebGLBinding", 2), ("XRWebGLLayer", 2), ("XSLTProcessor", 0),
];

/// 接口的必填参数个数；不可构造或未登记时返回 None。
pub fn required_constructor_arguments(interface: &str) -> Option<i32> {
    CONSTRUCTIBLE.binary_search_by(|(name, _)| (*name).cmp(interface)).ok().map(|index| CONSTRUCTIBLE[index].1)
}

/// 可构造接口被误用时的完整正文；用法正确时返回 None。未登记的接口按没有必填参数处理。
fn misuse_message(interface: &str, construct: bool, present: i32) -> Option<String> {
    let required = required_constructor_arguments(interface).unwrap_or(0);
    if !construct { return Some(format!("Failed to construct '{interface}': Please use the 'new' operator, this DOM object constructor cannot be called as a function.")); }
    let plural = if required == 1 { "" } else { "s" };
    (present < required).then(|| format!("Failed to construct '{interface}': {required} argument{plural} required, but only {present} present."))
}

/// 在构造回调最前面调用：接口被误用时抛出 TypeError 并返回 true，调用方必须立即返回。
pub fn throw_constructor_misuse(scope: &mut v8::PinScope<'_, '_>, args: &v8::FunctionCallbackArguments<'_>, interface: &str) -> bool {
    let Some(message) = misuse_message(interface, args.is_construct_call(), args.length()) else { return false };
    moli_v8_util::throw_type_error(scope, &message);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructible_table_is_sorted_and_messages_match_chrome() {
        assert!(CONSTRUCTIBLE.is_sorted_by(|left, right| left.0 < right.0));
        assert_eq!(misuse_message("Event", true, 0).as_deref(), Some("Failed to construct 'Event': 1 argument required, but only 0 present."));
        assert_eq!(misuse_message("ImageData", true, 1).as_deref(), Some("Failed to construct 'ImageData': 2 arguments required, but only 1 present."));
        assert_eq!(misuse_message("URL", false, 1).as_deref(), Some("Failed to construct 'URL': Please use the 'new' operator, this DOM object constructor cannot be called as a function."));
        assert_eq!(misuse_message("URL", true, 1), None);
        assert_eq!(misuse_message("Node", true, 0), None);
    }
}
