use super::*;

/// 在当前 Realm 抛出 `document.domain` 的 `SecurityError`，`message` 为正文。
pub(in crate::native_bridge) fn throw_document_domain_security_error(
    scope: &mut v8::PinScope<'_, '_>,
    message: String,
) {
    throw_dom_exception(
        scope,
        "SecurityError",
        18,
        message,
    );
}
