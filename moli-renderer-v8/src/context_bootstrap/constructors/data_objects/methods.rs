//! 按参数表校验的方法：先逐个转换参数并按 Chrome 原文报错，再给出没有真实设备、账号或扩展时的结果。

use super::media_element::throw_plain;
use super::signatures::{EMPTY, LIST, MISSING, Member, NO, NULL, Parameter, REQUIRED, arguments};
use super::*;
use base64::Engine as _;

const PRIORITY: Type = Type::Enum("AriaNotifyPriority", &["high", "normal"]);
const QUALITY: Type = Type::Enum("SpeechRecognitionQuality", &["command", "dictation", "conversation"]);
const SPEECH: &[Parameter] = &[Parameter::Options("SpeechRecognitionOptions", &[("SpeechRecognitionOptions", "langs", Type::SequenceOfText, REQUIRED), ("SpeechRecognitionOptions", "processLocally", Type::Boolean, NO), ("SpeechRecognitionOptions", "quality", QUALITY, MISSING)])];
const NOTIFY: &[Parameter] = &[Parameter::Value("", Type::Text, REQUIRED), Parameter::Options("AriaNotificationOptions", &[("AriaNotificationOptions", "priority", PRIORITY, MISSING)])];
const FULLSCREEN: &[Parameter] = &[Parameter::Options("FullscreenOptions", &[("FullscreenOptions", "navigationUI", Type::Enum("FullscreenNavigationUI", &["auto", "show", "hide"]), MISSING), ("FullscreenOptions", "screen", Type::Instance("Screen"), MISSING)])];
const ISSUER: &[Parameter] = &[Parameter::Value("", Type::UsvText, REQUIRED)];
const ELEMENT: &[Parameter] = &[Parameter::Value("", Type::Instance("Element"), REQUIRED)];
const TEXT: &[Parameter] = &[Parameter::Value("", Type::Text, REQUIRED)];
const PRESSURE_SOURCE: Type = Type::Enum("PressureSource", &["cpu"]);
const COUNT: &[Parameter] = &[Parameter::Value("", Type::UnsignedLong, REQUIRED)];
const START: Type = Type::EnumOrInstance("WellKnownDirectory", &["desktop", "documents", "downloads", "music", "pictures", "videos"], "FileSystemHandle");
const ACCEPT_TYPES: Type = Type::SequenceOfDictionary("FilePickerAcceptType", &[("FilePickerAcceptType", "accept", Type::TextListRecord, MISSING), ("FilePickerAcceptType", "description", Type::Text, MISSING)]);
const FILE_PICKER: [Member; 4] = [("FilePickerOptions", "excludeAcceptAllOption", Type::Boolean, NO), ("FilePickerOptions", "id", Type::Text, EMPTY), ("FilePickerOptions", "startIn", START, MISSING), ("FilePickerOptions", "types", ACCEPT_TYPES, LIST)];
const OPEN_PICKER: &[Member] = &[FILE_PICKER[0], FILE_PICKER[1], FILE_PICKER[2], FILE_PICKER[3], ("OpenFilePickerOptions", "multiple", Type::Boolean, NO)];
const SAVE_PICKER: &[Member] = &[FILE_PICKER[0], FILE_PICKER[1], FILE_PICKER[2], FILE_PICKER[3], ("SaveFilePickerOptions", "suggestedName", Type::UsvText, MISSING)];
const DIRECTORY_PICKER: &[Member] = &[("DirectoryPickerOptions", "id", Type::Text, EMPTY), ("DirectoryPickerOptions", "mode", Type::Enum("FileSystemPermissionMode", &["read", "readwrite"]), MISSING), ("DirectoryPickerOptions", "startIn", START, MISSING)];
const SVG_LIST: &[Parameter] = &[Parameter::Value("", Type::Instance("SVGRect"), REQUIRED), Parameter::Value("", Type::Instance("SVGElement"), NULL)];
const SVG_CHECK: &[Parameter] = &[Parameter::Value("", Type::Instance("SVGElement"), REQUIRED), Parameter::Value("", Type::Instance("SVGRect"), REQUIRED)];

