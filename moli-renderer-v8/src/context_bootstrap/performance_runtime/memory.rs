use super::PERFORMANCE_TIME_ORIGIN_SLOT;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_value, set_private_value,
    throw_type_error,
};
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiObject;
use std::time::{Duration, Instant};
use std::rc::Rc;

const MEMORY_PROTOTYPE_SLOT: &str = "__moliPerformanceMemoryPrototype";
const TOTAL_HEAP_SLOT: &str = "__moliMemoryInfoTotalHeap";
const USED_HEAP_SLOT: &str = "__moliMemoryInfoUsedHeap";
const HEAP_LIMIT_SLOT: &str = "__moliMemoryInfoHeapLimit";
const MEMORY_SLOTS: &[&str] = &[TOTAL_HEAP_SLOT, USED_HEAP_SLOT, HEAP_LIMIT_SLOT];
const SAMPLE_INTERVAL: Duration = Duration::from_millis(50);

/// Chrome 154 64 位桌面版公开的堆上限；真实限制由运行时单独控制，不从这里读取。
const DEFAULT_HEAP_LIMIT: f64 = 4_395_630_592.0;

struct RealmHeapLimit(u64);

/// 为当前 Realm 安装独立可见堆上限；参数为作用域和已校验的可选字节数，返回空，无 JS 属性和错误。
pub(crate) fn install_memory_heap_size_limit(scope: &mut v8::PinScope<'_, '_>, limit: Option<u64>) {
    let context = scope.get_current_context();
    if let Some(limit) = limit { context.set_slot(Rc::new(RealmHeapLimit(limit))); }
    else { context.remove_slot::<RealmHeapLimit>(); }
}

/// 读取对象所属 Realm 的上限；参数为当前作用域和原生 owner，返回可选字节数，无上下文或配置时 None，无错误。
pub(crate) fn memory_heap_size_limit_for_object(scope: &mut v8::PinScope<'_, '_>, owner: v8::Local<'_, v8::Object>) -> Option<u64> {
    owner.get_creation_context(scope)?.get_slot::<RealmHeapLimit>().map(|limit| limit.0)
}

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct MemoryInfoPrototypeDeclaration {
    #[webapi(accessor_property, name = "totalJSHeapSize", enumerable, getter = memory_info_getter, data = callback_data_index_value(scope, 0))]
    total_js_heap_size: (),

    #[webapi(accessor_property, name = "usedJSHeapSize", enumerable, getter = memory_info_getter, data = callback_data_index_value(scope, 1))]
    used_js_heap_size: (),

    #[webapi(accessor_property, name = "jsHeapSizeLimit", enumerable, getter = memory_info_getter, data = callback_data_index_value(scope, 2))]
    js_heap_size_limit: (),

    #[webapi(to_string_tag, readonly, init = string("MemoryInfo"))]
    tag: (),
}

#[derive(WebApiObject)]
#[webapi(prototype = "Object", interface = web_api_interfaces::MemoryInfo)]
struct MemoryInfoObjectDeclaration<'scope> {
    #[webapi(prototype)]
    prototype: Option<v8::Local<'scope, v8::Object>>,

    #[webapi(slot = TOTAL_HEAP_SLOT)]
    total: f64,
    #[webapi(slot = USED_HEAP_SLOT)]
    used: f64,
    #[webapi(slot = HEAP_LIMIT_SLOT)]
    limit: f64,
}

#[derive(Clone, Copy)]
struct HeapSample {
    taken_at: Instant,
    sizes: [f64; 3],
}

/// 读取Performance所属Realm的MemoryInfo快照；参数为标准getter调用，返回原生快照；非法receiver抛TypeError，数据来自共享的真实V8采样。
pub(super) fn performance_memory_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if get_private_value(scope, args.this(), PERFORMANCE_TIME_ORIGIN_SLOT).is_none() {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(snapshot) = memory_snapshot(scope, args.this()) { rv.set(snapshot.into()); }
}

/// 读取console命名空间的MemoryInfo；参数为原生getter调用，返回独立快照；不要求console receiver，分配失败保留V8异常，沿用Chromium命名空间访问语义。
pub(in crate::context_bootstrap) fn console_memory_getter<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let global = scope.get_current_context().global(scope);
    if let Some(snapshot) = memory_snapshot(scope, global) { rv.set(snapshot.into()); }
}

/// 保留console.memory原生空setter；参数接受任意赋值，返回undefined且无错误；赋值不替换只读堆统计来源。
pub(in crate::context_bootstrap) fn console_memory_setter(_scope: &mut v8::PinScope<'_, '_>, _args: v8::FunctionCallbackArguments<'_>, mut rv: v8::ReturnValue<'_, v8::Value>) { rv.set_undefined(); }

/// 为owner所属Realm构建快照；scope/owner为当前作用域和拥有者，返回独立MemoryInfo；Realm或分配不可用返回None，原型缓存在Realm全局私有槽供两入口共享。
fn memory_snapshot<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    let context = owner.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, context);
    let mut sizes = heap_sample(scope);
    sizes[2] = context.get_slot::<RealmHeapLimit>().map_or(DEFAULT_HEAP_LIMIT, |limit| limit.0 as f64);
    let global = context.global(scope);
    let prototype = match get_private_value(scope, global, MEMORY_PROTOTYPE_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        Some(prototype) => prototype,
        None => {
            let prototype = MemoryInfoPrototypeDeclaration::default().bind(scope).ok()?;
            set_private_value(scope, global, MEMORY_PROTOTYPE_SLOT, prototype.into());
            prototype
        }
    };
    MemoryInfoObjectDeclaration::new(Some(prototype), sizes[0], sizes[1], sizes[2]).bind(scope).ok()
}

fn memory_info_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(slot) = callback_data_item(scope, &args, MEMORY_SLOTS, "MemoryInfo attribute") else {
        return;
    };
    let Some(value) = get_private_value(scope, args.this(), slot) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(value);
}

/// 采样当前isolate真实堆；scope为所属作用域，返回总量/已用量/固定上限，无主动GC和错误；按Chromium精细模式使用50ms真实时间缓存，避免每个getter重复统计或暴露细粒度GC时刻。
fn heap_sample(scope: &mut v8::PinScope<'_, '_>) -> [f64; 3] {
    let now = Instant::now();
    if let Some(sample) = scope.get_slot::<HeapSample>()
        && now.duration_since(sample.taken_at) < SAMPLE_INTERVAL
    {
        return sample.sizes;
    }
    let statistics = scope.get_heap_statistics();
    let external = statistics.external_memory();
    let sizes = [
        statistics.total_physical_size().saturating_add(external),
        statistics.used_heap_size().saturating_add(external),
        statistics.heap_size_limit(),
    ]
    .map(|size| size as f64);
    scope.set_slot(HeapSample {
        taken_at: now,
        sizes,
    });
    sizes
}
