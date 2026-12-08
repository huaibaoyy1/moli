mod interfaces;
use super::objects::{build_webgl_debug_renderer_info_object, build_webgl_lose_context_object};
use super::*;
use crate::web_api_interfaces;
use crate::{
    util::{callback_data_item, get_private_value, set_private_value, v8_string, v8str},
    webidl,
};
pub(super) use interfaces::install_value_template_bindings;
use moli_webapi_declare::{WebApiObject, WebApiValue};

const WEBGL_VIEWPORT_SLOT: &str = "__moliWebGlViewport";
const WEBGL_ERROR_SLOT: &str = "__moliWebGlError";
const WEBGL_VIEWPORT: u32 = 0x0BA2;
const WEBGL_INVALID_VALUE: u32 = 0x0501;
const WEBGL_INVALID_ENUM: u32 = 0x0500;
const WEBGL_MAX_VIEWPORT_DIMS: [i32; 2] = [8192, 8192];
const WEBGL2_DRAWING_BUFFER_COLOR_SPACE_SLOT: &str = "__moliWebGl2DrawingBufferColorSpace";
const WEBGL2_UNPACK_COLOR_SPACE_SLOT: &str = "__moliWebGl2UnpackColorSpace";
const WEBGL_ANISOTROPY_PROTOTYPE_SLOT: &str = "__moliWebGlAnisotropyPrototype";
const WEBGL_ANISOTROPY_EXTENSION_SLOT: &str = "__moliWebGlAnisotropyExtension";
const WEBGL2_COLOR_SPACE_SLOTS: &[&str] = &[
    WEBGL2_DRAWING_BUFFER_COLOR_SPACE_SLOT,
    WEBGL2_UNPACK_COLOR_SPACE_SLOT,
];

/// 从context私有owner slot读取WebGL的canvas属性。
///
/// 参数为当前V8作用域、getter回调参数和返回槽；合法context返回其HTMLCanvasElement或OffscreenCanvas owner，缺失时返回`null`。非WebGL1/2 receiver抛`TypeError`；调用注意事项：所有权留在原生私有槽，不写入实例字段。
pub(crate) fn webgl_canvas_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::WebGLRenderingContext::is_instance(scope, args.this())
        && !web_api_interfaces::WebGL2RenderingContext::is_instance(scope, args.this())
    {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(canvas) = super::backing_store::canvas_owner_from_context(scope, args.this()) {
        rv.set(canvas.into());
    } else {
        rv.set(v8::null(scope).into());
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, strum::EnumString)]
enum WebGlExtension {
    #[strum(serialize = "WEBGL_debug_renderer_info")]
    DebugRendererInfo,
    #[strum(serialize = "WEBGL_lose_context")]
    LoseContext,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WebGLRenderingContext.getExtension")]
struct WebGlGetExtensionArgs {
    #[webidl(required)]
    name: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WebGLRenderingContext.getParameter")]
struct WebGlGetParameterArgs {
    #[webidl(required)]
    pname: u32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WebGLRenderingContext.getShaderPrecisionFormat")]
struct WebGlShaderPrecisionArgs {
    #[webidl(required)]
    shader_type: u32,
    #[webidl(required)]
    precision_type: u32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WebGL2RenderingContext.getShaderPrecisionFormat")]
struct WebGl2ShaderPrecisionArgs {
    #[webidl(required)]
    shader_type: u32,
    #[webidl(required)]
    precision_type: u32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WebGLRenderingContext.viewport")]
struct WebGlViewportArgs {
    #[webidl(required)]
    x: i32,
    #[webidl(required)]
    y: i32,
    #[webidl(required)]
    width: i32,
    #[webidl(required)]
    height: i32,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WebGlContextStateDeclaration<'s> {
    #[webapi(slot = WEBGL_VIEWPORT_SLOT)]
    viewport: v8::Local<'s, v8::Array>,
    #[webapi(slot = WEBGL_ERROR_SLOT)]
    error: u32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WebGL2RenderingContext.getExtension")]
struct WebGl2GetExtensionArgs {
    #[webidl(required)]
    name: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WebGL2RenderingContext.getParameter")]
struct WebGl2GetParameterArgs {
    #[webidl(required)]
    pname: u32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WebGL2RenderingContext.getInternalformatParameter")]
struct WebGl2GetInternalformatParameterArgs {
    #[webidl(required)]
    target: u32,
    #[webidl(required)]
    internalformat: u32,
    #[webidl(required)]
    pname: u32,
}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::WebGLBuffer,
    fallback_to_string_tag = "WebGLBuffer"
)]
struct WebGlBufferHandleDeclaration {}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::WebGLProgram,
    fallback_to_string_tag = "WebGLProgram"
)]
struct WebGlProgramHandleDeclaration {}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::WebGLShader,
    fallback_to_string_tag = "WebGLShader"
)]
struct WebGlShaderHandleDeclaration {}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::WebGLUniformLocation,
    fallback_to_string_tag = "WebGLUniformLocation"
)]
struct WebGlUniformLocationHandleDeclaration {}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::WebGLFramebuffer,
    fallback_to_string_tag = "WebGLFramebuffer"
)]
struct WebGlFramebufferHandleDeclaration {}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::WebGLRenderbuffer,
    fallback_to_string_tag = "WebGLRenderbuffer"
)]
struct WebGlRenderbufferHandleDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::WebGL2RenderingContext)]
struct WebGl2ContextObjectDeclaration {
    #[webapi(slot = WEBGL2_DRAWING_BUFFER_COLOR_SPACE_SLOT)]
    drawing_buffer_color_space: String,
    #[webapi(slot = WEBGL2_UNPACK_COLOR_SPACE_SLOT)]
    unpack_color_space: String,
}

