type MemberCallback = for<'s, 'i> fn(
    &mut v8::PinScope<'s, 'i>,
    v8::FunctionCallbackArguments<'s>,
    v8::ReturnValue<'s>,
);

/// Completes native constructor identity only after a successful callback.
/// Callback data, subclass receivers, and replacement return objects retain
/// their original V8 semantics.
#[doc(hidden)]
pub fn invoke_web_api_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s>,
    interface: crate::WebApiInterfaceDescriptor,
    callback: MemberCallback,
    _callback_name: &'static str,
) {
    // 命名构造器与元素接口共用实例类型，报错时要用页面实际调用的名字。
    let name = match _callback_name {
        name if name.ends_with("image_constructor_callback") => "Image",
        name if name.ends_with("audio_constructor_callback") => "Audio",
        name if name.ends_with("option_constructor_callback") => "Option",
        _ => interface.name(),
    };
    let receiver = args.this();
    let construct = args.is_construct_call();
    v8::tc_scope!(let scope, scope);
    #[cfg(debug_assertions)]
    let trace = crate::trace::capture(scope, &args, interface.name(), "constructor", _callback_name, "construct");
    // 用错构造器时直接抛错，不进入回调；放在记录开始之后，网页的这类试探才会出现在日志里。
    let misused = crate::throw_constructor_misuse(scope, &args, name);
    if !misused { callback(scope, args, rv); }
    if !misused && !scope.has_caught() && scope.can_continue()
        && let Some(object) = v8::Local::<v8::Object>::try_from(rv.get(scope)).ok().or(construct.then_some(receiver))
        && let Err(error) = interface.initialize(scope, object)
    {
        let message =
            v8::String::new(scope, &error.to_string()).expect("constructor identity error");
        let exception = moli_v8_util::type_error(scope, message);
        scope.throw_exception(exception);
    }
    #[cfg(debug_assertions)]
    if trace.is_some() {
        let status = if !scope.can_continue() { "terminated" } else if scope.has_caught() { "threw" } else { "returned" };
        let result = rv.get(scope);
        let value = scope.exception().unwrap_or(if construct && !result.is_object() { receiver.into() } else { result });
        crate::trace::finish(scope, trace, status, value);
    }
    if scope.has_caught() {
        scope.rethrow();
    }
}

/// 为已有原生适配器记录调用。接口、成员和回调名由绑定者提供，返回值、品牌校验与异常仍由原回调决定。
#[doc(hidden)]
pub fn invoke_traced_web_api_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s>,
    _interface: &str,
    _operation: &str,
    _callback_name: &str,
    callback: impl for<'i> FnOnce(&mut v8::PinScope<'s, 'i>, v8::FunctionCallbackArguments<'s>, v8::ReturnValue<'s>),
) {
    #[cfg(debug_assertions)]
    if let Some(trace) = crate::trace::capture(scope, &args, _interface, _operation, _callback_name, if _operation == "constructor" { "construct" } else { "" }) {
        let construct_receiver = args.is_construct_call().then(|| args.this());
        v8::tc_scope!(let scope, scope);
        callback(scope, args, rv);
        let status = if !scope.can_continue() { "terminated" } else if scope.has_caught() { "threw" } else { "returned" };
        let result = rv.get(scope);
        let value = scope.exception().unwrap_or(if let Some(receiver) = construct_receiver && !result.is_object() { receiver.into() } else { result });
        crate::trace::finish(scope, Some(trace), status, value);
        if scope.has_caught() { scope.rethrow(); }
        return;
    }
    callback(scope, args, rv);
}

/// 抛出同步 WebIDL 成员的非法 receiver 异常。
///
/// 参数：`scope` 为回调当前 V8 作用域。返回值：无。
/// 异常：抛出当前 realm 的 `TypeError("Illegal invocation")`。
/// 注意事项：不能用于替换 Promise 成员的上下文拒绝文本。
pub fn throw_illegal_invocation(scope: &mut v8::PinScope<'_, '_>) {
    throw_illegal_invocation_with_context(scope, "Illegal invocation");
}

