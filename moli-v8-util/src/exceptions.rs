use moli_web_errors::dom_exception_legacy_code;
use v8::{Exception, Function, Local, PinScope};

use crate::strings::{v8_string, v8str};

/// 待补上下文的错误正文；异常离开原生函数时由传播回调拼上准确的接口与成员名后清除。
const CONTEXT_PENDING_SLOT: &str = "__moliExceptionContextPending";

/// 抛出异常，并在正文没有前缀时登记“待补上下文”。
///
/// 参数为作用域、异常值与正文。跨域拦截、页面自建异常等已有完整文本的情况不要经过这里。无返回值。
pub fn throw_with_pending_context(scope: &mut PinScope<'_, '_>, exception: Local<'_, v8::Value>, message: &str) {
    // `Illegal invocation` 等由 V8 自身抛出的文本没有前缀，不能补。
    if !message.starts_with("Failed to ") && !message.starts_with("Illegal ") { mark_pending_context(scope, exception, message); }
    scope.throw_exception(exception);
}

/// 把不含“Failed to …”外层前缀的正文存入异常对象，供传播回调重写；非对象异常忽略。
fn mark_pending_context(scope: &mut PinScope<'_, '_>, exception: Local<'_, v8::Value>, detail: &str) {
    if let Ok(object) = Local::<v8::Object>::try_from(exception) && let Some(detail) = v8_string(scope, detail) {
        crate::set_private_value(scope, object, CONTEXT_PENDING_SLOT, detail.into());
    }
}

/// 取走异常的待补正文，并按接口、成员与种类拼出 Chrome 的完整文本。
///
/// `context` 为 V8 `ExceptionContext` 数值，`member` 可带 `get `/`set ` 前缀。
/// 没有登记、接口名缺失或种类未知时返回 None，调用方不得改动异常。
fn take_exception_context_message<'s>(scope: &mut PinScope<'s, '_>, exception: Local<'s, v8::Object>, interface: &str, member: &str, context: u32) -> Option<String> {
    // 内部桥接函数的名称不能外露；登记保留，由外层公开方法补上前缀。
    if interface.is_empty() || interface.starts_with("NativeBridge") || member.contains("__") { return None; }
    let detail = crate::get_private_value(scope, exception, CONTEXT_PENDING_SLOT).filter(|detail| detail.is_string())?.to_rust_string_lossy(scope);
    // DocumentFragment 与 CharacterData 的混入成员由共享声明安装，报错要写实际接口。
    let interface = match interface { "ParentNode" => "DocumentFragment", "ChildNode" => "CharacterData", interface => interface };
    let member = member.strip_prefix("get ").or_else(|| member.strip_prefix("set ")).unwrap_or(member);
    let prefix = match context {
        1 => format!("Failed to construct '{interface}': "),
        2 => format!("Failed to execute '{member}' on '{interface}': "),
        3 => format!("Failed to read the '{member}' property from '{interface}': "),
        4 => format!("Failed to set the '{member}' property on '{interface}': "),
        _ => return None,
    };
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
        // 原生错误的 message 是不可枚举的自有属性，保持描述符不变。
        let _ = exception.define_own_property(scope, v8str(scope, "message").into(), message.into(), v8::PropertyAttribute::DONT_ENUM);
    }
}

/// 抛出 `TypeError`；正文没有前缀时由传播回调补上接口与成员名。参数为作用域与正文，无返回值。
pub fn throw_type_error(scope: &mut PinScope<'_, '_>, message: &str) {
    let Some(text) = v8_string(scope, message) else { return };
    let exception = Exception::type_error(scope, text);
    throw_with_pending_context(scope, exception, message);
}

/// 抛出带备用前缀的 `TypeError`：`message` 是完整文本，`detail` 是去掉外层前缀的正文。
///
/// 传播回调能取得真实接口名时用 `detail` 重写，取不到（内部安装的函数）时保留 `message`。无返回值。
pub fn throw_type_error_with_detail(scope: &mut PinScope<'_, '_>, message: &str, detail: &str) {
    let Some(text) = v8_string(scope, message) else { return };
    let exception = Exception::type_error(scope, text);
    mark_pending_context(scope, exception, detail);
    scope.throw_exception(exception);
}

/// 抛出 `RangeError`；前缀规则同 [`throw_type_error`]。
pub fn throw_range_error(scope: &mut PinScope<'_, '_>, message: &str) {
    let Some(text) = v8_string(scope, message) else { return };
    let exception = Exception::range_error(scope, text);
    throw_with_pending_context(scope, exception, message);
}

pub fn throw_error(scope: &mut PinScope<'_, '_>, message: &str) {
    let Some(message) = v8_string(scope, message) else {
        return;
    };
    scope.throw_exception(Exception::error(scope, message));
}

pub fn dom_exception_value<'s>(
    scope: &mut PinScope<'s, '_>,
    name: &'static str,
    message: &str,
) -> Local<'s, v8::Value> {
    let message_value = v8_string(scope, message).unwrap_or_else(|| v8::String::empty(scope));
    let global = scope.get_current_context().global(scope);
    if let Some(constructor_value) = global.get(scope, v8str(scope, "DOMException").into())
        && let Ok(constructor) = Local::<Function>::try_from(constructor_value)
    {
        let args: [Local<'_, v8::Value>; 2] = [message_value.into(), v8str(scope, name).into()];
        if let Some(exception) = constructor.new_instance(scope, &args) {
            return exception.into();
        }
    }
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
