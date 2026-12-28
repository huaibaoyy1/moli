use crate::{context_bootstrap::{ensure_intrinsic_interface_prototype, window_receiver::is_window_receiver}, util::{get_private_value, set_private_value, throw_type_error, v8str}, web_api_interfaces};
use crate::context_bootstrap::shared::throw_error;
use anyhow::{Result, anyhow};
use moli_webapi_declare::{WebApiObject, v8};

const NAMES: &[&str] = &["locationbar", "menubar", "personalbar", "scrollbars", "statusbar", "toolbar"];
const CACHE: &str = "__moliWindowBarProps";
const OWNER: &str = "__moliBarPropOwner";

#[derive(Default, WebApiObject)]
#[webapi(plain, enumerable)]
struct WindowBarPropsDeclaration {
    #[webapi(accessor_property, getter = bar_getter, setter = bar_setter, data = v8::Integer::new(scope, 0))]
    locationbar: (),
    #[webapi(accessor_property, getter = bar_getter, setter = bar_setter, data = v8::Integer::new(scope, 1))]
    menubar: (),
    #[webapi(accessor_property, getter = bar_getter, setter = bar_setter, data = v8::Integer::new(scope, 2))]
    personalbar: (),
    #[webapi(accessor_property, getter = bar_getter, setter = bar_setter, data = v8::Integer::new(scope, 3))]
    scrollbars: (),
    #[webapi(accessor_property, getter = bar_getter, setter = bar_setter, data = v8::Integer::new(scope, 4))]
    statusbar: (),
    #[webapi(accessor_property, getter = bar_getter, setter = bar_setter, data = v8::Integer::new(scope, 5))]
    toolbar: (),
}

/// 安装六个Window BarProp访问器；scope/global须属于目标Realm，返回安装结果，V8失败报错；不提前创建对象，不改变全局成员顺序。
pub(in crate::context_bootstrap) fn install_window_bar_props<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) -> Result<()> {
    WindowBarPropsDeclaration::default().initialize(scope, global).map_err(|e| anyhow!(e.to_string()))
}

/// 在Window创建Realm缓存六个独立原生对象；window为合法receiver，返回私有数组，分配/品牌失败报错；缓存不暴露到页面属性。
fn bars_in_realm<'s>(scope: &mut v8::PinScope<'s, '_>, window: v8::Local<'s, v8::Object>) -> Result<v8::Local<'s, v8::Object>> {
    if let Some(value) = get_private_value(scope, window, CACHE).and_then(|v| v8::Local::<v8::Object>::try_from(v).ok()) { return Ok(value); }
    let prototype = ensure_intrinsic_interface_prototype(scope, "BarProp")?;
    let array = v8::Array::new(scope, NAMES.len() as i32);
    for index in 0..NAMES.len() {
        let bar = v8::Object::new(scope);
        if bar.set_prototype(scope, prototype.into()) != Some(true) { return Err(anyhow!("failed to set BarProp prototype")); }
        web_api_interfaces::BarProp::DESCRIPTOR.initialize(scope, bar).map_err(|e| anyhow!(e.to_string()))?;
        set_private_value(scope, bar, OWNER, window.into());
        if array.set_own_index(scope, index as u32, bar.into()) != Some(true) { return Err(anyhow!("failed to cache BarProp")); }
    }
    set_private_value(scope, window, CACHE, array.into());
    Ok(array.into())
}

/// 读取所属Window的缓存BarProp；args携带成员索引，rv返回目标Realm原生对象；非法receiver/分配失败抛错，跨Realm按receiver进入。
fn bar_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let window = args.this();
    if !is_window_receiver(scope, window) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(index) = args.data().uint32_value(scope).filter(|i| (*i as usize) < NAMES.len()) else { return; };
    let Some(context) = window.get_creation_context(scope) else { return; };
    let target_scope = &mut v8::ContextScope::new(scope, context);
    match bars_in_realm(target_scope, window) {
        Ok(bars) => { if let Some(bar) = bars.get_index(target_scope, index) { rv.set(bar); } }
        Err(e) => throw_error(target_scope, &e.to_string()),
    }
}

/// 按Replaceable语义覆盖Window自有属性；args为合法Window/成员索引/原值，返回空，非法receiver抛TypeError；不可配置时保持原值，不转换赋值对象。
fn bar_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !is_window_receiver(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(name) = args.data().uint32_value(scope).and_then(|i| NAMES.get(i as usize)) else { return; };
    let _ = args.this().define_own_property(scope, v8str(scope, name).into(), args.get(0), v8::PropertyAttribute::NONE);
}

/// 读取原生owner可见性；args为BarProp实例，rv返回活跃非popup窗口的状态，非法品牌抛TypeError；脱离iframe或关闭窗口返回false。
pub(in crate::context_bootstrap) fn bar_prop_visible_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::BarProp::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(window) = get_private_value(scope, args.this(), OWNER).and_then(|v| v8::Local::<v8::Object>::try_from(v).ok()) else { rv.set_bool(false); return; };
    let Some(host) = super::helpers::window_host_ptr(scope, window) else { rv.set_bool(false); return; };
    let host = unsafe { &*host };
    let visible = match crate::native_bridge::lightweight_popup_id_from_window(scope, window) {
        Some(id) => host.lightweight_popup_bars_visible(id),
        None => super::helpers::window_current_dispatch_scope(scope, window, host).is_some() && host.auxiliary_window().is_none_or(|window| !window.is_popup()),
    };
    rv.set_bool(visible);
}