const WEBGL2_SUPPORTED_EXTENSIONS: &[&str] = &[
    "EXT_color_buffer_float",
    "EXT_color_buffer_half_float",
    "WEBGL_lose_context",
];

fn webgl_array_value<'s, T>(
    scope: &mut v8::PinScope<'s, '_>,
    values: &[T],
) -> Option<v8::Local<'s, v8::Value>>
where
    T: WebApiValue<'s>,
{
    values.to_v8_value(scope)
}

/// 返回WebGL1扩展名；参数为V8调用和返回槽，无Rust返回值；非法或WebGL2 receiver抛TypeError，合法对象按当前Realm配置读取，不以跨版本分流放宽品牌。
pub(crate) fn webgl_get_supported_extensions_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::WebGLRenderingContext::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(realm) = args.this().get_creation_context(scope) else { rv.set_null(); return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    if let Some(value) = webgl_profile_extensions(scope, args.this(), false) {
        if value.is_array() {
            rv.set(value);
            return;
        }
    }
    let value = webgl_array_value(scope, WEBGL_SUPPORTED_EXTENSIONS)
        .unwrap_or_else(|| v8::Array::new(scope, 0).into());
    rv.set(value);
}

/// 返回WebGL2扩展名；参数为V8调用和返回槽，无Rust返回值；非法或WebGL1 receiver抛TypeError，合法对象保留自身接口合同。
pub(crate) fn webgl2_get_supported_extensions_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::WebGL2RenderingContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(realm) = args.this().get_creation_context(scope) else { rv.set_null(); return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    if let Some(value) = webgl_profile_extensions(scope, args.this(), true) {
        if value.is_array() {
            rv.set(value);
            return;
        }
    }
    let value = webgl_array_value(scope, WEBGL2_SUPPORTED_EXTENSIONS)
        .unwrap_or_else(|| v8::Array::new(scope, 0).into());
    rv.set(value);
}

/// 获取已准许的WebGL1扩展；参数为V8调用和返回槽，无Rust返回值；非法receiver/参数转换抛TypeError，不支持返回null，实例缓存留在合法context私有槽。
pub(crate) fn webgl_get_extension_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WebGLRenderingContext::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<WebGlGetExtensionArgs>(scope, &args) else {
        rv.set_undefined();
        return;
    };
    let Some(realm) = args.this().get_creation_context(scope) else { rv.set_null(); return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    if webgl_profile_has_extension(scope, args.this(), parsed.name.as_str(), false) {
        let value = if parsed.name == "WEBGL_debug_renderer_info" {
            build_webgl_debug_renderer_info_object(scope)
        } else if parsed.name == "WEBGL_lose_context" {
            build_webgl_lose_context_object(scope)
        } else {
            build_webgl_extension_object(scope, args.this(), &parsed.name)
        };
        rv.set(
            value
                .map(Into::into)
                .unwrap_or_else(|| v8::null(scope).into()),
        );
        return;
    }
    if webgl_profile_extensions(scope, args.this(), false).is_some_and(|value| value.is_array()) {
        rv.set_null();
        return;
    }
    let value = match parsed.name.parse::<WebGlExtension>() {
        Ok(WebGlExtension::DebugRendererInfo) => build_webgl_debug_renderer_info_object(scope),
        Ok(WebGlExtension::LoseContext) => build_webgl_lose_context_object(scope),
        Err(_) if parsed.name == "EXT_texture_filter_anisotropic" => build_webgl_anisotropy_extension(scope, args.this()),
        Err(_) => None,
    }
    .map(Into::into)
    .unwrap_or_else(|| v8::null(scope).into());
    rv.set(value);
}

