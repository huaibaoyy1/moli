//! 按参数表构造的接口：先逐个校验参数、按 Chrome 的顺序和原文报错，再把值写进实例。
//!
//! shortcut: 音频节点、编解码器、USB/XR 等只有参数检查与属性，不执行真实处理; 页面需要实际结果时改为各自的实现。

use super::*;

/// 参数或字典成员的类型。
#[derive(Clone, Copy)]
pub(in crate::context_bootstrap) enum Type {
    Any,
    Text,
    /// `USVString`：孤立代理项换成 U+FFFD。
    UsvText,
    Boolean,
    Short,
    UnsignedShort,
    UnsignedLong,
    Long,
    Double,
    /// 允许 NaN 与无穷大的双精度浮点数。
    UnrestrictedDouble,
    /// 带 `[EnforceRange]` 的整数：类型名、最小值、最大值。
    EnforceRange(&'static str, f64, f64),
    /// 单精度浮点数。
    Float,
    Function,
    ArrayBuffer,
    BufferSource,
    Enum(&'static str, &'static [&'static str]),
    /// 指定接口的实例。
    Instance(&'static str),
    /// 可迭代对象，保存为冻结数组。
    Sequence,
    /// 元素都是指定接口实例的可迭代对象，保存为数组。
    SequenceOf(&'static str),
    /// 音频、文本或视频轨道。
    Track,
    CssNumeric,
    /// 嵌套字典：字典名与成员；保存为只含已转换成员的新对象。
    Dictionary(&'static str, &'static [Member]),
    /// 元素都是指定字典的可迭代对象，保存为数组。
    SequenceOfDictionary(&'static str, &'static [Member]),
    /// 字符串的可迭代对象，保存为数组。
    SequenceOfText,
    /// 回调接口：任意对象。
    CallbackObject,
    /// 枚举文本或指定接口的实例：枚举名、合法值、接口。
    EnumOrInstance(&'static str, &'static [&'static str], &'static str),
    /// 键为文本、值为文本或文本列表的 `record`；保存为 `[键, 值…]` 数组的数组。
    TextListRecord,
}

/// 缺省时的取值；`Required` 表示必填，`Missing` 表示结果里不出现该成员。
#[derive(Clone, Copy)]
pub(in crate::context_bootstrap) enum Absent { Required, Missing, Value(Initial) }

/// 字典成员：声明它的字典、成员名、类型、缺省值；同一字典内按字母序。
pub(in crate::context_bootstrap) type Member = (&'static str, &'static str, Type, Absent);

pub(super) const NULL: Absent = Absent::Value(Initial::Null);
pub(super) const ZERO: Absent = Absent::Value(Initial::Number(0.0));
pub(super) const EMPTY: Absent = Absent::Value(Initial::Text(""));
pub(super) const NO: Absent = Absent::Value(Initial::Bool(false));
pub(super) const LIST: Absent = Absent::Value(Initial::List);
pub(super) const REQUIRED: Absent = Absent::Required;
pub(super) const MISSING: Absent = Absent::Missing;
const USB_STATUS: Type = Type::Enum("USBTransferStatus", &["ok", "stall", "babble"]);
pub(super) const TIMESTAMP: Type = Type::EnforceRange("long long", -9_007_199_254_740_991.0, 9_007_199_254_740_991.0);
pub(super) const DURATION: Type = Type::EnforceRange("unsigned long long", 0.0, 9_007_199_254_740_991.0);
const CHUNK_TYPE: &[&str] = &["key", "delta"];

/// 事件接口：初始化字典名与成员。
fn event_members(interface: &str) -> Option<(&'static str, &'static [Member])> {
    use Type::*;
    Some(match interface {
        "WindowControlsOverlayGeometryChangeEvent" => ("WindowControlsOverlayGeometryChangeEventInit", &[("WindowControlsOverlayGeometryChangeEventInit", "titlebarAreaRect", Instance("DOMRect"), REQUIRED), ("WindowControlsOverlayGeometryChangeEventInit", "visible", Boolean, NO)]),
        "VirtualKeyboardGeometryChangeEvent" => ("", &[]),
        "SpeechRecognitionEvent" => ("SpeechRecognitionEventInit", &[("SpeechRecognitionEventInit", "resultIndex", UnsignedLong, ZERO), ("SpeechRecognitionEventInit", "results", Instance("SpeechRecognitionResultList"), NULL)]),
        "SpeechRecognitionErrorEvent" => ("SpeechRecognitionErrorEventInit", &[("SpeechRecognitionErrorEventInit", "error", Text, EMPTY), ("SpeechRecognitionErrorEventInit", "message", Text, EMPTY)]),
        "RTCPeerConnectionIceErrorEvent" => ("RTCPeerConnectionIceErrorEventInit", &[("RTCPeerConnectionIceErrorEventInit", "address", Text, NULL), ("RTCPeerConnectionIceErrorEventInit", "errorCode", UnsignedLong, REQUIRED), ("RTCPeerConnectionIceErrorEventInit", "errorText", Text, EMPTY), ("RTCPeerConnectionIceErrorEventInit", "hostCandidate", Text, EMPTY), ("RTCPeerConnectionIceErrorEventInit", "port", UnsignedLong, NULL), ("RTCPeerConnectionIceErrorEventInit", "url", Text, EMPTY)]),
        "PresentationConnectionCloseEvent" => ("PresentationConnectionCloseEventInit", &[("PresentationConnectionCloseEventInit", "message", Text, EMPTY), ("PresentationConnectionCloseEventInit", "reason", Enum("PresentationConnectionCloseReason", &["error", "closed", "wentaway"]), REQUIRED)]),
        "PresentationConnectionAvailableEvent" => ("PresentationConnectionAvailableEventInit", &[("PresentationConnectionAvailableEventInit", "connection", Instance("PresentationConnection"), REQUIRED)]),
        "DocumentPictureInPictureEvent" => ("DocumentPictureInPictureEventInit", &[("DocumentPictureInPictureEventInit", "window", Instance("Window"), REQUIRED)]),
        "TextUpdateEvent" => ("TextUpdateEventInit", &[("TextUpdateEventInit", "selectionEnd", UnsignedLong, ZERO), ("TextUpdateEventInit", "selectionStart", UnsignedLong, ZERO), ("TextUpdateEventInit", "text", Text, EMPTY), ("TextUpdateEventInit", "updateRangeEnd", UnsignedLong, ZERO), ("TextUpdateEventInit", "updateRangeStart", UnsignedLong, ZERO)]),
        "TextFormatUpdateEvent" => ("TextFormatUpdateEventInit", &[("TextFormatUpdateEventInit", "textFormats", Sequence, LIST)]),
        "CharacterBoundsUpdateEvent" => ("CharacterBoundsUpdateEventInit", &[("CharacterBoundsUpdateEventInit", "rangeEnd", UnsignedLong, ZERO), ("CharacterBoundsUpdateEventInit", "rangeStart", UnsignedLong, ZERO)]),
        "RTCTrackEvent" => ("RTCTrackEventInit", &[("RTCTrackEventInit", "receiver", Instance("RTCRtpReceiver"), REQUIRED), ("RTCTrackEventInit", "streams", Sequence, LIST), ("RTCTrackEventInit", "track", Instance("MediaStreamTrack"), REQUIRED), ("RTCTrackEventInit", "transceiver", Instance("RTCRtpTransceiver"), REQUIRED)]),
        "MediaStreamEvent" => ("MediaStreamEventInit", &[("MediaStreamEventInit", "stream", Instance("MediaStream"), NULL)]),
        "PictureInPictureEvent" => ("PictureInPictureEventInit", &[("PictureInPictureEventInit", "pictureInPictureWindow", Instance("PictureInPictureWindow"), REQUIRED)]),
        "RTCErrorEvent" => ("RTCErrorEventInit", &[("RTCErrorEventInit", "error", Instance("RTCError"), REQUIRED)]),
        "RTCDTMFToneChangeEvent" => ("RTCDTMFToneChangeEventInit", &[("RTCDTMFToneChangeEventInit", "tone", Text, EMPTY)]),
        "PageRevealEvent" => ("PageRevealEventInit", &[("PageRevealEventInit", "viewTransition", Instance("ViewTransition"), NULL)]),
        "PageSwapEvent" => ("PageSwapEventInit", &[("PageSwapEventInit", "activation", Instance("NavigationActivation"), NULL), ("PageSwapEventInit", "viewTransition", Instance("ViewTransition"), NULL)]),
        "MediaStreamTrackEvent" => ("MediaStreamTrackEventInit", &[("MediaStreamTrackEventInit", "track", Instance("MediaStreamTrack"), REQUIRED)]),
        "MediaEncryptedEvent" => ("MediaEncryptedEventInit", &[("MediaEncryptedEventInit", "initData", ArrayBuffer, NULL), ("MediaEncryptedEventInit", "initDataType", Text, EMPTY)]),
        "MediaKeyMessageEvent" => ("MediaKeyMessageEventInit", &[("MediaKeyMessageEventInit", "message", ArrayBuffer, REQUIRED), ("MediaKeyMessageEventInit", "messageType", Enum("MediaKeyMessageType", &["license-request", "license-renewal", "license-release", "individualization-request"]), REQUIRED)]),
        "GamepadEvent" => ("GamepadEventInit", &[("GamepadEventInit", "gamepad", Instance("Gamepad"), NULL)]),
        "ContentVisibilityAutoStateChangeEvent" => ("ContentVisibilityAutoStateChangeEventInit", &[("ContentVisibilityAutoStateChangeEventInit", "skipped", Boolean, NO)]),
        "BeforeInstallPromptEvent" => ("BeforeInstallPromptEventInit", &[("BeforeInstallPromptEventInit", "platforms", Sequence, LIST)]),
        "AnimationPlaybackEvent" => ("AnimationPlaybackEventInit", &[("AnimationPlaybackEventInit", "currentTime", Double, NULL), ("AnimationPlaybackEventInit", "timelineTime", Double, NULL)]),
        "CookieChangeEvent" => ("CookieChangeEventInit", &[("CookieChangeEventInit", "changed", Sequence, LIST), ("CookieChangeEventInit", "deleted", Sequence, LIST)]),
        "GPUUncapturedErrorEvent" => ("GPUUncapturedErrorEventInit", &[("GPUUncapturedErrorEventInit", "error", Instance("GPUError"), REQUIRED)]),
        "MIDIConnectionEvent" => ("MIDIConnectionEventInit", &[("MIDIConnectionEventInit", "port", Instance("MIDIPort"), NULL)]),
        "MIDIMessageEvent" => ("MIDIMessageEventInit", &[("MIDIMessageEventInit", "data", BufferSource, NULL)]),
        "SensorErrorEvent" => ("SensorErrorEventInit", &[("SensorErrorEventInit", "error", Instance("DOMException"), REQUIRED)]),
        "HIDConnectionEvent" => ("HIDConnectionEventInit", &[("HIDConnectionEventInit", "device", Instance("HIDDevice"), REQUIRED)]),
        "USBConnectionEvent" => ("USBConnectionEventInit", &[("USBConnectionEventInit", "device", Instance("USBDevice"), REQUIRED)]),
        "PaymentRequestUpdateEvent" => ("PaymentRequestUpdateEventInit", &[]),
        "PaymentMethodChangeEvent" => ("PaymentMethodChangeEventInit", &[("PaymentMethodChangeEventInit", "methodDetails", Any, NULL), ("PaymentMethodChangeEventInit", "methodName", Text, EMPTY)]),
        "XRInputSourceEvent" => ("XRInputSourceEventInit", &[("XRInputSourceEventInit", "frame", Instance("XRFrame"), REQUIRED), ("XRInputSourceEventInit", "inputSource", Instance("XRInputSource"), REQUIRED)]),
        "XRInputSourcesChangeEvent" => ("XRInputSourcesChangeEventInit", &[("XRInputSourcesChangeEventInit", "added", Sequence, REQUIRED), ("XRInputSourcesChangeEventInit", "removed", Sequence, REQUIRED), ("XRInputSourcesChangeEventInit", "session", Instance("XRSession"), REQUIRED)]),
        "XRReferenceSpaceEvent" => ("XRReferenceSpaceEventInit", &[("XRReferenceSpaceEventInit", "referenceSpace", Instance("XRReferenceSpace"), REQUIRED), ("XRReferenceSpaceEventInit", "transform", Instance("XRRigidTransform"), NULL)]),
        "XRSessionEvent" => ("XRSessionEventInit", &[("XRSessionEventInit", "session", Instance("XRSession"), REQUIRED)]),
        "XRLayerEvent" => ("XRLayerEventInit", &[("XRLayerEventInit", "layer", Instance("XRLayer"), REQUIRED)]),
        "XRVisibilityMaskChangeEvent" => ("XRVisibilityMaskChangeEventInit", &[("XRVisibilityMaskChangeEventInit", "eye", Enum("XREye", &["none", "left", "right"]), REQUIRED), ("XRVisibilityMaskChangeEventInit", "index", UnsignedLong, REQUIRED), ("XRVisibilityMaskChangeEventInit", "indices", Any, REQUIRED), ("XRVisibilityMaskChangeEventInit", "session", Instance("XRSession"), REQUIRED), ("XRVisibilityMaskChangeEventInit", "vertices", Any, REQUIRED)]),
        "SpeechSynthesisEvent" => ("SpeechSynthesisEventInit", SPEECH_SYNTHESIS),
        // 先读父字典 `SpeechSynthesisEventInit`，再读自己的 `error`。
        "SpeechSynthesisErrorEvent" => ("SpeechSynthesisErrorEventInit", SPEECH_SYNTHESIS_ERROR),
        _ => return None,
    })
}

const SPEECH_SYNTHESIS: &[Member] = &[
    ("SpeechSynthesisEventInit", "charIndex", Type::UnsignedLong, ZERO), ("SpeechSynthesisEventInit", "charLength", Type::UnsignedLong, ZERO), ("SpeechSynthesisEventInit", "elapsedTime", Type::Double, ZERO),
    ("SpeechSynthesisEventInit", "name", Type::Text, EMPTY), ("SpeechSynthesisEventInit", "utterance", Type::Instance("SpeechSynthesisUtterance"), REQUIRED),
];
const SPEECH_SYNTHESIS_ERROR: &[Member] = &[
    SPEECH_SYNTHESIS[0], SPEECH_SYNTHESIS[1], SPEECH_SYNTHESIS[2], SPEECH_SYNTHESIS[3], SPEECH_SYNTHESIS[4],
    ("SpeechSynthesisErrorEventInit", "error", Type::Enum("SpeechSynthesisErrorCode", &["canceled", "interrupted", "audio-busy", "audio-hardware", "network", "synthesis-unavailable", "synthesis-failed", "language-unavailable", "voice-unavailable", "text-too-long", "invalid-argument", "not-allowed"]), REQUIRED),
];

/// 非事件构造函数或方法的一个位置参数。
#[derive(Clone, Copy)]
pub(super) enum Parameter {
    /// 普通值：保存位置（空串表示只校验）、类型、缺省值。
    Value(&'static str, Type, Absent),
    /// 字典：字典名与成员。
    Options(&'static str, &'static [Member]),
}

fn parameters(interface: &str) -> Option<&'static [Parameter]> {
    use Parameter::*;
    use Type::*;
    Some(match interface {
        "MediaStreamAudioDestinationNode" => &[Value("AudioNode::context", Instance("AudioContext"), REQUIRED), Options("AudioNodeOptions", &[])],
        "MediaStreamAudioSourceNode" => &[Value("AudioNode::context", Instance("AudioContext"), REQUIRED), Options("MediaStreamAudioSourceOptions", &[("MediaStreamAudioSourceOptions", "mediaStream", Instance("MediaStream"), REQUIRED)])],
        "MediaElementAudioSourceNode" => &[Value("AudioNode::context", Instance("AudioContext"), REQUIRED), Options("MediaElementAudioSourceOptions", &[("MediaElementAudioSourceOptions", "mediaElement", Instance("HTMLMediaElement"), REQUIRED)])],
        "ReportingObserver" => &[Value("", Function, REQUIRED), Options("ReportingObserverOptions", &[("ReportingObserverOptions", "buffered", Boolean, NO), ("ReportingObserverOptions", "types", SequenceOfText, MISSING)])],
        "FileSystemObserver" | "PressureObserver" => &[Value("", Function, REQUIRED)],
        "RTCError" => &[Options("RTCErrorInit", &[("RTCErrorInit", "errorDetail", Enum("RTCErrorDetailType", &["data-channel-failure", "dtls-failure", "fingerprint-failure", "hardware-encoder-error", "hardware-encoder-not-available", "sctp-failure", "sdp-syntax-error"]), REQUIRED), ("RTCErrorInit", "httpRequestStatusCode", Long, NULL), ("RTCErrorInit", "receivedAlert", UnsignedLong, NULL), ("RTCErrorInit", "sctpCauseCode", Long, NULL), ("RTCErrorInit", "sdpLineNumber", Long, NULL), ("RTCErrorInit", "sentAlert", UnsignedLong, NULL)]), Value("", Text, EMPTY)],
        "MediaStreamTrackProcessor" => &[Options("MediaStreamTrackProcessorInit", &[("MediaStreamTrackProcessorInit", "maxBufferSize", UnsignedLong, NULL), ("MediaStreamTrackProcessorInit", "track", Instance("MediaStreamTrack"), REQUIRED)])],
        "MediaStreamTrackGenerator" => &[Options("MediaStreamTrackGeneratorInit", &[("MediaStreamTrackGeneratorInit", "kind", Enum("MediaStreamTrackGeneratorKind", &["audio", "video"]), REQUIRED)])],
        "EncodedVideoChunk" => &[Options("EncodedVideoChunkInit", &[("EncodedVideoChunkInit", "data", BufferSource, REQUIRED), ("EncodedVideoChunkInit", "duration", DURATION, NULL), ("EncodedVideoChunkInit", "timestamp", TIMESTAMP, REQUIRED), ("EncodedVideoChunkInit", "transfer", Sequence, MISSING), ("EncodedVideoChunkInit", "type", Enum("EncodedVideoChunkType", CHUNK_TYPE), REQUIRED)])],
        "EncodedAudioChunk" => &[Options("EncodedAudioChunkInit", &[("EncodedAudioChunkInit", "data", BufferSource, REQUIRED), ("EncodedAudioChunkInit", "duration", DURATION, NULL), ("EncodedAudioChunkInit", "timestamp", TIMESTAMP, REQUIRED), ("EncodedAudioChunkInit", "transfer", Sequence, MISSING), ("EncodedAudioChunkInit", "type", Enum("EncodedAudioChunkType", CHUNK_TYPE), REQUIRED)])],
        "AudioDecoder" => &[Options("AudioDecoderInit", &[("AudioDecoderInit", "error", Function, REQUIRED), ("AudioDecoderInit", "output", Function, REQUIRED)])],
        "AudioEncoder" => &[Options("AudioEncoderInit", &[("AudioEncoderInit", "error", Function, REQUIRED), ("AudioEncoderInit", "output", Function, REQUIRED)])],
        "VideoDecoder" => &[Options("VideoDecoderInit", &[("VideoDecoderInit", "error", Function, REQUIRED), ("VideoDecoderInit", "output", Function, REQUIRED)])],
        "VideoEncoder" => &[Options("VideoEncoderInit", &[("VideoEncoderInit", "error", Function, REQUIRED), ("VideoEncoderInit", "output", Function, REQUIRED)])],
        "ImageDecoder" => &[Options("ImageDecoderInit", &[("ImageDecoderInit", "data", Any, REQUIRED), ("ImageDecoderInit", "type", Text, REQUIRED)])],
        "FederatedCredential" => &[Options("FederatedCredentialInit", &[("CredentialData", "id", Text, REQUIRED), ("FederatedCredentialInit", "iconURL", Text, EMPTY), ("FederatedCredentialInit", "name", Text, EMPTY), ("FederatedCredentialInit", "protocol", Text, NULL), ("FederatedCredentialInit", "provider", Text, REQUIRED)])],
        "PasswordCredential" => &[Options("PasswordCredentialData", &[("CredentialData", "id", Text, REQUIRED), ("PasswordCredentialData", "iconURL", Text, EMPTY), ("PasswordCredentialData", "name", Text, EMPTY), ("PasswordCredentialData", "password", Text, REQUIRED)])],
        "OverconstrainedError" => &[Value("OverconstrainedError::constraint", Text, EMPTY), Value("", Text, EMPTY)],
        "GPUInternalError" | "GPUOutOfMemoryError" | "GPUValidationError" => &[Value("GPUError::message", Text, REQUIRED)],
        "GPUPipelineError" => &[Value("", Text, EMPTY), Options("GPUPipelineErrorInit", &[("GPUPipelineErrorInit", "reason", Enum("GPUPipelineErrorReason", &["validation", "internal"]), REQUIRED)])],
        "ImageCapture" => &[Value("ImageCapture::track", Instance("MediaStreamTrack"), REQUIRED)],
        "CSSTranslate" => &[Value("CSSTranslate::x", CssNumeric, REQUIRED), Value("CSSTranslate::y", CssNumeric, REQUIRED), Value("CSSTranslate::z", CssNumeric, NULL)],
        "CSSSkew" => &[Value("CSSSkew::ax", CssNumeric, REQUIRED), Value("CSSSkew::ay", CssNumeric, REQUIRED)],
        "CSSSkewX" => &[Value("CSSSkewX::ax", CssNumeric, REQUIRED)],
        "CSSSkewY" => &[Value("CSSSkewY::ay", CssNumeric, REQUIRED)],
        "CSSPositionValue" => &[Value("CSSPositionValue::x", CssNumeric, REQUIRED), Value("CSSPositionValue::y", CssNumeric, REQUIRED)],
        "CSSScale" => &[Value("CSSScale::x", Double, REQUIRED), Value("CSSScale::y", Double, REQUIRED), Value("CSSScale::z", Double, NULL)],
        "CSSMatrixComponent" => &[Value("CSSMatrixComponent::matrix", Instance("DOMMatrixReadOnly"), REQUIRED)],
        "CSSTransformValue" => &[Value("", Sequence, REQUIRED)],
        "SpeechRecognitionPhrase" => &[Value("SpeechRecognitionPhrase::phrase", Text, REQUIRED), Value("SpeechRecognitionPhrase::boost", Float, Absent::Value(Initial::Number(1.0)))],
        "Profiler" => &[Options("ProfilerInitOptions", &[("ProfilerInitOptions", "maxBufferSize", UnsignedLong, REQUIRED), ("ProfilerInitOptions", "sampleInterval", Double, REQUIRED)])],
        "USBEndpoint" => &[Value("", Instance("USBAlternateInterface"), REQUIRED), Value("USBEndpoint::endpointNumber", UnsignedLong, REQUIRED), Value("USBEndpoint::direction", Enum("USBDirection", &["in", "out"]), REQUIRED)],
        "USBInterface" => &[Value("", Instance("USBConfiguration"), REQUIRED), Value("USBInterface::interfaceNumber", UnsignedLong, REQUIRED)],
        "USBAlternateInterface" => &[Value("", Instance("USBInterface"), REQUIRED), Value("USBAlternateInterface::alternateSetting", UnsignedLong, REQUIRED)],
        "USBConfiguration" => &[Value("", Instance("USBDevice"), REQUIRED), Value("USBConfiguration::configurationValue", UnsignedLong, REQUIRED)],
        "USBInTransferResult" => &[Value("USBInTransferResult::status", USB_STATUS, REQUIRED), Value("USBInTransferResult::data", Any, NULL)],
        "USBOutTransferResult" => &[Value("USBOutTransferResult::status", USB_STATUS, REQUIRED), Value("USBOutTransferResult::bytesWritten", UnsignedLong, ZERO)],
        "USBIsochronousInTransferPacket" => &[Value("USBIsochronousInTransferPacket::status", USB_STATUS, REQUIRED), Value("USBIsochronousInTransferPacket::data", Any, NULL)],
        "USBIsochronousOutTransferPacket" => &[Value("USBIsochronousOutTransferPacket::status", USB_STATUS, REQUIRED), Value("USBIsochronousOutTransferPacket::bytesWritten", UnsignedLong, ZERO)],
        "USBIsochronousInTransferResult" => &[Value("USBIsochronousInTransferResult::packets", Sequence, REQUIRED), Value("USBIsochronousInTransferResult::data", Any, NULL)],
        "USBIsochronousOutTransferResult" => &[Value("USBIsochronousOutTransferResult::packets", Sequence, REQUIRED)],
        "XRWebGLBinding" | "XRWebGLLayer" => &[Value("", Instance("XRSession"), REQUIRED)],
        "RTCRtpScriptTransform" => &[Value("", Instance("Worker"), REQUIRED)],
        "RTCEncodedVideoFrame" => &[Value("", Instance("RTCEncodedVideoFrame"), REQUIRED)],
        "RTCEncodedAudioFrame" => &[Value("", Instance("RTCEncodedAudioFrame"), REQUIRED)],
        "CSSPerspective" | "CSSRotate" => &[],
        _ => return None,
    })
}

/// 处理 `new interface(...)`；不在表里返回 `None`，`Some(None)` 表示已抛出异常。
pub(super) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str) -> Option<Option<()>> {
    if let Some((dictionary, members)) = event_members(interface) { return Some(construct_event(scope, args, interface, dictionary, members)); }
    parameters(interface).map(|parameters| construct_object(scope, args, interface, parameters))
}

fn construct_event<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, dictionary: &str, members: &[Member]) -> Option<()> {
    let event_type = args.get(0).to_string(scope)?.to_rust_string_lossy(scope);
    // 字典名为空表示该构造函数忽略第二个参数。
    let options = if dictionary.is_empty() { None }
        // 有必填成员的初始化字典不接受 undefined 与 null。
        else if args.length() > 1 && members.iter().any(|(.., absent)| matches!(absent, Absent::Required)) { Some(required_dictionary(scope, args.get(1), dictionary)?) }
        else { dictionary_object(scope, args.get(1), dictionary)? };
    let mut flags = [false; 3];
    if let Some(options) = options {
        for (flag, name) in flags.iter_mut().zip(["bubbles", "cancelable", "composed"]) { *flag = member(scope, options, name)?.is_some_and(|value| value.boolean_value(scope)); }
    }
    let values = read_members(scope, options, members)?;
    let [bubbles, cancelable, composed] = flags;
    let this = args.this();
    let state = crate::context_bootstrap::events::new_event_state(scope);
    crate::context_bootstrap::events::initialize_event_object(scope, state, &event_type, bubbles, cancelable);
    let composed = v8::Boolean::new(scope, composed).into();
    crate::context_bootstrap::define_event_property(scope, state, "composed", composed);
    web_api_interfaces::initialize(scope, state, interface).ok()?;
    crate::context_bootstrap::events::initialize_event_wrapper(scope, this, state)?;
    for (name, value) in values {
        // `SpeechSynthesisErrorEvent` 继承的成员由父接口的访问器读取。
        let owner = if interface == "SpeechSynthesisErrorEvent" && name != "error" { "SpeechSynthesisEvent" } else { interface };
        set_bulk_value(scope, this, &format!("{owner}::{name}"), value);
    }
    Some(())
}

/// 依次读取字典成员；缺少必填成员或类型不符时已抛出异常并返回 `None`。
pub(super) fn read_members<'s>(scope: &mut v8::PinScope<'s, '_>, options: Option<v8::Local<'s, v8::Object>>, members: &[Member]) -> Option<Vec<(&'static str, v8::Local<'s, v8::Value>)>> {
    read_nested_members(scope, options, members, "")
}

/// 同 [`read_members`]；`outer` 是外层字典成员的报错前缀。
fn read_nested_members<'s>(scope: &mut v8::PinScope<'s, '_>, options: Option<v8::Local<'s, v8::Object>>, members: &[Member], outer: &str) -> Option<Vec<(&'static str, v8::Local<'s, v8::Value>)>> {
    let mut values = Vec::with_capacity(members.len());
    for (dictionary, name, kind, absent) in members {
        let value = match options { Some(options) => member(scope, options, name)?, None => None };
        let value = match (value, absent) {
            (None, Absent::Required) => { throw_type_error(scope, &format!("{outer}Failed to read the '{name}' property from '{dictionary}': Required member is undefined.")); return None; }
            (None, Absent::Missing) => continue,
            (None, Absent::Value(initial)) => initial_value(scope, *initial),
            // 字典类型的成员没有 null 值：null 等于空字典。
            (Some(value), Absent::Value(Initial::Null)) if value.is_null() && !matches!(kind, Type::Dictionary(..)) => value,
            (Some(value), _) => convert(scope, value, *kind, &format!("{outer}Failed to read the '{name}' property from '{dictionary}': "), None)?,
        };
        values.push((*name, value));
    }
    Some(values)
}

/// 把值转换成只含已声明成员的普通对象，之后读取它不会再触发页面代码。
fn convert_dictionary<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, dictionary: &str, members: &[Member], prefix: &str) -> Option<v8::Local<'s, v8::Object>> {
    let has_required = members.iter().any(|(.., absent)| matches!(absent, Absent::Required));
    let options = v8::Local::<v8::Object>::try_from(value).ok();
    if options.is_none() && (has_required || !value.is_null_or_undefined()) { throw_type_error(scope, &format!("{prefix}The provided value is not of type '{dictionary}'.")); return None; }
    let result = moli_v8_util::new_null_prototype_object(scope);
    for (name, value) in read_nested_members(scope, options, members, prefix)? { let _ = result.create_data_property(scope, v8str(scope, name).into(), value); }
    Some(result)
}

