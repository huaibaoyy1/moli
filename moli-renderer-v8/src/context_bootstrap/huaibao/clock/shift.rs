use crate::{native_bridge::huaibao_dom, util::v8str};

struct ShiftGuard(moli_time::PageClock);
impl Drop for ShiftGuard { fn drop(&mut self){self.0.end_shift();} }

/// 同步落地跳读的原子部分；scope/delta为调用Realm和逻辑毫秒，返回epoch/相对时间/丢弃数，参数/owner/互斥或计数错误返回Err；不进入JS、不驱动Worker/input，guard结束保持冻结。
fn perform(scope:&mut v8::PinScope<'_,'_>,delta:f64)->Result<(f64,f64,u64),String>{
    if !delta.is_finite() || !(0.0..=86400000000.0).contains(&delta){return Err("shift duration must be finite and between 0 and 86400000000ms".into());}
    let (host,_)=huaibao_dom::owner(scope).ok_or("clock.shift requires a live Window owner")?;
    let clock=moli_v8_platform::current_clock().ok_or("Page clock is unavailable")?;
    if !clock.begin_shift(){return Err("clock advance or shift is already active for this Page".into());}
    let _guard=ShiftGuard(clock.clone());
    let through=clock.now_instant().checked_add(std::time::Duration::from_secs_f64(delta/1000.0)).ok_or("shift deadline overflow")?;
    let dropped=unsafe {&mut *host}.skip_window_timers_until(through).map_err(str::to_owned)?;
    clock.advance_to(through);
    Ok((clock.now_epoch_millis(),crate::context_bootstrap::current_dom_time_millis(scope),dropped))
}

/// 跳过到期Window timer并前拨逻辑读数；参数为deltaMs，返回已结算Promise<{now,performanceNow,dropped,frozen:true}>，转换异常传播，其余失败拒绝；同步原子落地后才结算，不暗中advance或执行回调。
pub(super) fn shift<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,mut rv:v8::ReturnValue<'s,v8::Value>){
    let Some(delta)=args.get(0).number_value(scope) else{return;};
    let Some(resolver)=v8::PromiseResolver::new(scope) else{return;};rv.set(resolver.get_promise(scope).into());
    match perform(scope,delta){
        Ok((now,performance,dropped))=>{let object=v8::Object::new(scope);for(key,value)in[("now",now),("performanceNow",performance),("dropped",dropped as f64)]{let value=v8::Number::new(scope,value);object.create_data_property(scope,v8str(scope,key).into(),value.into());}let frozen=v8::Boolean::new(scope,true);object.create_data_property(scope,v8str(scope,"frozen").into(),frozen.into());resolver.resolve(scope,object.into());}
        Err(message)=>{let Some(message)=v8::String::new(scope,&message) else{return;};let error=v8::Exception::type_error(scope,message);resolver.reject(scope,error);}
    }
}
