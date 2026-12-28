//! 用一张表描述的 HTML 内容属性反射，getter 与 setter 各只有一个回调。
//!
//! 声明处写 `data = html_reflection::data(scope, "接口.成员")`，成员必须在 [`ENTRIES`] 中登记。

use super::*;
use crate::native_bridge::DomTokenListKind;

/// 反射方式；`Text` 缺失时为空串，其余差异见各变体。
#[derive(Clone, Copy)]
enum Kind {
    Text,
    /// 缺失时为 null，写入 null 时移除内容属性。
    NullableText,
    Bool,
    /// 缺失时为 null，否则为 `anonymous` 或 `use-credentials`；写入 null 时移除内容属性。
    CrossOrigin,
    /// 只返回 `values` 中的值（不区分大小写），缺失与非法时分别返回 `missing`、`invalid`。
    Enum { values: &'static [&'static str], missing: &'static str, invalid: &'static str },
    /// `button.command`：除固定值外保留 `--` 开头的自定义命令。
    Command,
    /// `dialog.closedBy`：缺失或非法时，模态对话框为 `closerequest`，其余为 `none`。
    ClosedBy,
    Tokens(DomTokenListKind),
    /// 指向另一个元素；写入元素时内容属性变为空串并单独记住目标。
    Element,
}

struct Entry {
    interface: &'static str,
    member: &'static str,
    attribute: &'static str,
    kind: Kind,
}

const fn entry(interface: &'static str, member: &'static str, attribute: &'static str, kind: Kind) -> Entry {
    Entry { interface, member, attribute, kind }
}

const COMMANDS: &[&str] = &["toggle-popover", "show-popover", "hide-popover", "close", "request-close", "show-modal"];
const CLOSED_BY: &[&str] = &["any", "closerequest", "none"];
const POPOVER_ACTION: Kind = Kind::Enum { values: &["toggle", "show", "hide"], missing: "toggle", invalid: "toggle" };
const LOADING_AUTO: Kind = Kind::Enum { values: &["lazy", "eager", "auto"], missing: "auto", invalid: "auto" };
const LOADING_EAGER: Kind = Kind::Enum { values: &["lazy", "eager"], missing: "eager", invalid: "eager" };

const ENTRIES: &[Entry] = &[
    entry("Element", "elementTiming", "elementtiming", Kind::Text),
    entry("HTMLElement", "virtualKeyboardPolicy", "virtualkeyboardpolicy", Kind::Enum { values: &["auto", "manual"], missing: "", invalid: "" }),
    entry("HTMLElement", "focusGroup", "focusgroup", Kind::Tokens(DomTokenListKind::FocusGroup)),
    entry("SVGElement", "focusGroup", "focusgroup", Kind::Tokens(DomTokenListKind::FocusGroup)),
    entry("MathMLElement", "focusGroup", "focusgroup", Kind::Tokens(DomTokenListKind::FocusGroup)),
    entry("HTMLAnchorElement", "interestForElement", "interestfor", Kind::Element),
    entry("HTMLAnchorElement", "attributionSrc", "attributionsrc", Kind::Text),
    entry("HTMLAreaElement", "interestForElement", "interestfor", Kind::Element),
    entry("HTMLAreaElement", "attributionSrc", "attributionsrc", Kind::Text),
    entry("SVGAElement", "interestForElement", "interestfor", Kind::Element),
    entry("SVGImageElement", "crossOrigin", "crossorigin", Kind::CrossOrigin),
    entry("HTMLButtonElement", "command", "command", Kind::Command),
    entry("HTMLButtonElement", "commandForElement", "commandfor", Kind::Element),
    entry("HTMLButtonElement", "interestForElement", "interestfor", Kind::Element),
    entry("HTMLButtonElement", "popoverTargetElement", "popovertarget", Kind::Element),
    entry("HTMLButtonElement", "popoverTargetAction", "popovertargetaction", POPOVER_ACTION),
    entry("HTMLDialogElement", "closedBy", "closedby", Kind::ClosedBy),
    entry("HTMLIFrameElement", "sandbox", "sandbox", Kind::Tokens(DomTokenListKind::Sandbox)),
    entry("HTMLIFrameElement", "loading", "loading", LOADING_AUTO),
    entry("HTMLIFrameElement", "allowPaymentRequest", "allowpaymentrequest", Kind::Bool),
    entry("HTMLIFrameElement", "privateToken", "privatetoken", Kind::Text),
    entry("HTMLIFrameElement", "browsingTopics", "browsingtopics", Kind::Bool),
    entry("HTMLIFrameElement", "adAuctionHeaders", "adauctionheaders", Kind::Bool),
    entry("HTMLImageElement", "loading", "loading", LOADING_AUTO),
    entry("HTMLImageElement", "browsingTopics", "browsingtopics", Kind::Bool),
    entry("HTMLImageElement", "attributionSrc", "attributionsrc", Kind::Text),
    entry("HTMLInputElement", "webkitdirectory", "webkitdirectory", Kind::Bool),
    entry("HTMLInputElement", "incremental", "incremental", Kind::Bool),
    entry("HTMLInputElement", "popoverTargetElement", "popovertarget", Kind::Element),
    entry("HTMLInputElement", "popoverTargetAction", "popovertargetaction", POPOVER_ACTION),
    entry("HTMLLinkElement", "sizes", "sizes", Kind::Tokens(DomTokenListKind::Sizes)),
    entry("HTMLLinkElement", "imageSrcset", "imagesrcset", Kind::Text),
    entry("HTMLLinkElement", "imageSizes", "imagesizes", Kind::Text),
    entry("HTMLLinkElement", "blocking", "blocking", Kind::Tokens(DomTokenListKind::Blocking)),
    entry("HTMLMarqueeElement", "behavior", "behavior", Kind::Text),
    entry("HTMLMarqueeElement", "direction", "direction", Kind::Text),
    entry("HTMLMediaElement", "controlsList", "controlslist", Kind::Tokens(DomTokenListKind::ControlsList)),
    entry("HTMLMediaElement", "disableRemotePlayback", "disableremoteplayback", Kind::Bool),
    entry("HTMLMediaElement", "loading", "loading", LOADING_EAGER),
    entry("HTMLOutputElement", "htmlFor", "for", Kind::Tokens(DomTokenListKind::HtmlFor)),
    entry("HTMLScriptElement", "blocking", "blocking", Kind::Tokens(DomTokenListKind::Blocking)),
    entry("HTMLScriptElement", "attributionSrc", "attributionsrc", Kind::Text),
    entry("HTMLStyleElement", "blocking", "blocking", Kind::Tokens(DomTokenListKind::Blocking)),
    entry("HTMLTemplateElement", "htmlFor", "for", Kind::Text),
    entry("HTMLTemplateElement", "shadowRootReferenceTarget", "shadowrootreferencetarget", Kind::NullableText),
    entry("HTMLVideoElement", "disablePictureInPicture", "disablepictureinpicture", Kind::Bool),
];

