//! `MediaSession`、`Keyboard.lock()` 与 `navigator.registerProtocolHandler()` 的参数校验。
//!
//! 没有系统媒体面板、键盘捕获和协议注册，校验通过后不产生其他效果。

use super::media_element::throw_plain;
use super::*;

const ACTIONS: &[&str] = &["play", "pause", "seekbackward", "seekforward", "previoustrack", "nexttrack", "skipad", "stop", "seekto", "togglemicrophone", "togglecamera", "hangup", "previousslide", "nextslide", "enterpictureinpicture"];

/// 可直接注册的协议名，取自 Chrome 156。
const SCHEMES: &[&str] = &["bitcoin", "cabal", "dat", "did", "dweb", "ethereum", "ftp", "ftps", "geo", "hyper", "im", "ipfs", "ipns", "irc", "ircs", "magnet", "mailto", "matrix", "mms", "news", "nntp", "openpgp4fpr", "sftp", "sip", "sms", "smsto", "ssb", "ssh", "tel", "urn", "webcal", "wtai", "xmpp"];

/// `MediaSession` 的方法；参数错误时抛出并返回 `None`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    match method {
        "setActionHandler" => {
            if !require_arguments(scope, args, 2) { return None; }
            platform::enum_text(scope, args.get(0), "MediaSessionAction", ACTIONS)?;
            if !args.get(1).is_null_or_undefined() && !args.get(1).is_function() { throw_type_error(scope, "parameter 2 is not of type 'Function'."); return None; }
        }
        "setCameraActive" | "setMicrophoneActive" => { if !require_arguments(scope, args, 1) { return None; } }
        "setPositionState" => set_position_state(scope, args.get(0))?,
        _ => {}
    }
    Some(v8::undefined(scope).into())
}

fn set_position_state<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<()> {
    const STATE: &str = "MediaPositionState";
    let Some(options) = dictionary_object(scope, value, STATE)? else { return Some(()) };
    let duration = match member(scope, options, "duration")? { Some(value) => Some(value.number_value(scope)?), None => None };
    let mut read = |name: &'static str| read_member(scope, options, STATE, name, Kind::Double);
    let (rate, position) = (read("playbackRate")?, read("position")?);
    let (rate, position) = (rate.and_then(|value| value.number_value(scope)), position.and_then(|value| value.number_value(scope)));
    if duration.is_none() && rate.is_none() && position.is_none() { return Some(()); }
    let reason = match duration {
        None => "The duration must be provided.",
        Some(duration) if duration.is_nan() => "The provided duration cannot be NaN.",
        Some(duration) if duration < 0.0 => "The provided duration cannot be less than zero.",
        Some(_) if position.is_some_and(|position| position < 0.0) => "The provided position cannot be less than zero.",
        Some(duration) if position.is_some_and(|position| position > duration) => "The provided position cannot be greater than the duration.",
        Some(_) if rate == Some(0.0) => "The provided playbackRate cannot be equal to zero.",
        Some(_) => return Some(()),
    };
    throw_type_error(scope, reason);
    None
}

/// `metadata` 与 `playbackState` 写入前的转换；`None` 表示已抛错或忽略本次写入。
pub(super) fn convert<'s>(scope: &mut v8::PinScope<'s, '_>, name: &str, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Value>> {
    if name == "playbackState" { return value.to_string(scope).filter(|text| matches!(text.to_rust_string_lossy(scope).as_str(), "none" | "paused" | "playing")).map(Into::into); }
    if value.is_null_or_undefined() { return Some(v8::null(scope).into()); }
    let valid = v8::Local::<v8::Object>::try_from(value).is_ok_and(|object| web_api_interfaces::MediaMetadata::is_instance(scope, object));
    if !valid { throw_type_error(scope, "Failed to convert value to 'MediaMetadata'."); }
    valid.then_some(value)
}

/// `navigator.registerProtocolHandler()` 与 `unregisterProtocolHandler()`：依次检查协议名、占位符、地址与来源。
pub(super) fn protocol_handler<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<v8::Local<'s, v8::Value>> {
    if !require_arguments(scope, args, 2) { return None; }
    let scheme = args.get(0).to_string(scope)?.to_rust_string_lossy(scope);
    let target = args.get(1).to_string(scope)?.to_rust_string_lossy(scope);
    let base = crate::context_bootstrap::css_stylesheet_runtime::constructor_document_base_url(scope, None);
    let global = scope.get_current_context().global(scope);
    let origin = crate::context_bootstrap::navigation_projection::current_document_origin(scope, global);
    let Some((name, message)) = protocol_handler_error(&scheme, &target, base.as_ref(), origin.as_deref()) else { return Some(v8::undefined(scope).into()) };
    throw_dom_exception_value(scope, &message, name);
    None
}

