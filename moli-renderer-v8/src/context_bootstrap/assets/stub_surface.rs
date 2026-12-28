use super::super::specs::ConstructorSpec;
use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioSinkInfo, enumerable)]
struct AudioSinkInfoStubDeclaration {
    #[webapi(accessor_property = "type", getter = crate::context_bootstrap::web_audio_runtime::sink_type_getter)]
    type_: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaStreamEvent, enumerable)]
struct MediaStreamEventStubDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaStreamEvent"))]
    stream: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PictureInPictureEvent, enumerable)]
struct PictureInPictureEventStubDeclaration {
    #[webapi(accessor_property = "pictureInPictureWindow", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "PictureInPictureEvent"))]
    picture_in_picture_window: (),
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
        "URLPattern" => crate::context_bootstrap::url_pattern::initialize_prototype(scope, prototype),
        "AudioSinkInfo" => {
            AudioSinkInfoStubDeclaration::initialize_prototype_template(scope, prototype)
        }
        "MediaStreamEvent" => {
            MediaStreamEventStubDeclaration::initialize_prototype_template(scope, prototype)
        }
        "PictureInPictureEvent" => {
            PictureInPictureEventStubDeclaration::initialize_prototype_template(scope, prototype)
        }
        _ => {}
    }
}

/// 构造 `MediaStreamEvent` 与 `PictureInPictureEvent`；`name` 为接口名，参数错误按 Chrome 抛 TypeError。
fn construct_event<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s, v8::Value>, name: &'static str) {
    if moli_webapi_declare::throw_constructor_misuse(scope, args, name) { return; }
    crate::context_bootstrap::constructors::data_objects::construct(scope, args, rv, name);
}

fn media_stream_event_constructor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    construct_event(scope, &args, &mut rv, "MediaStreamEvent");
}

fn picture_in_picture_event_constructor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    construct_event(scope, &args, &mut rv, "PictureInPictureEvent");
}

/// `MediaStreamEvent` 的函数模板。
pub(super) fn build_media_stream_event_template<'s>(scope: &mut v8::PinScope<'s, '_, ()>) -> v8::Local<'s, v8::FunctionTemplate> {
    v8::FunctionTemplate::builder(media_stream_event_constructor_callback).length(1).build(scope)
}

/// `PictureInPictureEvent` 的函数模板。
pub(super) fn build_picture_in_picture_event_template<'s>(scope: &mut v8::PinScope<'s, '_, ()>) -> v8::Local<'s, v8::FunctionTemplate> {
    v8::FunctionTemplate::builder(picture_in_picture_event_constructor_callback).length(2).build(scope)
}