/// 返回 `"接口.成员"` 对应的回调数据；未登记时 panic，安装模板时即可发现。
pub(crate) fn data<'s>(scope: &mut v8::PinScope<'s, '_, ()>, key: &str) -> v8::Local<'s, v8::Value> {
    let index = ENTRIES
        .iter()
        .position(|entry| key.split_once('.') == Some((entry.interface, entry.member)))
        .unwrap_or_else(|| panic!("反射属性 {key} 没有登记"));
    v8::Integer::new_from_unsigned(scope, index as u32).into()
}

fn entry_from_data(scope: &mut v8::PinScope<'_, '_>, data: v8::Local<'_, v8::Value>) -> Option<&'static Entry> {
    ENTRIES.get(data.uint32_value(scope)? as usize)
}

/// 返回与 `raw` 不区分大小写匹配的规范值。
fn canonical(values: &'static [&'static str], raw: &str) -> Option<&'static str> {
    values.iter().copied().find(|value| raw.eq_ignore_ascii_case(value))
}

/// 读取反射属性；接收者不是元素时抛 `Illegal invocation`。
pub(crate) fn getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(entry) = entry_from_data(scope, args.data()) else { return };
    let Some((runtime_ptr, handle)) = element_reflection_receiver_or_throw(scope, args.this()) else { return };
    match entry.kind {
        Kind::Tokens(kind) => {
            if let Some(list) = unsafe { &mut *runtime_ptr }.native_bridge_mut().wrap_token_list(scope, runtime_ptr, handle, kind) { rv.set(list.into()); }
            return;
        }
        Kind::Element => return forms::set_element_reflection_return_value(scope, &mut rv, runtime_ptr, args.this(), handle, entry.attribute),
        _ => {}
    }
    let runtime = unsafe { &*runtime_ptr };
    let value = runtime.dom_host().get_attribute_ns(handle, None, entry.attribute);
    let text = match (entry.kind, value.as_deref()) {
        (Kind::Bool, value) => return rv.set_bool(value.is_some()),
        (Kind::NullableText | Kind::CrossOrigin, None) => return rv.set_null(),
        (Kind::CrossOrigin, Some(raw)) => canonical_cross_origin_value(raw),
        (Kind::Enum { missing, .. }, None) => missing,
        (Kind::Enum { values, invalid, .. }, Some(raw)) => canonical(values, raw).unwrap_or(invalid),
        (Kind::Command, Some(raw)) => canonical(COMMANDS, raw).unwrap_or(if raw.starts_with("--") { raw } else { "" }),
        (Kind::ClosedBy, value) => value.and_then(|raw| canonical(CLOSED_BY, raw)).unwrap_or(if details_dialog::dialog_is_modal(runtime, handle) { "closerequest" } else { "none" }),
        (_, value) => value.unwrap_or_default(),
    };
    if let Some(text) = v8_string(scope, text) { rv.set(text.into()); }
}

/// 写入反射属性；接收者不是元素抛 `Illegal invocation`，值不能转换时抛 TypeError 且不修改内容属性。
pub(crate) fn setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(entry) = entry_from_data(scope, args.data()) else { return };
    let value = args.get(0);
    match entry.kind {
        Kind::NullableText | Kind::CrossOrigin => set_nullable_dom_string_attribute_property_on_object(scope, args.this(), entry.attribute, value, entry.interface, entry.member),
        Kind::Bool => {
            let Some((runtime_ptr, handle)) = element_reflection_receiver_or_throw(scope, args.this()) else { return };
            set_reflected_boolean_attribute(scope, runtime_ptr, handle, entry.attribute, value.boolean_value(scope));
        }
        Kind::Element => {
            let Some((runtime_ptr, handle)) = element_reflection_receiver_or_throw(scope, args.this()) else { return };
            forms::set_element_reflection(scope, runtime_ptr, handle, value, entry.interface, entry.member, entry.attribute);
        }
        // 令牌列表的赋值转发到 `DOMTokenList.value`，报错也写它的名字。
        Kind::Tokens(_) => set_dom_string_attribute_property_on_object(scope, args.this(), entry.attribute, value, "DOMTokenList", "value"),
        _ => set_dom_string_attribute_property_on_object(scope, args.this(), entry.attribute, value, entry.interface, entry.member),
    }
}
