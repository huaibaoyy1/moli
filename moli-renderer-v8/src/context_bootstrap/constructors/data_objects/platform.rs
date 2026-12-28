//! 没有真实设备、认证器或系统服务时，浏览器单例的方法结果（凭据、唤醒锁、HID、USB、串口、XR、徽标等）。
//!
//! 取值是桌面 Chrome 在“无设备、无用户手势、未授权”状态下的结果；返回 Promise 的方法由声明层把结果与异常包成 Promise。

use super::media_element::throw_plain;
use super::*;

/// 本模块负责的接口。
pub(super) fn handles(interface: &str) -> bool {
    matches!(interface, "Navigator" | "WorkerNavigator" | "GPU" | "HID" | "USB" | "Serial" | "Ink" | "NavigatorLogin" | "NavigatorManagedData" | "WakeLock" | "WakeLockSentinel" | "WindowControlsOverlay" | "XRSystem" | "MediaDevices" | "EyeDropper" | "CredentialsContainer" | "PublicKeyCredential" | "Credential" | "PaymentRequest" | "ImageDecoder" | "MediaKeySystemAccess" | "Element" | "Document" | "LanguageModel" | "Summarizer" | "Translator" | "LanguageDetector")
}

/// `PublicKeyCredential.getClientCapabilities()` 的结果，取自没有平台认证器的桌面 Chrome 154。
const CLIENT_CAPABILITIES: &str = r#"{"conditionalCreate":true,"conditionalGet":true,"extension:appid":true,"extension:appidExclude":true,"extension:cmtgKey":false,"extension:credBlob":true,"extension:credProps":true,"extension:credentialProtectionPolicy":true,"extension:crossDeviceFallbackUrl":false,"extension:enforceCredentialProtectionPolicy":true,"extension:getCredBlob":true,"extension:hmacCreateSecret":true,"extension:largeBlob":true,"extension:minPinLength":true,"extension:payment":false,"extension:prf":true,"hybridTransport":false,"immediateGet":true,"passkeyPlatformAuthenticator":false,"relatedOrigins":true,"signalAllAcceptedCredentials":true,"signalCurrentUserDetails":true,"signalUnknownCredential":true,"userVerifyingPlatformAuthenticator":false}"#;