/// 获取已准许的WebGL2扩展；参数为V8调用和返回槽，无Rust返回值；非法receiver/参数转换抛TypeError，不支持返回null，禁止借用WebGL1对象。
pub(crate) fn webgl2_get_extension_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WebGL2RenderingContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(parsed) = webidl::parse_args::<WebGl2GetExtensionArgs>(scope, &args) else {
        rv.set_undefined();
        return;
    };
    let Some(realm) = args.this().get_creation_context(scope) else { rv.set_null(); return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    if webgl_profile_has_extension(scope, args.this(), parsed.name.as_str(), true) {
        let value = if parsed.name == "WEBGL_debug_renderer_info" {
            build_webgl_debug_renderer_info_object(scope)
        } else if parsed.name == "WEBGL_lose_context" {
            build_webgl_lose_context_object(scope)
        } else {
            build_webgl_extension_object(scope, args.this(), &parsed.name)
        };
        rv.set(
            value
                .map(Into::into)
                .unwrap_or_else(|| v8::null(scope).into()),
        );
        return;
    }
    if webgl_profile_extensions(scope, args.this(), true).is_some_and(|value| value.is_array()) {
        rv.set_null();
        return;
    }
    let value = match parsed.name.as_str() {
        "WEBGL_lose_context" => build_webgl_lose_context_object(scope),
        "EXT_color_buffer_float" | "EXT_color_buffer_half_float" | "EXT_texture_filter_anisotropic" => {
            build_webgl_extension_object(scope, args.this(), &parsed.name)
        }
        _ => None,
    }
    .map(Into::into)
    .unwrap_or_else(|| v8::null(scope).into());
    rv.set(value);
}

/// 创建已准许的扩展对象；参数为作用域、合法context及扩展名，返回对象或V8分配失败None；各向异性扩展保留真实原型/实例身份，不创建公开构造器。
fn build_webgl_extension_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    if name == "EXT_texture_filter_anisotropic" { return build_webgl_anisotropy_extension(scope, context); }
    let object = v8::Object::new(scope);
    let name = v8_string(scope, name)?;
    object
        .define_own_property(
            scope,
            v8::Symbol::get_to_string_tag(scope).into(),
            name.into(),
            v8::PropertyAttribute::DONT_ENUM | v8::PropertyAttribute::READ_ONLY,
        )
        .filter(|defined| *defined)
        .map(|_| object)
}

#[derive(WebApiObject)]
#[webapi(plain, enumerable)]
struct WebGlAnisotropyPrototypeDeclaration {
    #[webapi(constant = "TEXTURE_MAX_ANISOTROPY_EXT", value = 0x84FEu32)]
    texture_max_anisotropy: (),
    #[webapi(constant = "MAX_TEXTURE_MAX_ANISOTROPY_EXT", value = 0x84FFu32)]
    max_texture_max_anisotropy: (),
    #[webapi(to_string_tag, readonly)]
    tag: &'static str,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::EXTTextureFilterAnisotropic, no_dynamic_constructor)]
struct WebGlAnisotropyExtensionDeclaration<'s> {
    #[webapi(prototype)]
    prototype: v8::Local<'s, v8::Object>,
}

/// 创建各向异性扩展；参数为作用域及合法context，返回原生对象，分配/原型设置失败None；Realm私有原型与context私有实例分别缓存，保持O(1)复用和跨context隔离。
fn build_webgl_anisotropy_extension<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    if let Some(value) = get_private_value(scope, context, WEBGL_ANISOTROPY_EXTENSION_SLOT).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) { return Some(value); }
    let global = scope.get_current_context().global(scope);
    let prototype = if let Some(value) = get_private_value(scope, global, WEBGL_ANISOTROPY_PROTOTYPE_SLOT).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) { value } else {
        let prototype = v8::Object::new(scope);
        WebGlAnisotropyPrototypeDeclaration::new("EXTTextureFilterAnisotropic").initialize(scope, prototype).ok()?;
        set_private_value(scope, global, WEBGL_ANISOTROPY_PROTOTYPE_SLOT, prototype.into());
        prototype
    };
    let object = WebGlAnisotropyExtensionDeclaration { prototype }.bind(scope).ok()?;
    set_private_value(scope, context, WEBGL_ANISOTROPY_EXTENSION_SLOT, object.into());
    Some(object)
}

