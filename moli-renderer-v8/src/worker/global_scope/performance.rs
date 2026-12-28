//! Worker performance clock and time origin.

use super::*;
use moli_webapi_declare::WebApiFunctionTemplate;

const WORKER_PERFORMANCE_TIME_ORIGIN_SLOT: &str = crate::context_bootstrap::PERFORMANCE_TIME_ORIGIN_SLOT;

/// Worker 全局对象上保存 `performance` 的私有槽，由原型访问器读取。
pub(crate) const WORKER_GLOBAL_PERFORMANCE_SLOT: &str = "__moliWorkerGlobalPerformance";

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerGlobalPerformanceDeclaration<'scope> {
    #[webapi(slot = WORKER_GLOBAL_PERFORMANCE_SLOT)]
    performance: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Performance)]
struct WorkerPerformanceObjectDeclaration<'s> {
    #[webapi(prototype)]
    prototype: v8::Local<'s, v8::Object>,
    #[webapi(slot = WORKER_PERFORMANCE_TIME_ORIGIN_SLOT)]
    time_origin: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Performance, receiver, enumerable)]
struct WorkerPerformanceTimeOriginDeclaration {
    #[webapi(accessor_property, getter = worker_performance_time_origin_getter)]
    time_origin: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Performance, receiver, enumerable)]
struct WorkerPerformanceNowDeclaration {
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
    crate::context_bootstrap::initialize_worker_performance_timeline(scope, performance);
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
    template.set_class_name(v8str(scope, "Performance"));
    let prototype = template.prototype_template(scope);
    WorkerPerformanceTimeOriginDeclaration::initialize_prototype_template(scope, prototype);
    crate::context_bootstrap::install_worker_performance_timeline(scope, prototype);
    WorkerPerformanceNowDeclaration::initialize_prototype_template(scope, prototype);
    template
}

/// 拒绝直接实例化Performance；参数为构造回调，返回异常；工厂创建不调用此函数，保持标准非法构造行为。
fn worker_performance_constructor(scope: &mut v8::PinScope<'_, '_>, args: v8::FunctionCallbackArguments<'_>, _rv: v8::ReturnValue<'_, v8::Value>) {
    throw_type_error(scope, if args.is_construct_call() { "Failed to construct 'Performance': Illegal constructor" } else { "Illegal constructor" });
}

fn worker_performance_now_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(now) = crate::context_bootstrap::bound_dom_time_millis(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return; };
    rv.set_double(now);
}

/// 读取Worker所属时间原点；参数为原生getter回调，返回原点毫秒；无私有时钟状态的receiver抛TypeError。
fn worker_performance_time_origin_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(value) = crate::util::get_private_value(scope, args.this(), WORKER_PERFORMANCE_TIME_ORIGIN_SLOT) else { throw_type_error(scope, "Illegal invocation"); return; };
    rv.set(value);
}