/// 执行方法；抛错时返回 `None`，未列出的方法返回 undefined。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let first = args.get(0);
    Some(match (interface, method) {
        ("Navigator" | "WorkerNavigator", "setAppBadge") => {
            if !first.is_undefined() {
                let count = first.number_value(scope)?.trunc();
                if !(0.0..=9_007_199_254_740_991.0).contains(&count) { throw_type_error(scope, "Value is outside the 'unsigned long long' value range."); return None; }
            }
            v8::undefined(scope).into()
        }
        ("Navigator", "canLoadAdAuctionFencedFrame") => v8::Boolean::new(scope, false).into(),
        ("Navigator", "createAuctionNonce") => { let nonce = crate::context_bootstrap::crypto::random_uuid().ok()?; text_value(scope, &nonce) }
        ("Navigator", "runAdAuction") => v8::null(scope).into(),
        ("Navigator", "getInstalledRelatedApps" | "adAuctionComponents") | ("HID" | "USB", "getDevices") | ("Serial", "getPorts") => v8::Array::new(scope, 0).into(),
        // 等待用户处理权限提示或认证器操作，Promise 保持未决。
        ("Navigator", "requestMIDIAccess") => pending_promise(scope)?,
        ("Navigator", "requestMediaKeySystemAccess") => return super::encrypted_media::request_access(scope, args),
        ("MediaKeySystemAccess", "getConfiguration") => return super::encrypted_media::configuration(scope, args.this()),
        ("MediaKeySystemAccess", "createMediaKeys") => new_interface_object(scope, "MediaKeys")?.into(),
        // Windows 与 macOS 版 Chrome 的首选画布格式。
        ("GPU", "getPreferredCanvasFormat") => v8str(scope, "bgra8unorm").into(),
        ("HID", "requestDevice") => { require_filters(scope, first, "HIDDeviceRequestOptions")?; return reject_without_gesture(scope); }
        ("USB", "requestDevice") => { require_filters(scope, first, "USBDeviceRequestOptions")?; return reject_without_gesture(scope); }
        ("Serial", "requestPort") => return reject_without_gesture(scope),
        ("Ink", "requestPresenter") => {
            let area = match dictionary_object(scope, first, "InkPresenterParam")? { Some(options) => read_member(scope, options, "InkPresenterParam", "presentationArea", Kind::Element)?, None => None };
            let area = area.unwrap_or_else(|| v8::null(scope).into());
            let presenter = new_interface_object(scope, "DelegatedInkTrailPresenter")?;
            set_bulk_value(scope, presenter, "DelegatedInkTrailPresenter::presentationArea", area);
            presenter.into()
        }
        ("NavigatorLogin", "setStatus") => { enum_text(scope, first, "LoginStatus", &["logged-in", "logged-out"])?; v8::undefined(scope).into() }
        ("NavigatorManagedData", "getManagedConfiguration") => { throw_plain(scope, "Managed configuration is empty. This API is available only for managed apps.", "NotAllowedError"); return None; }
        ("WakeLock", "request") => {
            if !first.is_undefined() { enum_text(scope, first, "WakeLockType", &["screen"])?; }
            let sentinel = new_instance(scope, "WakeLockSentinel")?;
            let (released, kind) = (v8::Boolean::new(scope, false).into(), v8str(scope, "screen").into());
            set_bulk_value(scope, sentinel, "WakeLockSentinel::released", released);
            set_bulk_value(scope, sentinel, "WakeLockSentinel::type", kind);
            sentinel.into()
        }
        ("WakeLockSentinel", "release") => {
            let this = args.this();
            if bulk_value(scope, this, "WakeLockSentinel::released").is_some_and(|released| released.is_false()) {
                let released = v8::Boolean::new(scope, true).into();
                set_bulk_value(scope, this, "WakeLockSentinel::released", released);
                let event = simple_event(scope, "release", false)?;
                crate::context_bootstrap::media_queries::dispatch_simple_event_target_event(scope, this, LISTENERS_SLOT, "release", event);
            }
            v8::undefined(scope).into()
        }
        ("WindowControlsOverlay", "getTitlebarAreaRect") => crate::context_bootstrap::dom_rect::build_dom_rect_object(scope, 0.0, 0.0, 0.0, 0.0).into(),
        ("XRSystem", "isSessionSupported") => { let mode = enum_text(scope, first, "XRSessionMode", XR_MODES)?; v8::Boolean::new(scope, mode == "inline").into() }
        ("XRSystem", "requestSession") => {
            if enum_text(scope, first, "XRSessionMode", XR_MODES)? == "inline" { throw_dom_exception_value(scope, "The specified session configuration is not supported.", "NotSupportedError"); }
            else { throw_dom_exception_value(scope, "The requested session requires user activation.", "SecurityError"); }
            return None;
        }
        ("MediaDevices", "getDisplayMedia") => {
            let requested = match dictionary_object(scope, first, "DisplayMediaStreamOptions")? {
                Some(options) => { let audio = member(scope, options, "audio")?.is_some_and(|value| value.boolean_value(scope)); audio || member(scope, options, "video")?.is_none_or(|value| value.boolean_value(scope)) }
                None => true,
            };
            if requested { throw_plain(scope, "Permission denied", "NotAllowedError"); } else { throw_type_error(scope, "either audio or video must be requested"); }
            return None;
        }
        ("EyeDropper", "open") => { throw_dom_exception_value(scope, "EyeDropper::open() requires user gesture.", "NotAllowedError"); return None; }
        ("Element", "requestFullscreen") => { let error = moli_v8_util::type_error(scope, v8str(scope, "Permissions check failed")); scope.throw_exception(error); return None; }
        ("Document", "exitFullscreen") => { throw_type_error(scope, "Document not active"); return None; }
        ("Document", "exitPictureInPicture") => { throw_dom_exception_value(scope, "There is no Picture-in-Picture element in this document.", "InvalidStateError"); return None; }
        ("CredentialsContainer", "create" | "get") => return request_credential(scope, first, method),
        ("CredentialsContainer", "store") if !v8::Local::<v8::Object>::try_from(first).is_ok_and(|credential| web_api_interfaces::Credential::is_instance(scope, credential)) => { throw_type_error(scope, "parameter 1 is not of type 'Credential'."); return None; }
        ("Credential", "isConditionalMediationAvailable") | ("PublicKeyCredential", "isUserVerifyingPlatformAuthenticatorAvailable") => v8::Boolean::new(scope, false).into(),
        ("PublicKeyCredential", "isConditionalMediationAvailable") => v8::Boolean::new(scope, true).into(),
        ("PublicKeyCredential", "getClientCapabilities") => { let text = v8str(scope, CLIENT_CAPABILITIES); v8::json::parse(scope, text)? }
        ("PaymentRequest", "securePaymentConfirmationAvailability") => v8str(scope, "unavailable-feature-not-enabled").into(),
        ("PaymentRequest", "getSecurePaymentConfirmationCapabilities") => { throw_plain(scope, "The feature is not enabled.", "NotSupportedError"); return None; }
        // 设备端模型尚未下载：查询得到 downloadable，没有手势时不能创建。
        ("LanguageModel" | "Summarizer" | "Translator" | "LanguageDetector", "availability") => v8str(scope, "downloadable").into(),
        ("LanguageModel" | "Summarizer" | "Translator" | "LanguageDetector", "create") => { throw_plain(scope, "Requires a user gesture when availability is \"downloading\" or \"downloadable\".", "NotAllowedError"); return None; }
        ("ImageDecoder", "isTypeSupported") => {
            let media_type = first.to_string(scope)?.to_rust_string_lossy(scope).to_ascii_lowercase();
            v8::Boolean::new(scope, matches!(media_type.as_str(), "image/png" | "image/jpeg" | "image/webp" | "image/gif" | "image/avif" | "image/bmp")).into()
        }
        _ => v8::undefined(scope).into(),
    })
}

