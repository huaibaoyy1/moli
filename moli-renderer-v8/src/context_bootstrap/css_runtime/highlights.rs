//! CSS 自定义高亮：`Highlight`（类集合）与 `HighlightRegistry`（类映射）。
//! 状态保存在私有槽里的原生 Set/Map，页面看不到内部字段，也看不到实现源码。

use super::*;
use crate::util::{get_private_object, materialize_hidden_function_template_prototype};
use crate::web_api_interfaces;
use crate::webidl_iterator::{NativeCollectionIteratorStep, SetlikeWebIdlIteratorKind, SetlikeWebIdlIteratorMethod, advance_native_collection_iterator, call_setlike_webidl_for_each, invoke_webidl_collection_for_each_callback, new_native_set_iterator, new_setlike_webidl_iterator, prepare_webidl_collection_for_each_callback};

const RANGES_SLOT: &str = "__moliHighlightRanges";
const PRIORITY_SLOT: &str = "__moliHighlightPriority";
const TYPE_SLOT: &str = "__moliHighlightType";
const REGISTRY_NAMES_SLOT: &str = "__moliHighlightRegistryNames";
const REGISTRY_MAP_SLOT: &str = "__moliHighlightRegistryMap";
const HIT_TEST_SLOT: &str = "__moliHighlightRegistryHitTest";
const ITERATOR_SOURCE_SLOT: &str = "__moliHighlightRegistryIteratorSource";
const ITERATOR_NEXT_SLOT: &str = "__moliHighlightRegistryIteratorNext";
const ITERATOR_MAP_SLOT: &str = "__moliHighlightRegistryIteratorMap";
const ITERATOR_KIND_SLOT: &str = "__moliHighlightRegistryIteratorKind";
const ITERATOR_PROTOTYPE_SLOT: &str = "__moliHighlightRegistryIteratorPrototype";

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Highlight, enumerable)]
struct HighlightPrototypeDeclaration {
    #[webapi(accessor_property, getter = highlight_priority_getter, setter = highlight_priority_setter)]
    priority: (),
    #[webapi(accessor_property = "type", getter = highlight_type_getter, setter = highlight_type_setter)]
    highlight_type: (),
    #[webapi(accessor_property, getter = highlight_size_getter)]
    size: (),
    #[webapi(method, length = 1, callback = highlight_add_callback)]
    add: (),
    #[webapi(method, length = 0, callback = highlight_clear_callback)]
    clear: (),
    #[webapi(method, length = 1, callback = highlight_delete_callback)]
    delete: (),
    #[webapi(method, length = 0, callback = highlight_iterator_callback, data = v8str(scope, "entries"))]
    entries: (),
    #[webapi(method, length = 1, callback = highlight_for_each_callback)]
    for_each: (),
    #[webapi(method, length = 1, callback = highlight_has_callback)]
    has: (),
    #[webapi(method, length = 0, callback = highlight_iterator_callback, data = v8str(scope, "keys"))]
    keys: (),
    #[webapi(method, length = 0, callback = highlight_iterator_callback, data = v8str(scope, "values"))]
    values: (),
    #[webapi(alias = "values", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HighlightRegistry, enumerable)]
struct HighlightRegistryPrototypeDeclaration {
    #[webapi(accessor_property, getter = registry_size_getter)]
    size: (),
    #[webapi(method, length = 0, callback = registry_clear_callback)]
    clear: (),
    #[webapi(method, length = 1, callback = registry_delete_callback)]
    delete: (),
    #[webapi(method, length = 0, callback = registry_iterator_callback, data = v8str(scope, "entries"))]
    entries: (),
    #[webapi(method, length = 1, callback = registry_for_each_callback)]
    for_each: (),
    #[webapi(method, length = 1, callback = registry_get_callback)]
    get: (),
    #[webapi(method, length = 1, callback = registry_has_callback)]
    has: (),
    #[webapi(method, length = 0, callback = registry_iterator_callback, data = v8str(scope, "keys"))]
    keys: (),
    #[webapi(method, length = 2, callback = registry_set_callback)]
    set: (),
    #[webapi(method, length = 0, callback = registry_iterator_callback, data = v8str(scope, "values"))]
    values: (),
    #[webapi(method, length = 2, callback = registry_highlights_from_point_callback)]
    highlights_from_point: (),
    #[webapi(alias = "entries", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::HighlightRegistryIterator,
    intrinsic_prototype_parent = v8::Intrinsic::MapIteratorPrototype,
    prototype_to_string_tag = "HighlightRegistry Iterator",
    readonly_prototype,
    enumerable
)]
struct HighlightRegistryIteratorPrototypeDeclaration {
    #[webapi(method, length = 0, callback = registry_iterator_next_callback)]
    next: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct HighlightRegistryIteratorDeclaration<'s> {
    #[webapi(slot = ITERATOR_SOURCE_SLOT)]
    source: v8::Local<'s, v8::Object>,
    #[webapi(slot = ITERATOR_NEXT_SLOT)]
    next: v8::Local<'s, v8::Function>,
    #[webapi(slot = ITERATOR_MAP_SLOT)]
    map: v8::Local<'s, v8::Map>,
    #[webapi(slot = ITERATOR_KIND_SLOT)]
    kind: v8::Local<'s, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct IteratorResultDeclaration<'s> {
    value: v8::Local<'s, v8::Value>,
    done: bool,
}

/// 安装两个接口的原型成员；其他接口名不做处理。
pub(in crate::context_bootstrap) fn install_highlight_template_bindings<'s>(scope: &mut v8::PinScope<'s, '_, ()>, template: v8::Local<'s, v8::FunctionTemplate>, name: &str) {
    let prototype = template.prototype_template(scope);
    match name {
        "Highlight" => HighlightPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "HighlightRegistry" => HighlightRegistryPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        _ => {}
    }
}

