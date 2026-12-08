use std::collections::HashSet;

use anyhow::{Context, Result, bail, ensure};
use moli_v8_util::{get_private_value, private_key};
use crate::util::{throw_type_error, v8str};

mod bindings;
use bindings::MemberType;

struct Item<'s> { name: String, replace: bool, binding: Option<Binding<'s>> }
enum Binding<'s> {
    Attribute { ty: MemberType, get: Option<v8::Local<'s, v8::Function>>, set: Option<v8::Local<'s, v8::Function>> },
    Method { types: Vec<MemberType>, returns: MemberType, callback: v8::Local<'s, v8::Function> },
    Constant(v8::Local<'s, v8::Value>),
}

struct Descriptor<'s> { name: v8::Local<'s, v8::String>, has: v8::PropertyDescriptor, configurable: bool }
const CHECKER: &str = "__moliWebIdlExtensibilityChecker";

/// 捕获原生检查器并保存到当前 Window；目前只接受启动时的 Object 绑定，失败返回错误。
pub(super) fn capture_checker<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) -> Result<()> {
    let object = global.get(scope, v8str(scope, "Object").into()).and_then(|value| value.to_object(scope)).context("missing Object intrinsic")?;
    let check = object.get(scope, v8str(scope, "isExtensible").into()).context("missing Object.isExtensible intrinsic")?;
    let key = private_key(scope, CHECKER).context("could not allocate WebIDL checker key")?;
    ensure!(global.set_private(scope, key, check) == Some(true), "could not retain Object.isExtensible");
    Ok(())
}

/// 创建当前 Realm 重排函数；宿主模式要求同步控制权限，绑定失败返回错误。
pub(super) fn bind<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>, host_only: bool) -> Result<v8::Local<'s, v8::Function>> {
    let check = get_private_value(scope, global, CHECKER).context("missing WebIDL extensibility checker")?;
    let builder = if host_only { v8::Function::builder(host_reorder_callback) } else { v8::Function::builder(reorder_callback) };
    builder.data(check).length(2).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).context("could not bind webidlreorder")
}

/// 宿主权限有效时执行重排，返回值及异常由共用入口处理。
fn host_reorder_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, result: v8::ReturnValue<'s>) {
    if super::require_host_turn(scope) { reorder_callback(scope, args, result); }
}

fn reorder_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut result: v8::ReturnValue<'s>) {
    let mut caught = std::pin::pin!(v8::TryCatch::new(scope));
    let caught = &mut caught.init();
    let target = args.get(0);
    let order = args.get(1);
    let checker = args.data();
    match reorder(caught, target, order, checker) {
        Ok(()) => result.set_bool(true),
        Err(error) => {
            if caught.has_caught() { caught.rethrow(); return; }
            throw_type_error(caught, &error.to_string());
            caught.rethrow();
        }
    }
}

fn field<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, key: &str) -> Result<v8::Local<'s, v8::Value>> {
    let key = v8::String::new(scope, key).context("could not allocate WebIDL field name")?;
    object.get(scope, key.into()).context("could not read WebIDL member definition")
}

fn string(scope: &mut v8::PinScope<'_, '_>, value: v8::Local<'_, v8::Value>) -> Result<String> {
    Ok(v8::Local::<v8::String>::try_from(value).map_err(|_| anyhow::anyhow!("WebIDL name or type must be a string"))?.to_rust_string_lossy(scope))
}

fn function<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Result<Option<v8::Local<'s, v8::Function>>> {
    if value.is_undefined() { return Ok(None); }
    let function = v8::Local::<v8::Function>::try_from(value).map_err(|_| anyhow::anyhow!("WebIDL implementation must be a function"))?;
    ensure!(function.get_creation_context(scope) == Some(scope.get_current_context()), "WebIDL implementation must belong to the current Realm");
    Ok(Some(function))
}

fn item<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Result<Item<'s>> {
    if value.is_string() { return Ok(Item { name: string(scope, value)?, replace: false, binding: None }); }
    let row = v8::Local::<v8::Object>::try_from(value).map_err(|_| anyhow::anyhow!("WebIDL order entry must be a name or definition"))?;
    ensure!(!row.is_proxy() && !row.is_array(), "invalid WebIDL member definition");
    let name = field(scope, row, "name")?;
    let name = string(scope, name)?;
    let kind = field(scope, row, "kind")?;
    let replace = field(scope, row, "replace")?;
    ensure!(replace.is_undefined() || replace.is_boolean(), "replace must be boolean");
    let replace = replace.is_true();
    let binding = match string(scope, kind)?.as_str() {
        "property" => {
            let ty = field(scope, row, "type")?;
            let ty = MemberType::parse(scope, ty, false)?;
            let get = field(scope, row, "get")?;
            let set = field(scope, row, "set")?;
            let (get, set) = (function(scope, get)?, function(scope, set)?);
            ensure!(get.is_some() || set.is_some(), "a WebIDL property requires get or set");
            Binding::Attribute { ty, get, set }
        }
        "method" => {
            let callback = field(scope, row, "call")?;
            let callback = function(scope, callback)?.context("a WebIDL method requires call")?;
            let fields = field(scope, row, "args")?;
            let mut types = Vec::new();
            if !fields.is_undefined() {
                let list = v8::Local::<v8::Array>::try_from(fields).map_err(|_| anyhow::anyhow!("method args must be a type array"))?;
                for i in 0..list.length() {
                    let ty = list.get_index(scope, i).context("could not read argument type")?;
                    types.push(MemberType::parse(scope, ty, false)?);
                }
            }
            let returns = field(scope, row, "returns")?;
            Binding::Method { types, returns: MemberType::parse(scope, returns, true)?, callback }
        }
        "constant" => {
            let value = field(scope, row, "value")?;
            ensure!(value.is_boolean() || value.is_null() || value.is_number(), "WebIDL constant must have a numeric, boolean, or null value");
            Binding::Constant(value)
        }
        _ => bail!("WebIDL kind must be property, method, or constant"),
    };
    Ok(Item { name, replace, binding: Some(binding) })
}

