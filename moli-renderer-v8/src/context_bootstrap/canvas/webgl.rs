mod interfaces;
use super::webgl_state;
use super::*;
use crate::web_api_interfaces;
use crate::{
    util::{callback_data_item, get_private_value, set_private_value, v8_string, v8str},
    webidl,
};
pub(super) use interfaces::install_value_template_bindings;
use moli_webapi_declare::{WebApiObject, WebApiValue};

pub(super) const WEBGL_VIEWPORT_SLOT: &str = "__moliWebGlViewport";
const WEBGL_ERROR_SLOT: &str = "__moliWebGlError";
const WEBGL_VIEWPORT: u32 = 0x0BA2;
const WEBGL_INVALID_VALUE: u32 = 0x0501;
const WEBGL_INVALID_ENUM: u32 = 0x0500;
/// 与 `MAX_VIEWPORT_DIMS` 公布的上限一致。
const WEBGL_MAX_VIEWPORT_DIMS: [i32; 2] = [32767, 32767];
const WEBGL2_DRAWING_BUFFER_COLOR_SPACE_SLOT: &str = "__moliWebGl2DrawingBufferColorSpace";
const WEBGL2_UNPACK_COLOR_SPACE_SLOT: &str = "__moliWebGl2UnpackColorSpace";
const WEBGL_ANISOTROPY_PROTOTYPE_SLOT: &str = "__moliWebGlAnisotropyPrototype";
const WEBGL_ANISOTROPY_EXTENSION_SLOT: &str = "__moliWebGlAnisotropyExtension";
const WEBGL2_COLOR_SPACE_SLOTS: &[&str] = &[
    WEBGL2_DRAWING_BUFFER_COLOR_SPACE_SLOT,
    WEBGL2_UNPACK_COLOR_SPACE_SLOT,
];

/// 判断对象是否为 WebGL1 或 WebGL2 上下文。
fn is_webgl_context<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> bool {
    web_api_interfaces::WebGLRenderingContext::is_instance(scope, object) || web_api_interfaces::WebGL2RenderingContext::is_instance(scope, object)
}

/// `drawingBufferWidth` / `drawingBufferHeight`：与画布同尺寸且至少为 1，上下文丢失后为 0。
///
/// 回调数据为真表示高度；非法 receiver 抛 TypeError。
pub(crate) fn webgl_drawing_buffer_size_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !is_webgl_context(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if webgl_state::is_lost(scope, args.this()) { rv.set_uint32(0); return; }
    let size = super::backing_store::canvas_owner_from_context(scope, args.this()).and_then(|canvas| super::backing_store::canvas_like_dimensions(scope, canvas));
    let (width, height) = size.unwrap_or((300, 150));
    rv.set_uint32(if args.data().is_true() { height } else { width }.max(1));
}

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
#[webapi(interface = web_api_interfaces::WebGL2RenderingContext)]
struct WebGl2ContextObjectDeclaration {
    #[webapi(slot = WEBGL2_DRAWING_BUFFER_COLOR_SPACE_SLOT)]
    drawing_buffer_color_space: String,
    #[webapi(slot = WEBGL2_UNPACK_COLOR_SPACE_SLOT)]
    unpack_color_space: String,
}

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
    if webgl_state::is_lost(scope, args.this()) { rv.set_null(); return; }
    if let Some(value) = webgl_profile_extensions(scope, args.this(), false) {
        if value.is_array() {
            rv.set(value);
            return;
        }
    }
    let value = webgl_array_value(scope, webgl_state::default_extensions(false))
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
    if webgl_state::is_lost(scope, args.this()) { rv.set_null(); return; }
    if let Some(value) = webgl_profile_extensions(scope, args.this(), true) {
        if value.is_array() {
            rv.set(value);
            return;
        }
    }
    let value = webgl_array_value(scope, webgl_state::default_extensions(true))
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
    let supported = webgl_supported_extension_names(scope, args.this(), false);
    match webgl_state::extension_object(scope, args.this(), &parsed.name, &supported) {
        Some(object) => rv.set(object.into()),
        None => rv.set_null(),
    }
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
    let supported = webgl_supported_extension_names(scope, args.this(), true);
    match webgl_state::extension_object(scope, args.this(), &parsed.name, &supported) {
        Some(object) => rv.set(object.into()),
        None => rv.set_null(),
    }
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
pub(super) fn build_webgl_anisotropy_extension<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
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
    match webgl_state::current_parameter(scope, args.this(), false, parsed.pname) {
        webgl_state::Parameter::Current(value) => { rv.set(value); return; }
        webgl_state::Parameter::Null => { rv.set_null(); return; }
        webgl_state::Parameter::Unchanged => {}
    }
    if parsed.pname == WEBGL_VIEWPORT {
        return_webgl_viewport(scope, args.this(), &mut rv);
        return;
    }
    let value = match webgl_profile_parameter(scope, args.this(), parsed.pname, false) {
        Some(value) => value,
        None if parsed.pname == 0x84FF => v8::Integer::new(scope, 16).into(),
        None => webgl_state::default_parameter(scope, args.this(), false, parsed.pname),
    };
    rv.set(value);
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
    match webgl_state::current_parameter(scope, args.this(), true, parsed.pname) {
        webgl_state::Parameter::Current(value) => { rv.set(value); return; }
        webgl_state::Parameter::Null => { rv.set_null(); return; }
        webgl_state::Parameter::Unchanged => {}
    }
    if parsed.pname == WEBGL_VIEWPORT {
        return_webgl_viewport(scope, args.this(), &mut rv);
        return;
    }
    let value = match webgl_profile_parameter(scope, args.this(), parsed.pname, true) {
        Some(value) => value,
        None if parsed.pname == 0x84FF => v8::Integer::new(scope, 16).into(),
        None => webgl_state::default_parameter(scope, args.this(), true, parsed.pname),
    };
    rv.set(value);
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
pub(super) enum WebGlArrayKind {
    Int32,
    Uint32,
    Float32,
}