/// `new Highlight(...ranges)`：参数必须都是范围对象，重复的只保留一个；品牌由构造适配层写入。
pub(in crate::context_bootstrap) fn highlight_constructor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let ranges = v8::Set::new(scope);
    for index in 0..args.length() {
        if !is_range(scope, args.get(index)) {
            throw_type_error(scope, &format!("Failed to construct 'Highlight': parameter {} is not of type 'AbstractRange'.", index + 1));
            return;
        }
        ranges.add(scope, args.get(index));
    }
    let this = args.this();
    set_private_value(scope, this, RANGES_SLOT, ranges.into());
    set_private_value(scope, this, PRIORITY_SLOT, v8::Integer::new(scope, 0).into());
    set_private_value(scope, this, TYPE_SLOT, v8str(scope, "highlight").into());
    rv.set(this.into());
}

/// 创建一个 CSS 命名空间专用的空注册表；接口原型不可用时返回错误。
pub(super) fn build_highlight_registry<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Object>> {
    let registry = v8::Object::new(scope);
    let prototype = crate::context_bootstrap::ensure_intrinsic_interface_prototype(scope, "HighlightRegistry")?;
    registry.set_prototype(scope, prototype.into());
    web_api_interfaces::HighlightRegistry::DESCRIPTOR.initialize(scope, registry)?;
    let (names, map) = (v8::Set::new(scope), v8::Map::new(scope));
    set_private_value(scope, registry, REGISTRY_NAMES_SLOT, names.into());
    set_private_value(scope, registry, REGISTRY_MAP_SLOT, map.into());
    Ok(registry)
}

/// 判断值是否为 Range 或 StaticRange 实例。
fn is_range<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> bool {
    v8::Local::<v8::Object>::try_from(value).is_ok_and(|object| web_api_interfaces::AbstractRange::is_instance(scope, object))
}

/// 取出 Highlight 的范围集合；非法 receiver 抛 TypeError。
fn ranges<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Set>> {
    let ranges = get_private_value(scope, receiver, RANGES_SLOT).and_then(|value| v8::Local::<v8::Set>::try_from(value).ok());
    if ranges.is_none() { throw_type_error(scope, "Illegal invocation"); }
    ranges
}

