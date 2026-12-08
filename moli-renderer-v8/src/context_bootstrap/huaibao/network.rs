use anyhow::Result;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use moli_webapi_declare::WebApiObject;
use serde_json::{Value, json};
use crate::{network::interception::NetworkController, util::{context_host_ptr_from_global_bridge, throw_type_error, v8str}};
use crate::native_bridge::{OwnerDispatchScope, WindowEnvironmentSettings};

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct Network {
    #[webapi(method, length = 1, callback = enable)] enable: (),
    #[webapi(method, length = 0, callback = disable)] disable: (),
    #[webapi(method, length = 0, callback = state)] state: (),
    #[webapi(method, name = "startTiming", length = 0, callback = start_timing)] start_timing: (),
    #[webapi(method, name = "getTimings", length = 0, callback = get_timings)] get_timings: (),
    #[webapi(method, name = "takeRequest", length = 0, callback = take_request)] take_request: (),
    #[webapi(method, name = "continue", length = 1, callback = continue_request)] continue_request: (),
    #[webapi(method, length = 1, callback = abort)] abort: (),
    #[webapi(method, length = 2, callback = fulfill)] fulfill: (),
}
/// 参数scope为所属Realm；返回原生网络控制对象或绑定错误，不暴露broker内部状态，Node等待使用独立控制通道。
pub(super) fn build<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Object>> { Ok(Network::default().bind(scope)?) }

/// 参数scope为当前Realm；返回同Page纯Rust控制器或空；不能跨线程携带host，退出借用后才操作V8。
fn controller(scope: &mut v8::PinScope<'_, '_>) -> Option<NetworkController> {
    let host = context_host_ptr_from_global_bridge(scope)?;
    let host = unsafe { &*host };
    let loader = host.document_resource_loader_for_dispatch_scope(host.entered_owner_dispatch_scope(scope))?;
    Some(NetworkController(loader.request_client().page_network_policy().request_broker()))
}
/// 参数request为已拥有JSON，scope/rv为Realm输出；返回空，控制错误抛TypeError；takeRequest不等待且正文为独立Uint8Array。
fn execute<'s>(scope: &mut v8::PinScope<'s, '_>, request: Value, rv: &mut v8::ReturnValue<'s, v8::Value>) {
    let Some(controller) = controller(scope) else { throw_type_error(scope, "network controller is unavailable"); return; };
    let value = match controller.control(&request) { Ok(value) => value, Err(error) => { throw_type_error(scope, &error.to_string()); return; } };
    let body = value.get("bodyBase64").and_then(Value::as_str).and_then(|body| STANDARD.decode(body).ok());
    let mut value = value; if let Some(value) = value.as_object_mut() { value.remove("bodyBase64"); }
    let Ok(value) = serde_v8::to_v8(scope, value) else { throw_type_error(scope, "network result serialization failed"); return; };
    if let (Some(body), Ok(object)) = (body, v8::Local::<v8::Object>::try_from(value)) {
        let len = body.len(); let store = v8::ArrayBuffer::new_backing_store_from_boxed_slice(body.into_boxed_slice()).make_shared();
        let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
        if let Some(bytes) = v8::Uint8Array::new(scope, buffer, 0, len) { let key = v8str(scope, "body"); let _ = object.set(scope, key.into(), bytes.into()); }
    }
    rv.set(value);
}
/// 参数scope/args为当前调用；返回JSON参数或原转换错误，未提供参数按null处理，不执行用户脚本包装。
fn argument<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, index: i32) -> Option<Value> {
    if args.get(index).is_undefined() { return Some(Value::Null); }
    match serde_v8::from_v8(scope, args.get(index)) { Ok(value) => Some(value), Err(_) => { throw_type_error(scope, "network argument must be JSON"); None } }
}
/// 参数scope/args为原生调用；返回无损安全整数ID或抛TypeError，不让serde将大于u32的ID改成浮点JSON再误拒绝。
fn request_id<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<u64> {
    let value = args.get(0);
    if !value.is_number() { throw_type_error(scope, "network request ID must be a positive safe integer"); return None; }
    let number = value.number_value(scope)?;
    match crate::network::interception::request_id(number) { Ok(id) => Some(id), Err(error) => { throw_type_error(scope, &error.to_string()); None } }
}
fn enable<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let Some(options) = argument(scope, &args, 0) else { return; }; execute(scope, json!({"action":"enable","options":options}), &mut rv); }
fn disable<'s>(scope: &mut v8::PinScope<'s, '_>, _: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { execute(scope, json!({"action":"disable"}), &mut rv); }
fn state<'s>(scope: &mut v8::PinScope<'s, '_>, _: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { execute(scope, json!({"action":"state"}), &mut rv); }
/// 解析实际调用 Realm 的已登记 Window 身份。无活动注册时返回 None，避免把 iframe 或退休 Realm 误判为 Top。
fn timing_context(scope: &mut v8::PinScope<'_, '_>) -> Option<(NetworkController, OwnerDispatchScope, String)> {
    let host = unsafe { &*context_host_ptr_from_global_bridge(scope)? };
    let owner = host.current_runtime_window_execution_context_identity(scope)?.dispatch_scope();
    let loader = host.document_resource_loader_for_dispatch_scope(owner)?;
    let origin = WindowEnvironmentSettings::for_current_realm(scope).map(|settings| settings.origin().clone())
        .unwrap_or_else(|| loader.fetch_context().request_origin());
    Some((NetworkController(loader.request_client().page_network_policy().request_broker()), owner, origin.ascii_serialization().to_owned()))
}