/// 依次转换方法的实参；`Options` 得到只含已声明成员的无原型对象。已抛出异常时返回 `None`。
pub(super) fn arguments<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, parameters: &[Parameter]) -> Option<Vec<v8::Local<'s, v8::Value>>> {
    let mut values = Vec::with_capacity(parameters.len());
    for (index, parameter) in parameters.iter().enumerate() {
        let value = args.get(index as i32);
        values.push(match parameter {
            Parameter::Value(_, kind, absent) => convert_argument(scope, value, *kind, *absent, index + 1)?,
            Parameter::Options(dictionary, members) => convert_dictionary(scope, value, dictionary, members, "")?.into(),
        });
    }
    Some(values)
}

/// 转换一个位置参数；可省略参数传 undefined、可空参数传 null 时取缺省值。
fn convert_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, kind: Type, absent: Absent, position: usize) -> Option<v8::Local<'s, v8::Value>> {
    match absent {
        Absent::Value(initial) if value.is_undefined() || (value.is_null() && matches!(initial, Initial::Null)) => Some(initial_value(scope, initial)),
        _ => convert(scope, value, kind, "", Some(position)),
    }
}

fn construct_object<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, parameters: &[Parameter]) -> Option<()> {
    check_overloads(scope, args, interface)?;
    let (this, first) = (args.this(), args.get(0));
    // 直接传类型或轨道的重载，等同于只给出对应成员的选项字典。
    let direct = match interface {
        "MediaStreamTrackGenerator" if first.is_string() => Some("MediaStreamTrackGenerator::kind"),
        "MediaStreamTrackProcessor" if is_instance(scope, first, "MediaStreamTrack") => Some("MediaStreamTrackProcessor::track"),
        _ => None,
    };
    if let Some(key) = direct {
        initialize_instance(scope, this, interface);
        set_bulk_value(scope, this, key, first);
        return Some(());
    }
    let mut values = Vec::new();
    for (index, parameter) in parameters.iter().enumerate() {
        let value = args.get(index as i32);
        match parameter {
            Parameter::Value(key, kind, absent) => {
                let value = convert_argument(scope, value, *kind, *absent, index + 1)?;
                if !key.is_empty() { values.push(((*key).to_owned(), value)); }
            }
            Parameter::Options(dictionary, members) => {
                let required = members.iter().any(|(.., absent)| matches!(absent, Absent::Required));
                let options = if required { Some(required_dictionary(scope, value, dictionary)?) } else { dictionary_object(scope, value, dictionary)? };
                for (name, value) in read_members(scope, options, members)? { values.push((format!("{interface}::{name}"), value)); }
            }
        }
    }
    match interface {
        "Profiler" => { throw_dom_exception_value(scope, "JS profiling is disabled by Document Policy.", "NotAllowedError"); return None; }
        "SpeechRecognitionPhrase" if values.last().and_then(|(_, boost)| boost.number_value(scope)).is_some_and(|boost| !(0.0..=10.0).contains(&boost)) => {
            throw_dom_exception_value(scope, "Speech recognition phrase boost value must be inside the range [0, 10].", "SyntaxError");
            return None;
        }
        _ => {}
    }
    match interface {
        "GPUPipelineError" | "RTCError" | "OverconstrainedError" => {
            let message = args.get(if interface == "GPUPipelineError" { 0 } else { 1 });
            let message = if message.is_undefined() { String::new() } else { message.to_string(scope)?.to_rust_string_lossy(scope) };
            super::super::dom_exception::initialize_dom_exception_subclass(scope, this, &message, interface);
        }
        _ => initialize_instance(scope, this, interface),
    }
    if matches!(interface, "MediaStreamAudioDestinationNode" | "MediaStreamAudioSourceNode" | "MediaElementAudioSourceNode") {
        let object = |index: usize| values.get(index).and_then(|(_, value)| v8::Local::<v8::Object>::try_from(*value).ok());
        let (context, source) = (object(0)?, object(1));
        return crate::context_bootstrap::web_audio_runtime::nodes::initialize_media_node(scope, this, context, source);
    }
    for (key, value) in values {
        // 编码块持有自己的一份数据；移交的缓冲区随后脱离。
        let value = if matches!(key.as_str(), "EncodedVideoChunk::data" | "EncodedAudioChunk::data") {
            let bytes = crate::blob::buffer_source_bytes_from_value(scope, value).unwrap_or_default();
            let store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
            v8::ArrayBuffer::with_backing_store(scope, &store).into()
        } else { value };
        if matches!(key.as_str(), "EncodedVideoChunk::transfer" | "EncodedAudioChunk::transfer") { detach_buffers(scope, value); continue; }
        set_bulk_value(scope, this, &key, value);
    }
    if let Some(length) = matches!(interface, "EncodedVideoChunk" | "EncodedAudioChunk").then(|| bulk_value(scope, this, &format!("{interface}::data"))).flatten().and_then(buffer_length) {
        let length = v8::Number::new(scope, length as f64).into();
        set_bulk_value(scope, this, &format!("{interface}::byteLength"), length);
    }
    let two_dimensional = match interface { "CSSTranslate" | "CSSScale" => Some(args.get(2).is_undefined()), "CSSSkew" | "CSSSkewX" | "CSSSkewY" => Some(true), _ => None };
    if let Some(value) = two_dimensional { let value = v8::Boolean::new(scope, value).into(); set_bulk_value(scope, this, "CSSTransformComponent::is2D", value); }
    if codecs::handles(interface) { codecs::initialize(scope, this, interface); }
    Some(())
}