/// 校验必需的范围参数；不合法时抛出带方法名的 TypeError。
fn range_argument<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let message = if args.length() == 0 { "1 argument required, but only 0 present." } else if !is_range(scope, args.get(0)) { "parameter 1 is not of type 'AbstractRange'." } else { return Some(args.get(0)); };
    throw_type_error(scope, &format!("Failed to execute '{method}' on 'Highlight': {message}"));
    None
}

fn highlight_priority_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if ranges(scope, args.this()).is_some() && let Some(value) = get_private_value(scope, args.this(), PRIORITY_SLOT) { rv.set(value); }
}

/// 按 WebIDL `long` 转换优先级。
fn highlight_priority_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if ranges(scope, args.this()).is_none() { return; }
    let Some(value) = args.get(0).int32_value(scope) else { return; };
    set_private_value(scope, args.this(), PRIORITY_SLOT, v8::Integer::new(scope, value).into());
}

fn highlight_type_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if ranges(scope, args.this()).is_some() && let Some(value) = get_private_value(scope, args.this(), TYPE_SLOT) { rv.set(value); }
}

/// 只接受枚举值，其他字符串按 WebIDL 规则静默忽略。
fn highlight_type_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if ranges(scope, args.this()).is_none() { return; }
    let Some(value) = args.get(0).to_string(scope) else { return; };
    if matches!(value.to_rust_string_lossy(scope).as_str(), "highlight" | "spelling-error" | "grammar-error") { set_private_value(scope, args.this(), TYPE_SLOT, value.into()); }
}

fn highlight_size_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(ranges) = ranges(scope, args.this()) { rv.set_uint32(ranges.size() as u32); }
}

fn highlight_add_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(ranges) = ranges(scope, args.this()) else { return; };
    let Some(range) = range_argument(scope, &args, "add") else { return; };
    ranges.add(scope, range);
    rv.set(args.this().into());
}

fn highlight_clear_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(ranges) = ranges(scope, args.this()) { ranges.clear(); }
}

fn highlight_delete_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(ranges) = ranges(scope, args.this()) else { return; };
    let Some(range) = range_argument(scope, &args, "delete") else { return; };
    rv.set_bool(ranges.delete(scope, range).unwrap_or(false));
}

fn highlight_has_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(ranges) = ranges(scope, args.this()) else { return; };
    let Some(range) = range_argument(scope, &args, "has") else { return; };
    rv.set_bool(ranges.has(scope, range).unwrap_or(false));
}

fn highlight_iterator_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(ranges) = ranges(scope, args.this()) else { return; };
    let method = match args.data().to_rust_string_lossy(scope).as_str() { "entries" => SetlikeWebIdlIteratorMethod::Entries, "keys" => SetlikeWebIdlIteratorMethod::Keys, _ => SetlikeWebIdlIteratorMethod::Values };
    if let Some(iterator) = new_setlike_webidl_iterator(scope, ranges, SetlikeWebIdlIteratorKind::Highlight, method) { rv.set(iterator.into()); }
}

/// 校验 `forEach` 的回调参数，报错文字与 Chrome 一致。
fn callback_argument<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str) -> bool {
    let message = if args.length() == 0 { "1 argument required, but only 0 present." }
        else if !v8::Local::<v8::Object>::try_from(args.get(0)).is_ok_and(|callback| callback.is_callable()) { "parameter 1 is not of type 'Function'." }
        else { return true; };
    throw_type_error(scope, &format!("Failed to execute 'forEach' on '{interface}': {message}"));
    false
}

fn highlight_for_each_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(ranges) = ranges(scope, args.this()) else { return; };
    if callback_argument(scope, &args, "Highlight") { let _ = call_setlike_webidl_for_each(scope, ranges, args.this(), args.get(0), args.get(1), "Highlight.forEach"); }
}

/// 注册表状态：保持插入顺序的名称集合，以及名称到高亮的映射。
struct Registry<'s> { names: v8::Local<'s, v8::Set>, map: v8::Local<'s, v8::Map> }

/// 取出注册表状态；非法 receiver 抛 TypeError。
fn registry<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> Option<Registry<'s>> {
    let names = get_private_value(scope, receiver, REGISTRY_NAMES_SLOT).and_then(|value| v8::Local::<v8::Set>::try_from(value).ok());
    let map = get_private_value(scope, receiver, REGISTRY_MAP_SLOT).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok());
    if let (Some(names), Some(map)) = (names, map) { return Some(Registry { names, map }); }
    throw_type_error(scope, "Illegal invocation");
    None
}