/// 顶层 Window 开启同 Page 计时并返回 null；在 iframe 或 popup 调用会抛 TypeError。
fn start_timing<'s>(scope: &mut v8::PinScope<'s, '_>, _: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((controller, OwnerDispatchScope::Top, _)) = timing_context(scope) else {
        throw_type_error(scope, "network.startTiming requires the top Window or the Page host");
        return;
    };
    match controller.control(&json!({"action":"startTiming"})) {
        Ok(_) => rv.set_null(),
        Err(error) => throw_type_error(scope, &error.to_string()),
    }
}

/// 同步读取当前源可见记录；无参数，返回只读快照。页面不能传入宿主的无过滤权限。
fn get_timings<'s>(scope: &mut v8::PinScope<'s, '_>, _: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((controller, _, origin)) = timing_context(scope) else { throw_type_error(scope, "network controller is unavailable"); return; };
    match serde_v8::to_v8(scope, controller.timings(Some(&origin))) {
        Ok(value) => rv.set(value),
        Err(_) => throw_type_error(scope, "network timing serialization failed"),
    }
}
fn take_request<'s>(scope: &mut v8::PinScope<'s, '_>, _: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { execute(scope, json!({"action":"takeRequest"}), &mut rv); }
fn continue_request<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let Some(id) = request_id(scope, &args) else { return; }; execute(scope, json!({"action":"continue","id":id}), &mut rv); }
fn abort<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let Some(id) = request_id(scope, &args) else { return; }; execute(scope, json!({"action":"abort","id":id}), &mut rv); }
fn fulfill<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(id) = request_id(scope, &args) else { return; };
    let Ok(object) = v8::Local::<v8::Object>::try_from(args.get(1)) else { throw_type_error(scope, "network fulfill requires response"); return; };
    let status_key = v8str(scope, "status"); let headers_key = v8str(scope, "headers"); let body_key = v8str(scope, "body");
    let Some(status) = object.get(scope, status_key.into()) else { return; };
    let Some(headers) = object.get(scope, headers_key.into()) else { return; };
    let Some(body) = object.get(scope, body_key.into()) else { return; };
    let status: Value = match serde_v8::from_v8(scope, status) { Ok(value) => value, Err(_) => { throw_type_error(scope, "network status must be numeric"); return; } };
    let headers: Value = if headers.is_undefined() { json!([]) } else { match serde_v8::from_v8(scope, headers) { Ok(value) => value, Err(_) => { throw_type_error(scope, "network headers must be pairs"); return; } } };
    let bytes = if body.is_undefined() { Vec::new() } else if let Ok(view) = v8::Local::<v8::Uint8Array>::try_from(body) {
        if view.byte_length() > 16 * 1024 * 1024 { throw_type_error(scope, "network body exceeds 16MiB"); return; }
        let mut bytes = vec![0; view.byte_length()]; view.copy_contents(&mut bytes); bytes
    } else { throw_type_error(scope, "network fulfill body must be Uint8Array"); return; };
    execute(scope, json!({"action":"fulfill","id":id,"response":{"status":status,"headers":headers,"bodyBase64":STANDARD.encode(bytes)}}), &mut rv);
}
