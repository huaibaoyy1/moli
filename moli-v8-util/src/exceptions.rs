use moli_web_errors::dom_exception_legacy_code;
use v8::{Exception, Local, PinScope};

use crate::strings::{v8_string, v8str};

/// 待补上下文的错误正文；异常离开原生函数时由传播回调拼上准确的接口与成员名后清除。
const CONTEXT_PENDING_SLOT: &str = "__moliExceptionContextPending";

/// 已经写明操作对象的开头；`Failed to parse …`、`Failed to read the 'x' property from …` 等仍是正文，需要再补外层。
const COMPLETE_PREFIXES: [&str; 10] = ["Failed to execute '", "Failed to construct '", "Failed to set the '", "Failed to read a", "Failed to set a", "Failed to enumerate", "Failed to delete a", "Failed to delete the '", "Failed to register", "Failed to fetch"];

/// 去掉各层“Failed to execute 'x' on 'Y': ”之类的位置前缀，返回最内层原文。
///
/// Chrome 在补上下文之前就已构造错误对象，因此 `stack` 首行只有这段原文；没有位置前缀时原样返回。
fn innermost_reason(message: &str) -> &str {
    let mut rest = message;
    while ["Failed to execute '", "Failed to construct '", "Failed to read the '", "Failed to set the '"].iter().any(|prefix| rest.starts_with(prefix)) {
        let Some((_, detail)) = rest.split_once("': ") else { break };
        rest = detail;
    }
    rest
}

/// 用完整文本构造原生错误：带位置前缀时，`stack` 首行为最内层原文，`message` 为可枚举的完整文本。
///
/// `create` 为 V8 的错误构造函数，`text` 为完整文本；返回错误值。没有位置前缀时与直接构造完全相同。
fn error_with_context<'s>(scope: &PinScope<'s, '_>, text: Local<'_, v8::String>, create: fn(&PinScope<'s, '_>, Local<v8::String>) -> Local<'s, v8::Value>) -> Local<'s, v8::Value> {
    let message = text.to_rust_string_lossy(scope);
    let reason = innermost_reason(&message);
    if reason.len() == message.len() { return create(scope, text); }
    let Some(reason) = v8_string(scope, reason) else { return create(scope, text) };
    let error = create(scope, reason);
    if let Ok(object) = Local::<v8::Object>::try_from(error) { let _ = object.define_own_property(scope, v8str(scope, "message").into(), text.into(), v8::PropertyAttribute::NONE); }
    error
}

/// 构造 `TypeError`；`text` 的位置前缀处理见 [`error_with_context`]。返回错误值，不抛出。
pub fn type_error<'s>(scope: &PinScope<'s, '_>, text: Local<'_, v8::String>) -> Local<'s, v8::Value> { error_with_context(scope, text, Exception::type_error) }

/// 构造 `RangeError`；`text` 的位置前缀处理见 [`error_with_context`]。返回错误值，不抛出。
pub fn range_error<'s>(scope: &PinScope<'s, '_>, text: Local<'_, v8::String>) -> Local<'s, v8::Value> { error_with_context(scope, text, Exception::range_error) }

/// 抛出异常，并在正文没有前缀时登记“待补上下文”。
///
/// 参数为作用域、异常值与正文。跨域拦截、页面自建异常等已有完整文本的情况不要经过这里。无返回值。
pub fn throw_with_pending_context(scope: &mut PinScope<'_, '_>, exception: Local<'_, v8::Value>, message: &str) {
    // `Illegal invocation` 等由 V8 自身抛出的文本没有前缀，不能补。
    if !message.starts_with("Illegal ") && !COMPLETE_PREFIXES.iter().any(|prefix| message.starts_with(prefix)) { mark_pending_context(scope, exception, message); }
    scope.throw_exception(exception);
}