/// 检查参数个数并把首个参数转换为名称字符串；失败时已抛出异常。
fn name_argument<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str, required: i32) -> Option<v8::Local<'s, v8::Value>> {
    if args.length() < required {
        throw_type_error(scope, &format!("Failed to execute '{method}' on 'HighlightRegistry': {required} argument{} required, but only {} present.", if required == 1 { "" } else { "s" }, args.length()));
        return None;
    }
    args.get(0).to_string(scope).map(Into::into)
}

fn registry_size_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(registry) = registry(scope, args.this()) { rv.set_uint32(registry.map.size() as u32); }
}

fn registry_clear_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(registry) = registry(scope, args.this()) { registry.names.clear(); registry.map.clear(); }
}

fn registry_delete_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(registry) = registry(scope, args.this()) else { return; };
    let Some(name) = name_argument(scope, &args, "delete", 1) else { return; };
    registry.names.delete(scope, name);
    rv.set_bool(registry.map.delete(scope, name).unwrap_or(false));
}

fn registry_get_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(registry) = registry(scope, args.this()) else { return; };
    let Some(name) = name_argument(scope, &args, "get", 1) else { return; };
    if let Some(value) = registry.map.get(scope, name) { rv.set(value); }
}

fn registry_has_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(registry) = registry(scope, args.this()) else { return; };
    let Some(name) = name_argument(scope, &args, "has", 1) else { return; };
    rv.set_bool(registry.map.has(scope, name).unwrap_or(false));
}

/// 写入或替换一项；替换不改变原有顺序，返回注册表自身。
fn registry_set_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(registry) = registry(scope, args.this()) else { return; };
    let Some(name) = name_argument(scope, &args, "set", 2) else { return; };
    if !v8::Local::<v8::Object>::try_from(args.get(1)).is_ok_and(|value| web_api_interfaces::Highlight::is_instance(scope, value)) {
        throw_type_error(scope, "Failed to execute 'set' on 'HighlightRegistry': parameter 2 is not of type 'Highlight'.");
        return;
    }
    registry.names.add(scope, name);
    registry.map.set(scope, name, args.get(1));
    rv.set(args.this().into());
}

/// 创建实时迭代器：沿名称集合前进，因此迭代中的增删立即可见。
fn registry_iterator_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(registry) = registry(scope, args.this()) else { return; };
    let Some((source, next)) = new_native_set_iterator(scope, registry.names, SetlikeWebIdlIteratorMethod::Values) else { return; };
    let Ok(iterator) = HighlightRegistryIteratorDeclaration::new(source, next, registry.map, args.data()).bind(scope) else { return; };
    let global = scope.get_current_context().global(scope);
    let prototype = match get_private_object(scope, global, ITERATOR_PROTOTYPE_SLOT) {
        Some(prototype) => prototype,
        None => {
            let template = HighlightRegistryIteratorPrototypeDeclaration::build(scope);
            let Some(prototype) = materialize_hidden_function_template_prototype(scope, template) else { return; };
            set_private_value(scope, global, ITERATOR_PROTOTYPE_SLOT, prototype.into());
            prototype
        }
    };
    iterator.set_prototype(scope, prototype.into());
    if web_api_interfaces::initialize(scope, iterator, "HighlightRegistry Iterator").is_ok() { rv.set(iterator.into()); }
}