/// 返回 Chrome 对这组参数的报错；合法时返回 `None`。
fn protocol_handler_error(scheme: &str, target: &str, base: Option<&url::Url>, origin: Option<&str>) -> Option<(&'static str, String)> {
    let lower = scheme.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("web+") {
        if rest.is_empty() || !rest.bytes().all(|byte| byte.is_ascii_lowercase()) {
            return Some(("SecurityError", format!("The scheme name '{scheme}' is not allowed. Schemes starting with '{scheme}' must be followed by one or more ASCII letters.")));
        }
    } else if !SCHEMES.contains(&lower.as_str()) {
        return Some(("SecurityError", format!("The scheme '{scheme}' doesn't belong to the scheme allowlist. Please prefix non-allowlisted schemes with the string 'web+'.")));
    }
    if !target.contains("%s") { return Some(("SyntaxError", format!("The url provided ('{target}') does not contain '%s'."))); }
    let Ok(url) = url::Url::options().base_url(base).parse(&target.replacen("%s", "", 1)) else {
        return Some(("SyntaxError", format!("The custom handler URL created by removing '%s' and prepending '{}' is invalid.", base.map_or("", url::Url::as_str))));
    };
    if !matches!(url.scheme(), "http" | "https") { return Some(("SecurityError", "The scheme of the url provided must be HTTP(S).".to_owned())); }
    if origin.is_some_and(|origin| url.origin().ascii_serialization() != origin) { return Some(("SecurityError", "Can only register custom handler in the document's origin.".to_owned())); }
    None
}

/// `navigator.keyboard.lock(codes)`：给出的按键编码全部无效时拒绝。
pub(super) fn lock_keyboard<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<v8::Local<'s, v8::Value>> {
    let undefined = v8::undefined(scope).into();
    if args.get(0).is_undefined() { return Some(undefined); }
    let mut codes = Vec::new();
    for value in iterable_values(scope, args.get(0), "")? { codes.push(value.to_string(scope)?.to_rust_string_lossy(scope)); }
    if !codes.is_empty() && !codes.iter().any(|code| is_key_code(code)) { throw_plain(scope, "No valid key codes passed into lock().", "InvalidAccessError"); return None; }
    Some(undefined)
}

/// 是否为 `KeyboardEvent.code` 的合法取值。
fn is_key_code(code: &str) -> bool {
    const NAMED: &[&str] = &["Escape", "Minus", "Equal", "Backspace", "Tab", "BracketLeft", "BracketRight", "Enter", "ControlLeft", "ControlRight", "Semicolon", "Quote", "Backquote", "ShiftLeft", "ShiftRight", "Backslash", "Comma", "Period", "Slash", "AltLeft", "AltRight", "Space", "CapsLock", "NumLock", "ScrollLock", "PrintScreen", "Pause", "Home", "End", "PageUp", "PageDown", "Insert", "Delete", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "MetaLeft", "MetaRight", "ContextMenu", "Fn", "FnLock", "Help", "Power", "Sleep", "WakeUp", "IntlBackslash", "IntlRo", "IntlYen", "KanaMode", "Convert", "NonConvert", "Lang1", "Lang2", "Lang3", "Lang4", "Lang5", "AudioVolumeUp", "AudioVolumeDown", "AudioVolumeMute", "MediaPlayPause", "MediaStop", "MediaTrackNext", "MediaTrackPrevious", "BrowserBack", "BrowserForward", "BrowserHome", "BrowserRefresh", "BrowserSearch", "BrowserStop", "BrowserFavorites", "LaunchMail", "LaunchApp1", "LaunchApp2", "Eject", "Undo", "Again", "Props", "Select", "Open", "Copy", "Paste", "Cut", "Find"];
    let tail = |prefix: &str| code.strip_prefix(prefix);
    NAMED.contains(&code)
        || tail("Key").is_some_and(|key| key.len() == 1 && key.as_bytes()[0].is_ascii_uppercase())
        || tail("Digit").is_some_and(|digit| digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit())
        || tail("Numpad").is_some_and(|key| matches!(key, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "Add" | "Subtract" | "Multiply" | "Divide" | "Decimal" | "Enter" | "Equal" | "Comma" | "ParenLeft" | "ParenRight" | "Backspace"))
        || tail("F").and_then(|number| number.parse::<u8>().ok()).is_some_and(|number| (1..=24).contains(&number))
}

#[cfg(test)]
mod tests {
    use super::{is_key_code, protocol_handler_error};

    #[test]
    fn protocol_handler_checks_match_chrome() {
        let base = url::Url::parse("http://h/none").unwrap();
        let error = |scheme, target| protocol_handler_error(scheme, target, Some(&base), Some("http://h")).map(|(name, message)| format!("{name}: {message}"));
        assert_eq!(error("web+a", "/%s"), None);
        assert_eq!(error("MAILTO", "%s"), None);
        assert_eq!(error("x", "/").as_deref(), Some("SecurityError: The scheme 'x' doesn't belong to the scheme allowlist. Please prefix non-allowlisted schemes with the string 'web+'."));
        assert_eq!(error("web+a1", "/%s").as_deref(), Some("SecurityError: The scheme name 'web+a1' is not allowed. Schemes starting with 'web+a1' must be followed by one or more ASCII letters."));
        assert_eq!(error("web+a", "/").as_deref(), Some("SyntaxError: The url provided ('/') does not contain '%s'."));
        assert_eq!(error("web+a", "http://[%s").as_deref(), Some("SyntaxError: The custom handler URL created by removing '%s' and prepending 'http://h/none' is invalid."));
        assert_eq!(error("web+a", "x:%s").as_deref(), Some("SecurityError: The scheme of the url provided must be HTTP(S)."));
        assert_eq!(error("web+a", "https://example.com/%s").as_deref(), Some("SecurityError: Can only register custom handler in the document's origin."));
    }

    #[test]
    fn key_codes_are_recognised() {
        assert!(["KeyA", "Digit0", "F12", "Numpad3", "Escape"].iter().all(|code| is_key_code(code)));
        assert!(["x", "Keya", "F25", "Digit10", ""].iter().all(|code| !is_key_code(code)));
    }
}
