//! Fixed-shape plumbing shared by the Date and Intl wrappers. Only V8's
//! Proxy trap envelope and our private callback data are decoded here. The
//! page's argument values and options must still be interpreted by V8, not
//! eagerly converted as WebIDL strings, numbers, sequences or dictionaries.

use crate::util::v8str;
use crate::webidl;

#[derive(webidl::WebIdlArgs)]
pub(super) struct ConstructorApplyArgs<'s> {
    #[webidl(required)]
    pub target: v8::Local<'s, v8::Value>,
    #[webidl(required)]
    pub receiver: v8::Local<'s, v8::Value>,
    #[webidl(required)]
    pub arguments: v8::Local<'s, v8::Array>,
}

#[derive(webidl::WebIdlArgs)]
pub(super) struct ConstructorConstructArgs<'s> {
    #[webidl(required)]
    pub target: v8::Local<'s, v8::Value>,
    #[webidl(required)]
    pub arguments: v8::Local<'s, v8::Array>,
    #[webidl(required)]
    pub new_target: v8::Local<'s, v8::Value>,
}

#[derive(webidl::WebIdlDictionary)]
pub(super) struct ReflectIntrinsics<'s> {
    #[webidl(required)]
    pub apply: v8::Local<'s, v8::Function>,
    #[webidl(required)]
    pub construct: v8::Local<'s, v8::Function>,
}

impl<'s> ReflectIntrinsics<'s> {
    pub fn from_global(
        scope: &mut v8::PinScope<'s, '_>,
        global: v8::Local<'s, v8::Object>,
    ) -> Option<Self> {
        let reflect = global.get(scope, v8str(scope, "Reflect").into())?;
        let reflect = v8::Local::<v8::Object>::try_from(reflect).ok()?;
        webidl::parse_dictionary_object(scope, reflect).ok()
    }
}

pub(super) fn callback_data<'s, T: webidl::WebIdlDictionary<'s>>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Value>,
) -> Option<T> {
    // These objects are built by our declarations, retained only in native
    // callback data and never published to page JavaScript. Named own fields
    // replace positional arrays without introducing page-visible coercions.
    let object = v8::Local::<v8::Object>::try_from(data).ok()?;
    webidl::parse_dictionary_object(scope, object).ok()
}

#[derive(Clone, Copy, moli_webapi_declare::WebApiObject, webidl::WebIdlDictionary)]
#[webapi(plain, data_properties)]
struct NativeConstructorData<'s> {
    #[webidl(required)]
    target: v8::Local<'s, v8::Function>,
    #[webidl(required)]
    apply: v8::Local<'s, v8::Function>,
    #[webidl(required)]
    construct: v8::Local<'s, v8::Function>,
}

/// 用 Rust 原生函数顶替内建构造器 `holder[key]`，不使用页面可见的 Proxy。
///
/// 新函数的 name、length、`prototype`（不可写/不可枚举/不可配置，指向原原型对象）与原生一致，
/// 其余自有静态属性按原顺序和原特性复制，`prototype.constructor` 改指新函数，所以
/// `Function.prototype.toString`、描述符、`Reflect.ownKeys` 顺序、instanceof 和子类化都与原生相同。
/// 调用时按是否带 new 分派给 `handler.apply(target, this, args)` 或
/// `handler.construct(target, args, newTarget)`，两者沿用原 Proxy trap 的签名。
/// 参数：`holder` 为挂载对象（global 或 Intl），`original` 为原内建构造器，`prototype` 为其原型。
/// 错误：handler 缺方法或 V8 建函数/定义属性失败；调用方须在作者脚本执行前调用。
/// 已知差异：以 Proxy 作 newTarget 构造时，V8 为 API 函数预分配接收者会多读一次 `prototype`。
pub(super) fn replace_constructor_natively<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
    key: v8::Local<'s, v8::String>,
    original: v8::Local<'s, v8::Function>,
    prototype: v8::Local<'s, v8::Object>,
    handler: v8::Local<'s, v8::Object>,
) -> anyhow::Result<()> {
    let apply = handler_method(scope, handler, "apply")?;
    let construct = handler_method(scope, handler, "construct")?;
    let data = NativeConstructorData::new(original, apply, construct).bind(scope)?;
    let length = original.get(scope, v8str(scope, "length").into()).and_then(|value| value.int32_value(scope)).unwrap_or(0);
    let function = v8::Function::builder(native_constructor_callback).data(data.into()).length(length).build(scope).ok_or_else(|| anyhow::anyhow!("failed to create native constructor"))?;
    if let Ok(name) = v8::Local::<v8::String>::try_from(original.get_name(scope)) { function.set_name(name); }
    let prototype_key = v8str(scope, "prototype");
    let fixed = v8::PropertyAttribute::READ_ONLY | v8::PropertyAttribute::DONT_ENUM | v8::PropertyAttribute::DONT_DELETE;
    anyhow::ensure!(function.define_own_property(scope, prototype_key.into(), prototype.into(), fixed) == Some(true), "failed to define constructor prototype");
    let names = original
        .get_own_property_names(scope, v8::GetPropertyNamesArgs { mode: v8::KeyCollectionMode::OwnOnly, property_filter: v8::PropertyFilter::ALL_PROPERTIES, index_filter: v8::IndexFilter::IncludeIndices, key_conversion: v8::KeyConversionMode::KeepNumbers })
        .ok_or_else(|| anyhow::anyhow!("failed to list constructor statics"))?;
    for index in 0..names.length() {
        let Some(name) = names.get_index(scope, index) else { continue; };
        if ["length", "name", "prototype"].iter().any(|skip| name.strict_equals(v8str(scope, skip).into())) { continue; }
        let Ok(property) = v8::Local::<v8::Name>::try_from(name) else { continue; };
        let (Some(value), Some(attributes)) = (original.get(scope, name), original.get_property_attributes(scope, name)) else { continue; };
        anyhow::ensure!(function.define_own_property(scope, property, value, attributes) == Some(true), "failed to copy constructor static");
    }
    let _ = holder.set(scope, key.into(), function.into());
    let _ = prototype.set(scope, v8str(scope, "constructor").into(), function.into());
    Ok(())
}

/// 读取处理器对象上的方法；处理器是我们自己建的内部对象，不会触发页面 getter。
fn handler_method<'s>(scope: &mut v8::PinScope<'s, '_>, handler: v8::Local<'s, v8::Object>, name: &'static str) -> anyhow::Result<v8::Local<'s, v8::Function>> {
    handler.get(scope, v8str(scope, name).into()).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()).ok_or_else(|| anyhow::anyhow!("missing constructor handler {name}"))
}

/// 原生构造器入口：把实参打包成数组，按调用方式交给 apply/construct 处理器。
fn native_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(data) = callback_data::<NativeConstructorData>(scope, args.data()) else { return; };
    let values = (0..args.length()).map(|index| args.get(index)).collect::<Vec<_>>();
    let arguments = v8::Array::new_with_elements(scope, &values);
    let receiver = v8::undefined(scope).into();
    let new_target = args.new_target();
    let result = if new_target.is_undefined() {
        crate::util::call_script_visible_function(scope, data.apply, receiver, &[data.target.into(), args.this().into(), arguments.into()], "invoke built-in constructor as a function")
    } else {
        crate::util::call_script_visible_function(scope, data.construct, receiver, &[data.target.into(), arguments.into(), new_target], "construct built-in object")
    };
    if let Some(result) = result { rv.set(result); }
}