/// 前进一步；非法 receiver 抛 TypeError。
fn registry_iterator_next_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let this = args.this();
    let source = get_private_object(scope, this, ITERATOR_SOURCE_SLOT);
    let next = get_private_value(scope, this, ITERATOR_NEXT_SLOT).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok());
    let map = get_private_value(scope, this, ITERATOR_MAP_SLOT).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok());
    let kind = get_private_value(scope, this, ITERATOR_KIND_SLOT);
    let (Some(source), Some(next), Some(map), Some(kind)) = (source, next, map, kind) else { throw_type_error(scope, "Illegal invocation"); return; };
    let (value, done): (v8::Local<'s, v8::Value>, bool) = match advance_native_collection_iterator(scope, source, next) {
        None => return,
        Some(NativeCollectionIteratorStep::Done) => (v8::undefined(scope).into(), true),
        Some(NativeCollectionIteratorStep::Value(name)) => {
            let highlight = map.get(scope, name).unwrap_or_else(|| v8::undefined(scope).into());
            (match kind.to_rust_string_lossy(scope).as_str() { "keys" => name, "values" => highlight, _ => v8::Array::new_with_elements(scope, &[name, highlight]).into() }, false)
        }
    };
    if let Ok(result) = IteratorResultDeclaration::new(value, done).bind(scope) { rv.set(result.into()); }
}

fn registry_for_each_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(registry) = registry(scope, args.this()) else { return; };
    if !callback_argument(scope, &args, "HighlightRegistry") { return; }
    let Some(callback) = prepare_webidl_collection_for_each_callback(scope, args.get(0), "HighlightRegistry.forEach") else { return; };
    let Some((source, next)) = new_native_set_iterator(scope, registry.names, SetlikeWebIdlIteratorMethod::Values) else { return; };
    while let Some(NativeCollectionIteratorStep::Value(name)) = advance_native_collection_iterator(scope, source, next) {
        let highlight = registry.map.get(scope, name).unwrap_or_else(|| v8::undefined(scope).into());
        if invoke_webidl_collection_for_each_callback(scope, &callback, args.get(1), highlight, name, args.this()).is_none() { return; }
    }
}

/// 返回坐标处的高亮，按优先级从高到低、同级后注册者在前；几何判断由内部脚本完成。
fn registry_highlights_from_point_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let this = args.this();
    let Some(registry) = registry(scope, this) else { return; };
    if args.length() < 2 {
        throw_type_error(scope, &format!("Failed to execute 'highlightsFromPoint' on 'HighlightRegistry': 2 arguments required, but only {} present.", args.length()));
        return;
    }
    let hit_test = match get_private_value(scope, this, HIT_TEST_SLOT).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()) {
        Some(function) => function,
        None => {
            let Some(function) = v8_string(scope, HIT_TEST_SOURCE)
                .and_then(|source| v8::Script::compile(scope, source, None))
                .and_then(|script| crate::script_execution::execute_compiled_script(scope, script))
                .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()) else { return; };
            set_private_value(scope, this, HIT_TEST_SLOT, function.into());
            function
        }
    };
    let pairs = registry.map.as_array(scope);
    let mut entries = Vec::with_capacity(registry.map.size());
    for index in (0..pairs.length()).step_by(2) {
        let Some(highlight) = pairs.get_index(scope, index + 1).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) else { continue; };
        let Some(ranges) = ranges(scope, highlight) else { return; };
        let ranges = ranges.as_array(scope);
        let priority = get_private_value(scope, highlight, PRIORITY_SLOT).unwrap_or_else(|| v8::Integer::new(scope, 0).into());
        entries.push(v8::Array::new_with_elements(scope, &[highlight.into(), ranges.into(), priority]).into());
    }
    let entries = v8::Array::new_with_elements(scope, &entries);
    let undefined = v8::undefined(scope).into();
    if let Some(result) = hit_test.call(scope, undefined, &[entries.into(), args.get(0), args.get(1), args.get(2)]) { rv.set(result); }
}