/// 把不含“Failed to …”外层前缀的正文存入异常对象，供传播回调重写；非对象异常忽略。
fn mark_pending_context(scope: &mut PinScope<'_, '_>, exception: Local<'_, v8::Value>, detail: &str) {
    if let Ok(object) = Local::<v8::Object>::try_from(exception) && let Some(detail) = v8_string(scope, detail) {
        crate::set_private_value(scope, object, CONTEXT_PENDING_SLOT, detail.into());
    }
}

/// 把 V8 刚生成的错误对象（如编译得到的 SyntaxError）登记为待补前缀，正文取它自己的 `message`。
///
/// 只能用于页面脚本还没接触过的对象，否则读取 `message` 可能触发页面代码。
pub fn mark_error_context_pending(scope: &mut PinScope<'_, '_>, exception: Local<'_, v8::Value>) {
    let key = v8str(scope, "message");
    let detail = Local::<v8::Object>::try_from(exception).ok().and_then(|object| object.get(scope, key.into())).filter(|detail| detail.is_string());
    if let Some(detail) = detail { let detail = detail.to_rust_string_lossy(scope); mark_pending_context(scope, exception, &detail); }
}

/// 引擎在原生代码里做类型转换时抛出的错误正文；不是这类错误时返回 `None`。
///
/// 页面自己的 `toString`、getter 或回调里抛出的同样文字不算：Chrome 只给原生代码直接触发的转换错误补前缀。
/// 两者靠抛出位置区分，原生代码没有脚本栈帧，因此错误位置就是当前最上层脚本帧。读取过程不执行页面代码。
fn conversion_error_message<'s>(scope: &mut PinScope<'s, '_>, exception: Local<'s, v8::Object>) -> Option<String> {
    if !exception.is_native_error() { return None; }
    let descriptor = Local::<v8::Object>::try_from(exception.get_own_property_descriptor(scope, v8str(scope, "message").into())?).ok()?;
    let value = descriptor.get(scope, v8str(scope, "value").into()).filter(|value| value.is_string())?;
    let message = value.to_rust_string_lossy(scope);
    if !message.starts_with("Cannot convert ") && !message.starts_with("Cannot perform '") { return None; }
    let thrown = Exception::create_message(scope, exception.into());
    let frame = v8::StackTrace::current_stack_trace(scope, 1)?.get_frame(scope, 0)?;
    (thrown.get_line_number(scope) == Some(frame.get_line_number()) && thrown.get_start_column() + 1 == frame.get_column()).then_some(message)
}

/// 给原生转换错误登记带位置的正文，例如 `Failed to read the 'x' property from 'YInit': `；其他异常不改动。
///
/// `prefix` 为内层位置前缀，外层的接口与方法名仍由传播回调补上。
pub fn mark_conversion_error(scope: &mut PinScope<'_, '_>, exception: Local<'_, v8::Value>, prefix: &str) {
    let exception = Local::new(scope, exception);
    let Ok(object) = Local::<v8::Object>::try_from(exception) else { return };
    if let Some(message) = conversion_error_message(scope, object) { mark_pending_context(scope, exception, &(prefix.to_owned() + &message)); }
}

