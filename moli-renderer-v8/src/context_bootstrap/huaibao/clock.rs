//! Page逻辑时间控制入口；Date/Performance仍使用原来的原生API。
use anyhow::Result;
use moli_webapi_declare::WebApiObject;
use crate::{host::{ClockAdvanceOptions,queue_clock_advance},util::{throw_type_error,v8str}};
mod shift;
use shift::shift;
#[derive(Default,WebApiObject)]
#[webapi(plain)]
struct Clock {
    #[webapi(method,length=0,callback=freeze)] freeze: (),
    #[webapi(method,length=0,callback=resume)] resume: (),
    #[webapi(method,length=0,callback=state)] state: (),
    #[webapi(method,length=1,callback=advance)] advance: (),
    #[webapi(method,length=1,callback=shift)] shift: (),
}
/// 创建Realm原生容器；scope为owner作用域，返回对象，绑定失败传播，不替换标准对象。
pub(super) fn build<'s>(scope:&mut v8::PinScope<'s,'_>) -> Result<v8::Local<'s,v8::Object>> { Ok(Clock::default().bind(scope)?) }
/// 返回页面逻辑时钟快照；参数为owner作用域，返回对象，不持有公开V8指针，未安装时钟报错。
fn state_value<'s>(scope:&mut v8::PinScope<'s,'_>) -> Option<v8::Local<'s,v8::Object>> {
    let clock=moli_v8_platform::current_clock()?; let result=v8::Object::new(scope); let now=clock.now_epoch_millis();
    let performance_now=crate::context_bootstrap::current_dom_time_millis(scope);
    for (key,number) in [("now",now),("performanceNow",performance_now)] { let number=v8::Number::new(scope,number); result.create_data_property(scope,v8str(scope,key).into(),number.into()); }
    let frozen=v8::Boolean::new(scope,clock.is_frozen()); result.create_data_property(scope,v8str(scope,"frozen").into(),frozen.into()); Some(result)
}
/// 返回当前状态；参数为原生函数回调，返回快照；owner关闭时抛TypeError。
fn state<'s>(scope:&mut v8::PinScope<'s,'_>,_args:v8::FunctionCallbackArguments<'s>,mut rv:v8::ReturnValue<'s,v8::Value>) { if let Some(value)=state_value(scope) { rv.set(value.into()); } else { throw_type_error(scope,"Page clock is unavailable"); } }
/// 冻结同Page时间线；参数为原生函数回调，返回快照；不改变GC/网络超时。
fn freeze<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,rv:v8::ReturnValue<'s,v8::Value>) { if crate::util::context_host_ptr_from_global_bridge(scope).is_none() { throw_type_error(scope,"clock.freeze requires a Window owner"); return; } if let Some(clock)=moli_v8_platform::current_clock() { clock.freeze(); } state(scope,args,rv); }
/// 恢复真实速率；参数为原生回调，返回快照；推进未完成时拒绝恢复，不补历史时间。
fn resume<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,rv:v8::ReturnValue<'s,v8::Value>) { if crate::util::context_host_ptr_from_global_bridge(scope).is_none() { throw_type_error(scope,"clock.resume requires a Window owner"); return; } if moli_v8_platform::current_clock().is_some_and(|clock|!clock.resume()) { throw_type_error(scope,"cannot resume while clock advance is active"); return; } state(scope,args,rv); }
/// 异步按期限推进；参数为delta毫秒及可选预算，返回Promise；无效参数/超限拒绝，已执行任务不回滚。
fn advance<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,mut rv:v8::ReturnValue<'s,v8::Value>) {
    let Some(delta)=args.get(0).number_value(scope) else { return; }; let mut options=ClockAdvanceOptions::default();
    if !args.get(1).is_undefined() { let Ok(object)=v8::Local::<v8::Object>::try_from(args.get(1)) else { throw_type_error(scope,"advance options must be an object"); return; }; for key in ["maxTasks","timeoutMs"] { let Some(value)=object.get(scope,v8str(scope,key).into()) else { return; }; if value.is_undefined() { continue; } let Some(value)=value.number_value(scope) else { return; }; if !value.is_finite() || value<1.0 || value>10000000.0 || value.fract()!=0.0 { throw_type_error(scope,"clock budgets must be positive finite integers"); return; } if key=="maxTasks" { options.max_tasks=value as usize; } else { options.timeout=std::time::Duration::from_millis(value as u64); } } }
    match queue_clock_advance(scope,delta,options,Vec::new()) { Ok(promise)=>rv.set(promise.into()),Err(error)=>{ let Some(resolver)=v8::PromiseResolver::new(scope) else { return; }; let message=v8::String::new(scope,&error).unwrap(); let error=v8::Exception::type_error(scope,message); resolver.reject(scope,error); rv.set(resolver.get_promise(scope).into()); } }
}
