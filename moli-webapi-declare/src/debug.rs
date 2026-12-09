//! WebIDL 模板注册与当前 Realm 的回调分派。

use std::{
    borrow::Cow,
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};

use moli_v8_util::{get_private_value, private_key};

use crate::v8;

const REGISTRY: &str = "__moliWebIdlOverrides";
const TOKEN: &str = "__moliWebIdlOverrideToken";

/// 标识生成器已经核清 receiver 责任的模板成员。
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct DebugMember {
    pub interface: &'static str,
    pub name: &'static str,
    pub callback: &'static str,
    pub module: &'static str,
    pub kind: u8,
    pub bulk: bool,
    pub promise: bool,
}

impl DebugMember {
    fn function_name(self) -> Cow<'static, str> {
        match self.kind {
            1 => format!("get {}", self.name).into(),
            2 => format!("set {}", self.name).into(),
            _ => self.name.into(),
        }
    }

    fn key<'s>(self, scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::String> {
        let key = format!("{}\0{}\0{}\0{}\0{}", self.module, self.interface, self.name, self.kind, self.callback);
        v8::String::new(scope, &key).expect("WebIDL debug keys come from bounded template metadata")
    }
}

#[derive(Default)]
struct Templates(RefCell<HashMap<Cow<'static, str>, Vec<(DebugMember, v8::Global<v8::FunctionTemplate>)>>>);

/// 进程内持有 [`ActiveOverrides`] 的 Realm 数。为0时 [`dispatch`] 直接返回，避免每次原生调用都取当前Context并查slot。
/// 计数随 ActiveOverrides 构造/析构增减，Realm被回收或全部撤销时自动归还；接管只在所属Realm的线程生效，Relaxed足够。
static ACTIVE_OVERRIDE_REALMS: AtomicUsize = AtomicUsize::new(0);

struct ActiveOverrides(RefCell<HashMap<DebugMember, v8::Global<v8::String>>>);

impl ActiveOverrides {
    /// 创建当前Realm的接管索引并登记进程计数；无参数，返回空索引，无错误。
    fn new() -> Self {
        ACTIVE_OVERRIDE_REALMS.fetch_add(1, Ordering::Relaxed);
        Self(RefCell::default())
    }
}

impl Drop for ActiveOverrides {
    fn drop(&mut self) {
        ACTIVE_OVERRIDE_REALMS.fetch_sub(1, Ordering::Relaxed);
    }
}

struct ForwardedTarget {
    registry: v8::Global<v8::Map>,
    key: v8::Global<v8::Value>,
}

#[derive(Clone, Default)]
struct Forwarding(Rc<RefCell<Option<ForwardedTarget>>>);

struct RestoreForwarding<'a>(&'a RefCell<Option<ForwardedTarget>>, Option<ForwardedTarget>);

impl Drop for RestoreForwarding<'_> {
    fn drop(&mut self) {
        self.0.replace(self.1.take());
    }
}

/// 为当前 Isolate 准备模板记录，跨 Realm 仅共享模板和静态元数据。
pub fn enable_templates<C>(scope: &mut v8::PinScope<'_, '_, C>) {
    if scope.get_slot::<Templates>().is_none() { scope.set_slot(Templates::default()); }
}

/// 保留生成器声明的真实模板，注册时通过 V8 在目标 Realm 的函数身份核对。
pub(crate) fn remember_template<'s>(scope: &v8::PinScope<'s, '_, ()>, member: DebugMember, template: v8::Local<'s, v8::FunctionTemplate>) {
    if let Some(templates) = scope.get_slot::<Templates>() {
        templates.0.borrow_mut().entry(member.function_name()).or_default().push((member, v8::Global::new(scope, template)));
    }
}

/// 首次注册时创建由当前 Window 持有的表；返回该 Realm 的 Map，V8 绑定失败返回空。
fn registry_for_install<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Map>> {
    if let Some(map) = registry(scope) { return Some(map); }
    let global = scope.get_current_context().global(scope);
    let key = private_key(scope, REGISTRY)?;
    let map = v8::Map::new(scope);
    (global.set_private(scope, key, map.into()) == Some(true)).then_some(map)
}