const XR_MODES: &[&str] = &["inline", "immersive-vr", "immersive-ar"];

/// `credentials.create()/get()`：校验请求的凭据类型；没有认证器与账号选择界面，公钥请求保持未决，密码查询得到 null。
fn request_credential<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let (dictionary, public_key_dictionary) = if method == "create" { ("CredentialCreationOptions", "PublicKeyCredentialCreationOptions") } else { ("CredentialRequestOptions", "PublicKeyCredentialRequestOptions") };
    let options = dictionary_object(scope, value, dictionary)?;
    let mut read = |name: &'static str| match options { Some(options) => member(scope, options, name), None => Some(None) };
    let (federated, identity, password, public_key) = (read("federated")?, read("identity")?, read("password")?, read("publicKey")?);
    if crate::context_bootstrap::window_members::locks::document_is_inactive(scope) { throw_dom_exception_value(scope, "Context is detached", "InvalidStateError"); return None; }
    if let Some(public_key) = public_key {
        let Ok(public_key) = v8::Local::<v8::Object>::try_from(public_key) else {
            throw_type_error(scope, &format!("Failed to read the 'publicKey' property from '{dictionary}': The provided value is not of type '{public_key_dictionary}'."));
            return None;
        };
        let challenge = member(scope, public_key, "challenge")?;
        if challenge.is_some_and(|challenge| !challenge.is_array_buffer() && !challenge.is_array_buffer_view()) {
            throw_type_error(scope, &format!("Failed to read the 'publicKey' property from '{dictionary}': Failed to read the 'challenge' property from '{public_key_dictionary}': The provided value is not of type '(ArrayBuffer or ArrayBufferView)'."));
            return None;
        }
        if challenge.is_none() {
            throw_type_error(scope, &format!("Failed to read the 'publicKey' property from '{dictionary}': Failed to read the 'challenge' property from '{public_key_dictionary}': Required member is undefined."));
            return None;
        }
        return pending_promise(scope);
    }
    let count = usize::from(federated.is_some()) + usize::from(password.is_some());
    if method == "create" && count != 1 { throw_plain(scope, "Only exactly one of 'password', 'federated', and 'publicKey' credential types are currently supported.", "NotSupportedError"); return None; }
    if method == "get" && identity.is_some() { throw_plain(scope, "Error retrieving a token.", "NetworkError"); return None; }
    if method == "get" && count == 0 { throw_plain(scope, "No credential type was specified in the request.", "NotSupportedError"); return None; }
    Some(v8::null(scope).into())
}

/// 未决的 Promise。
fn pending_promise<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Value>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    Some(resolver.get_promise(scope).into())
}

/// 需要用户手势的权限请求：脚本调用一律没有手势。
fn reject_without_gesture<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Value>> {
    throw_dom_exception_value(scope, "Must be handling a user gesture to show a permission request.", "SecurityError");
    None
}

/// 要求选项字典带 `filters`；不满足时抛 TypeError 并返回 `None`。
fn require_filters<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, dictionary: &'static str) -> Option<()> {
    let Ok(options) = v8::Local::<v8::Object>::try_from(value) else { throw_type_error(scope, &format!("The provided value is not of type '{dictionary}'.")); return None; };
    if member(scope, options, "filters")?.is_some() { return Some(()); }
    throw_type_error(scope, &format!("Failed to read the 'filters' property from '{dictionary}': Required member is undefined."));
    None
}

/// 转换枚举参数；不在 `allowed` 中时抛 TypeError 并返回 `None`。
pub(super) fn enum_text(scope: &mut v8::PinScope<'_, '_>, value: v8::Local<'_, v8::Value>, label: &str, allowed: &[&str]) -> Option<String> {
    let text = value.to_string(scope)?.to_rust_string_lossy(scope);
    if allowed.contains(&text.as_str()) { return Some(text); }
    throw_type_error(scope, &format!("The provided value '{text}' is not a valid enum value of type {label}."));
    None
}