/// 读取WebGL1参数；参数为V8调用和返回槽，无Rust返回值；非法receiver/转换抛TypeError，未启用的扩展枚举返回null并记录GL错误；不将WebGL2当作同接口receiver。
pub(crate) fn webgl_get_parameter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WebGLRenderingContext::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<WebGlGetParameterArgs>(scope, &args) else {
        rv.set_undefined();
        return;
    };
    let Some(realm) = args.this().get_creation_context(scope) else { rv.set_null(); return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    if parsed.pname == 0x84FF && get_private_value(scope, args.this(), WEBGL_ANISOTROPY_EXTENSION_SLOT).is_none() {
        record_webgl_error(scope, args.this(), WEBGL_INVALID_ENUM);
        rv.set_null();
        return;
    }
    if let Some(value) = webgl_profile_parameter(scope, args.this(), parsed.pname, false) {
        rv.set(value);
        return;
    }
    match parsed.pname {
        WEBGL_VIEWPORT => return_webgl_viewport(scope, args.this(), &mut rv),
        0x84FF if get_private_value(scope, args.this(), WEBGL_ANISOTROPY_EXTENSION_SLOT).is_some() => rv.set(v8::Integer::new(scope, 16).into()),
        0x846D | 0x846E => rv.set(webgl_float32_array(scope, &[1.0, 1.0])),
        0x0D3A => rv.set(webgl_int32_array(scope, &WEBGL_MAX_VIEWPORT_DIMS)),
        0x0D52..=0x0D55 => rv.set(v8::Integer::new(scope, 8).into()),
        0x0D56 => rv.set(v8::Integer::new(scope, 24).into()),
        0x0D57 => rv.set(v8::Integer::new(scope, 0).into()),
        0x0D33 | 0x84E8 | 0x851C => rv.set(v8::Integer::new(scope, 4096).into()),
        0x8869 => rv.set(v8::Integer::new(scope, 16).into()),
        0x8872 | 0x8B4C => rv.set(v8::Integer::new(scope, 8).into()),
        0x8B4D => rv.set(v8::Integer::new(scope, 16).into()),
        0x8DFB..=0x8DFD => rv.set(v8::Integer::new(scope, 128).into()),
        0x1F00 | 0x9245 => rv.set(v8::String::empty(scope).into()),
        0x1F01 | 0x9246 => rv.set(v8::String::empty(scope).into()),
        0x1F02 => rv.set(v8::String::new(scope, "WebGL 1.0").unwrap().into()),
        0x8B8C => rv.set(v8::String::new(scope, "WebGL GLSL ES 1.0").unwrap().into()),
        _ => rv.set(v8::null(scope).into()),
    }
}

/// 读取WebGL2参数；参数为V8调用和返回槽，无Rust返回值；非法receiver/转换抛TypeError，扩展枚举按启用状态处理，不混用WebGL1 receiver。
pub(crate) fn webgl2_get_parameter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WebGL2RenderingContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(parsed) = webidl::parse_args::<WebGl2GetParameterArgs>(scope, &args) else {
        rv.set_undefined();
        return;
    };
    let Some(realm) = args.this().get_creation_context(scope) else { rv.set_null(); return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    if parsed.pname == 0x84FF && get_private_value(scope, args.this(), WEBGL_ANISOTROPY_EXTENSION_SLOT).is_none() {
        record_webgl_error(scope, args.this(), WEBGL_INVALID_ENUM);
        rv.set_null();
        return;
    }
    if let Some(value) = webgl_profile_parameter(scope, args.this(), parsed.pname, true) {
        rv.set(value);
        return;
    }
    match parsed.pname {
        WEBGL_VIEWPORT => return_webgl_viewport(scope, args.this(), &mut rv),
        0x8B9B => rv.set(v8::Integer::new(scope, 0x1908).into()),
        0x84FF if get_private_value(scope, args.this(), WEBGL_ANISOTROPY_EXTENSION_SLOT).is_some() => rv.set(v8::Integer::new(scope, 16).into()),
        0x8B9A => rv.set(v8::Integer::new(scope, 0x1401).into()),
        0x8073 => rv.set(v8::Integer::new(scope, 2048).into()),
        0x80E8 | 0x80E9 => rv.set(v8::Integer::new(scope, i32::MAX).into()),
        0x84FD => rv.set(v8::Integer::new(scope, 15).into()),
        0x8824 | 0x8CDF => rv.set(v8::Integer::new(scope, 6).into()),
        0x8B49 | 0x8B4A => rv.set(v8::Integer::new(scope, 16_384).into()),
        0x88FF => rv.set(v8::Integer::new(scope, 2048).into()),
        0x8905 => rv.set(v8::Integer::new(scope, 7).into()),
        0x8904 => rv.set(v8::Integer::new(scope, -8).into()),
        0x8B4B => rv.set(v8::Integer::new(scope, 124).into()),
        0x8C80 | 0x8C8B => rv.set(v8::Integer::new(scope, 4).into()),
        0x8C8A | 0x9122 | 0x9125 => rv.set(v8::Integer::new(scope, 128).into()),
        0x8D57 => rv.set(v8::Integer::new(scope, 4).into()),
        0x8A2B | 0x8A2D => rv.set(v8::Integer::new(scope, 14).into()),
        0x8A2E => rv.set(v8::Integer::new(scope, 60).into()),
        0x8A2F => rv.set(v8::Integer::new(scope, 72).into()),
        0x8A30 => rv.set(v8::Integer::new(scope, 65_536).into()),
        0x8A31 | 0x8A33 => rv.set(v8::Integer::new(scope, 245_760).into()),
        0x9111 | 0x9247 => rv.set(v8::Integer::new(scope, 0).into()),
        0x8D6B => rv.set(v8::Integer::new(scope, 1_073_741_823).into()),
        0x8A34 => rv.set(v8::Integer::new(scope, 256).into()),
        0x1F00 => rv.set(v8str(scope, "WebKit").into()),
        0x1F01 => rv.set(v8str(scope, "WebKit WebGL").into()),
        0x9245 | 0x9246 => rv.set(v8::String::empty(scope).into()),
        0x1F02 => rv.set(v8str(scope, "WebGL 2.0 (OpenGL ES 3.0 Chromium)").into()),
        0x8B8C => {
            rv.set(v8str(scope, "WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.0 Chromium)").into())
        }
        0x86A3 => rv.set(webgl_uint32_array(scope, &[])),
        0x0D33 | 0x84E8 | 0x851C => rv.set(v8::Integer::new(scope, 8192).into()),
        0x0D3A => rv.set(webgl_int32_array(scope, &WEBGL_MAX_VIEWPORT_DIMS)),
        0x846D | 0x846E => rv.set(webgl_float32_array(scope, &[1.0, 1.0])),
        0x0D52..=0x0D55 => rv.set(v8::Integer::new(scope, 8).into()),
        0x0D56 => rv.set(v8::Integer::new(scope, 24).into()),
        0x0D57 => rv.set(v8::Integer::new(scope, 0).into()),
        0x8869 => rv.set(v8::Integer::new(scope, 16).into()),
        0x8872 | 0x8B4C => rv.set(v8::Integer::new(scope, 16).into()),
        0x8B4D => rv.set(v8::Integer::new(scope, 64).into()),
        _ => rv.set(v8::null(scope).into()),
    }
}