fn registry<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Map>> {
    let global = scope.get_current_context().global(scope);
    v8::Local::<v8::Map>::try_from(get_private_value(scope, global, REGISTRY)?).ok()
}

/// 从真实模板取当前 Realm 的函数，绝不调用目标函数，也不采信网页改写的原型属性。
fn find_target<'s>(scope: &v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Function>) -> Option<DebugMember> {
    let templates = scope.get_slot::<Templates>()?.0.borrow();
    let name = target.get_name(scope).to_rust_string_lossy(scope);
    templates.get(name.as_str())?.iter().find_map(|&(member, ref saved)| {
        v8::Local::new(scope, saved).get_function(scope)
            .filter(|function| function.strict_equals(target.into())).map(|_| member)
    })
}

/// 注册同 Realm 的原生目标和 JS 回调，成功返回不透明 token，错误返回 TypeError 的文案。
pub fn install<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Value>, callback: v8::Local<'s, v8::Value>) -> Result<v8::Local<'s, v8::Object>, &'static str> {
    let target = v8::Local::<v8::Function>::try_from(target).map_err(|_| "Unsupported WebIDL debug target")?;
    let callback = v8::Local::<v8::Function>::try_from(callback).map_err(|_| "WebIDL debug callback must be a function")?;
    let context = Some(scope.get_current_context());
    if callback.get_creation_context(scope) != context { return Err("WebIDL debug callback must belong to this Realm"); }
    if target.get_creation_context(scope) != context { return Err("Unsupported WebIDL debug target"); }
    let member = find_target(scope, target).ok_or("Unsupported WebIDL debug target")?;
    let map = registry_for_install(scope).ok_or("WebIDL debug is unavailable in this Realm")?;
    let key = member.key(scope);
    if map.has(scope, key.into()) == Some(true) { return Err("WebIDL debug target already has an override"); }
    let token = v8::Object::new(scope);
    let private = private_key(scope, TOKEN).ok_or("Could not create WebIDL debug token")?;
    if token.set_private(scope, private, key.into()) != Some(true) { return Err("Could not create WebIDL debug token"); }
    let row = v8::Array::new_with_elements(scope, &[token.into(), callback.into(), target.into()]);
    map.set(scope, key.into(), row.into()).ok_or("Could not register WebIDL debug callback")?;
    let context = scope.get_current_context();
    if context.get_slot::<ActiveOverrides>().is_none() { context.set_slot(Rc::new(ActiveOverrides::new())); }
    context.get_slot::<ActiveOverrides>().expect("WebIDL active index is installed").0.borrow_mut().insert(member, v8::Global::new(scope, key));
    Ok(token)
}

/// 撤销当前注册表中与 `token` 身份相同的记录，旧 token 不影响后续注册。
pub fn restore<'s>(scope: &mut v8::PinScope<'s, '_>, token: v8::Local<'s, v8::Value>) -> bool {
    let Some(map) = registry(scope) else { return false; };
    let Some((key, _)) = active_registration(scope, map, token) else { return false; };
    if map.delete(scope, key) != Some(true) { return false; }
    let context = scope.get_current_context();
    if map.size() == 0 {
        context.remove_slot::<ActiveOverrides>();
    } else if let Some(active) = context.get_slot::<ActiveOverrides>() {
        active.0.borrow_mut().retain(|_, active_key| !v8::Local::new(scope, &*active_key).strict_equals(key));
    }
    true
}

/// 查找当前 Realm 的仍生效注册，返回精确的操作键和记录。旧 token、跨 Realm 或无效值返回 None。
fn active_registration<'s>(scope: &mut v8::PinScope<'s, '_>, map: v8::Local<'s, v8::Map>, token: v8::Local<'s, v8::Value>) -> Option<(v8::Local<'s, v8::Value>, v8::Local<'s, v8::Array>)> {
    let object = v8::Local::<v8::Object>::try_from(token).ok()?;
    let key = get_private_value(scope, object, TOKEN)?;
    let row = v8::Local::<v8::Array>::try_from(map.get(scope, key)?).ok()?;
    row.get_index(scope, 0)?.strict_equals(token).then_some((key, row))
}

