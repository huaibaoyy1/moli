pub use crate::callback::{
    invoke_promise_callback, invoke_traced_web_api_callback, invoke_web_api_constructor, throw_illegal_invocation, throw_missing_arguments,
    throw_promise_illegal_invocation,
};
#[cfg(debug_assertions)]
pub use crate::trace::{capture as webidl_trace_capture, finish as webidl_trace_finish, set_error_text as set_webidl_error_text, route as webidl_trace_route};
pub use moli_v8_util::{global_constructor_prototype, new_null_prototype_object, v8_string, v8str};

/// Complete description of one function installed by
/// `WebApiFunctionTemplate`.
///
/// The derive maps each Rust callback to V8's raw callback type at the call
/// site. Keeping that raw pointer in this short-lived value lets the shared
/// installers avoid monomorphization without adding a callback trampoline or
/// persistent callback data.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateMember<'s> {
    pub callback: v8::FunctionCallback,
    pub length: i32,
    pub data: Option<v8::Local<'s, v8::Value>>,
    pub class_name: Option<v8::Local<'s, v8::String>>,
    /// 所属接口名，用于给未带前缀的 DOMException 补上“Failed to execute …”。
    pub interface: &'static str,
    pub debug: Option<crate::debug::DebugMember>,
}

/// V8 `ExceptionContext` 的取值：操作、读属性、写属性。
const OPERATION: u32 = 2;
const ATTRIBUTE_GET: u32 = 3;
const ATTRIBUTE_SET: u32 = 4;

/// 按成员描述构建函数模板，并在带调试元数据时弱引用登记供 WebIDL 接管反查。
///
/// scope 需可变：登记弱句柄要求 `&mut Isolate`。`property_key` 是安装到的属性键，`context` 是上面的成员种类。
/// 返回新模板，无错误；不进入 JS。
#[inline(always)]
fn build_function_template_member<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    member: FunctionTemplateMember<'s>,
    property_key: v8::Local<'s, v8::Name>,
    context: u32,
) -> v8::Local<'s, v8::FunctionTemplate> {
    let builder = v8::FunctionTemplate::builder_raw(member.callback)
        .length(member.length)
        .constructor_behavior(v8::ConstructorBehavior::Throw);
    let function = match member.data {
        Some(data) => builder.data(data).build(scope),
        None => builder.build(scope),
    };
    // 方法的函数名由属性键决定，这里的 class name 只供异常传播通知读取。
    if let Some(class_name) = member.class_name.or_else(|| v8::Local::<v8::String>::try_from(property_key).ok()) {
        function.set_class_name(class_name);
    }
    function.set_interface_context(v8str(scope, member.interface), context);
    if let Some(debug) = member.debug { crate::debug::remember_template(scope, debug, function); }
    function
}

/// 为 `WebApiObject` 声明创建带报错接口名的函数。
///
/// `interface`/`member` 是文案中的接口与成员名，`context` 为 V8 `ExceptionContext` 取值，`data` 为回调数据。
/// 返回当前 realm 的函数；V8 无法实例化时返回 None。函数由 realm 缓存，只供每个 realm 安装一次的声明使用。
#[inline(never)]
pub fn build_contextual_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback: v8::FunctionCallback,
    length: i32,
    data: Option<v8::Local<'s, v8::Value>>,
    interface: &str,
    member: &str,
    context: u32,
) -> Option<v8::Local<'s, v8::Function>> {
    let builder = v8::FunctionTemplate::builder_raw(callback).length(length).constructor_behavior(v8::ConstructorBehavior::Throw);
    let template = match data { Some(data) => builder.data(data).build(scope), None => builder.build(scope) };
    template.set_class_name(v8_string(scope, member)?);
    template.set_interface_context(v8_string(scope, interface)?, context);
    template.get_function(scope)
}

/// Builds and installs a method declared by `WebApiFunctionTemplate`.
#[doc(hidden)]
#[inline(never)]
pub fn install_function_template_method<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    target: v8::Local<'s, v8::ObjectTemplate>,
    property_key: v8::Local<'s, v8::Name>,
    member: FunctionTemplateMember<'s>,
    attributes: v8::PropertyAttribute,
) -> v8::Local<'s, v8::FunctionTemplate> {
    let function = build_function_template_member(scope, member, property_key, OPERATION);
    target.set_with_attr(property_key, function.into(), attributes);
    function
}

/// Builds and installs a static method declared by
/// `WebApiFunctionTemplate`.
#[doc(hidden)]
#[inline(never)]
pub fn install_function_template_static_method<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    target: v8::Local<'s, v8::FunctionTemplate>,
    property_key: v8::Local<'s, v8::Name>,
    member: FunctionTemplateMember<'s>,
    attributes: v8::PropertyAttribute,
) -> v8::Local<'s, v8::FunctionTemplate> {
    let function = build_function_template_member(scope, member, property_key, OPERATION);
    target.set_with_attr(property_key, function.into(), attributes);
    function
}

/// Builds and installs an accessor declared by `WebApiFunctionTemplate`.
#[doc(hidden)]
#[inline(never)]
pub fn install_function_template_accessor<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    target: v8::Local<'s, v8::ObjectTemplate>,
    property_key: v8::Local<'s, v8::Name>,
    getter: FunctionTemplateMember<'s>,
    setter: Option<FunctionTemplateMember<'s>>,
    attributes: v8::PropertyAttribute,
) {
    let getter = build_function_template_member(scope, getter, property_key, ATTRIBUTE_GET);
    let setter = setter.map(|setter| build_function_template_member(scope, setter, property_key, ATTRIBUTE_SET));
    target.set_accessor_property(property_key, Some(getter), setter, attributes);
}
