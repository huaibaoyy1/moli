use anyhow::{Context, Result};

use crate::util::{throw_type_error, v8str};
use super::require_host_turn;

/// authority 决定是否要求宿主配置回合；返回当前 Realm 的原生创建器，分配失败向上传递。
pub(super) fn bind<'s>(scope: &mut v8::PinScope<'s, '_>, authority: v8::Local<'s, v8::Boolean>) -> Result<v8::Local<'s, v8::Function>> {
    v8::Function::builder(create).length(2).data(authority.into())
        .constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).context("could not bind createFunction")
}

/// 接收配置和同 Realm 回调，返回原生函数；无效配置抛 TypeError，属性读取异常原样传播。
fn create<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    use v8::ConstructorBehavior::{Allow, Throw};

    if args.data().is_true() && !require_host_turn(scope) { return; }
    let Ok(options) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        return throw_type_error(scope, "createFunction options must be an object");
    };
    let Ok(callback) = v8::Local::<v8::Function>::try_from(args.get(1)) else {
        return throw_type_error(scope, "createFunction callback must be a function");
    };
    if callback.get_creation_context(scope) != Some(scope.get_current_context()) {
        return throw_type_error(scope, "createFunction callback must belong to the current Realm");
    }

    let Some(name) = options.get(scope, v8str(scope, "name").into()) else { return; };
    let Ok(name) = v8::Local::<v8::String>::try_from(name) else {
        return throw_type_error(scope, "createFunction name must be a string");
    };
    let Some(length) = options.get(scope, v8str(scope, "length").into()) else { return; };
    let length = if length.is_undefined() {
        0
    } else {
        let Ok(number) = v8::Local::<v8::Number>::try_from(length) else {
            return throw_type_error(scope, "createFunction length must be a non-negative int32");
        };
        let number = number.value();
        if !(0.0..=f64::from(i32::MAX)).contains(&number) || number.fract() != 0.0 {
            return throw_type_error(scope, "createFunction length must be a non-negative int32");
        }
        number as i32
    };
    let Some(mode) = options.get(scope, v8str(scope, "mode").into()) else { return; };
    let (behavior, construct_only) = if mode.is_undefined() {
        (Throw, false)
    } else {
        let Ok(mode) = v8::Local::<v8::String>::try_from(mode) else { return invalid_mode(scope); };
        match mode.to_rust_string_lossy(scope).as_str() {
            "call" => (Throw, false),
            "construct" => (Allow, true),
            "both" => (Allow, false),
            _ => return invalid_mode(scope),
        }
    };
    // 将回调保存在函数的 V8 data；函数可达期间无需宿主维护额外句柄。
    let construct_only = v8::Boolean::new(scope, construct_only);
    let data = v8::Array::new_with_elements(scope, &[callback.into(), construct_only.into(), name.into()]);
    let Some(native) = v8::Function::builder(invoke).length(length).data(data.into()).constructor_behavior(behavior).build(scope) else { return; };
    native.set_name(name);
    rv.set(native.into());
}

/// 无参数；抛出调用模式配置错误，供创建器立即返回。
fn invalid_mode(scope: &mut v8::PinScope<'_, '_>) {
    throw_type_error(scope, "createFunction mode must be call, construct, or both");
}

/// 创建出的函数的原生入口；开发版另记一条标明来自 hook 的调用日志。
fn invoke<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s>) {
    #[cfg(debug_assertions)]
    if moli_trace::webidl_trace_enabled() {
        let name = v8::Local::<v8::Array>::try_from(args.data()).ok().and_then(|data| data.get_index(scope, 2)).map(|name| name.to_rust_string_lossy(scope)).unwrap_or_default();
        return moli_webapi_declare::invoke_created_function(scope, args, rv, &name, |scope, args, rv| call_back(scope, args, rv));
    }
    call_back(scope, args, rv);
}

/// 将 V8 receiver 和实际参数转交给回调；保留返回值与异常，构造模式受 V8 原生构造返回语义约束。
fn call_back<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    let Ok(data) = v8::Local::<v8::Array>::try_from(args.data()) else { return; };
    if data.get_index(scope, 1).is_some_and(|mode| mode.is_true()) && !args.is_construct_call() {
        return throw_type_error(scope, "Constructor requires new");
    }
    let Some(callback) = data.get_index(scope, 0).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()) else { return; };
    let values = (0..args.length()).map(|index| args.get(index)).collect::<Vec<_>>();
    if let Some(value) = callback.call(scope, args.this().into(), &values) { rv.set(value); }
}