/// 表格表达不了的重载与特殊报错。
fn check_overloads<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str) -> Option<()> {
    let first = args.get(0);
    let reason = match interface {
        "RTCEncodedVideoFrame" | "RTCEncodedAudioFrame" if args.length() == 1 && !is_instance(scope, first, interface) => "Overload resolution failed.",
        "MediaStreamTrackProcessor" if args.length() > 1 && !is_instance(scope, first, "MediaStreamTrack") => "parameter 1 is not of type 'MediaStreamTrack'.",
        "MediaStreamTrackProcessor" | "PasswordCredential" if !first.is_null_or_undefined() && !first.is_object() => "Overload resolution failed.",
        "MediaStreamTrackGenerator" if first.is_symbol() => "Cannot convert a Symbol value to a string",
        "MediaStreamTrackGenerator" if !first.is_null_or_undefined() && !first.is_object() && !matches!(first.to_rust_string_lossy(scope).as_str(), "audio" | "video") => "Invalid track generator kind",
        "CSSPerspective" if !is_instance(scope, first, "CSSNumericValue") => "Must pass length or none to CSSPerspective",
        "CSSRotate" if args.length() == 1 && !is_instance(scope, first, "CSSNumericValue") => "parameter 1 is not of type 'CSSNumericValue'.",
        "CSSRotate" if matches!(args.length(), 2 | 3) => "Overload resolution failed.",
        _ => return Some(()),
    };
    throw_type_error(scope, reason);
    None
}

