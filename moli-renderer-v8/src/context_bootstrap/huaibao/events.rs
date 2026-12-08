use anyhow::Result;
use moli_webapi_declare::WebApiObject;
use crate::context_bootstrap::{event_initialized, exposed_interfaces, mark_event_trusted};
use crate::util::throw_type_error;

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct Events {
    #[webapi(method, length = 2, callback = create)]
    create: (),
    #[webapi(method, length = 2, callback = dispatch)]
    dispatch: (),
}

/// 为当前Realm创建扩展方法容器；scope为owner作用域，返回对象；绑定失败传播，方法不允许new调用。
pub(super) fn build<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Object>> { Ok(Events::default().bind(scope)?) }

/// 创建显式trusted事件；参数依次为接口名、事件类型和初始化字典，返回原生事件；非Event接口抛TypeError，字典转换异常原样传播。
fn create<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if args.length() < 2 { throw_type_error(scope, "huaibao.events.create requires interface and event type"); return; }
    let Some(name) = args.get(0).to_string(scope) else { return; };
    let name = name.to_rust_string_lossy(scope);
    let mut descriptor = crate::web_api_interfaces::descriptor(&name);
    let mut valid = false;
    while let Some(value) = descriptor {
        if value.name() == "Event" { valid = true; break; }
        descriptor = value.parent_name().and_then(crate::web_api_interfaces::descriptor);
    }
    if !valid { throw_type_error(scope, "huaibao.events.create requires an Event interface"); return; }
    let constructor = match exposed_interfaces::ensure_intrinsic_interface_constructor(scope, &name) {
        Ok(value) => value,
        Err(_) => { throw_type_error(scope, "Event interface is not available in this Realm"); return; }
    };
    let Some(event) = constructor.new_instance(scope, &[args.get(1), args.get(2)]) else { return; };
    if event_initialized(scope, event) != Some(true) { throw_type_error(scope, "Event interface did not create an initialized Event"); return; }
    mark_event_trusted(scope, event);
    rv.set(event.into());
}

/// 原生派发扩展事件；参数为EventTarget与Event，返回是否未取消；非法目标/重复派发抛标准错误，标准dispatchEvent入口保持原实现。
fn dispatch<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(target) = v8::Local::<v8::Object>::try_from(args.get(0)) else { throw_type_error(scope, "huaibao.events.dispatch requires an EventTarget"); return; };
    if let Some(value) = crate::window_host::dispatch_trusted_event_value(scope, target, args.get(1)) { rv.set_bool(value); }
}