fn snapshot<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>, name: v8::Local<'s, v8::String>) -> Result<Descriptor<'s>> {
    let object = target.get_own_property_descriptor(scope, name.into()).and_then(|value| value.to_object(scope)).context("missing own descriptor")?;
    let value_name = v8str(scope, "value");
    let mut has = if object.has_own_property(scope, value_name.into()) == Some(true) {
        let value = field(scope, object, "value")?;
        let writable = field(scope, object, "writable")?.is_true();
        v8::PropertyDescriptor::new_from_value_writable(value, writable)
    } else {
        let get = field(scope, object, "get")?;
        let set = field(scope, object, "set")?;
        v8::PropertyDescriptor::new_from_get_set(get, set)
    };
    let configurable = field(scope, object, "configurable")?.is_true();
    has.set_configurable(configurable);
    has.set_enumerable(field(scope, object, "enumerable")?.is_true());
    Ok(Descriptor { name, has, configurable })
}

/// 先完整准备描述符和原生入口，再调整后缀。不可移动的常量可保留原位，失败时不提交修改。
fn reorder<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Value>, order: v8::Local<'s, v8::Value>, checker: v8::Local<'s, v8::Value>) -> Result<()> {
    let target = v8::Local::<v8::Object>::try_from(target).map_err(|_| anyhow::anyhow!("WebIDL target must be a native prototype"))?;
    let (interface, constructor) = crate::context_bootstrap::exposed_interfaces::debug_interface_for_prototype(scope, target).context("WebIDL target must be a registered native prototype in this Realm")?;
    let order = v8::Local::<v8::Array>::try_from(order).map_err(|_| anyhow::anyhow!("WebIDL order must be an array"))?;
    let mut items = Vec::new();
    let mut names = HashSet::new();
    for i in 0..order.length() {
        let value = order.get_index(scope, i).context("invalid WebIDL order entry")?;
        let entry = item(scope, value)?;
        ensure!(!entry.name.is_empty() && entry.name != "constructor" && !entry.name.contains('\0') && !entry.name.parse::<u32>().is_ok_and(|index| index.to_string() == entry.name), "invalid or reserved WebIDL member name");
        ensure!(names.insert(entry.name.clone()), "duplicate WebIDL member {}", entry.name);
        items.push(entry);
    }
    let checker = v8::Local::<v8::Function>::try_from(checker).map_err(|_| anyhow::anyhow!("missing intrinsic extensibility check"))?;
    let receiver = v8::undefined(scope);
    let own = target.get_own_property_names(scope, v8::GetPropertyNamesArgsBuilder::new().property_filter(v8::PropertyFilter::SKIP_SYMBOLS).key_conversion(v8::KeyConversionMode::ConvertToString).build()).context("could not enumerate WebIDL prototype")?;
    let mut old = Vec::new();
    for i in 0..own.length() {
        let key = own.get_index(scope, i).context("missing WebIDL property name")?;
        let key = v8::Local::<v8::String>::try_from(key).map_err(|_| anyhow::anyhow!("invalid own property name"))?;
        let name = key.to_rust_string_lossy(scope);
        if name != "constructor" { old.push((name, snapshot(scope, target, key)?)); }
    }
    let prefix = old.iter().zip(&items).take_while(|((name, _), item)| *name == item.name && item.binding.is_none()).count();
    ensure!(old[prefix..].iter().all(|(_, old)| old.configurable), "cannot move, replace, or remove a non-configurable WebIDL member");
    ensure!(checker.call(scope, receiver.into(), &[target.into()]).is_some_and(|value| value.is_true()), "WebIDL prototype is not extensible");
    let mut definitions = Vec::new();
    let mut constants = Vec::new();
    for entry in items.into_iter().skip(prefix) {
        let existing = old.iter().find(|(name, _)| *name == entry.name);
        let key = v8::String::new(scope, &entry.name).context("could not allocate WebIDL member name")?;
        if let Some(binding) = entry.binding {
            ensure!(entry.replace == existing.is_some(), "replace must be true exactly for an existing WebIDL member: {}", entry.name);
            if let Binding::Constant(value) = binding {
                ensure!(constructor.has_own_property(scope, key.into()) == Some(false), "constant collides with a constructor member");
                ensure!(checker.call(scope, receiver.into(), &[constructor.into()]).is_some_and(|value| value.is_true()), "WebIDL interface object is not extensible");
                constants.push((key, bindings::constant(value)));
                definitions.push((key, bindings::constant(value)));
            } else {
                definitions.push((key, bindings::create(scope, interface, &entry.name, binding)?));
            }
        } else {
            ensure!(existing.is_some(), "unknown own WebIDL member: {}", entry.name);
            definitions.push((key, snapshot(scope, target, key)?.has));
        }
    }
    // 全部验证和创建结束后再修改普通原生对象，提交过程中不会调用作者代码。
    for (_, descriptor) in &old[prefix..] { ensure!(target.delete(scope, descriptor.name.into()) == Some(true), "could not remove WebIDL member"); }
    for (key, descriptor) in definitions { ensure!(target.define_property(scope, key.into(), &descriptor) == Some(true), "could not install WebIDL member"); }
    for (key, descriptor) in constants { ensure!(constructor.define_property(scope, key.into(), &descriptor) == Some(true), "could not install WebIDL constant on interface object"); }
    Ok(())
}