const SELECTION: &[Member] = &[("AuthenticatorSelectionCriteria", "authenticatorAttachment", Type::Text, MISSING), ("AuthenticatorSelectionCriteria", "requireResidentKey", Type::Boolean, NO), ("AuthenticatorSelectionCriteria", "residentKey", Type::Text, MISSING), ("AuthenticatorSelectionCriteria", "userVerification", Type::Text, MISSING)];
const EXTENSIONS: &[Member] = &[("AuthenticationExtensionsClientInputsJSON", "appid", Type::Text, MISSING), ("AuthenticationExtensionsClientInputsJSON", "appidExclude", Type::Text, MISSING), ("AuthenticationExtensionsClientInputsJSON", "credProps", Type::Boolean, NO), ("AuthenticationExtensionsClientInputsJSON", "credentialProtectionPolicy", Type::Text, MISSING), ("AuthenticationExtensionsClientInputsJSON", "enforceCredentialProtectionPolicy", Type::Boolean, NO)];
const DESCRIPTOR: &[Member] = &[("PublicKeyCredentialDescriptorJSON", "id", Type::Text, REQUIRED), ("PublicKeyCredentialDescriptorJSON", "transports", Type::SequenceOfText, MISSING), ("PublicKeyCredentialDescriptorJSON", "type", Type::Text, REQUIRED)];
const KEY_PARAMETERS: &[Member] = &[("PublicKeyCredentialParameters", "alg", Type::Long, REQUIRED), ("PublicKeyCredentialParameters", "type", Type::Text, REQUIRED)];
const RELYING_PARTY: &[Member] = &[("PublicKeyCredentialEntity", "name", Type::Text, REQUIRED), ("PublicKeyCredentialRpEntity", "id", Type::Text, MISSING)];
const USER: &[Member] = &[("PublicKeyCredentialUserEntityJSON", "displayName", Type::Text, REQUIRED), ("PublicKeyCredentialUserEntityJSON", "id", Type::Text, REQUIRED), ("PublicKeyCredentialUserEntityJSON", "name", Type::Text, REQUIRED)];
const CREATION: &str = "PublicKeyCredentialCreationOptionsJSON";
const REQUEST: &str = "PublicKeyCredentialRequestOptionsJSON";

