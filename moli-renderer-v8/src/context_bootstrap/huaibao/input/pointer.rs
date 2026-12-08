use crate::{host::{ClockAdvanceStep,queue_native_input}, native_bridge::{huaibao_dom, huaibao_input::{self,PointerAction}}, util::throw_type_error};

/// 登记原生元素动作；scope/args/rv为当前Realm回调，action为点击或按下释放，返回Promise；参数同步TypeError，队列或实际命中失败拒绝Promise；不调用公开click或构造JS事件。
fn schedule<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,mut rv:v8::ReturnValue<'s,v8::Value>,action:PointerAction){
    if args.length()>1 {throw_type_error(scope,"native pointer input accepts only one target");return;}
    if huaibao_dom::owner(scope).is_none(){throw_type_error(scope,"native pointer input requires a live Window owner");return;}
    let target=if action==PointerAction::Up && args.get(0).is_undefined(){None}else{let Some(target)=huaibao_input::target(scope,args.get(0)) else{return;};Some(target)};
    let steps=vec![ClockAdvanceStep{offset_ms:0.0,callback:Box::new(move|vm|vm.perform_huaibao_pointer(target,action))}];
    match queue_native_input(scope,steps){
        Ok(promise)=>rv.set(promise.into()),
        Err(error)=>{let Some(resolver)=v8::PromiseResolver::new(scope) else{return;};let Some(message)=v8::String::new(scope,&error) else{return;};let error=v8::Exception::error(scope,message);resolver.reject(scope,error);rv.set(resolver.get_promise(scope).into());}
    }
}

/// 原生单击；参数为Element或深层选择器，返回输入完成Promise，错误沿schedule传播；只提供鼠标左键单击，不修改标准HTMLElement.click。
pub(super) fn click<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,rv:v8::ReturnValue<'s,v8::Value>){schedule(scope,args,rv,PointerAction::Click);}
/// 原生按下；参数为Element或深层选择器，返回Promise并保留左键状态，错误沿schedule传播；后续移动沿用当前按钮掩码。
pub(super) fn pointer_down<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,rv:v8::ReturnValue<'s,v8::Value>){schedule(scope,args,rv,PointerAction::Down);}
/// 原生释放；参数可省略以使用当前位置，也可指定Element/选择器，返回Promise，错误沿schedule传播；按原生capture规则决定接收者。
pub(super) fn pointer_up<'s>(scope:&mut v8::PinScope<'s,'_>,args:v8::FunctionCallbackArguments<'s>,rv:v8::ReturnValue<'s,v8::Value>){schedule(scope,args,rv,PointerAction::Up);}
