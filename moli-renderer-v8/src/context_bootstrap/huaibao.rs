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

use anyhow::{Context, Result, ensure};
use moli_webapi_declare::WebApiObject;
use crate::util::{get_private_object, new_null_prototype_object, set_private_value, v8str};
use super::HUAIBAO_HOST_SLOT;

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
    retain_host(scope, global, [("events", events), ("clock", clock), ("timers", timers), ("network", network), ("input", input), ("workers", workers), ("dom", dom)])?;
    webidl_debug::prepare_window(scope, global)?;
    webidl_debug::attach(scope, global, object)?;
    if global.define_own_property(scope, v8str(scope, "huaibao").into(), object.into(), v8::PropertyAttribute::DONT_ENUM) != Some(true) { anyhow::bail!("failed to install huaibao"); }
    Ok(())
}

/// 在页面拿到 `huaibao` 之前，把各子对象的原生方法复制到无原型的副本里，存为全局对象的私有属性。
///
/// 宿主（Node 等）调用 clock/timers/input 时从这张表取函数，页面替换或修改 `window.huaibao`
/// 及其子对象都影响不到宿主。表是普通 GC 对象，随 Realm 回收，不额外持有强引用。
/// 读写方式与 console 原始对象槽相同：安装时写在 `global`，运行时从当前 context 的 global 读回。
///
/// # 参数
/// - `scope`：目标 Window Realm 的作用域；
/// - `global`：同一 Realm 的全局对象；
/// - `groups`：刚构建、尚未暴露给页面的子对象，按名称列出。
///
/// # 错误
/// 读取属性名或复制属性失败时报错，调用方中止本次 `huaibao` 安装。
fn retain_host<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>, groups: [(&'static str, v8::Local<'s, v8::Object>); 7]) -> Result<()> {
    let table = new_null_prototype_object(scope);
    for (group_name, group) in groups {
        let copy = new_null_prototype_object(scope);
        let keys = group.get_own_property_names(scope, v8::GetPropertyNamesArgs { mode: v8::KeyCollectionMode::OwnOnly, property_filter: v8::PropertyFilter::ALL_PROPERTIES, index_filter: v8::IndexFilter::IncludeIndices, key_conversion: v8::KeyConversionMode::KeepNumbers }).context("failed to list huaibao host methods")?;
        for index in 0..keys.length() {
            let key = keys.get_index(scope, index).context("failed to read huaibao host method name")?;
            let value = group.get(scope, key).context("failed to read huaibao host method")?;
            let property = v8::Local::<v8::Name>::try_from(key).map_err(|_| anyhow::anyhow!("huaibao host method name is not a property key"))?;
            ensure!(copy.create_data_property(scope, property, value) == Some(true), "failed to retain huaibao host method");
        }
        ensure!(table.create_data_property(scope, v8str(scope, group_name).into(), copy.into()) == Some(true), "failed to retain huaibao host group");
    }
    set_private_value(scope, global, HUAIBAO_HOST_SLOT, table.into());
    Ok(())
}

/// 读取当前 Realm 的宿主原始方法表，供宿主控制调用作为 `huaibao` 形参传入。
///
/// 返回 `None` 表示当前 Realm 没有安装 `huaibao`（如 Worker），调用方应报“宿主控制不可用”。
/// 只读、无副作用，不会触发页面 getter。
pub(crate) fn host_table<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    get_private_object(scope, global, HUAIBAO_HOST_SLOT)
}