/// 读取context所属Realm的WebGL参数；参数为作用域、合法context、枚举和版本标记，返回配置值或None；缺失沿既有后端回退，跨Realm借用方法不读取调用方配置。
fn webgl_profile_parameter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    pname: u32,
    webgl2: bool,
) -> Option<v8::Local<'s, v8::Value>> {
    let profile = crate::fingerprint_profile::for_object(scope, context)?;
    let params = profile.cap_value(
        "canvas",
        if webgl2 {
            "webgl2params"
        } else {
            "webglparams"
        },
    )?;
    let value = params.get(pname.to_string())?;
    let kind = match pname {
        33901 | 33902 | 0x8005 | 0x0C22 | 0x0B70 => Some(WebGlArrayKind::Float32),
        34467 => Some(WebGlArrayKind::Uint32),
        3386 | 0x0BA2 | 0x0C10 => Some(WebGlArrayKind::Int32),
        _ => None,
    };
    if let Some(kind) = kind {
        let values = numeric_profile_array(value)?;
        if matches!(pname, 3386 | 33901 | 33902) && values.len() != 2 {
            return None;
        }
        return match kind {
            WebGlArrayKind::Float32 => webgl_float32_array_from_values(scope, &values),
            WebGlArrayKind::Uint32 => Some(webgl_uint32_array(
                scope,
                &values.iter().map(|value| *value as u32).collect::<Vec<_>>(),
            )),
            WebGlArrayKind::Int32 => Some(webgl_int32_array(
                scope,
                &values.iter().map(|value| *value as i32).collect::<Vec<_>>(),
            )),
        };
    }
    crate::fingerprint_profile::value(scope, value)
}

/// 读取 JSON 中按索引存储的参数数组；参数为数组或数字索引对象，返回有限数值序列，缺项/类型不符返回 None；不按哈希字段顺序猜测 typed array 内容。
fn numeric_profile_array(value: &serde_json::Value) -> Option<Vec<f64>> {
    let len = match value {
        serde_json::Value::Array(values) => values.len(),
        serde_json::Value::Object(values) => values.len(),
        _ => return None,
    };
    (0..len)
        .map(|index| {
            match value {
                serde_json::Value::Array(values) => values.get(index)?.as_f64(),
                _ => value.get(index.to_string())?.as_f64(),
            }
            .filter(|value| value.is_finite())
        })
        .collect()
}

#[derive(Clone, Copy)]
enum WebGlArrayKind {
    Int32,
    Uint32,
    Float32,
}

fn webgl_float32_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    values: &[f32],
) -> v8::Local<'s, v8::Value> {
    webgl_float32_array_from_values(
        scope,
        &values.iter().map(|value| *value as f64).collect::<Vec<_>>(),
    )
    .unwrap_or_else(|| v8::Array::new(scope, 0).into())
}

fn webgl_float32_array_from_values<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    values: &[f64],
) -> Option<v8::Local<'s, v8::Value>> {
    let bytes = values
        .iter()
        .flat_map(|value| (*value as f32).to_ne_bytes())
        .collect::<Vec<_>>();
    let backing = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &backing);
    Some(v8::Float32Array::new(scope, buffer, 0, values.len())?.into())
}

/// 读取context所属Realm的扩展列表；参数为作用域、合法context及版本标记，返回配置数组或None；不跨cap回退，不序列化整份profile。
fn webgl_profile_extensions<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    webgl2: bool,
) -> Option<v8::Local<'s, v8::Value>> {
    let profile = crate::fingerprint_profile::for_object(scope, context)?;
    crate::fingerprint_profile::value(scope, profile.cap_value("canvas", if webgl2 { "webgl2Extensions" } else { "webglExtensions" })?)
}