/// 方法的参数表；`key` 为“接口::方法”，不在表里返回 `None`。必填参数个数由声明层检查。
fn parameters(key: &str) -> Option<&'static [Parameter]> {
    use Parameter::{Options, Value};
    use Type::{Any, Boolean, Enum, Float, Instance, Long, Sequence, SequenceOfText, Text, UnrestrictedDouble, UnsignedLong, UnsignedShort, UsvText};
    Some(match key {
        "SpeechRecognition::available" | "SpeechRecognition::install" => SPEECH,
        "Element::ariaNotify" | "Document::ariaNotify" => NOTIFY,
        "Element::requestFullscreen" | "Element::webkitRequestFullscreen" | "Element::webkitRequestFullScreen" => FULLSCREEN,
        "Element::pseudo" | "CSSPseudoElement::pseudo" | "DigitalCredential::userAgentAllowsProtocol" => TEXT,
        "Document::hasPrivateToken" | "Document::hasRedemptionRecord" => ISSUER,
        "Document::browsingTopics" => &[Options("BrowsingTopicsOptions", &[("BrowsingTopicsOptions", "skipObservation", Boolean, NO)])],
        "CropTarget::fromElement" | "RestrictionTarget::fromElement" => ELEMENT,
        "XRWebGLLayer::getNativeFramebufferScaleFactor" => &[Value("", Instance("XRSession"), REQUIRED)],
        "DataTransfer::setDragImage" => &[Value("", Instance("Element"), REQUIRED), Value("", Long, REQUIRED), Value("", Long, REQUIRED)],
        "EncodedVideoChunk::copyTo" | "EncodedAudioChunk::copyTo" => &[Value("", Any, REQUIRED)],
        "PressureObserver::observe" => &[Value("", PRESSURE_SOURCE, REQUIRED), Options("PressureObserverOptions", &[("PressureObserverOptions", "sampleInterval", Type::EnforceRange("unsigned long", 0.0, 4_294_967_295.0), MISSING)])],
        "PressureObserver::unobserve" => &[Value("", PRESSURE_SOURCE, REQUIRED)],
        "PressureObserver::takeRecords" | "ReportingObserver::takeRecords" => &[],
        "XSLTProcessor::clearParameters" | "XSLTProcessor::reset" => &[],
        "XSLTProcessor::getParameter" | "XSLTProcessor::removeParameter" => &[Value("", Any, REQUIRED), Value("", Text, REQUIRED)],
        "XSLTProcessor::setParameter" => &[Value("", Any, REQUIRED), Value("", Text, REQUIRED), Value("", Text, REQUIRED)],
        "XSLTProcessor::importStylesheet" | "XSLTProcessor::transformToDocument" => &[Value("", Instance("Node"), REQUIRED)],
        "XSLTProcessor::transformToFragment" => &[Value("", Instance("Node"), REQUIRED), Value("", Instance("Document"), REQUIRED)],
        "RTCDTMFSender::insertDTMF" => &[Value("", Text, REQUIRED), Value("", UnsignedLong, MISSING), Value("", UnsignedLong, MISSING)],
        "Range::expand" => &[Value("", Text, MISSING)],
        "SVGImageElement::decode" => &[],
        "CrashReportContext::initialize" => COUNT,
        "CrashReportContext::set" => &[Value("", Text, REQUIRED), Value("", Text, REQUIRED)],
        "CrashReportContext::delete" => TEXT,
        "ImageCapture::getPhotoCapabilities" | "ImageCapture::getPhotoSettings" | "ImageCapture::takePhoto" | "ImageCapture::grabFrame" => &[],
        "HTMLVideoElement::cancelVideoFrameCallback" => &[Value("", Long, REQUIRED)],
        "SVGSVGElement::getEnclosureList" | "SVGSVGElement::getIntersectionList" => SVG_LIST,
        "SVGSVGElement::checkEnclosure" | "SVGSVGElement::checkIntersection" => SVG_CHECK,
        "SVGSVGElement::suspendRedraw" | "SVGSVGElement::unsuspendRedraw" => COUNT,
        "SVGSVGElement::setCurrentTime" => &[Value("", Float, REQUIRED)],
        "MediaDevices::setCaptureHandleConfig" => &[Options("CaptureHandleConfig", &[("CaptureHandleConfig", "exposeOrigin", Boolean, NO), ("CaptureHandleConfig", "handle", Text, EMPTY), ("CaptureHandleConfig", "permittedOrigins", SequenceOfText, LIST)])],
        "IdentityProvider::getUserInfo" => &[Options("IdentityProviderConfig", &[("IdentityProviderConfig", "clientId", Text, MISSING), ("IdentityProviderConfig", "configURL", UsvText, REQUIRED)])],
        "IdentityProvider::resolve" => &[Value("", Any, REQUIRED), Options("IdentityResolveOptions", &[("IdentityResolveOptions", "accountId", UsvText, MISSING), ("IdentityResolveOptions", "body", Text, MISSING), ("IdentityResolveOptions", "method", Enum("ResolveRedirectRequestMethod", &["GET", "POST"]), MISSING), ("IdentityResolveOptions", "redirect", UsvText, MISSING)])],
        "IdentityCredential::disconnect" => &[Options("IdentityCredentialDisconnectOptions", &[("IdentityProviderConfig", "clientId", Text, MISSING), ("IdentityProviderConfig", "configURL", UsvText, REQUIRED), ("IdentityCredentialDisconnectOptions", "accountHint", UsvText, REQUIRED)])],
        "PublicKeyCredential::signalUnknownCredential" => &[Options("UnknownCredentialOptions", &[("UnknownCredentialOptions", "credentialId", Text, REQUIRED), ("UnknownCredentialOptions", "rpId", Text, REQUIRED)])],
        "PublicKeyCredential::signalAllAcceptedCredentials" => &[Options("AllAcceptedCredentialsOptions", &[("AllAcceptedCredentialsOptions", "allAcceptedCredentialIds", SequenceOfText, REQUIRED), ("AllAcceptedCredentialsOptions", "rpId", Text, REQUIRED), ("AllAcceptedCredentialsOptions", "userId", Text, REQUIRED)])],
        "PublicKeyCredential::signalCurrentUserDetails" => &[Options("CurrentUserDetailsOptions", &[("CurrentUserDetailsOptions", "displayName", Text, REQUIRED), ("CurrentUserDetailsOptions", "name", Text, REQUIRED), ("CurrentUserDetailsOptions", "rpId", Text, REQUIRED), ("CurrentUserDetailsOptions", "userId", Text, REQUIRED)])],
        "PublicKeyCredential::parseCreationOptionsFromJSON" => &[Options(CREATION, CREATION_MEMBERS)],
        "PublicKeyCredential::parseRequestOptionsFromJSON" => &[Options(REQUEST, REQUEST_MEMBERS)],
        "Window::requestResize" => &[],
        "Window::queryLocalFonts" => &[Options("QueryOptions", &[("QueryOptions", "postscriptNames", Sequence, MISSING)])],
        "Window::getScreenDetails" => &[],
        "Window::showOpenFilePicker" => &[Options("OpenFilePickerOptions", OPEN_PICKER)],
        "Window::showSaveFilePicker" => &[Options("SaveFilePickerOptions", SAVE_PICKER)],
        "Window::showDirectoryPicker" => &[Options("DirectoryPickerOptions", DIRECTORY_PICKER)],
        "Window::webkitRequestFileSystem" => &[Value("", UnsignedShort, REQUIRED), Value("", UnrestrictedDouble, REQUIRED), Value("", Type::CallbackObject, REQUIRED), Value("", Type::CallbackObject, NULL)],
        _ => return None,
    })
}