/// 取走异常的待补正文，并按接口、成员与种类拼出 Chrome 的完整文本。
///
/// `context` 为 V8 `ExceptionContext` 数值，`member` 可带 `get `/`set ` 前缀。
/// 没有登记、接口名缺失或种类未知时返回 None，调用方不得改动异常。
fn take_exception_context_message<'s>(scope: &mut PinScope<'s, '_>, exception: Local<'s, v8::Object>, interface: &str, member: &str, context: u32) -> Option<String> {
    // 内部桥接函数的名称不能外露；登记保留，由外层公开方法补上前缀。
    if interface.is_empty() || interface.starts_with("NativeBridge") || member.contains("__") { return None; }
    let detail = match crate::get_private_value(scope, exception, CONTEXT_PENDING_SLOT) {
        Some(detail) if detail.is_string() => detail.to_rust_string_lossy(scope),
        _ => conversion_error_message(scope, exception)?,
    };
    // 文档成员由共享声明安装，报错写定义它的接口；构造时才写接口自己。
    let interface = match interface { "HTMLDocument" | "XMLDocument" if context != 1 => "Document", interface => interface };
    let member = member.strip_prefix("get ").or_else(|| member.strip_prefix("set ")).unwrap_or(member);
    // SVG 元素的公共属性由共享声明安装；转发写入（`PutForwards`）的属性报错写实际被写的对象。
    let (interface, member) = match (interface, member) {
        ("SVGElementGlobalAttributes", member) => ("SVGElement", member),
        ("StyleSheet", "media") if context == 4 => ("MediaList", "mediaText"),
        ("Window" | "Document", "location") if context == 4 => ("Location", "href"),
        ("Element", "classList" | "part") | ("HTMLElement", "focusGroup") | ("HTMLIFrameElement", "sandbox") | ("HTMLLinkElement", "relList" | "sizes" | "blocking") | ("HTMLAnchorElement" | "HTMLAreaElement" | "HTMLFormElement" | "SVGAElement", "relList")
        | ("HTMLOutputElement", "htmlFor") | ("HTMLScriptElement" | "HTMLStyleElement", "blocking") | ("HTMLMediaElement", "controlsList") if context == 4 => ("DOMTokenList", "value"),
        other => other,
    };
    let prefix = match context {
        1 => format!("Failed to construct '{interface}': "),
        2 => format!("Failed to execute '{member}' on '{interface}': "),
        3 => format!("Failed to read the '{member}' property from '{interface}': "),
        4 => format!("Failed to set the '{member}' property on '{interface}': "),
        EXCEPTION_CONTEXT_NAMED_SET => format!("Failed to set a named property '{member}' on '{interface}': "),
        _ => return None,
    };
    // 读写属性的正文可能已写明同一属性，不重复补。
    if detail.starts_with(&prefix) { return None; }
    let done = v8::undefined(scope);
    crate::set_private_value(scope, exception, CONTEXT_PENDING_SLOT, done.into());
    Some(prefix + &detail)
}

/// DOMException 正文所在的私有槽；`message` 是原型访问器，改写时必须改槽而不是自有属性。
pub const DOM_EXCEPTION_MESSAGE_SLOT: &str = "__lmDomExceptionMessage";

/// 用真实的接口与成员名重写待补异常的正文；参数含义见 [`take_exception_context_message`]，没有登记时不改动异常。
pub fn apply_exception_context<'s>(scope: &mut PinScope<'s, '_>, exception: Local<'s, v8::Object>, interface: &str, member: &str, context: u32) {
    let Some(message) = take_exception_context_message(scope, exception, interface, member, context).and_then(|message| v8_string(scope, &message)) else { return };
    if crate::get_private_value(scope, exception, DOM_EXCEPTION_MESSAGE_SLOT).is_some_and(|message| message.is_string()) {
        crate::set_private_value(scope, exception, DOM_EXCEPTION_MESSAGE_SLOT, message.into());
    } else {
        // Chrome 改写后的 message 是可枚举的自有属性。
        let _ = exception.define_own_property(scope, v8str(scope, "message").into(), message.into(), v8::PropertyAttribute::NONE);
    }
}

/// 经跨源代理写属性；V8 的传播回调没有对应取值，只由 `with_exception_context` 显式传入。
pub const EXCEPTION_CONTEXT_NAMED_SET: u32 = 1000;

/// 抛出 `TypeError`；正文没有前缀时由传播回调补上接口与成员名。参数为作用域与正文，无返回值。
pub fn throw_type_error(scope: &mut PinScope<'_, '_>, message: &str) {
    let Some(text) = v8_string(scope, message) else { return };
    let exception = type_error(scope, text);
    throw_with_pending_context(scope, exception, message);
}