/// 命中测试脚本；函数对象只存于私有槽，页面无法取得。
const HIT_TEST_SOURCE: &str = r#"
(() => {
  function isShadowRoot(value) {
    return !!value && value.nodeType === 11 && typeof value.host === 'object';
  }

  function rootOf(node) {
    return node && typeof node.getRootNode === 'function' ? node.getRootNode() : null;
  }

  function shadowRootAllowed(root, allowedShadowRoots) {
    return !isShadowRoot(root) || allowedShadowRoots.includes(root);
  }

  function pointInRect(rect, x, y) {
    return x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom;
  }

  function materializedRangeForBoundaryChecks(range) {
    if (range && typeof range.isPointInRange === 'function') {
      return range;
    }
    const start = range && range.startContainer;
    const end = range && range.endContainer;
    if (!start || !end) return null;
    const doc = start.ownerDocument || document;
    const materialized = doc.createRange();
    materialized.setStart(start, range.startOffset);
    materialized.setEnd(end, range.endOffset);
    return materialized;
  }

  function commonAncestorNode(a, b) {
    const ancestors = [];
    for (let current = a; current; current = current.parentNode) {
      ancestors.push(current);
    }
    for (let current = b; current; current = current.parentNode) {
      if (ancestors.includes(current)) return current;
    }
    return null;
  }

  function forEachTextDescendant(root, callback) {
    if (!root) return;
    if (root.nodeType === 3) {
      callback(root);
      return;
    }
    const doc = root.ownerDocument || document;
    const walker = doc.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    for (let current = walker.nextNode(); current; current = walker.nextNode()) {
      callback(current);
    }
  }

  function rangeContainsTextOffset(range, node, offset) {
    try {
      if (!range.isPointInRange(node, offset)) return false;
      return range.endContainer !== node || range.endOffset !== offset;
    } catch {
      return false;
    }
  }

  function rangeContainsPoint(range, x, y, allowedShadowRoots) {
    const start = range && range.startContainer;
    const end = range && range.endContainer;
    if (!start || !end) return false;
    if (start === end && range.startOffset === range.endOffset) return false;
    const startRoot = rootOf(start);
    const endRoot = rootOf(end);
    if (startRoot !== endRoot || !shadowRootAllowed(startRoot, allowedShadowRoots)) {
      return false;
    }
    const materialized = materializedRangeForBoundaryChecks(range);
    if (!materialized || typeof materialized.getClientRects !== 'function') return false;
    const common = commonAncestorNode(start, end);
    let hit = false;
    forEachTextDescendant(common, textNode => {
      if (hit) return;
      const length = (textNode.data || '').length;
      const first = textNode === materialized.startContainer
        ? Math.min(materialized.startOffset, length)
        : 0;
      const last = textNode === materialized.endContainer
        ? Math.min(materialized.endOffset, length)
        : length;
      if (first >= last || !rangeContainsTextOffset(materialized, textNode, first)) return;
      try {
        const textRange = (textNode.ownerDocument || document).createRange();
        textRange.setStart(textNode, first);
        textRange.setEnd(textNode, last);
        const rects = textRange.getClientRects();
        for (let index = 0; index < rects.length; index++) {
          if (pointInRect(rects[index], x, y)) {
            hit = true;
            return;
          }
        }
      } catch {
        return;
      }
    });
    return hit;
  }

  return (entries, x, y, options) => {
    x = Number(x);
    y = Number(y);
    if (!Number.isFinite(x) || !Number.isFinite(y)) {
      throw new TypeError("Failed to execute 'highlightsFromPoint' on 'HighlightRegistry': The provided float value is non-finite.");
    }
    if (options !== undefined && options !== null && typeof options !== 'object') {
      throw new TypeError("Failed to execute 'highlightsFromPoint' on 'HighlightRegistry': The provided value is not of type 'HighlightsFromPointOptions'.");
    }
    const allowedShadowRoots = [];
    if (options && options.shadowRoots !== undefined) {
      for (const root of options.shadowRoots) {
        if (!isShadowRoot(root)) {
          throw new TypeError("Failed to execute 'highlightsFromPoint' on 'HighlightRegistry': Failed to read the 'shadowRoots' property from 'HighlightsFromPointOptions': Failed to convert value to 'ShadowRoot'.");
        }
        allowedShadowRoots.push(root);
      }
    }
    const matches = [];
    entries.forEach(([highlight, ranges, priority], order) => {
      const hit = ranges.filter(range => rangeContainsPoint(range, x, y, allowedShadowRoots));
      if (hit.length > 0) matches.push({ highlight, ranges: hit, priority, order });
    });
    matches.sort((a, b) => (b.priority - a.priority) || (b.order - a.order));
    return matches.map(({ highlight, ranges }) => ({ highlight, ranges }));
  };
})()
"#;