/// 按类型建立 TypedArray；数值按目标元素类型截断，分配失败时返回空数组。
pub(super) fn webgl_array<'s>(scope: &mut v8::PinScope<'s, '_>, kind: WebGlArrayKind, values: &[f64]) -> v8::Local<'s, v8::Value> {
    match kind {
        WebGlArrayKind::Float32 => webgl_float32_array_from_values(scope, values).unwrap_or_else(|| v8::Array::new(scope, 0).into()),
        WebGlArrayKind::Int32 => webgl_int32_array(scope, &values.iter().map(|value| *value as i32).collect::<Vec<_>>()),
        WebGlArrayKind::Uint32 => webgl_uint32_array(scope, &values.iter().map(|value| *value as u32).collect::<Vec<_>>()),
    }
}

/// 建立 `WebGLActiveInfo`；参数为变量名、GL 类型与数组长度，原型或品牌不可用时返回 None。
pub(super) fn webgl_active_info<'s>(scope: &mut v8::PinScope<'s, '_>, name: &str, kind: u32, size: u32) -> Option<v8::Local<'s, v8::Object>> {
    interfaces::active_info(scope, name, kind, size)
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

/// 当前可用的扩展名：优先使用配置列表，没有配置时为 Windows 版 Chrome 的默认列表。参数为作用域、合法 context 与版本标记，无错误。
fn webgl_supported_extension_names<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, webgl2: bool) -> Vec<String> {
    let configured = webgl_profile_extensions(scope, context, webgl2).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok());
    match configured {
        Some(array) => (0..array.length()).filter_map(|index| array.get_index(scope, index)).map(|value| value.to_rust_string_lossy(scope)).collect(),
        None => webgl_state::default_extensions(webgl2).iter().map(|name| (*name).to_owned()).collect(),
    }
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
    if let Some(error) = webgl_state::take_lost_error(scope, args.this()) {
        rv.set(v8::Integer::new_from_unsigned(scope, error).into());
        return;
    }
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
pub(crate) fn record_webgl_error<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, error: u32) {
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

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
pub(super) struct WebGlContextAttributes {
    pub(super) alpha: bool,
    pub(super) antialias: bool,
    pub(super) depth: bool,
    desynchronized: bool,
    fail_if_major_performance_caveat: bool,
    power_preference: &'static str,
    premultiplied_alpha: bool,
    preserve_drawing_buffer: bool,
    pub(super) stencil: bool,
    xr_compatible: bool,
}

impl WebGlContextAttributes {
    /// 从 `getContext()` 第二个参数读取选项；非对象或成员缺省时取默认值，读取时页面 getter 抛出的异常保留在 V8 中。
    pub(super) fn from_options<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>) -> Self {
        let mut attributes = Self::default();
        let Ok(options) = v8::Local::<v8::Object>::try_from(options) else { return attributes; };
        for (name, target) in [
            ("alpha", &mut attributes.alpha),
            ("antialias", &mut attributes.antialias),
            ("depth", &mut attributes.depth),
            ("desynchronized", &mut attributes.desynchronized),
            ("failIfMajorPerformanceCaveat", &mut attributes.fail_if_major_performance_caveat),
            ("premultipliedAlpha", &mut attributes.premultiplied_alpha),
            ("preserveDrawingBuffer", &mut attributes.preserve_drawing_buffer),
            ("stencil", &mut attributes.stencil),
            ("xrCompatible", &mut attributes.xr_compatible),
        ] {
            if let Some(value) = options.get(scope, v8str(scope, name).into()).filter(|value| !value.is_undefined()) { *target = value.boolean_value(scope); }
        }
        if let Some(value) = options.get(scope, v8str(scope, "powerPreference").into()) {
            attributes.power_preference = match value.to_rust_string_lossy(scope).as_str() { "high-performance" => "high-performance", "low-power" => "low-power", _ => "default" };
        }
        attributes
    }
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

/// `isContextLost()`；非法 receiver 抛 TypeError。
pub(crate) fn webgl_is_context_lost_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if get_private_value(scope, args.this(), WEBGL_ERROR_SLOT).is_none() { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set_bool(webgl_state::is_lost(scope, args.this()));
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
    if webgl_state::is_lost(scope, context) { rv.set_null(); return; }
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
    if !is_webgl_context(scope, args.this()) {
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
    if !is_webgl_context(scope, args.this()) {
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
    // WebIDL 属性 setter 忽略非法枚举值。
    if !matches!(value.as_str(), "srgb" | "display-p3") { return; }
    if let Some(value) = v8_string(scope, &value) {
        set_private_value(scope, args.this(), slot, value.into());
    }
    rv.set_undefined();
}
