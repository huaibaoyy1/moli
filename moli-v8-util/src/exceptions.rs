use moli_web_errors::dom_exception_legacy_code;
use v8::{Exception, Function, Local, PinScope};

use crate::strings::{v8_string, v8str};

/// 尚未带上下文前缀的 DOMException 标记；异常离开原生函数时由传播回调补前缀并清除。
const CONTEXT_PENDING_SLOT: &str = "__moliExceptionContextPending";

/// 抛出 DOMException，并在正文没有前缀时登记“待补上下文”。
///
/// 参数为作用域、异常值与正文。跨域拦截、页面自建异常等已有完整文本的情况不要经过这里。无返回值。
pub fn throw_with_pending_context(scope: &mut PinScope<'_, '_>, exception: Local<'_, v8::Value>, message: &str) {
    if !message.starts_with("Failed to ") && let Ok(object) = Local::<v8::Object>::try_from(exception) {
        let pending = v8::Boolean::new(scope, true);
        crate::set_private_value(scope, object, CONTEXT_PENDING_SLOT, pending.into());
    }
    scope.throw_exception(exception);
}

/// 取走异常的“待补上下文”标记，并按接口、成员与种类拼出 Chrome 的前缀。
///
/// `context` 为 V8 `ExceptionContext` 数值，`member` 可带 `get `/`set ` 前缀。
/// 没有标记、接口名缺失或种类未知时返回 None，调用方不得改动异常。
pub fn take_exception_context_prefix<'s>(scope: &mut PinScope<'s, '_>, exception: Local<'s, v8::Object>, interface: &str, member: &str, context: u32) -> Option<String> {
    // 内部桥接函数的名称不能外露；标记保留，由外层公开方法补上前缀。
    if interface.is_empty() || interface.starts_with("NativeBridge") || member.contains("__") { return None; }
    crate::get_private_value(scope, exception, CONTEXT_PENDING_SLOT).filter(|pending| pending.is_true())?;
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
    let done = v8::Boolean::new(scope, false);
    crate::set_private_value(scope, exception, CONTEXT_PENDING_SLOT, done.into());
    Some(prefix)
}

pub fn throw_type_error(scope: &mut PinScope<'_, '_>, message: &str) {
    let Some(message) = v8_string(scope, message) else {
        return;
    };
    scope.throw_exception(Exception::type_error(scope, message));
}

pub fn throw_range_error(scope: &mut PinScope<'_, '_>, message: &str) {
    let Some(message) = v8_string(scope, message) else {
        return;
    };
    scope.throw_exception(Exception::range_error(scope, message));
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
