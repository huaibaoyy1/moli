//! Worker performance clock and time origin.

use super::*;
use moli_webapi_declare::WebApiFunctionTemplate;

const WORKER_PERFORMANCE_TIME_ORIGIN_SLOT: &str = crate::context_bootstrap::PERFORMANCE_TIME_ORIGIN_SLOT;

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerGlobalPerformanceDeclaration<'scope> {
    #[webapi(data_property)]
    performance: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Performance)]
struct WorkerPerformanceObjectDeclaration<'s> {
    #[webapi(prototype)]
    prototype: v8::Local<'s, v8::Object>,
    #[webapi(slot = WORKER_PERFORMANCE_TIME_ORIGIN_SLOT)]
    time_origin: f64,
    #[webapi(slot = crate::context_bootstrap::SIMPLE_EVENT_TARGET_SLOT, value = "moli.WorkerPerformance.listeners")]
    listeners: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Performance, receiver, enumerable)]
struct WorkerPerformancePrototypeDeclaration {
    #[webapi(accessor_property, getter = worker_performance_time_origin_getter)]
    time_origin: (),
    #[webapi(method, callback = worker_performance_now_callback, length = 0)]
    now: (),
}

pub(super) fn install_worker_performance<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let origin = crate::context_bootstrap::performance_time_origin_now();
    let isolated = get_worker_state(scope).is_some_and(|state| { let state = state.borrow(); state.secure_context && state.policy_context.cross_origin_isolated });
    let time_origin = moli_time::coarsened_epoch_millis(origin.epoch_millis(), isolated);
    let prototype = crate::context_bootstrap::exposed_interfaces::ensure_intrinsic_interface_prototype(scope, "Performance")?;
    let performance = WorkerPerformanceObjectDeclaration::new(prototype, time_origin)
        .bind(scope)
        .map_err(|error| anyhow!("failed to create worker performance: {error}"))?;
    crate::context_bootstrap::bind_performance_monotonic_origin(scope, performance, origin);
    crate::context_bootstrap::bind_performance_monotonic_origin(scope, global, origin);
    let isolated = v8::Boolean::new(scope, isolated);
    set_private_value(scope, performance, crate::context_bootstrap::PERFORMANCE_ISOLATED_CAPABILITY_SLOT, isolated.into());
    set_private_value(scope, global, crate::context_bootstrap::PERFORMANCE_ISOLATED_CAPABILITY_SLOT, isolated.into());
    WorkerGlobalPerformanceDeclaration::new(performance)
        .initialize(scope, global)
        .map_err(|error| anyhow!("failed to initialize worker performance: {error}"))
}

/// 构建Worker的Performance原型；scope为模板作用域，返回模板；不创建实例，只供Worker registry在继承EventTarget前安装一次。
pub(crate) fn build_worker_performance_template<'s>(scope: &mut v8::PinScope<'s, '_, ()>) -> v8::Local<'s, v8::FunctionTemplate> {
    let template = v8::FunctionTemplate::new(scope, worker_performance_constructor);
    WorkerPerformancePrototypeDeclaration::initialize_prototype_template(scope, template.prototype_template(scope));
    template
}

/// 拒绝直接实例化Performance；参数为构造回调，返回异常；工厂创建不调用此函数，保持标准非法构造行为。
fn worker_performance_constructor(scope: &mut v8::PinScope<'_, '_>, _args: v8::FunctionCallbackArguments<'_>, _rv: v8::ReturnValue<'_, v8::Value>) { throw_type_error(scope, "Illegal constructor"); }

fn worker_performance_now_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if crate::util::get_private_value(scope, args.this(), WORKER_PERFORMANCE_TIME_ORIGIN_SLOT).is_none() { throw_type_error(scope, "Illegal invocation"); return; }
    let now = crate::context_bootstrap::dom_time_since_origin_millis(scope, args.this());
    rv.set(
        v8::Number::new(
            scope,
            now,
        )
        .into(),
    );
}

/// 读取Worker所属时间原点；参数为原生getter回调，返回原点毫秒；无私有时钟状态的receiver抛TypeError。
fn worker_performance_time_origin_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(value) = crate::util::get_private_value(scope, args.this(), WORKER_PERFORMANCE_TIME_ORIGIN_SLOT) else { throw_type_error(scope, "Illegal invocation"); return; };
    rv.set(value);
}