/// 判断context所属profile是否声明扩展；参数为作用域、合法context、扩展名和版本，返回布尔值；数组形状异常返回false，不借用调用方Realm配置。
fn webgl_profile_has_extension<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, name: &str, webgl2: bool) -> bool {
    let Some(value) = webgl_profile_extensions(scope, context, webgl2) else {
        return false;
    };
    let Some(array) = v8::Local::<v8::Array>::try_from(value).ok() else {
        return false;
    };
    (0..array.length()).any(|index| {
        array
            .get_index(scope, index)
            .and_then(|item| item.to_string(scope))
            .is_some_and(|item| item.to_rust_string_lossy(scope) == name)
    })
}

pub(crate) fn webgl2_get_internalformat_parameter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<WebGl2GetInternalformatParameterArgs>(scope, &args)
    else {
        rv.set_undefined();
        return;
    };
    const RENDERBUFFER: u32 = 0x8D41;
    const SAMPLES: u32 = 0x80A9;
    const MULTISAMPLED_FORMATS: &[u32] = &[
        0x8056, 0x8057, 0x8D62, 0x81A5, 0x8D48, 0x8051, 0x8058, 0x8059, 0x81A6, 0x8C43, 0x8CAC,
        0x8CAD, 0x88F0, 0x8229, 0x822B,
    ];
    let samples = if parsed.target == RENDERBUFFER
        && parsed.pname == SAMPLES
        && MULTISAMPLED_FORMATS.contains(&parsed.internalformat)
    {
        &[4][..]
    } else {
        &[][..]
    };
    rv.set(webgl_int32_array(scope, samples));
}

fn webgl_int32_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    values: &[i32],
) -> v8::Local<'s, v8::Value> {
    let mut bytes = Vec::with_capacity(std::mem::size_of_val(values));
    for value in values {
        bytes.extend_from_slice(&value.to_ne_bytes());
    }
    let backing_store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &backing_store);
    v8::Int32Array::new(scope, buffer, 0, values.len())
        .expect("WebGL Int32Array construction should succeed")
        .into()
}

fn webgl_uint32_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    values: &[u32],
) -> v8::Local<'s, v8::Value> {
    let mut bytes = Vec::with_capacity(std::mem::size_of_val(values));
    for value in values {
        bytes.extend_from_slice(&value.to_ne_bytes());
    }
    let backing_store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &backing_store);
    v8::Uint32Array::new(scope, buffer, 0, values.len())
        .expect("WebGL Uint32Array construction should succeed")
        .into()
}

pub(crate) fn webgl_create_buffer_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = WebGlBufferHandleDeclaration::new()
        .bind(scope)
        .expect("WebGLBuffer handle declaration should bind");
    rv.set(value.into());
}

pub(crate) fn webgl_create_framebuffer_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = WebGlFramebufferHandleDeclaration::new()
        .bind(scope)
        .expect("WebGLFramebuffer handle declaration should bind");
    rv.set(value.into());
}

pub(crate) fn webgl_create_renderbuffer_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = WebGlRenderbufferHandleDeclaration::new()
        .bind(scope)
        .expect("WebGLRenderbuffer handle declaration should bind");
    rv.set(value.into());
}

pub(crate) fn webgl_check_framebuffer_status_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(v8::Integer::new(scope, 0x8CD5).into());
}

pub(crate) fn webgl_create_program_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = WebGlProgramHandleDeclaration::new()
        .bind(scope)
        .expect("WebGLProgram handle declaration should bind");
    rv.set(value.into());
}

pub(crate) fn webgl_create_shader_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = WebGlShaderHandleDeclaration::new()
        .bind(scope)
        .expect("WebGLShader handle declaration should bind");
    rv.set(value.into());
}

pub(crate) fn webgl_uniform_location_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = WebGlUniformLocationHandleDeclaration::new()
        .bind(scope)
        .expect("WebGLUniformLocation handle declaration should bind");
    rv.set(value.into());
}

pub(crate) fn webgl_get_attrib_location_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(v8::Integer::new(scope, 0).into());
}

/// 消费一个原生GL错误标志；参数为V8调用与返回槽，无Rust返回值；非法receiver抛TypeError，不同错误类型分别保留，同类重复不增加队列。
pub(crate) fn webgl_get_error_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(errors) = get_private_value(scope, args.this(), WEBGL_ERROR_SLOT).and_then(|value| value.uint32_value(scope)) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let (error, pending) = if errors == 0 { (0, 0) } else { (WEBGL_INVALID_ENUM + errors.trailing_zeros(), errors & (errors - 1)) };
    rv.set(v8::Integer::new_from_unsigned(scope, error).into());
    set_private_value(
        scope,
        args.this(),
        WEBGL_ERROR_SLOT,
        v8::Integer::new_from_unsigned(scope, pending).into(),
    );
}

