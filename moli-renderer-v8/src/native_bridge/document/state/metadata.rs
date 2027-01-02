use super::*;

/// `current` 为文档当前域名；没有浏览上下文的文档传 `None`。`sandboxed` 表示文档在沙箱内。
pub(in crate::native_bridge) fn throw_document_domain_security_error(
    scope: &mut v8::PinScope<'_, '_>,
    value: &str,
    current: Option<&str>,
    sandboxed: bool,
) {
    let message = match current {
        _ if sandboxed => "Assignment is forbidden for sandboxed iframes.".to_owned(),
        None => "A browsing context is required to set a domain.".to_owned(),
        Some(_) if value.is_empty() => format!("'{value}' is an empty domain."),
        Some(current) => format!("'{value}' is not a suffix of '{current}'."),
    };
    throw_dom_exception(
        scope,
        "SecurityError",
        18,
        message,
    );
}