const CREATION_MEMBERS: &[Member] = &[
    (CREATION, "attestation", Type::Text, signatures::Absent::Value(Initial::Text("none"))), (CREATION, "authenticatorSelection", Type::Dictionary("AuthenticatorSelectionCriteria", SELECTION), MISSING), (CREATION, "challenge", Type::Text, REQUIRED),
    (CREATION, "excludeCredentials", Type::SequenceOfDictionary("PublicKeyCredentialDescriptorJSON", DESCRIPTOR), LIST), (CREATION, "extensions", Type::Dictionary("AuthenticationExtensionsClientInputsJSON", EXTENSIONS), MISSING), (CREATION, "hints", Type::SequenceOfText, LIST),
    (CREATION, "pubKeyCredParams", Type::SequenceOfDictionary("PublicKeyCredentialParameters", KEY_PARAMETERS), REQUIRED), (CREATION, "rp", Type::Dictionary("PublicKeyCredentialRpEntity", RELYING_PARTY), REQUIRED), (CREATION, "timeout", Type::UnsignedLong, MISSING),
    (CREATION, "user", Type::Dictionary("PublicKeyCredentialUserEntityJSON", USER), REQUIRED),
];
const REQUEST_MEMBERS: &[Member] = &[
    (REQUEST, "allowCredentials", Type::SequenceOfDictionary("PublicKeyCredentialDescriptorJSON", DESCRIPTOR), LIST), (REQUEST, "challenge", Type::Text, REQUIRED), (REQUEST, "extensions", Type::Dictionary("AuthenticationExtensionsClientInputsJSON", EXTENSIONS), MISSING),
    (REQUEST, "hints", Type::SequenceOfText, LIST), (REQUEST, "rpId", Type::Text, MISSING), (REQUEST, "timeout", Type::UnsignedLong, MISSING), (REQUEST, "userVerification", Type::Text, signatures::Absent::Value(Initial::Text("preferred"))),
];

/// 执行表内方法；不在表里返回 `None`，`Some(None)` 表示已抛出异常。
pub(in crate::context_bootstrap) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, key: &str) -> Option<Option<v8::Local<'s, v8::Value>>> {
    let parameters = parameters(key)?;
    Some(arguments(scope, args, parameters).and_then(|values| run(scope, args.this(), key, &values)))
}

