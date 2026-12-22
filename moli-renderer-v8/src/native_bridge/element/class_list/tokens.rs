use super::*;
use indexmap::IndexSet;

/// 读取 `runtime` 中 `handle` 的 `kind` 对应内容属性，缺失返回 `None`。同名外部命名空间属性不属于 token list。
pub(super) fn token_list_attribute(runtime: &JsContextHost, handle: DomHandle, kind: DomTokenListKind) -> Option<String> {
    runtime.dom_host().get_attribute_ns(handle, None, token_list_attribute_name(kind))
}

/// 返回 `runtime` 中指定节点和列表的有序去重 token。属性缺失返回空，不执行脚本。
pub(super) fn class_list_tokens(runtime: &JsContextHost, handle: DomHandle, kind: DomTokenListKind) -> Vec<String> {
    parse_token_list(token_list_attribute(runtime, handle, kind).as_deref().unwrap_or_default())
}

/// 按 ASCII 空白拆分 `value`，用有序集合保留首次出现的位置。空串返回空，不执行脚本。
pub(super) fn parse_token_list(value: &str) -> Vec<String> {
    value.split_ascii_whitespace().map(str::to_owned).collect::<IndexSet<_>>().into_iter().collect()
}

pub(super) fn set_class_list_tokens(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
    kind: DomTokenListKind,
    tokens: &[String],
) {
    let value = tokens.join(" ");
    set_reflected_attribute(
        scope,
        runtime_ptr,
        handle,
        token_list_attribute_name(kind),
        &value,
    );
}

pub(super) fn token_list_attribute_name(kind: DomTokenListKind) -> &'static str {
    match kind {
        DomTokenListKind::Class => "class",
        DomTokenListKind::Part => "part",
        DomTokenListKind::Rel => "rel",
        DomTokenListKind::Blocking => "blocking",
        DomTokenListKind::ControlsList => "controlslist",
        DomTokenListKind::FocusGroup => "focusgroup",
        DomTokenListKind::HtmlFor => "for",
        DomTokenListKind::Sandbox => "sandbox",
        DomTokenListKind::Sizes => "sizes",
    }
}