/// 用当前 Realm 的有效 token 调用一次原入口。receiver、实参、异常和 Promise 沿用原生函数语义。
/// Err 表示 token 无效，Ok(None) 表示原调用已抛异常或终止，由 V8 传播。
pub fn call_original<'s>(scope: &mut v8::PinScope<'s, '_>, token: v8::Local<'s, v8::Value>, receiver: v8::Local<'s, v8::Value>, args: &[v8::Local<'s, v8::Value>]) -> Result<Option<v8::Local<'s, v8::Value>>, &'static str> {
    let map = registry(scope).ok_or("Invalid or inactive WebIDL debug token")?;
    let (key, row) = active_registration(scope, map, token).ok_or("Invalid or inactive WebIDL debug token")?;
    let target = row.get_index(scope, 2).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
        .ok_or("Could not find the registered WebIDL target")?;
    let forwarding = scope.get_slot::<Forwarding>().cloned().unwrap_or_else(|| {
        let state = Forwarding::default();
        scope.set_slot(state.clone());
        state
    });
    let next = ForwardedTarget { registry: v8::Global::new(scope, map), key: v8::Global::new(scope, key) };
    let previous = forwarding.0.replace(Some(next));
    let _restore = RestoreForwarding(&forwarding.0, previous);
    Ok(target.call(scope, receiver, args))
}

/// 原入口命中同一 Realm 和操作时消费一次绕行，原生副作用引起的嵌套调用仍可命中接管。
fn take_forwarding(scope: &v8::PinScope<'_, '_>, map: v8::Local<'_, v8::Map>, key: v8::Local<'_, v8::String>) -> bool {
    let Some(forwarding) = scope.get_slot::<Forwarding>() else { return false; };
    let mut slot = forwarding.0.borrow_mut();
    if slot.as_ref().is_some_and(|target| {
        v8::Local::new(scope, &target.registry).strict_equals(map.into()) && v8::Local::new(scope, &target.key).strict_equals(key.into())
    }) {
        slot.take();
        true
    } else {
        false
    }
}

/// 品牌通过才调用已注册的回调。已命中时，JS 抛错也由原生适配器传播，避免重复执行原逻辑。
pub fn dispatch<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s>, member: DebugMember) -> bool {
    if ACTIVE_OVERRIDE_REALMS.load(Ordering::Relaxed) == 0 { return false; }
    let Some(active) = scope.get_current_context().get_slot::<ActiveOverrides>() else { return false; };
    let Some(key) = active.0.borrow().get(&member).map(|key| v8::Local::new(scope, key)) else { return false; };
    let Some(map) = registry(scope) else { return false; };
    if take_forwarding(scope, map, key) { return false; }
    let Some(row) = map.get(scope, key.into()).and_then(|val| v8::Local::<v8::Array>::try_from(val).ok()) else { return false; };
    if args.this().get_creation_context(scope) != Some(scope.get_current_context()) { return false; }
    if member.bulk && !crate::bulk_receiver_ok(scope, args) {
        crate::__private::throw_illegal_invocation(scope);
        return true;
    }
    let Some(callback) = row.get_index(scope, 1).and_then(|val| v8::Local::<v8::Function>::try_from(val).ok()) else { return false; };
    let setter = [args.get(0)];
    let method;
    let values = match member.kind {
        1 => &[],
        2 => &setter[..],
        _ => { method = (0..args.length()).map(|index| args.get(index)).collect::<Vec<_>>(); &method[..] }
    };
    if let Some(result) = callback.call(scope, args.this().into(), values) && member.kind != 2 {
        if member.promise && !result.is_promise() {
            if let Some(resolver) = v8::PromiseResolver::new(scope) && resolver.resolve(scope, result).is_some() {
                rv.set(resolver.get_promise(scope).into());
            }
        } else {
            rv.set(result);
        }
    }
    true
}