/// 抛出带备用前缀的 `TypeError`：`message` 是完整文本，`detail` 是去掉外层前缀的正文。
///
/// 传播回调能取得真实接口名时用 `detail` 重写，取不到（内部安装的函数）时保留 `message`。无返回值。
pub fn throw_type_error_with_detail(scope: &mut PinScope<'_, '_>, message: &str, detail: &str) {
    let Some(text) = v8_string(scope, message) else { return };
    let exception = type_error(scope, text);
    mark_pending_context(scope, exception, detail);
    scope.throw_exception(exception);
}

/// 抛出 `RangeError`；前缀规则同 [`throw_type_error`]。
pub fn throw_range_error(scope: &mut PinScope<'_, '_>, message: &str) {
    let Some(text) = v8_string(scope, message) else { return };
    let exception = range_error(scope, text);
    throw_with_pending_context(scope, exception, message);
}

pub fn throw_error(scope: &mut PinScope<'_, '_>, message: &str) {
    let Some(message) = v8_string(scope, message) else {
        return;
    };
    scope.throw_exception(Exception::error(scope, message));
}

/// 按正文与名称创建当前 Realm 的 `DOMException`。
pub type DomExceptionFactory = for<'s, 'i> fn(&mut PinScope<'s, 'i>, &str, &str) -> Local<'s, v8::Value>;

static DOM_EXCEPTION_FACTORY: std::sync::OnceLock<DomExceptionFactory> = std::sync::OnceLock::new();

/// 登记渲染层的 `DOMException` 创建函数；登记后不再读取网页可改写的全局构造器，重复登记无效果。
pub fn set_dom_exception_factory(factory: DomExceptionFactory) {
    let _ = DOM_EXCEPTION_FACTORY.set(factory);
}

fn dom_exception_value<'s>(
    scope: &mut PinScope<'s, '_>,
    name: &'static str,
    message: &str,
) -> Local<'s, v8::Value> {
    if let Some(factory) = DOM_EXCEPTION_FACTORY.get() { return factory(scope, message, name); }
    // 没有渲染层的独立 V8 环境没有 `DOMException`，用带名称和代码的普通错误代替。
    let message_value = v8_string(scope, message).unwrap_or_else(|| v8::String::empty(scope));
    let fallback = Exception::error(scope, message_value);
    if let Some(object) = fallback.to_object(scope) {
        let name_value = v8str(scope, name);
        let code_value =
            v8::Integer::new_from_unsigned(scope, u32::from(dom_exception_legacy_code(name)));
        let _ = object.set(scope, v8str(scope, "name").into(), name_value.into());
        let _ = object.set(scope, v8str(scope, "code").into(), code_value.into());
    }
    fallback
}

pub fn throw_dom_exception(scope: &mut PinScope<'_, '_>, name: &'static str, message: &str) {
    let exception = dom_exception_value(scope, name, message);
    throw_with_pending_context(scope, exception, message);
}

pub fn throw_index_size_error(scope: &mut PinScope<'_, '_>) {
    throw_dom_exception(
        scope,
        "IndexSizeError",
        "Index or size is negative or greater than the allowed amount.",
    );
}

#[cfg(test)]
mod tests {
    use super::innermost_reason;

    #[test]
    fn stack_header_keeps_only_the_innermost_reason() {
        for (message, reason) in [
            ("Failed to execute 'query' on 'Permissions': Failed to read the 'name' property from 'PermissionDescriptor': The provided value 'zz' is not a valid enum value of type PermissionName.", "The provided value 'zz' is not a valid enum value of type PermissionName."),
            ("Failed to construct 'Blob': The provided value cannot be converted to a sequence.", "The provided value cannot be converted to a sequence."),
            ("Failed to fetch", "Failed to fetch"),
            ("Failed to register a ServiceWorker: The URL protocol of the script ('http://[/') is not supported.", "Failed to register a ServiceWorker: The URL protocol of the script ('http://[/') is not supported."),
            ("mine", "mine"),
        ] {
            assert_eq!(innermost_reason(message), reason);
        }
    }
}