/// 参数已转换完毕后的行为；抛错时返回 `None`。
fn run<'s>(scope: &mut v8::PinScope<'s, '_>, this: v8::Local<'s, v8::Object>, key: &str, values: &[v8::Local<'s, v8::Value>]) -> Option<v8::Local<'s, v8::Value>> {
    let options = values.last().and_then(|value| v8::Local::<v8::Object>::try_from(*value).ok());
    Some(match key {
        "SpeechRecognition::available" | "SpeechRecognition::install" => {
            if texts(scope, options?, "langs").is_empty() { throw_type_error(scope, "Langs array cannot be empty."); return None; }
            // 没有安装本地语言包：在线识别可用，本地识别与安装都不可用。
            if key.ends_with("install") { v8::Boolean::new(scope, false).into() } else { let local = field(scope, options?, "processLocally").is_some_and(|value| value.is_true()); v8str(scope, if local { "unavailable" } else { "available" }).into() }
        }
        "Element::requestFullscreen" => {
            let connected = crate::native_bridge::node_runtime_and_handle_from_object(scope, this).is_ok_and(|(runtime, handle)| unsafe { &*runtime }.dom_host().is_connected(handle));
            return throw_plain_type_error(scope, if connected { "Permissions check failed" } else { "Element is not connected" });
        }
        "Element::pseudo" => return pseudo_element(scope, this, values[0]),
        "CSSPseudoElement::pseudo" => v8::null(scope).into(),
        "DigitalCredential::userAgentAllowsProtocol" => v8::Boolean::new(scope, true).into(),
        "Document::hasPrivateToken" | "Document::hasRedemptionRecord" => {
            let trusted = url::Url::parse(&values[0].to_rust_string_lossy(scope)).is_ok_and(|url| matches!(url.scheme(), "http" | "https") && moli_url::is_potentially_trustworthy_url(&url));
            if !trusted { throw_type_error(scope, &format!("{}: Private Token issuer origins must be both HTTP(S) and secure (\"potentially trustworthy\").", &key["Document::".len()..])); return None; }
            v8::Boolean::new(scope, false).into()
        }
        "Document::browsingTopics" => { throw_dom_exception_value(scope, "document.browsingTopics() is deprecated and has been removed.", "NotSupportedError"); return None; }
        "EncodedVideoChunk::copyTo" | "EncodedAudioChunk::copyTo" => {
            let source = bulk_value(scope, this, &format!("{}::data", key.trim_end_matches("::copyTo")))?;
            let Some(capacity) = signatures::buffer_length(values[0]) else { throw_type_error(scope, "The provided value is not of type '([AllowShared] ArrayBuffer or [AllowShared] ArrayBufferView)'."); return None; };
            let bytes = crate::blob::buffer_source_bytes_from_value(scope, source)?;
            if bytes.len() > capacity { throw_type_error(scope, "destination is not large enough."); return None; }
            if !crate::context_bootstrap::opfs::copy_sync_bytes_to_buffer_source(scope, values[0], &bytes) { return None; }
            v8::undefined(scope).into()
        }
        // 压力始终不变化，因此没有记录。
        "PressureObserver::takeRecords" | "ReportingObserver::takeRecords" => v8::Array::new(scope, 0).into(),
        "XSLTProcessor::getParameter" => { let parameters = xslt_parameters(scope, this); parameters.get(scope, values[1]).filter(|value| !value.is_undefined()).unwrap_or_else(|| v8::null(scope).into()) }
        "XSLTProcessor::setParameter" => { xslt_parameters(scope, this).set(scope, values[1], values[2]); v8::undefined(scope).into() }
        "XSLTProcessor::removeParameter" => { xslt_parameters(scope, this).delete(scope, values[1]); v8::undefined(scope).into() }
        "XSLTProcessor::clearParameters" | "XSLTProcessor::reset" => { xslt_parameters(scope, this).clear(); v8::undefined(scope).into() }
        // shortcut: 没有 XSLT 引擎, 转换一律返回 null（与样式表无效时相同）; 页面依赖转换结果时接入引擎。
        "XSLTProcessor::transformToDocument" | "XSLTProcessor::transformToFragment" => v8::null(scope).into(),
        "RTCDTMFSender::insertDTMF" => {
            if !bulk_value(scope, this, "RTCDTMFSender::canInsertDTMF").is_some_and(|value| value.is_true()) {
                throw_dom_exception_value(scope, "The 'canInsertDTMF' attribute is false: this sender cannot send DTMF.", "InvalidStateError");
                return None;
            }
            set_bulk_value(scope, this, "RTCDTMFSender::toneBuffer", values[0]);
            v8::undefined(scope).into()
        }
        "CrashReportContext::initialize" | "CrashReportContext::set" | "CrashReportContext::delete" => return crash_report(scope, this, key, values),
        // 只区分有没有图像地址：没有时按无法解码拒绝。
        "SVGImageElement::decode" => {
            let linked = crate::native_bridge::node_runtime_and_handle_from_object(scope, this).is_ok_and(|(runtime, handle)| ["href", "xlink:href"].iter().any(|name| unsafe { &*runtime }.dom_host().get_attribute(handle, name).is_some()));
            if !linked { throw_plain(scope, "The source image cannot be decoded.", "EncodingError"); return None; }
            v8::undefined(scope).into()
        }
        // 画布轨道没有拍照参数，也拍不了照片；没有新帧时取帧保持未决。
        "ImageCapture::getPhotoCapabilities" => { let text = v8str(scope, r#"{"redEyeReduction":"never"}"#); v8::json::parse(scope, text)? }
        "ImageCapture::getPhotoSettings" => { let text = v8str(scope, r#"{"imageHeight":0,"imageWidth":0}"#); v8::json::parse(scope, text)? }
        "ImageCapture::takePhoto" => { throw_plain(scope, "setPhotoOptions failed", "UnknownError"); return None; }
        "ImageCapture::grabFrame" => platform::pending_promise(scope)?,
        "CropTarget::fromElement" => new_instance(scope, "CropTarget")?.into(),
        "RestrictionTarget::fromElement" => new_instance(scope, "RestrictionTarget")?.into(),
        "XRWebGLLayer::getNativeFramebufferScaleFactor" | "SVGSVGElement::suspendRedraw" => v8::Integer::new(scope, 1).into(),
        "SVGSVGElement::getEnclosureList" | "SVGSVGElement::getIntersectionList" => crate::native_bridge::empty_node_list(scope, this)?.into(),
        // shortcut: 不做 SVG 相交计算, 一律视为不相交; 页面依赖命中结果时接入几何布局。
        "SVGSVGElement::checkEnclosure" | "SVGSVGElement::checkIntersection" => v8::Boolean::new(scope, false).into(),
        "MediaDevices::setCaptureHandleConfig" => {
            if field(scope, options?, "handle").and_then(|handle| v8::Local::<v8::String>::try_from(handle).ok()).is_some_and(|handle| handle.length() > 1024) { throw_type_error(scope, "Handle length exceeds 1024 16-bit characters."); return None; }
            let origins = texts(scope, options?, "permittedOrigins");
            let error = if origins.iter().any(|origin| origin == "*") { (origins.len() > 1).then_some("Wildcard only valid in isolation.") } else { origins.iter().any(|origin| !url::Url::parse(origin).is_ok_and(|url| url.origin().is_tuple())).then_some("Invalid origin encountered.") };
            if let Some(error) = error { throw_dom_exception_value(scope, error, "NotSupportedError"); return None; }
            v8::undefined(scope).into()
        }
        "IdentityProvider::getUserInfo" => {
            let complete = !text(scope, options?, "clientId").is_empty() && url::Url::parse(&text(scope, options?, "configURL")).is_ok();
            throw_plain(scope, if complete { "UserInfo request must be initiated from a frame that is the same origin with the provider." } else { "Provider information is incomplete." }, "InvalidStateError");
            return None;
        }
        "IdentityProvider::resolve" => {
            let token = values[0];
            let unconvertible = token.is_undefined() || token.is_symbol() || token.is_function() || token.is_big_int();
            if unconvertible { throw_plain(scope, "Failed to convert token value.", "DataError"); } else { throw_plain(scope, "Not allowed to provide a token.", "NotAllowedError"); }
            return None;
        }
        "IdentityCredential::disconnect" => {
            if text(scope, options?, "clientId").is_empty() { return throw_plain_type_error(scope, "clientId is required"); }
            throw_plain(scope, "Error disconnecting account.", "NetworkError");
            return None;
        }
        "PublicKeyCredential::signalUnknownCredential" => return signal(scope, options?, &["credentialId"]),
        "PublicKeyCredential::signalAllAcceptedCredentials" => return signal(scope, options?, &["allAcceptedCredentialIds", "userId"]),
        "PublicKeyCredential::signalCurrentUserDetails" => return signal(scope, options?, &["userId"]),
        "PublicKeyCredential::parseCreationOptionsFromJSON" => credential_options(scope, options?, CREATION_MEMBERS)?.into(),
        "PublicKeyCredential::parseRequestOptionsFromJSON" => credential_options(scope, options?, REQUEST_MEMBERS)?.into(),
        "Window::requestResize" => { throw_dom_exception_value(scope, "Requesting resize is allowed only from HTML documents with `responsive-embedded-sizing` meta tags.", "NotAllowedError"); return None; }
        "Window::queryLocalFonts" => { throw_plain(scope, "User activation is required.", "SecurityError"); return None; }
        "Window::getScreenDetails" => { throw_plain(scope, "Transient activation is required to request permission.", "NotAllowedError"); return None; }
        "Window::showOpenFilePicker" | "Window::showSaveFilePicker" | "Window::showDirectoryPicker" => {
            match picker_error(scope, options?) {
                Some(error) => throw_type_error(scope, &error),
                None => throw_dom_exception_value(scope, "Must be handling a user gesture to show a file picker.", "SecurityError"),
            }
            return None;
        }
        _ => v8::undefined(scope).into(),
    })
}

/// `XSLTProcessor` 的参数表；Chrome 忽略命名空间，只按本地名保存。
fn xslt_parameters<'s>(scope: &mut v8::PinScope<'s, '_>, processor: v8::Local<'s, v8::Object>) -> v8::Local<'s, v8::Map> {
    const PARAMETERS: &str = "XSLTProcessor::parameters";
    if let Some(parameters) = bulk_value(scope, processor, PARAMETERS).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok()) { return parameters; }
    let parameters = v8::Map::new(scope);
    set_bulk_value(scope, processor, PARAMETERS, parameters.into());
    parameters
}

/// `crashReport` 的三个方法：只初始化一次，写入内容按 JSON 长度计入申请的容量；内容只供浏览器上报崩溃，页面读不回。
fn crash_report<'s>(scope: &mut v8::PinScope<'s, '_>, this: v8::Local<'s, v8::Object>, key: &str, values: &[v8::Local<'s, v8::Value>]) -> Option<v8::Local<'s, v8::Value>> {
    const CAPACITY: &str = "CrashReportContext::capacity";
    const DATA: &str = "CrashReportContext::data";
    const MAX_CAPACITY: f64 = 65_536.0;
    let undefined = v8::undefined(scope).into();
    let capacity = bulk_value(scope, this, CAPACITY).and_then(|value| value.number_value(scope));
    if key.ends_with("initialize") {
        if capacity.is_some() { throw_dom_exception_value(scope, "The initialize() method has already been called.", "InvalidStateError"); return None; }
        // 申请失败也算调用过，此后一直是未初始化状态。
        let accepted = values[0].number_value(scope)? <= MAX_CAPACITY;
        let capacity = if accepted { values[0] } else { v8::Number::new(scope, f64::NAN).into() };
        set_bulk_value(scope, this, CAPACITY, capacity);
        if accepted { return Some(undefined); }
        throw_plain(scope, "The requested size is too large.", "NotAllowedError");
        return None;
    }
    let Some(capacity) = capacity.filter(|capacity| !capacity.is_nan()) else {
        throw_dom_exception_value(scope, "CrashReportContext is not initialized. Call initialize() and wait for it to resolve.", "InvalidStateError");
        return None;
    };
    let text = bulk_value(scope, this, DATA).map(|text| text.to_rust_string_lossy(scope)).unwrap_or_default();
    let mut data = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&text).unwrap_or_default();
    let name = values[0].to_rust_string_lossy(scope);
    if key.ends_with("delete") { data.remove(&name); } else { data.insert(name, values[1].to_rust_string_lossy(scope).into()); }
    let text = serde_json::Value::Object(data).to_string();
    if text.len() as f64 > capacity { throw_dom_exception_value(scope, "The crash report data is too large to be stored in the requested buffer.", "NotAllowedError"); return None; }
    let text = text_value(scope, &text);
    set_bulk_value(scope, this, DATA, text);
    Some(undefined)
}

/// 文件选择器选项的取值检查，返回第一个不合法处的报错正文。
fn picker_error<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Object>) -> Option<String> {
    let mut accepts_any = false;
    let types = field(scope, options, "types").map(|types| items(scope, types)).unwrap_or_default();
    for entry in types {
        let accept = v8::Local::<v8::Object>::try_from(entry).ok().and_then(|entry| field(scope, entry, "accept"));
        let Some(accept) = accept else { continue };
        for entry in items(scope, accept) {
            let entry = items(scope, entry).into_iter().map(|item| item.to_rust_string_lossy(scope)).collect::<Vec<_>>();
            let (media_type, extensions) = entry.split_first()?;
            let valid = media_type.split_once('/').is_some_and(|(kind, subtype)| [kind, subtype].iter().all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c))));
            if !valid { return Some(format!("Invalid type: {media_type}")); }
            accepts_any = true;
            for extension in extensions {
                let reason = if !extension.starts_with('.') { "must start with '.'." }
                    else if !extension.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+')) { "contains invalid characters." }
                    else if extension.ends_with('.') { "must not end with '.'." }
                    else if extension.chars().count() > 16 { "cannot be longer than 16 characters." }
                    else { continue };
                return Some(format!("Extension '{extension}' {reason}"));
            }
        }
    }
    if !accepts_any && field(scope, options, "excludeAcceptAllOption").is_some_and(|value| value.is_true()) { return Some("Need at least one accepted type".to_owned()); }
    let id = text(scope, options, "id");
    if !id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-')) { return Some(format!("ID '{id}' contains invalid characters.")); }
    (id.len() > 32).then(|| format!("ID '{id}' cannot be longer than 32 characters."))
}