/// 抛出缺少必填参数的 `TypeError`；`required` 为必填个数，`present` 为实际个数，前缀由传播回调或 Promise 适配器补全。
pub fn throw_missing_arguments(scope: &mut v8::PinScope<'_, '_>, required: i32, present: i32) {
    moli_v8_util::throw_type_error(scope, &format!("{required} argument{} required, but only {present} present.", if required == 1 { "" } else { "s" }));
}

/// 在当前 callback realm 构造具有成员上下文的非法 receiver 异常。
///
/// 参数：`scope` 为当前 V8 作用域；`message` 是声明生成的浏览器错误文本。
/// 返回值：无。异常：抛出 TypeError，由 Promise 适配器转换为拒绝。
/// 注意事项：仅在 receiver 失败后调用，不读取 JS 接口名或原型，也不分配正常调用的 Promise。
fn throw_illegal_invocation_with_context(scope: &mut v8::PinScope<'_, '_>, message: &str) {
    let message = v8::String::new(scope, message).expect("illegal invocation message");
    let exception = moli_v8_util::type_error(scope, message);
    scope.throw_exception(exception);
}

/// 使用原生接口元数据构造 Promise receiver 拒绝上下文，统一操作、getter 及异步迭代器命名。
///
/// 参数：`scope` 为回调作用域；`interface` 为静态接口名；`member` 为成员名；`getter` 区分读属性与操作。
/// 返回值：无。异常：抛出当前 realm 的 TypeError，外层 Promise 适配器会转换为拒绝。
/// 注意事项：只有非法 receiver 才构造文本；复用此函数可避免每个生成回调重复格式化逻辑。
pub fn throw_promise_illegal_invocation(scope: &mut v8::PinScope<'_, '_>, interface: &str, member: &str, getter: bool) {
    let iterator = interface.strip_suffix(" AsyncIterator").map(|owner| format!("AsyncIterator_{owner}"));
    let interface = iterator.as_deref().unwrap_or(interface);
    let message = if getter { format!("Failed to read the '{member}' property from '{interface}': Illegal invocation") } else { format!("Failed to execute '{member}' on '{interface}': Illegal invocation") };
    throw_illegal_invocation_with_context(scope, &message);
}

/// 捕获 Promise 成员的 receiver 或参数转换异常，并在回调 realm 创建拒绝的 Promise。
///
/// 参数：`scope` 为当前作用域；`args` 为原调用参数；`rv` 为返回值；`callback` 为已生成的回调；`interface`/`member`/`getter` 用于补全拒绝原因的前缀，因为异常不会再经过 V8 传播回调；`wraps_result` 表示是否把非 Promise 结果包成已兑现的 Promise。
/// 返回值：无，通过 `rv` 返回原结果或拒绝的 Promise。
/// 异常：普通异常转为拒绝；V8 执行终止保持原样，不转换。
/// 注意事项：结果已是 Promise 时原样返回，从而保留缓存的 Promise 身份。
pub fn invoke_promise_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s>,
    callback: MemberCallback,
    interface: &str,
    member: &str,
    getter: bool,
    wraps_result: bool,
) {
    v8::tc_scope!(let scope, scope);
    callback(scope, args, rv);
    // Termination is not a catchable WebIDL exception. Leave it to V8.
    if !scope.can_continue() {
        return;
    }
    let Some(exception) = scope.exception() else {
        // WebIDL 规定这类成员必定返回 Promise；同步得到结果的回调在这里统一包装。
        let result = rv.get(scope);
        if wraps_result && !result.is_promise() && let Some(resolver) = v8::PromiseResolver::new(scope) && resolver.resolve(scope, result).is_some() {
            rv.set(resolver.get_promise(scope).into());
        }
        return;
    };
    scope.reset();
    if let Ok(object) = v8::Local::<v8::Object>::try_from(exception) {
        moli_v8_util::apply_exception_context(scope, object, interface, member, if getter { 3 } else { 2 });
    }
    // The callback's current realm supplies both TypeError and Promise, even
    // when its receiver or caller belongs to a different realm.
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    if resolver.reject(scope, exception).is_some() {
        rv.set(resolver.get_promise(scope).into());
    }
}