fn is_instance<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, interface: &str) -> bool {
    // 窗口代理对象不一定带接口品牌，另按宿主指针识别。
    v8::Local::<v8::Object>::try_from(value).is_ok_and(|object| moli_webapi_declare::implements_interface(scope, object, interface)
        || (matches!(interface, "EventTarget" | "Window") && crate::util::context_host_ptr_from_window_object(scope, object).is_some()))
}

/// 让 `transfer` 列表里的缓冲区脱离。
pub(super) fn detach_buffers<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Value>) {
    let Ok(list) = v8::Local::<v8::Array>::try_from(list) else { return };
    for index in 0..list.length() {
        if let Some(Ok(buffer)) = list.get_index(scope, index).map(v8::Local::<v8::ArrayBuffer>::try_from) { let _ = buffer.detach(None); }
    }
}

pub(super) fn buffer_length(value: v8::Local<'_, v8::Value>) -> Option<usize> {
    v8::Local::<v8::ArrayBufferView>::try_from(value).map(|view| view.byte_length()).or_else(|_| v8::Local::<v8::ArrayBuffer>::try_from(value).map(|buffer| buffer.byte_length())).ok()
}

/// 转换一个值；`prefix` 是字典成员的报错前缀，`position` 是位置参数的序号。
pub(in crate::context_bootstrap) fn convert<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, kind: Type, prefix: &str, position: Option<usize>) -> Option<v8::Local<'s, v8::Value>> {
    let mismatch = |expected: &str| match position { Some(position) => format!("parameter {position} is not of type '{expected}'."), None => format!("Failed to convert value to '{expected}'.") };
    // 引擎的转换错误不带成员位置，这里直接给出 Chrome 的完整正文。
    let target = match kind {
        Type::Text | Type::UsvText | Type::Enum(..) | Type::EnumOrInstance(..) if value.is_symbol() => Some("Symbol value to a string"),
        Type::Short | Type::UnsignedShort | Type::UnsignedLong | Type::Long | Type::Double | Type::UnrestrictedDouble | Type::EnforceRange(..) | Type::Float if value.is_symbol() => Some("Symbol value to a number"),
        Type::Short | Type::UnsignedShort | Type::UnsignedLong | Type::Long | Type::Double | Type::UnrestrictedDouble | Type::EnforceRange(..) | Type::Float if value.is_big_int() => Some("BigInt value to a number"),
        _ => None,
    };
    if let Some(target) = target { throw_type_error(scope, &format!("{prefix}Cannot convert a {target}")); return None; }
    let reason = match kind {
        Type::Any => return Some(value),
        Type::Text => return value.to_string(scope).map(Into::into),
        Type::UsvText => { let text = value.to_string(scope)?.to_rust_string_lossy(scope); return Some(text_value(scope, &text)); }
        Type::Boolean => return Some(v8::Boolean::new(scope, value.boolean_value(scope)).into()),
        Type::Short => return value.int32_value(scope).map(|value| v8::Integer::new(scope, i32::from(value as i16)).into()),
        Type::UnsignedShort => return value.int32_value(scope).map(|value| v8::Integer::new(scope, i32::from(value as u16)).into()),
        Type::UnsignedLong => return value.uint32_value(scope).map(|value| v8::Integer::new_from_unsigned(scope, value).into()),
        Type::Long => return value.int32_value(scope).map(|value| v8::Integer::new(scope, value).into()),
        Type::Double => {
            let number = value.number_value(scope)?;
            if number.is_finite() { return Some(v8::Number::new(scope, number).into()); }
            "The provided double value is non-finite.".to_owned()
        }
        Type::UnrestrictedDouble => return value.number_value(scope).map(|value| v8::Number::new(scope, value).into()),
        Type::EnforceRange(label, minimum, maximum) => {
            let number = value.number_value(scope)?;
            let whole = number.trunc();
            if (minimum..=maximum).contains(&whole) { return Some(v8::Number::new(scope, whole + 0.0).into()); }
            if number.is_nan() { format!("Value is not of type '{label}'.") } else if number.is_infinite() { format!("Value is infinite and not of type '{label}'.") } else { format!("Value is outside the '{label}' value range.") }
        }
        Type::Dictionary(dictionary, members) => return convert_dictionary(scope, value, dictionary, members, prefix).map(Into::into),
        Type::SequenceOfDictionary(dictionary, members) => {
            let missing = if value.is_object() { "The object must have a callable @@iterator property." } else { "The provided value cannot be converted to a sequence." };
            let converted: Vec<v8::Local<v8::Value>> = convert_iterable(scope, value, &format!("{prefix}{missing}"), |scope, item| convert_dictionary(scope, item, dictionary, members, prefix).map(Into::into))?;
            return Some(v8::Array::new_with_elements(scope, &converted).into());
        }
        Type::Float => {
            let number = value.number_value(scope)? as f32;
            if number.is_finite() { return Some(v8::Number::new(scope, f64::from(number)).into()); }
            "The provided float value is non-finite.".to_owned()
        }
        Type::Function => { if value.is_function() { return Some(value); } mismatch("Function") }
        Type::ArrayBuffer => { if value.is_array_buffer() { return Some(value); } mismatch("ArrayBuffer") }
        Type::BufferSource => { if buffer_length(value).is_some() { return Some(value); } "The provided value is not of type '(ArrayBuffer or ArrayBufferView)'.".to_owned() }
        Type::EnumOrInstance(_, _, interface) if is_instance(scope, value, interface) => return Some(value),
        Type::TextListRecord => {
            let Ok(source) = v8::Local::<v8::Object>::try_from(value) else { throw_type_error(scope, &format!("{prefix}Only objects can be converted to record<K,V> types")); return None; };
            let names = source.get_own_property_names(scope, v8::GetPropertyNamesArgs { mode: v8::KeyCollectionMode::OwnOnly, property_filter: v8::PropertyFilter::ONLY_ENUMERABLE | v8::PropertyFilter::SKIP_SYMBOLS, index_filter: v8::IndexFilter::IncludeIndices, key_conversion: v8::KeyConversionMode::ConvertToString })?;
            let mut entries: Vec<v8::Local<v8::Value>> = Vec::new();
            for index in 0..names.length() {
                let name = names.get_index(scope, index)?;
                let value = source.get(scope, name)?;
                let mut entry = vec![name];
                if value.is_object() { entry.extend(convert_iterable(scope, value, &format!("{prefix}The object must have a callable @@iterator property."), |scope, item| convert(scope, item, Type::UsvText, prefix, None))?); }
                else { entry.push(convert(scope, value, Type::UsvText, prefix, None)?); }
                entries.push(v8::Array::new_with_elements(scope, &entry).into());
            }
            return Some(v8::Array::new_with_elements(scope, &entries).into());
        }
        Type::Enum(label, allowed) | Type::EnumOrInstance(label, allowed, _) => {
            let text = value.to_string(scope)?;
            let raw = text.to_rust_string_lossy(scope);
            if allowed.contains(&raw.as_str()) { return Some(text.into()); }
            format!("The provided value '{raw}' is not a valid enum value of type {label}.")
        }
        Type::Track => { if ["TextTrack", "AudioTrack", "VideoTrack"].iter().any(|expected| is_instance(scope, value, expected)) { return Some(value); } "The provided value is not of type '(AudioTrack or TextTrack or VideoTrack)'.".to_owned() }
        Type::Instance(expected) => { if is_instance(scope, value, expected) { return Some(value); } mismatch(expected) }
        Type::CssNumeric => {
            if is_instance(scope, value, "CSSNumericValue") { return Some(value); }
            mismatch("CSSNumericValue")
        }
        Type::SequenceOf(expected) => {
            let object = v8::Local::<v8::Object>::try_from(value).ok();
            let missing = format!("{prefix}{}", if object.is_some() { "The object must have a callable @@iterator property." } else { "The provided value cannot be converted to a sequence." });
            let items = convert_iterable(scope, value, &missing, |scope, item| {
                if is_instance(scope, item, expected) { return Some(item); }
                throw_type_error(scope, &format!("{prefix}Failed to convert value to '{expected}'."));
                None
            })?;
            return Some(v8::Array::new_with_elements(scope, &items).into());
        }
        Type::SequenceOfText => {
            let missing = if value.is_object() { "The object must have a callable @@iterator property." } else { "The provided value cannot be converted to a sequence." };
            let items = convert_iterable(scope, value, &format!("{prefix}{missing}"), |scope, item| convert(scope, item, Type::Text, prefix, None))?;
            return Some(v8::Array::new_with_elements(scope, &items).into());
        }
        Type::CallbackObject => { if value.is_object() { return Some(value); } mismatch("Object") }
        Type::Sequence => {
            let items = iterable_values(scope, value, &if prefix.is_empty() { String::new() } else { format!("{prefix}{}", if value.is_object() { "The object must have a callable @@iterator property." } else { "The provided value cannot be converted to a sequence." }) })?;
            let array = v8::Array::new_with_elements(scope, &items);
            array.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
            return Some(array.into());
        }
    };
    throw_type_error(scope, &format!("{prefix}{reason}"));
    None
}