/// 合并原生GL错误类型；参数为合法context和GL错误枚举，无返回值/异常；私有位图保持O(1)且不会覆盖其他待消费错误，只供已校验receiver的回调调用。
fn record_webgl_error<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, error: u32) {
    let pending = get_private_value(scope, context, WEBGL_ERROR_SLOT).and_then(|value| value.uint32_value(scope)).unwrap_or(0);
    set_private_value(scope, context, WEBGL_ERROR_SLOT, v8::Integer::new_from_unsigned(scope, pending | (1 << (error - WEBGL_INVALID_ENUM))).into());
}

/// 更新合法WebGL对象的viewport；参数为V8调用及返回槽，无返回值；非法receiver/参数转换抛TypeError，负尺寸记录GL错误并保留旧viewport。
pub(crate) fn webgl_viewport_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if get_private_value(scope, args.this(), WEBGL_VIEWPORT_SLOT).is_none() {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<WebGlViewportArgs>(scope, &args) else {
        return;
    };
    if parsed.width < 0 || parsed.height < 0 {
        record_webgl_error(scope, args.this(), WEBGL_INVALID_VALUE);
        return;
    }
    set_webgl_viewport(
        scope,
        args.this(),
        [
            parsed.x,
            parsed.y,
            parsed.width.min(WEBGL_MAX_VIEWPORT_DIMS[0]),
            parsed.height.min(WEBGL_MAX_VIEWPORT_DIMS[1]),
        ],
    );
}

fn set_webgl_viewport<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    values: [i32; 4],
) {
    let values = values.map(|value| v8::Integer::new(scope, value).into());
    let viewport = v8::Array::new_with_elements(scope, &values);
    set_private_value(scope, context, WEBGL_VIEWPORT_SLOT, viewport.into());
}

fn return_webgl_viewport<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Some(viewport) = get_private_value(scope, context, WEBGL_VIEWPORT_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
    else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let values = [0, 1, 2, 3].map(|index| {
        viewport
            .get_index(scope, index)
            .and_then(|value| value.int32_value(scope))
            .unwrap_or_default()
    });
    // Each query returns a copy; mutating or detaching the result cannot
    // change the context's GL state. This does not claim GPU raster support.
    rv.set(webgl_int32_array(scope, &values));
}

pub(super) fn init_webgl_context_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
) {
    let values = [0, 0, 300, 150].map(|value| v8::Integer::new(scope, value).into());
    let viewport = v8::Array::new_with_elements(scope, &values);
    WebGlContextStateDeclaration::new(viewport, 0)
        .initialize(scope, context)
        .expect("WebGL context state should initialize");
}

pub(super) fn initialize_attached_webgl_viewport<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    canvas: v8::Local<'s, v8::Object>,
    context: v8::Local<'s, v8::Object>,
) {
    if get_private_value(scope, context, WEBGL_VIEWPORT_SLOT).is_none() {
        return;
    }
    // Only context creation takes the canvas dimensions as the initial
    // viewport. Resizing the drawing buffer must not reset viewport state.
    if let Some((width, height)) = super::backing_store::canvas_like_dimensions(scope, canvas) {
        set_webgl_viewport(
            scope,
            context,
            [
                0,
                0,
                width.min(WEBGL_MAX_VIEWPORT_DIMS[0] as u32) as i32,
                height.min(WEBGL_MAX_VIEWPORT_DIMS[1] as u32) as i32,
            ],
        );
    }
}

pub(crate) fn webgl_boolean_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(v8::Boolean::new(scope, true).into());
}

pub(crate) fn webgl_get_shader_info_log_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(v8::String::empty(scope).into());
}

pub(crate) fn webgl_noop_callback(
    _scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
}

pub(crate) fn webgl_get_context_attributes_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = WebGlContextAttributes::default()
        .bind(scope)
        .expect("WebGL context attributes declaration should bind");
    rv.set(value.into());
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct WebGlContextAttributes {
    alpha: bool,
    antialias: bool,
    depth: bool,
    desynchronized: bool,
    fail_if_major_performance_caveat: bool,
    premultiplied_alpha: bool,
    preserve_drawing_buffer: bool,
    stencil: bool,
    xr_compatible: bool,
    power_preference: &'static str,
}

impl Default for WebGlContextAttributes {
    fn default() -> Self {
        Self {
            alpha: true,
            antialias: true,
            depth: true,
            desynchronized: false,
            fail_if_major_performance_caveat: false,
            premultiplied_alpha: true,
            preserve_drawing_buffer: false,
            stencil: false,
            xr_compatible: false,
            power_preference: "default",
        }
    }
}

pub(crate) fn webgl_is_context_lost_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(v8::Boolean::new(scope, false).into());
}

/// 返回当前WebGL后端的着色器精度对象；参数为V8作用域、shader/precision枚举和返回槽，无Rust返回值；非法receiver/缺参抛TypeError，非法枚举返回null并记录GL错误；合法跨Realm调用不依赖全局构造器。
pub(crate) fn webgl_get_shader_precision_format_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WebGLRenderingContext::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<WebGlShaderPrecisionArgs>(scope, &args) else { return; };
    webgl_shader_precision_format(scope, args.this(), parsed.shader_type, parsed.precision_type, rv);
}