/// 抛出正文不带“Failed to execute …”前缀的 TypeError。
fn throw_plain_type_error<'s>(scope: &mut v8::PinScope<'s, '_>, message: &'static str) -> Option<v8::Local<'s, v8::Value>> {
    let error = moli_v8_util::type_error(scope, v8str(scope, message));
    scope.throw_exception(error);
    None
}

/// 已转换字典中的成员；字典没有原型，读取不会触发页面代码。
fn field<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Object>, name: &'static str) -> Option<v8::Local<'s, v8::Value>> {
    options.get(scope, v8str(scope, name).into()).filter(|value| !value.is_undefined())
}

fn text<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Object>, name: &'static str) -> String {
    field(scope, options, name).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default()
}

fn items<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Value>) -> Vec<v8::Local<'s, v8::Value>> {
    let Ok(list) = v8::Local::<v8::Array>::try_from(list) else { return Vec::new() };
    (0..list.length()).filter_map(|index| list.get_index(scope, index)).collect()
}

fn texts<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Object>, name: &'static str) -> Vec<String> {
    let Some(list) = field(scope, options, name) else { return Vec::new() };
    items(scope, list).into_iter().map(|item| item.to_rust_string_lossy(scope)).collect()
}

fn decode(text: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(text).ok()
}

/// 通知认证器更新凭据：先检查编码，再检查依赖方标识；没有认证器时成功得到 undefined。
fn signal<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Object>, encoded: &[&'static str]) -> Option<v8::Local<'s, v8::Value>> {
    for name in encoded {
        let values = if *name == "allAcceptedCredentialIds" { texts(scope, options, name) } else { vec![text(scope, options, name)] };
        if values.iter().any(|value| decode(value).is_none()) { throw_type_error(scope, &format!("Invalid base64url string for {name}.")); return None; }
    }
    let relying_party = text(scope, options, "rpId");
    let base = crate::context_bootstrap::css_stylesheet_runtime::constructor_document_base_url(scope, None);
    let error = match base.as_ref().and_then(url::Url::host) {
        Some(url::Host::Domain(host)) if host == relying_party || (relying_party.contains('.') && host.strip_suffix(relying_party.as_str()).is_some_and(|rest| rest.ends_with('.'))) => return Some(v8::undefined(scope).into()),
        Some(url::Host::Domain(_)) => "The relying party ID is not a registrable domain suffix of, nor equal to the current domain.",
        _ => "This is an invalid domain.",
    };
    throw_plain(scope, error, "SecurityError");
    None
}

/// 按 `names` 的顺序把已转换字典复制成页面可见的普通对象，缺省成员不出现。
fn record<'s>(scope: &mut v8::PinScope<'s, '_>, source: v8::Local<'s, v8::Value>, names: &[&'static str]) -> Option<v8::Local<'s, v8::Object>> {
    let source = v8::Local::<v8::Object>::try_from(source).ok()?;
    let result = v8::Object::new(scope);
    for name in names {
        if let Some(value) = field(scope, source, name) { let _ = result.create_data_property(scope, v8str(scope, name).into(), value); }
    }
    Some(result)
}

/// 把 base64url 文本成员换成 `ArrayBuffer`；编码非法时抛 EncodingError 并返回 `None`。
fn decode_member<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &'static str, message: &str) -> Option<()> {
    let encoded = field(scope, object, name)?.to_rust_string_lossy(scope);
    let Some(bytes) = decode(&encoded) else { throw_dom_exception_value(scope, message, "EncodingError"); return None; };
    let store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
    let _ = object.create_data_property(scope, v8str(scope, name).into(), buffer.into());
    Some(())
}

/// `PublicKeyCredential.parse…OptionsFromJSON()`：把 JSON 形态的选项换成可直接交给 `credentials` 的对象。
fn credential_options<'s>(scope: &mut v8::PinScope<'s, '_>, source: v8::Local<'s, v8::Object>, members: &[Member]) -> Option<v8::Local<'s, v8::Object>> {
    let result = v8::Object::new(scope);
    for (_, name, ..) in members {
        let Some(value) = field(scope, source, name) else { continue };
        let value: v8::Local<v8::Value> = match *name {
            "allowCredentials" | "excludeCredentials" => {
                let mut list = Vec::new();
                for item in items(scope, value) {
                    let item = record(scope, item, &["id", "transports", "type"])?;
                    decode_member(scope, item, "id", &format!("'{name}' contains PublicKeyCredentialDescriptorJSON with invalid base64url data in 'id'"))?;
                    list.push(item.into());
                }
                v8::Array::new_with_elements(scope, &list).into()
            }
            "pubKeyCredParams" => {
                let mut list = Vec::new();
                for item in items(scope, value) { list.push(record(scope, item, &["alg", "type"])?.into()); }
                v8::Array::new_with_elements(scope, &list).into()
            }
            "rp" => record(scope, value, &["name", "id"])?.into(),
            "user" => { let user = record(scope, value, &["name", "displayName", "id"])?; decode_member(scope, user, "id", "'user.id' contains invalid base64url data")?; user.into() }
            "authenticatorSelection" => record(scope, value, &["authenticatorAttachment", "requireResidentKey", "residentKey", "userVerification"])?.into(),
            "extensions" => record(scope, value, &["appid", "appidExclude", "credProps", "credentialProtectionPolicy", "enforceCredentialProtectionPolicy"])?.into(),
            _ => value,
        };
        let _ = result.create_data_property(scope, v8str(scope, name).into(), value);
        if *name == "challenge" { decode_member(scope, result, "challenge", "'challenge' contains invalid base64url data")?; }
    }
    Some(result)
}

/// `element.pseudo(type)`：同一元素的同一伪元素始终返回同一对象，不支持的名字返回 null。
fn pseudo_element<'s>(scope: &mut v8::PinScope<'s, '_>, element: v8::Local<'s, v8::Object>, name: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Value>> {
    let slot = match name.to_rust_string_lossy(scope).as_str() {
        "::before" | ":before" => "::before",
        "::after" | ":after" => "::after",
        "::marker" => "::marker",
        "::backdrop" => "::backdrop",
        _ => return Some(v8::null(scope).into()),
    };
    let key = format!("Element::pseudo{slot}");
    if let Some(existing) = bulk_value(scope, element, &key) { return Some(existing); }
    let object = new_instance(scope, "CSSPseudoElement")?;
    let kind = v8str(scope, slot).into();
    set_bulk_value(scope, object, "CSSPseudoElement::type", kind);
    set_bulk_value(scope, object, "CSSPseudoElement::element", element.into());
    set_bulk_value(scope, object, "CSSPseudoElement::parent", element.into());
    set_bulk_value(scope, element, &key, object.into());
    Some(object.into())
}
