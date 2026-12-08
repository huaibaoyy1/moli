//! 页面显式调用的原生扩展入口；标准Web API行为不通过页面脚本改写。
mod events;
mod clock;
mod timers;
mod network;
mod input;
mod workers;
mod checksum;
pub(crate) use checksum::flush as flush_file_checksum_tasks;
mod dom;
pub(crate) use checksum::{retire as retire_file_checksum, set_enabled as set_file_checksum_enabled};
pub(crate) use checksum::{NativePage, NativeWorker, page as native_worker_page, try_spawn as try_spawn_native_worker};
pub(super) mod webidl_debug;
pub(crate) use webidl_debug::run_host;

use anyhow::Result;
use moli_webapi_declare::WebApiObject;

#[derive(WebApiObject)]
#[webapi(plain, data_properties)]
struct Huaibao<'s> { events: v8::Local<'s, v8::Object>, clock: v8::Local<'s, v8::Object>, timers: v8::Local<'s, v8::Object>, network: v8::Local<'s, v8::Object>, input: v8::Local<'s, v8::Object>, workers: v8::Local<'s, v8::Object>, dom: v8::Local<'s, v8::Object> }

/// 安装当前Window的扩展对象；scope/global为所属Realm，返回安装结果；V8定义失败报错，不能跨Realm复用对象。
pub(crate) fn install<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) -> Result<()> {
    let events = events::build(scope)?;
    let clock = clock::build(scope)?;
    let timers = timers::build(scope)?;
    let network = network::build(scope)?;
    let input = input::build(scope)?;
    let workers = workers::build(scope)?;
    let dom = dom::build(scope)?;
    let object = Huaibao::new(events, clock, timers, network, input, workers, dom).bind(scope)?;
    webidl_debug::prepare_window(scope, global)?;
    webidl_debug::attach(scope, global, object)?;
    if global.define_own_property(scope, crate::util::v8str(scope, "huaibao").into(), object.into(), v8::PropertyAttribute::DONT_ENUM) != Some(true) { anyhow::bail!("failed to install huaibao"); }
    Ok(())
}