/// 返回WebGL2精度对象；参数为V8作用域/调用/返回槽，无Rust返回值；非法receiver或参数转换抛TypeError，枚举错误由共同原生实现记录，不能借用WebGL1 receiver。
pub(crate) fn webgl2_get_shader_precision_format_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) {
    if !web_api_interfaces::WebGL2RenderingContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(parsed) = webidl::parse_args::<WebGl2ShaderPrecisionArgs>(scope, &args) else { return; };
    webgl_shader_precision_format(scope, args.this(), parsed.shader_type, parsed.precision_type, rv);
}

/// 共用两接口的能力计算；参数为已校验context、两枚举和返回槽，无返回值；非法枚举返回null/GL错误，工厂使用原生私有槽，不再重复receiver品牌判断。
fn webgl_shader_precision_format<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, shader_type: u32, precision_type: u32, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let precision = match (shader_type, precision_type) {
        (0x8B30 | 0x8B31, 0x8DF0..=0x8DF2) => Some((23, 127, 127)),
        (0x8B30 | 0x8B31, 0x8DF3..=0x8DF5) => Some((0, 31, 30)),
        _ => None,
    };
    let Some((precision, range_min, range_max)) = precision else {
        record_webgl_error(scope, context, WEBGL_INVALID_ENUM);
        rv.set_null();
        return;
    };
    let Some(realm) = context.get_creation_context(scope) else { rv.set_null(); return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let prototype = crate::context_bootstrap::ensure_intrinsic_interface_prototype(
        scope,
        "WebGLShaderPrecisionFormat",
    )
    .expect("WebGLShaderPrecisionFormat intrinsic prototype should be available");
    let value = WebGlShaderPrecisionFormat::new(prototype, precision, range_min, range_max)
        .bind(scope)
        .expect("WebGL shader precision format declaration should bind");
    rv.set(value.into());
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::WebGLShaderPrecisionFormat)]
struct WebGlShaderPrecisionFormat<'s> {
    #[webapi(prototype)]
    prototype: v8::Local<'s, v8::Object>,
    #[webapi(slot = interfaces::PRECISION)]
    precision: i32,
    #[webapi(slot = interfaces::RANGE_MIN)]
    range_min: i32,
    #[webapi(slot = interfaces::RANGE_MAX)]
    range_max: i32,
}

pub(crate) fn webgl_lose_context_noop_callback(
    _scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
}

pub(super) fn init_webgl2_context_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) {
    init_webgl_context_object(scope, object);
    WebGl2ContextObjectDeclaration::new("srgb".to_owned(), "srgb".to_owned())
        .initialize(scope, object)
        .expect("WebGL2RenderingContext declaration should initialize object");
}

pub(crate) fn webgl2_color_space_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WebGL2RenderingContext::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(slot) = callback_data_item(
        scope,
        &args,
        WEBGL2_COLOR_SPACE_SLOTS,
        "WebGL2RenderingContext color-space slots",
    ) else {
        rv.set_undefined();
        return;
    };
    let value = get_private_value(scope, args.this(), slot)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_else(|| "srgb".to_owned());
    rv.set(
        v8_string(scope, &value)
            .unwrap_or_else(|| v8::String::empty(scope))
            .into(),
    );
}

pub(crate) fn webgl2_color_space_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WebGL2RenderingContext::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(slot) = callback_data_item(
        scope,
        &args,
        WEBGL2_COLOR_SPACE_SLOTS,
        "WebGL2RenderingContext color-space slots",
    ) else {
        rv.set_undefined();
        return;
    };
    let value = match webidl::convert::<webidl::DomString>(
        scope,
        args.get(0),
        webidl::Context::member("WebGL2RenderingContext", "colorSpace"),
    ) {
        Ok(value) => value.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    if !matches!(value.as_str(), "srgb" | "display-p3") {
        throw_type_error(
            scope,
            &format!("'{value}' is not a valid enum value of type PredefinedColorSpace."),
        );
        return;
    }
    if let Some(value) = v8_string(scope, &value) {
        set_private_value(scope, args.this(), slot, value.into());
    }
    rv.set_undefined();
}

#[cfg(test)]
mod tests {
    use super::WebGlExtension;

    #[test]
    fn webgl_extension_names_are_case_sensitive() {
        assert_eq!(
            "WEBGL_debug_renderer_info".parse::<WebGlExtension>(),
            Ok(WebGlExtension::DebugRendererInfo)
        );
        assert_eq!(
            "WEBGL_lose_context".parse::<WebGlExtension>(),
            Ok(WebGlExtension::LoseContext)
        );
        assert!("webgl_lose_context".parse::<WebGlExtension>().is_err());
        assert!("WEBGL_debug_shaders".parse::<WebGlExtension>().is_err());
    }
}
