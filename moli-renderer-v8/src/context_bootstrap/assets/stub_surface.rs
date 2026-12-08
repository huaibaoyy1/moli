use super::super::specs::ConstructorSpec;
use crate::{context_bootstrap::events, util::throw_type_error, web_api_interfaces};
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::URLPattern, enumerable)]
struct UrlPatternStubDeclaration {
    #[webapi(accessor_property, getter = stub_getter)]
    protocol: (),
    #[webapi(accessor_property, getter = stub_getter)]
    username: (),
    #[webapi(accessor_property, getter = stub_getter)]
    password: (),
    #[webapi(accessor_property, getter = stub_getter)]
    hostname: (),
    #[webapi(accessor_property, getter = stub_getter)]
    port: (),
    #[webapi(accessor_property, getter = stub_getter)]
    pathname: (),
    #[webapi(accessor_property, getter = stub_getter)]
    search: (),
    #[webapi(accessor_property, getter = stub_getter)]
    hash: (),
    #[webapi(accessor_property = "hasRegExpGroups", getter = stub_getter)]
    has_reg_exp_groups: (),
    #[webapi(method, length = 0, callback = stub_method)]
    exec: (),
    #[webapi(method, length = 0, callback = stub_method)]
    test: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioSinkInfo, enumerable)]
struct AudioSinkInfoStubDeclaration {
    #[webapi(accessor_property = "type", getter = stub_getter)]
    type_: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamEvent, enumerable)]
struct MediaStreamEventStubDeclaration {
    #[webapi(accessor_property, getter = stub_getter)]
    stream: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PictureInPictureEvent, enumerable)]
struct PictureInPictureEventStubDeclaration {
    #[webapi(accessor_property = "pictureInPictureWindow", getter = stub_getter)]
    picture_in_picture_window: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::StylePropertyMap, enumerable)]
struct StylePropertyMapStubDeclaration {
    #[webapi(method, length = 1, callback = stub_method)]
    append: (),
    #[webapi(method, length = 0, callback = stub_method)]
    clear: (),
    #[webapi(method, length = 1, callback = stub_method)]
    delete: (),
    #[webapi(method, length = 1, callback = stub_method)]
    set: (),
}

/// 安装当前批次的 shape-only Web API 声明。
///
/// 参数：`scope` 为当前 V8 作用域；`template` 为接口模板；`spec` 为构造器元数据。
/// 返回值：无，成员直接写入模板。
/// 异常：声明层由 V8 负责记录模板安装失败；本函数不执行宿主业务。
/// 注意事项：只处理明确登记的缺失接口，不覆盖已有 installer 的成员。
pub(super) fn install_stub_surface_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    spec: ConstructorSpec,
) {
    let prototype = template.prototype_template(scope);
    match spec.interface.name() {
        "URLPattern" => UrlPatternStubDeclaration::initialize_prototype_template(scope, prototype),
        "AudioSinkInfo" => {
            AudioSinkInfoStubDeclaration::initialize_prototype_template(scope, prototype)
        }
        "MediaStreamEvent" => {
            MediaStreamEventStubDeclaration::initialize_prototype_template(scope, prototype)
        }
        "PictureInPictureEvent" => {
            PictureInPictureEventStubDeclaration::initialize_prototype_template(scope, prototype)
        }
        "StylePropertyMap" => {
            StylePropertyMapStubDeclaration::initialize_prototype_template(scope, prototype)
        }
        _ => {}
    }
}

/// 构造可公开创建的 URLPattern 空实现实例。
///
/// 参数：`scope`、`args`、`rv` 分别为 V8 作用域、构造参数和返回值。
/// 返回值：通过 `rv` 返回带 URLPattern native identity 的 `this`。
/// 异常：非构造调用抛出 TypeError。
/// 注意事项：当前只建立身份和原型，不解析 pattern 输入。
pub(super) fn url_pattern_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !args.is_construct_call() {
        throw_type_error(scope, "Constructor requires the 'new' operator.");
        return;
    }
    rv.set(args.this().into());
}

/// 构造事件型空实现实例，并保留 Event 的 backing/wrapper 生命周期。
///
/// 参数：`scope`、`args`、`rv` 分别为 V8 作用域、构造参数和返回值；`interface`
/// 为目标接口；`required_args` 为最少参数数量；`name` 为浏览器错误上下文。
/// 返回值：通过 `rv` 返回带 native identity 的事件 wrapper。
/// 异常：缺少参数或非构造调用抛出 TypeError。
/// 注意事项：当前不解析接口专属初始化字典，只保证可构造和 receiver 身份。
fn event_stub_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    interface: moli_webapi_declare::WebApiInterfaceDescriptor,
    required_args: i32,
    name: &'static str,
) {
    if !args.is_construct_call() {
        crate::util::throw_type_error(scope, &format!("Failed to construct '{name}': Please use the 'new' operator."));
        return;
    }
    if args.length() < required_args {
        crate::util::throw_type_error(scope, &format!("Failed to construct '{name}': {required_args} arguments required."));
        return;
    }
    let Some(event_type) = events::event_type_argument(scope, &args, name) else {
        return;
    };
    let event = events::new_event_state(scope);
    events::initialize_event_object_with_type(scope, event, event_type, false, false);
    if interface.initialize(scope, event).is_err() {
        crate::util::throw_type_error(scope, &format!("Failed to construct '{name}'."));
        return;
    }
    if events::initialize_event_wrapper(scope, args.this(), event).is_some() {
        rv.set(args.this().into());
    }
}

/// 构造 MediaStreamEvent 空实现实例。
pub(super) fn media_stream_event_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    event_stub_constructor_callback(
        scope,
        args,
        rv,
        web_api_interfaces::MediaStreamEvent::DESCRIPTOR,
        1,
        "MediaStreamEvent",
    );
}

/// 构造 PictureInPictureEvent 空实现实例。
pub(super) fn picture_in_picture_event_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    event_stub_constructor_callback(
        scope,
        args,
        rv,
        web_api_interfaces::PictureInPictureEvent::DESCRIPTOR,
        2,
        "PictureInPictureEvent",
    );
}

/// 构造 MediaStreamEvent 的函数模板。
pub(super) fn build_media_stream_event_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
) -> v8::Local<'s, v8::FunctionTemplate> {
    v8::FunctionTemplate::builder(media_stream_event_constructor_callback)
        .length(1)
        .build(scope)
}

/// 构造 PictureInPictureEvent 的函数模板。
pub(super) fn build_picture_in_picture_event_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
) -> v8::Local<'s, v8::FunctionTemplate> {
    v8::FunctionTemplate::builder(picture_in_picture_event_constructor_callback)
        .length(2)
        .build(scope)
}

/// 提供尚未实现的 WebIDL getter 形状。
///
/// 参数：`scope`、`args`、`rv` 分别为 V8 作用域、调用参数和返回值。
/// 返回值：通过 `rv` 返回 `undefined`。
/// 异常：非法 receiver 在 derive 生成的 wrapper 中先被拒绝。
/// 注意事项：这里只补齐 API 形状，不读取或改变宿主状态。
fn stub_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set(v8::undefined(scope).into());
}

/// 提供尚未实现的 WebIDL method 形状。
///
/// 参数：`scope`、`args`、`rv` 分别为 V8 作用域、调用参数和返回值。
/// 返回值：通过 `rv` 返回 `undefined`。
/// 异常：非法 receiver 在 derive 生成的 wrapper 中先被拒绝。
/// 注意事项：参数暂不转换，后续实现业务语义时必须保留 receiver 先行检查。
fn stub_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set(v8::undefined(scope).into());
}
