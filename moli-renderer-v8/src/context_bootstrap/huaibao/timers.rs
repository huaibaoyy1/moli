//! 当前Realm用户定时器原生控制入口。
use anyhow::Result;
use moli_webapi_declare::WebApiObject;
use crate::{host::{TimerControlAction,TimerControlSnapshot,NativeTimerController},util::{context_host_ptr_from_global_bridge,throw_type_error,v8str}};
#[derive(Default,WebApiObject)]
#[webapi(plain)]
struct Timers {
    #[webapi(method,length=0,callback=list)] list: (),
    #[webapi(method,length=1,callback=pause)] pause: (),
    #[webapi(method,length=1,callback=resume)] resume: (),
    #[webapi(method,length=1,callback=clear)] clear: (),
    #[webapi(method="pauseAll",length=0,callback=pause_all)] pause_all: (),
    #[webapi(method="resumeAll",length=0,callback=resume_all)] resume_all: (),
    #[webapi(method="clearAll",length=0,callback=clear_all)] clear_all: (),
}
/// 创建Realm扩展容器；scope为owner作用域，返回原生对象；绑定失败传播，不允许构造调用。
pub(super) fn build<'s>(scope:&mut v8::PinScope<'s,'_>) -> Result<v8::Local<'s,v8::Object>> { Ok(Timers::default().bind(scope)?) }
/// 读取当前Realm快照；scope为owner作用域，返回快照，关闭owner报TypeError。
fn snapshots(scope:&mut v8::PinScope<'_,'_>) -> Option<Vec<TimerControlSnapshot>> {
    if let Some(controller)=scope.get_slot::<NativeTimerController>().cloned() { return Some((controller.list)()); }
    let host=context_host_ptr_from_global_bridge(scope)?;
    let realm=crate::native_bridge::current_runtime_observable_context_token(scope)?;
    Some(unsafe { &*host }.controlled_timer_list(realm))
}
/// 将只含数值的快照返回页面；参数为标准回调，无异常外的返回值，不公开原生回调引用。
fn list<'s>(scope:&mut v8::PinScope<'s,'_>,_args:v8::FunctionCallbackArguments<'s>,mut rv:v8::ReturnValue<'s,v8::Value>) {
    let Some(timers)=snapshots(scope) else { throw_type_error(scope,"timer owner is unavailable"); return; };
    let result=v8::Array::new(scope,timers.len() as i32);
    for (index,timer) in timers.into_iter().enumerate() { let object=v8::Object::new(scope); for (key,value) in [("id",timer.id as f64),("remainingMs",timer.remaining_ms)] { let value=v8::Number::new(scope,value); object.create_data_property(scope,v8str(scope,key).into(),value.into()); } for (key,value) in [("interval",timer.interval),("paused",timer.paused)] { let value=v8::Boolean::new(scope,value); object.create_data_property(scope,v8str(scope,key).into(),value.into()); } result.set_own_index(scope,index as u32,object.into()); }
    rv.set(result.into());
}
/// 校验并控制timer；参数为action及是否批量，返回bool或数量，非法ID报TypeError，已取消ID返回false。
fn control<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,mut rv:v8::ReturnValue<'s,v8::Value>,action:TimerControlAction,all:bool) {
    let id=if all { None } else { let Some(id)=args.get(0).number_value(scope) else { return; }; if !id.is_finite() || id<1.0 || id>u32::MAX as f64 || id.fract()!=0.0 { throw_type_error(scope,"timer id must be a positive integer"); return; } Some(id as u32) };
    let count=if let Some(controller)=scope.get_slot::<NativeTimerController>().cloned() { (controller.control)(id,action) } else { let Some(host)=context_host_ptr_from_global_bridge(scope) else { throw_type_error(scope,"timer owner is unavailable"); return; }; let Some(realm)=crate::native_bridge::current_runtime_observable_context_token(scope) else { throw_type_error(scope,"timer Realm is unavailable"); return; }; unsafe { &mut *host }.control_user_timers(realm,id,action) };
    if all { rv.set_uint32(count as u32); } else { rv.set_bool(count!=0); }
}
macro_rules! action { ($name:ident,$kind:ident,$all:expr) => { fn $name<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,rv:v8::ReturnValue<'s,v8::Value>) { control(scope,args,rv,TimerControlAction::$kind,$all); } }; }
action!(pause,Pause,false); action!(resume,Resume,false); action!(clear,Clear,false); action!(pause_all,Pause,true); action!(resume_all,Resume,true); action!(clear_all,Clear,true);
