//! WebGL 上下文的可读回状态：页面改过的值按标准读回，配置值只作初始值，不做光栅化。
//!
//! 状态存放在上下文与各 WebGL 对象的私有槽中，随 JS 对象回收，不占用全局表。
//! 数值依据真 Chrome 154 实测；错误码按 WebGL 规范记录到已有的错误位图。
use super::webgl::{WEBGL_VIEWPORT_SLOT, WebGlArrayKind, record_webgl_error, webgl_array};
use super::webgl_glsl::{self, Interface, Variable};
use super::webgl_tables::{DEFAULTS, DEFAULTS_2, EXTENSIONS, P, SUPPORTED_1, SUPPORTED_2};
use super::*;
use crate::util::{get_private_value, new_null_prototype_object, set_private_value, v8_string, v8str};
use crate::web_api_interfaces as api;
use moli_webapi_declare::WebApiInterfaceDescriptor;

const STATE_SLOT: &str = "__moliWebGlState";
const OWNER_SLOT: &str = "__moliWebGlOwner";
const EXTENSIONS_SLOT: &str = "__moliWebGlExtensions";
const LOST_SLOT: &str = "__moliWebGlLost";
const ATTRIBUTES_SLOT: &str = "__moliWebGlContextAttributes";
const DELETED: &str = "deleted";
const DELETE_STATUS: u32 = 35712;
/// 着色器被几个程序附着、程序是否为当前程序的引用计数，存于对象状态表；与 GL 枚举不冲突。
const REFERENCES: u32 = 3;
const BOUND: &str = "bound";

const INVALID_ENUM: u32 = 0x0500;
const INVALID_VALUE: u32 = 0x0501;
const INVALID_OPERATION: u32 = 0x0502;
const CONTEXT_LOST: u32 = 37442;
/// 顶点属性在状态表里的键前缀；与 GL 枚举（均小于 0x10000）不重叠。
const ATTRIBUTE_KEY: u32 = 0x10_0000;
const TEXTURE_KEY: u32 = 0x20_0000;
const INDEXED_KEY: u32 = 0x30_0000;
/// 纹理单元数（MAX_COMBINED_TEXTURE_IMAGE_UNITS）。
const TEXTURE_UNITS: u32 = 32;
const VERTEX_ATTRIBUTES: u32 = 16;

/// 上下文丢失的阶段。
const LOST_NONE: u32 = 0;
/// 已丢失，且还没有取走 `CONTEXT_LOST_WEBGL` 错误。
const LOST_ERROR_PENDING: u32 = 1;
const LOST: u32 = 2;

type Object<'s> = v8::Local<'s, v8::Object>;
type Value<'s> = v8::Local<'s, v8::Value>;
type Scope<'a, 's, 'i> = &'a mut v8::PinScope<'s, 'i>;

macro_rules! methods {
    ($($name:ident $js:literal $length:literal),+ $(,)?) => {
        /// 有状态的 WebGL 方法。
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum Method { $($name),+ }
        /// 方法、JS 名称与必需参数个数；模板回调数据保存下标。
        const METHODS: &[(Method, &str, i32)] = &[$((Method::$name, $js, $length)),+];
    };
}

methods! {
    ActiveTexture "activeTexture" 1, AttachShader "attachShader" 2, BindAttribLocation "bindAttribLocation" 3,
    BindBuffer "bindBuffer" 2, BindBufferBase "bindBufferBase" 3, BindBufferRange "bindBufferRange" 5,
    BindFramebuffer "bindFramebuffer" 2, BindRenderbuffer "bindRenderbuffer" 2, BindSampler "bindSampler" 2,
    BindTexture "bindTexture" 2, BindTransformFeedback "bindTransformFeedback" 2, BindVertexArray "bindVertexArray" 1,
    BlendColor "blendColor" 4, BlendEquation "blendEquation" 1, BlendEquationSeparate "blendEquationSeparate" 2,
    BlendFunc "blendFunc" 2, BlendFuncSeparate "blendFuncSeparate" 4, BufferData "bufferData" 3,
    CheckFramebufferStatus "checkFramebufferStatus" 1, Clear "clear" 1, ClearColor "clearColor" 4, ClearDepth "clearDepth" 1,
    ClearStencil "clearStencil" 1, ColorMask "colorMask" 4, CompileShader "compileShader" 1,
    CreateBuffer "createBuffer" 0, CreateFramebuffer "createFramebuffer" 0, CreateProgram "createProgram" 0,
    CreateQuery "createQuery" 0, CreateRenderbuffer "createRenderbuffer" 0, CreateSampler "createSampler" 0,
    CreateShader "createShader" 1, CreateTexture "createTexture" 0, CreateTransformFeedback "createTransformFeedback" 0,
    CreateVertexArray "createVertexArray" 0, CullFace "cullFace" 1,
    DeleteBuffer "deleteBuffer" 1, DeleteFramebuffer "deleteFramebuffer" 1, DeleteProgram "deleteProgram" 1,
    DeleteQuery "deleteQuery" 1, DeleteRenderbuffer "deleteRenderbuffer" 1, DeleteSampler "deleteSampler" 1,
    DeleteShader "deleteShader" 1, DeleteSync "deleteSync" 1, DeleteTexture "deleteTexture" 1,
    DeleteTransformFeedback "deleteTransformFeedback" 1, DeleteVertexArray "deleteVertexArray" 1,
    DepthFunc "depthFunc" 1, DepthMask "depthMask" 1, DepthRange "depthRange" 2, DetachShader "detachShader" 2,
    Disable "disable" 1, DisableVertexAttribArray "disableVertexAttribArray" 1,
    DrawArrays "drawArrays" 3, DrawArraysInstanced "drawArraysInstanced" 4, DrawElements "drawElements" 4,
    DrawElementsInstanced "drawElementsInstanced" 5, DrawRangeElements "drawRangeElements" 6,
    Enable "enable" 1, EnableVertexAttribArray "enableVertexAttribArray" 1, FenceSync "fenceSync" 2,
    FramebufferRenderbuffer "framebufferRenderbuffer" 4, FramebufferTexture2D "framebufferTexture2D" 5, FrontFace "frontFace" 1,
    GetActiveAttrib "getActiveAttrib" 2, GetActiveUniform "getActiveUniform" 2, GetAttachedShaders "getAttachedShaders" 1,
    GetAttribLocation "getAttribLocation" 2, GetBufferParameter "getBufferParameter" 2,
    GetFramebufferAttachmentParameter "getFramebufferAttachmentParameter" 3, GetIndexedParameter "getIndexedParameter" 2,
    GetProgramInfoLog "getProgramInfoLog" 1, GetProgramParameter "getProgramParameter" 2,
    GetRenderbufferParameter "getRenderbufferParameter" 2, GetSamplerParameter "getSamplerParameter" 2,
    GetShaderInfoLog "getShaderInfoLog" 1, GetShaderParameter "getShaderParameter" 2, GetShaderSource "getShaderSource" 1,
    GetTexParameter "getTexParameter" 2, GetUniform "getUniform" 2, GetUniformBlockIndex "getUniformBlockIndex" 2,
    GetUniformLocation "getUniformLocation" 2, GetVertexAttrib "getVertexAttrib" 2, GetVertexAttribOffset "getVertexAttribOffset" 2,
    Hint "hint" 2, IsBuffer "isBuffer" 1, IsEnabled "isEnabled" 1, IsFramebuffer "isFramebuffer" 1, IsProgram "isProgram" 1,
    IsQuery "isQuery" 1, IsRenderbuffer "isRenderbuffer" 1, IsSampler "isSampler" 1, IsShader "isShader" 1, IsSync "isSync" 1,
    IsTexture "isTexture" 1, IsTransformFeedback "isTransformFeedback" 1, IsVertexArray "isVertexArray" 1,
    LineWidth "lineWidth" 1, LinkProgram "linkProgram" 1, PixelStorei "pixelStorei" 2, PolygonOffset "polygonOffset" 2,
    ReadBuffer "readBuffer" 1, RenderbufferStorage "renderbufferStorage" 4, SampleCoverage "sampleCoverage" 2,
    SamplerParameterf "samplerParameterf" 3, SamplerParameteri "samplerParameteri" 3, Scissor "scissor" 4,
    ShaderSource "shaderSource" 2, StencilFunc "stencilFunc" 3, StencilFuncSeparate "stencilFuncSeparate" 4,
    StencilMask "stencilMask" 1, StencilMaskSeparate "stencilMaskSeparate" 2, StencilOp "stencilOp" 3,
    StencilOpSeparate "stencilOpSeparate" 4, TexParameterf "texParameterf" 3, TexParameteri "texParameteri" 3,
    Uniform1f "uniform1f" 2, Uniform1fv "uniform1fv" 2, Uniform1i "uniform1i" 2, Uniform1iv "uniform1iv" 2,
    Uniform1ui "uniform1ui" 2, Uniform1uiv "uniform1uiv" 2, Uniform2f "uniform2f" 3, Uniform2fv "uniform2fv" 2,
    Uniform2i "uniform2i" 3, Uniform2iv "uniform2iv" 2, Uniform2ui "uniform2ui" 3, Uniform2uiv "uniform2uiv" 2,
    Uniform3f "uniform3f" 4, Uniform3fv "uniform3fv" 2, Uniform3i "uniform3i" 4, Uniform3iv "uniform3iv" 2,
    Uniform3ui "uniform3ui" 4, Uniform3uiv "uniform3uiv" 2, Uniform4f "uniform4f" 5, Uniform4fv "uniform4fv" 2,
    Uniform4i "uniform4i" 5, Uniform4iv "uniform4iv" 2, Uniform4ui "uniform4ui" 5, Uniform4uiv "uniform4uiv" 2,
    UniformMatrix2fv "uniformMatrix2fv" 3, UniformMatrix2x3fv "uniformMatrix2x3fv" 3, UniformMatrix2x4fv "uniformMatrix2x4fv" 3,
    UniformMatrix3fv "uniformMatrix3fv" 3, UniformMatrix3x2fv "uniformMatrix3x2fv" 3, UniformMatrix3x4fv "uniformMatrix3x4fv" 3,
    UniformMatrix4fv "uniformMatrix4fv" 3, UniformMatrix4x2fv "uniformMatrix4x2fv" 3, UniformMatrix4x3fv "uniformMatrix4x3fv" 3,
    UseProgram "useProgram" 1, ValidateProgram "validateProgram" 1,
    VertexAttrib1f "vertexAttrib1f" 2, VertexAttrib1fv "vertexAttrib1fv" 2, VertexAttrib2f "vertexAttrib2f" 3,
    VertexAttrib2fv "vertexAttrib2fv" 2, VertexAttrib3f "vertexAttrib3f" 4, VertexAttrib3fv "vertexAttrib3fv" 2,
    VertexAttrib4f "vertexAttrib4f" 5, VertexAttrib4fv "vertexAttrib4fv" 2,
    VertexAttribDivisor "vertexAttribDivisor" 2, VertexAttribIPointer "vertexAttribIPointer" 5,
    VertexAttribPointer "vertexAttribPointer" 6,
}

/// 模板声明用：把 JS 方法名换成 [`METHODS`] 下标；名称写错时在建模板阶段 panic，不会进入页面。
pub(crate) fn webgl_method_data<'s>(scope: &mut v8::PinScope<'s, '_, ()>, name: &str) -> v8::Local<'s, v8::Integer> {
    let index = METHODS.iter().position(|(_, js, _)| *js == name).unwrap_or_else(|| panic!("unknown WebGL method `{name}`"));
    v8::Integer::new(scope, index as i32)
}

/// 取得对象的私有状态表，不存在时建立；表不带原型，也不会暴露给页面。
fn state<'s>(scope: Scope<'_, 's, '_>, owner: Object<'s>) -> Object<'s> {
    if let Some(table) = get_private_value(scope, owner, STATE_SLOT).and_then(|value| Object::try_from(value).ok()) { return table; }
    let table = new_null_prototype_object(scope);
    set_private_value(scope, owner, STATE_SLOT, table.into());
    table
}

fn read<'s>(scope: Scope<'_, 's, '_>, table: Object<'s>, key: u32) -> Option<Value<'s>> {
    table.get_index(scope, key).filter(|value| !value.is_undefined())
}

fn write<'s>(scope: Scope<'_, 's, '_>, table: Object<'s>, key: u32, value: Value<'s>) {
    let _ = table.set_own_index(scope, key, value);
}

fn write_number(scope: Scope<'_, '_, '_>, table: v8::Local<'_, v8::Object>, key: u32, value: f64) {
    let value = v8::Number::new(scope, value).into();
    let _ = table.set_own_index(scope, key, value);
}

fn write_bool(scope: Scope<'_, '_, '_>, table: v8::Local<'_, v8::Object>, key: u32, value: bool) {
    let value = v8::Boolean::new(scope, value).into();
    let _ = table.set_own_index(scope, key, value);
}

fn write_numbers<'s>(scope: Scope<'_, 's, '_>, table: Object<'s>, key: u32, values: &[f64]) {
    let values = values.iter().map(|value| v8::Number::new(scope, *value).into()).collect::<Vec<_>>();
    let array = v8::Array::new_with_elements(scope, &values);
    write(scope, table, key, array.into());
}

fn read_number<'s>(scope: Scope<'_, 's, '_>, table: Object<'s>, key: u32) -> Option<f64> {
    read(scope, table, key).and_then(|value| value.number_value(scope))
}

fn read_object<'s>(scope: Scope<'_, 's, '_>, table: Object<'s>, key: u32) -> Option<Object<'s>> {
    read(scope, table, key).and_then(|value| Object::try_from(value).ok())
}

fn array_numbers<'s>(scope: Scope<'_, 's, '_>, value: Value<'s>) -> Vec<f64> {
    let Ok(object) = Object::try_from(value) else { return Vec::new(); };
    let length = if let Ok(array) = v8::Local::<v8::Array>::try_from(value) { array.length() as usize } else if let Ok(array) = v8::Local::<v8::TypedArray>::try_from(value) { array.length() } else { 0 };
    (0..length as u32).map(|index| object.get_index(scope, index).and_then(|value| value.number_value(scope)).unwrap_or(0.0)).collect()
}

fn text_key<'s>(scope: Scope<'_, 's, '_>, table: Object<'s>, key: &str) -> Option<Value<'s>> {
    let key = v8_string(scope, key)?;
    table.get(scope, key.into()).filter(|value| !value.is_undefined())
}

fn set_text_key<'s>(scope: Scope<'_, 's, '_>, table: Object<'s>, key: &str, value: Value<'s>) {
    if let Some(key) = v8_string(scope, key) { let _ = table.set(scope, key.into(), value); }
}

fn flag<'s>(scope: Scope<'_, 's, '_>, object: Object<'s>, key: &str) -> bool {
    let table = state(scope, object);
    text_key(scope, table, key).is_some_and(|value| value.is_true())
}

fn set_flag<'s>(scope: Scope<'_, 's, '_>, object: Object<'s>, key: &str) {
    let table = state(scope, object);
    let value = v8::Boolean::new(scope, true).into();
    set_text_key(scope, table, key, value);
}

fn lost_phase<'s>(scope: Scope<'_, 's, '_>, context: Object<'s>) -> u32 {
    get_private_value(scope, context, LOST_SLOT).and_then(|value| value.uint32_value(scope)).unwrap_or(LOST_NONE)
}

/// 上下文当前是否处于丢失状态；参数为作用域与合法 WebGL 上下文，无错误。
pub(super) fn is_lost<'s>(scope: Scope<'_, 's, '_>, context: Object<'s>) -> bool {
    lost_phase(scope, context) != LOST_NONE
}

/// 取走“上下文已丢失”错误；仅第一次返回 `CONTEXT_LOST_WEBGL`，未丢失返回 None，其余返回 0。
pub(super) fn take_lost_error<'s>(scope: Scope<'_, 's, '_>, context: Object<'s>) -> Option<u32> {
    if lost_phase(scope, context) != LOST_ERROR_PENDING { return None; }
    let phase = v8::Integer::new_from_unsigned(scope, LOST).into();
    set_private_value(scope, context, LOST_SLOT, phase);
    Some(CONTEXT_LOST)
}

/// 记录 `getContext()` 的创建选项；`options` 不是对象时保留默认值，无返回值。
pub(crate) fn initialize_webgl_context_attributes<'s>(scope: &mut v8::PinScope<'s, '_>, context: Object<'s>, options: Value<'s>) {
    let attributes = super::webgl::WebGlContextAttributes::from_options(scope, options);
    if let Ok(value) = attributes.bind(scope) { set_private_value(scope, context, ATTRIBUTES_SLOT, value.into()); }
}

/// 返回创建选项的新副本；丢失上下文时返回 null。参数为 WebGL 上下文回调，非法 receiver 抛 TypeError。
pub(crate) fn webgl_get_context_attributes_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if receiver_version(scope, args.this()).is_none() { throw_type_error(scope, "Illegal invocation"); return; }
    if is_lost(scope, args.this()) { rv.set_null(); return; }
    let stored = get_private_value(scope, args.this(), ATTRIBUTES_SLOT).unwrap_or_else(|| v8::undefined(scope).into());
    let attributes = super::webgl::WebGlContextAttributes::from_options(scope, stored);
    if let Ok(value) = attributes.bind(scope) { rv.set(value.into()); }
}

/// 判断 receiver 的版本；`Some(true)` 为 WebGL2，非 WebGL 上下文返回 None。
fn receiver_version<'s>(scope: Scope<'_, 's, '_>, object: Object<'s>) -> Option<bool> {
    if api::WebGLRenderingContext::is_instance(scope, object) { Some(false) } else if api::WebGL2RenderingContext::is_instance(scope, object) { Some(true) } else { None }
}

/// 所有有状态方法的统一入口；回调数据是 [`METHODS`] 下标。
///
/// 非法 receiver、参数不足和对象类型不符抛 `TypeError`；其余错误按 WebGL 规范记录到错误位图，不抛异常。
pub(crate) fn webgl_state_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(webgl2) = receiver_version(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return; };
    let Some((method, name, length)) = args.data().uint32_value(scope).and_then(|index| METHODS.get(index as usize)).copied() else { return; };
    let context = args.this();
    let Some(realm) = context.get_creation_context(scope) else { return; };
    if args.length() < length {
        let plural = if length == 1 { "" } else { "s" };
        throw_type_error(scope, &format!("Failed to execute '{name}' on '{}': {length} argument{plural} required, but only {} present.", interface_name(webgl2), args.length()));
        return;
    }
    let mut call = Call { context, webgl2, name, args: &args, rv };
    // 返回对象属于上下文所在的 Realm；参数类型错误仍在同一 Realm 构造，与 Blink 的跨 Realm 调用一致。
    let scope = &mut v8::ContextScope::new(scope, realm);
    call.run(scope, method);
}

fn interface_name(webgl2: bool) -> &'static str {
    if webgl2 { "WebGL2RenderingContext" } else { "WebGLRenderingContext" }
}

/// 一次方法调用。
struct Call<'a, 's, 'r> {
    context: Object<'s>,
    webgl2: bool,
    name: &'static str,
    args: &'a v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'r, v8::Value>,
}

/// 对象参数的解析结果；`Err` 表示已抛出异常或记录错误，调用应立即结束。
type Handle<'s> = Result<Option<Object<'s>>, ()>;

impl<'s> Call<'_, 's, '_> {
    fn error(&self, scope: Scope<'_, 's, '_>, code: u32) { record_webgl_error(scope, self.context, code); }
    fn u32(&self, scope: Scope<'_, 's, '_>, index: i32) -> u32 { self.args.get(index).uint32_value(scope).unwrap_or(0) }
    fn i32(&self, scope: Scope<'_, 's, '_>, index: i32) -> i32 { self.args.get(index).int32_value(scope).unwrap_or(0) }
    /// GLfloat 参数：先收敛到单精度，再以双精度保存。
    fn f32(&self, scope: Scope<'_, 's, '_>, index: i32) -> f64 { f64::from(self.args.get(index).number_value(scope).unwrap_or(f64::NAN) as f32) }
    fn bool(&self, scope: Scope<'_, 's, '_>, index: i32) -> bool { self.args.get(index).boolean_value(scope) }
    /// 限制在 0..1；NaN 按 0 处理。
    fn unit(&self, scope: Scope<'_, 's, '_>, index: i32) -> f64 { let value = self.f32(scope, index); if value.is_nan() { 0.0 } else { value.clamp(0.0, 1.0) } }

    /// 解析 WebGL 对象参数；类型不符抛 TypeError，属于其他上下文记录 INVALID_OPERATION。
    fn handle(&self, scope: Scope<'_, 's, '_>, index: i32, interface: WebApiInterfaceDescriptor, nullable: bool) -> Handle<'s> {
        let value = self.args.get(index);
        if nullable && value.is_null_or_undefined() { return Ok(None); }
        let object = Object::try_from(value).ok().filter(|object| interface.is_instance(scope, *object));
        let Some(object) = object else {
            throw_type_error(scope, &format!("Failed to execute '{}' on '{}': parameter {} is not of type '{}'.", self.name, interface_name(self.webgl2), index + 1, interface.name()));
            return Err(());
        };
        if !self.owns(scope, object) { self.error(scope, INVALID_OPERATION); return Err(()); }
        Ok(Some(object))
    }

    fn owns(&self, scope: Scope<'_, 's, '_>, object: Object<'s>) -> bool {
        get_private_value(scope, object, OWNER_SLOT).is_some_and(|owner| owner.strict_equals(self.context.into()))
    }

    /// 必需且未删除的对象；已删除时记录 INVALID_VALUE。
    fn live(&self, scope: Scope<'_, 's, '_>, index: i32, interface: WebApiInterfaceDescriptor) -> Result<Object<'s>, ()> {
        let object = self.handle(scope, index, interface, false)?.ok_or(())?;
        if flag(scope, object, DELETED) { self.error(scope, INVALID_VALUE); return Err(()); }
        Ok(object)
    }

    fn create(&mut self, scope: Scope<'_, 's, '_>, interface: WebApiInterfaceDescriptor) -> Option<Object<'s>> {
        let object = v8::Object::new(scope);
        // Worker 不暴露部分构造器；没有公开原型时仍返回带原生品牌的对象。
        if let Some(prototype) = global_constructor_prototype(scope, interface.name()) { object.set_prototype(scope, prototype.into()); }
        interface.initialize(scope, object).ok()?;
        set_private_value(scope, object, OWNER_SLOT, self.context.into());
        self.rv.set(object.into());
        Some(object)
    }

    /// 当前顶点数组的状态表；未绑定时使用上下文默认表。
    fn vertex_state(&self, scope: Scope<'_, 's, '_>) -> Object<'s> {
        let table = state(scope, self.context);
        match read_object(scope, table, 34229) { Some(array) => state(scope, array), None => table }
    }

    fn run(&mut self, scope: Scope<'_, 's, '_>, method: Method) {
        use Method as M;
        if is_lost(scope, self.context) { self.run_lost(scope, method); return; }
        let _ = match method {
            M::CreateBuffer => { self.create(scope, api::WebGLBuffer::DESCRIPTOR); Ok(()) }
            M::CreateFramebuffer => { self.create(scope, api::WebGLFramebuffer::DESCRIPTOR); Ok(()) }
            M::CreateProgram => { self.create(scope, api::WebGLProgram::DESCRIPTOR); Ok(()) }
            M::CreateQuery => { self.create(scope, api::WebGLQuery::DESCRIPTOR); Ok(()) }
            M::CreateRenderbuffer => { self.create(scope, api::WebGLRenderbuffer::DESCRIPTOR); Ok(()) }
            M::CreateSampler => { self.create(scope, api::WebGLSampler::DESCRIPTOR); Ok(()) }
            M::CreateTexture => { self.create(scope, api::WebGLTexture::DESCRIPTOR); Ok(()) }
            M::CreateTransformFeedback => { self.create(scope, api::WebGLTransformFeedback::DESCRIPTOR); Ok(()) }
            M::CreateVertexArray => { self.create(scope, api::WebGLVertexArrayObject::DESCRIPTOR); Ok(()) }
            M::CreateShader => self.create_shader(scope),
            M::FenceSync => { if self.u32(scope, 0) == 37143 && self.u32(scope, 1) == 0 { self.create(scope, api::WebGLSync::DESCRIPTOR); } else { self.error(scope, INVALID_ENUM); self.rv.set_null(); } Ok(()) }
            M::DeleteBuffer => self.delete(scope, api::WebGLBuffer::DESCRIPTOR),
            M::DeleteFramebuffer => self.delete(scope, api::WebGLFramebuffer::DESCRIPTOR),
            M::DeleteProgram => self.delete(scope, api::WebGLProgram::DESCRIPTOR),
            M::DeleteQuery => self.delete(scope, api::WebGLQuery::DESCRIPTOR),
            M::DeleteRenderbuffer => self.delete(scope, api::WebGLRenderbuffer::DESCRIPTOR),
            M::DeleteSampler => self.delete(scope, api::WebGLSampler::DESCRIPTOR),
            M::DeleteShader => self.delete(scope, api::WebGLShader::DESCRIPTOR),
            M::DeleteSync => self.delete(scope, api::WebGLSync::DESCRIPTOR),
            M::DeleteTexture => self.delete(scope, api::WebGLTexture::DESCRIPTOR),
            M::DeleteTransformFeedback => self.delete(scope, api::WebGLTransformFeedback::DESCRIPTOR),
            M::DeleteVertexArray => self.delete(scope, api::WebGLVertexArrayObject::DESCRIPTOR),
            M::IsBuffer => self.is(scope, api::WebGLBuffer::DESCRIPTOR, true),
            M::IsFramebuffer => self.is(scope, api::WebGLFramebuffer::DESCRIPTOR, true),
            M::IsProgram => self.is(scope, api::WebGLProgram::DESCRIPTOR, false),
            M::IsQuery => self.is(scope, api::WebGLQuery::DESCRIPTOR, true),
            M::IsRenderbuffer => self.is(scope, api::WebGLRenderbuffer::DESCRIPTOR, true),
            M::IsSampler => self.is(scope, api::WebGLSampler::DESCRIPTOR, false),
            M::IsShader => self.is(scope, api::WebGLShader::DESCRIPTOR, false),
            M::IsSync => self.is(scope, api::WebGLSync::DESCRIPTOR, false),
            M::IsTexture => self.is(scope, api::WebGLTexture::DESCRIPTOR, true),
            M::IsTransformFeedback => self.is(scope, api::WebGLTransformFeedback::DESCRIPTOR, true),
            M::IsVertexArray => self.is(scope, api::WebGLVertexArrayObject::DESCRIPTOR, true),
            M::BindBuffer => self.bind_buffer(scope),
            M::BindBufferBase | M::BindBufferRange => self.bind_indexed_buffer(scope, method == M::BindBufferRange),
            M::BindFramebuffer => self.bind_framebuffer(scope),
            M::BindRenderbuffer => self.bind_simple(scope, 36161, 36007, api::WebGLRenderbuffer::DESCRIPTOR),
            M::BindTransformFeedback => self.bind_simple(scope, 36386, 36389, api::WebGLTransformFeedback::DESCRIPTOR),
            M::BindTexture => self.bind_texture(scope),
            M::BindSampler => self.bind_sampler(scope),
            M::BindVertexArray => self.handle(scope, 0, api::WebGLVertexArrayObject::DESCRIPTOR, true).map(|array| { let table = state(scope, self.context); self.bind(scope, table, 34229, array); }),
            M::BufferData => self.buffer_data(scope),
            M::GetBufferParameter => self.get_buffer_parameter(scope),
            M::GetIndexedParameter => self.get_indexed_parameter(scope),
            M::TexParameterf | M::TexParameteri => self.tex_parameter(scope),
            M::GetTexParameter => self.get_tex_parameter(scope),
            M::SamplerParameterf | M::SamplerParameteri => self.sampler_parameter(scope),
            M::GetSamplerParameter => self.get_sampler_parameter(scope),
            M::RenderbufferStorage => self.renderbuffer_storage(scope),
            M::GetRenderbufferParameter => self.get_renderbuffer_parameter(scope),
            M::FramebufferTexture2D | M::FramebufferRenderbuffer => self.framebuffer_attach(scope, method == M::FramebufferTexture2D),
            M::GetFramebufferAttachmentParameter => self.get_attachment_parameter(scope),
            M::CheckFramebufferStatus => { self.check_framebuffer(scope); Ok(()) }
            M::ShaderSource | M::CompileShader | M::GetShaderSource | M::GetShaderInfoLog | M::GetShaderParameter => self.shader(scope, method),
            M::AttachShader | M::DetachShader | M::GetAttachedShaders => self.attachments(scope, method),
            M::LinkProgram | M::ValidateProgram | M::UseProgram | M::GetProgramInfoLog | M::GetProgramParameter | M::BindAttribLocation | M::GetAttribLocation | M::GetActiveAttrib | M::GetActiveUniform | M::GetUniformBlockIndex | M::GetUniformLocation => self.program(scope, method),
            M::GetUniform => self.get_uniform(scope),
            M::EnableVertexAttribArray | M::DisableVertexAttribArray | M::VertexAttribPointer | M::VertexAttribIPointer | M::VertexAttribDivisor | M::GetVertexAttrib | M::GetVertexAttribOffset => { self.vertex_attribute(scope, method); Ok(()) }
            M::VertexAttrib1f => { self.vertex_value(scope, 1, false); Ok(()) }
            M::VertexAttrib2f => { self.vertex_value(scope, 2, false); Ok(()) }
            M::VertexAttrib3f => { self.vertex_value(scope, 3, false); Ok(()) }
            M::VertexAttrib4f => { self.vertex_value(scope, 4, false); Ok(()) }
            M::VertexAttrib1fv => { self.vertex_value(scope, 1, true); Ok(()) }
            M::VertexAttrib2fv => { self.vertex_value(scope, 2, true); Ok(()) }
            M::VertexAttrib3fv => { self.vertex_value(scope, 3, true); Ok(()) }
            M::VertexAttrib4fv => { self.vertex_value(scope, 4, true); Ok(()) }
            M::DrawArrays | M::DrawArraysInstanced | M::DrawElements | M::DrawElementsInstanced | M::DrawRangeElements => { self.draw(scope); Ok(()) }
            _ => match uniform_shape(method) {
                Some(shape) => self.set_uniform(scope, shape),
                None => { self.fixed_state(scope, method); Ok(()) }
            },
        };
    }

    /// 丢失期间：创建类返回无效对象，查询返回空值，其余不产生效果（真 Chrome 154 实测）。
    fn run_lost(&mut self, scope: Scope<'_, 's, '_>, method: Method) {
        use Method as M;
        let interface = match method {
            M::CreateBuffer => api::WebGLBuffer::DESCRIPTOR,
            M::CreateFramebuffer => api::WebGLFramebuffer::DESCRIPTOR,
            M::CreateProgram => api::WebGLProgram::DESCRIPTOR,
            M::CreateRenderbuffer => api::WebGLRenderbuffer::DESCRIPTOR,
            M::CreateShader => api::WebGLShader::DESCRIPTOR,
            M::CreateTexture => api::WebGLTexture::DESCRIPTOR,
            _ => {
                match method {
                    M::CheckFramebufferStatus => self.rv.set(v8::Integer::new(scope, 36061).into()),
                    M::GetAttribLocation => self.rv.set(v8::Integer::new(scope, -1).into()),
                    M::GetVertexAttribOffset => self.rv.set(v8::Integer::new(scope, 0).into()),
                    _ if self.name.starts_with("is") => self.rv.set(v8::Boolean::new(scope, false).into()),
                    _ if self.name.starts_with("get") => self.rv.set_null(),
                    _ => {}
                }
                return;
            }
        };
        if let Some(object) = self.create(scope, interface) { set_flag(scope, object, DELETED); }
    }

    fn delete(&mut self, scope: Scope<'_, 's, '_>, interface: WebApiInterfaceDescriptor) -> Result<(), ()> {
        let Some(object) = self.handle(scope, 0, interface, true)? else { return Ok(()); };
        if flag(scope, object, DELETED) { return Ok(()); }
        if matches!(interface.name(), "WebGLProgram" | "WebGLShader") {
            // 仍被附着的着色器和当前程序只标记待删除，最后一个引用释放时才失效。
            let info = state(scope, object);
            write_bool(scope, info, DELETE_STATUS, true);
            self.adjust_references(scope, object, 0.0);
            return Ok(());
        }
        set_flag(scope, object, DELETED);
        // 删除时解除当前上下文里的绑定。
        let tables = [state(scope, self.context), self.vertex_state(scope)];
        for table in tables {
            let names = table.get_own_property_names(scope, Default::default());
            for index in 0..names.map_or(0, |names| names.length()) {
                let Some(key) = names.and_then(|names| names.get_index(scope, index)).and_then(|key| key.uint32_value(scope)) else { continue; };
                if read(scope, table, key).is_some_and(|value| value.strict_equals(object.into())) {
                    let null = v8::null(scope).into();
                    write(scope, table, key, null);
                }
            }
        }
        Ok(())
    }

    /// 调整程序或着色器的引用计数；计数归零且已请求删除时对象失效，程序失效会一并释放它附着的着色器。
    fn adjust_references(&self, scope: Scope<'_, 's, '_>, object: Object<'s>, delta: f64) {
        let info = state(scope, object);
        let references = read_number(scope, info, REFERENCES).unwrap_or(0.0) + delta;
        write_number(scope, info, REFERENCES, references);
        if references > 0.0 || !read(scope, info, DELETE_STATUS).is_some_and(|value| value.is_true()) { return; }
        set_flag(scope, object, DELETED);
        if api::WebGLProgram::DESCRIPTOR.is_instance(scope, object) {
            for shader in self.attached(scope, info).into_iter().flatten() { self.adjust_references(scope, shader, -1.0); }
        }
    }

    /// `is*` 查询；`needs_bind` 表示对象要绑定过一次才算存在。
    fn is(&mut self, scope: Scope<'_, 's, '_>, interface: WebApiInterfaceDescriptor, needs_bind: bool) -> Result<(), ()> {
        let value = self.args.get(0);
        let valid = if value.is_null_or_undefined() { false } else {
            let Some(object) = Object::try_from(value).ok().filter(|object| interface.is_instance(scope, *object)) else { return self.handle(scope, 0, interface, false).map(|_| ()); };
            self.owns(scope, object) && !flag(scope, object, DELETED) && (!needs_bind || flag(scope, object, BOUND))
        };
        self.rv.set(v8::Boolean::new(scope, valid).into());
        Ok(())
    }

    /// 写入绑定点；已删除的对象记录 INVALID_OPERATION 并返回 false。
    fn bind(&self, scope: Scope<'_, 's, '_>, table: Object<'s>, key: u32, object: Option<Object<'s>>) -> bool {
        let value = match object {
            Some(object) if flag(scope, object, DELETED) => { self.error(scope, INVALID_OPERATION); return false; }
            Some(object) => { set_flag(scope, object, BOUND); object.into() }
            None => v8::null(scope).into(),
        };
        write(scope, table, key, value);
        true
    }

    fn bind_simple(&mut self, scope: Scope<'_, 's, '_>, target: u32, key: u32, interface: WebApiInterfaceDescriptor) -> Result<(), ()> {
        let object = self.handle(scope, 1, interface, true)?;
        if self.u32(scope, 0) != target { self.error(scope, INVALID_ENUM); return Err(()); }
        let table = state(scope, self.context);
        self.bind(scope, table, key, object);
        Ok(())
    }

    /// 缓冲区目标对应的绑定参数枚举。
    fn buffer_binding(&self, target: u32) -> Option<u32> {
        match target {
            34962 => Some(34964),
            34963 => Some(34965),
            _ if !self.webgl2 => None,
            36662 => Some(36662),
            36663 => Some(36663),
            35051 => Some(35053),
            35052 => Some(35055),
            35982 => Some(35983),
            35345 => Some(35368),
            _ => None,
        }
    }

    /// 绑定点所在的状态表；元素数组缓冲区属于顶点数组对象。
    fn buffer_table(&self, scope: Scope<'_, 's, '_>, key: u32) -> Object<'s> {
        if key == 34965 { self.vertex_state(scope) } else { state(scope, self.context) }
    }

    fn bind_buffer(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let buffer = self.handle(scope, 1, api::WebGLBuffer::DESCRIPTOR, true)?;
        let target = self.u32(scope, 0);
        let Some(key) = self.buffer_binding(target) else { self.error(scope, INVALID_ENUM); return Err(()); };
        self.bind_buffer_to(scope, target, key, buffer);
        Ok(())
    }

    /// 元素数组缓冲区不能与其他目标混用（COPY 目标除外）。
    fn bind_buffer_to(&self, scope: Scope<'_, 's, '_>, target: u32, key: u32, buffer: Option<Object<'s>>) -> bool {
        if let Some(buffer) = buffer && !matches!(target, 36662 | 36663) {
            let info = state(scope, buffer);
            let element = target == 34963;
            match text_key(scope, info, "element").map(|value| value.is_true()) {
                Some(previous) if previous != element => { self.error(scope, INVALID_OPERATION); return false; }
                Some(_) => {}
                None => { let value = v8::Boolean::new(scope, element).into(); set_text_key(scope, info, "element", value); }
            }
        }
        let table = self.buffer_table(scope, key);
        self.bind(scope, table, key, buffer)
    }

    fn bind_indexed_buffer(&mut self, scope: Scope<'_, 's, '_>, range: bool) -> Result<(), ()> {
        let buffer = self.handle(scope, 2, api::WebGLBuffer::DESCRIPTOR, true)?;
        let (target, index) = (self.u32(scope, 0), self.u32(scope, 1));
        let limit = match target { 35982 => 4, 35345 => 24, _ => { self.error(scope, INVALID_ENUM); return Err(()); } };
        if index >= limit { self.error(scope, INVALID_VALUE); return Err(()); }
        let key = self.buffer_binding(target).ok_or(())?;
        if !self.bind_buffer_to(scope, target, key, buffer) { return Err(()); }
        let table = state(scope, self.context);
        let slot = INDEXED_KEY + (target & 0xFFFF) * 256 + index * 4;
        self.bind(scope, table, slot, buffer);
        let (offset, size) = if range { (self.f32(scope, 3), self.f32(scope, 4)) } else { (0.0, 0.0) };
        write_number(scope, table, slot + 1, offset);
        write_number(scope, table, slot + 2, size);
        Ok(())
    }

    fn get_indexed_parameter(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let (pname, index) = (self.u32(scope, 0), self.u32(scope, 1));
        let (target, part) = match pname { 35983 => (35982, 0), 35972 => (35982, 1), 35973 => (35982, 2), 35368 => (35345, 0), 35369 => (35345, 1), 35370 => (35345, 2), _ => { self.error(scope, INVALID_ENUM); self.rv.set_null(); return Err(()); } };
        if index >= if target == 35982 { 4 } else { 24 } { self.error(scope, INVALID_VALUE); self.rv.set_null(); return Err(()); }
        let table = state(scope, self.context);
        let value = read(scope, table, INDEXED_KEY + (target & 0xFFFF) * 256 + index * 4 + part);
        self.rv.set(match value { Some(value) => value, None if part == 0 => v8::null(scope).into(), None => v8::Integer::new(scope, 0).into() });
        Ok(())
    }

    fn bind_framebuffer(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let object = self.handle(scope, 1, api::WebGLFramebuffer::DESCRIPTOR, true)?;
        let table = state(scope, self.context);
        let keys: &[u32] = match self.u32(scope, 0) { 36160 => &[36006, 36010], 36009 if self.webgl2 => &[36006], 36008 if self.webgl2 => &[36010], _ => { self.error(scope, INVALID_ENUM); return Err(()); } };
        for key in keys { if !self.bind(scope, table, *key, object) { break; } }
        Ok(())
    }

    /// 纹理目标在每个单元里的序号；非法目标返回 None。
    fn texture_target(&self, target: u32) -> Option<u32> {
        match target { 3553 => Some(0), 34067 => Some(1), 32879 if self.webgl2 => Some(2), 35866 if self.webgl2 => Some(3), _ => None }
    }

    fn active_unit(&self, scope: Scope<'_, 's, '_>) -> u32 {
        let table = state(scope, self.context);
        read_number(scope, table, 34016).map_or(0, |value| value as u32 - 33984)
    }

    fn bound_texture(&self, scope: Scope<'_, 's, '_>, target: u32) -> Option<Object<'s>> {
        let index = self.texture_target(target)?;
        let key = TEXTURE_KEY + self.active_unit(scope) * 8 + index;
        let table = state(scope, self.context);
        read_object(scope, table, key)
    }

    fn bind_texture(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let texture = self.handle(scope, 1, api::WebGLTexture::DESCRIPTOR, true)?;
        let target = self.u32(scope, 0);
        let Some(index) = self.texture_target(target) else { self.error(scope, INVALID_ENUM); return Err(()); };
        if let Some(texture) = texture {
            let info = state(scope, texture);
            match read_number(scope, info, 1) {
                Some(previous) if previous as u32 != target => { self.error(scope, INVALID_OPERATION); return Err(()); }
                Some(_) => {}
                None => write_number(scope, info, 1, f64::from(target)),
            }
        }
        let key = TEXTURE_KEY + self.active_unit(scope) * 8 + index;
        let table = state(scope, self.context);
        self.bind(scope, table, key, texture);
        Ok(())
    }

    fn bind_sampler(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let sampler = self.handle(scope, 1, api::WebGLSampler::DESCRIPTOR, true)?;
        let unit = self.u32(scope, 0);
        if unit >= TEXTURE_UNITS { self.error(scope, INVALID_VALUE); return Err(()); }
        let table = state(scope, self.context);
        self.bind(scope, table, TEXTURE_KEY + unit * 8 + 7, sampler);
        Ok(())
    }

    fn buffer_data(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let usage = self.u32(scope, 2);
        let Some(key) = self.buffer_binding(self.u32(scope, 0)) else { self.error(scope, INVALID_ENUM); return Err(()); };
        let valid = matches!(usage, 35040 | 35044 | 35048) || (self.webgl2 && matches!(usage, 35041 | 35042 | 35045 | 35046 | 35049 | 35050));
        if !valid { self.error(scope, INVALID_ENUM); return Err(()); }
        let data = self.args.get(1);
        let size = if let Ok(view) = v8::Local::<v8::ArrayBufferView>::try_from(data) { view.byte_length() as f64 } else if let Ok(buffer) = v8::Local::<v8::ArrayBuffer>::try_from(data) { buffer.byte_length() as f64 } else { data.number_value(scope).unwrap_or(0.0) };
        if data.is_null() || size < 0.0 { self.error(scope, INVALID_VALUE); return Err(()); }
        let table = self.buffer_table(scope, key);
        let Some(buffer) = read_object(scope, table, key) else { self.error(scope, INVALID_OPERATION); return Err(()); };
        let info = state(scope, buffer);
        write_number(scope, info, 34660, size);
        write_number(scope, info, 34661, f64::from(usage));
        Ok(())
    }

    fn get_buffer_parameter(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let pname = self.u32(scope, 1);
        self.rv.set_null();
        let Some(key) = self.buffer_binding(self.u32(scope, 0)).filter(|_| matches!(pname, 34660 | 34661)) else { self.error(scope, INVALID_ENUM); return Err(()); };
        let table = self.buffer_table(scope, key);
        let value = match read_object(scope, table, key) {
            Some(buffer) => { let info = state(scope, buffer); read_number(scope, info, pname).unwrap_or(if pname == 34661 { 35044.0 } else { 0.0 }) }
            None => { self.error(scope, INVALID_OPERATION); 0.0 }
        };
        self.rv.set(v8::Number::new(scope, value).into());
        Ok(())
    }

    /// 纹理与采样器参数的默认值；未知参数返回 None。
    fn texture_default(&self, pname: u32) -> Option<f64> {
        Some(match pname {
            10240 => 9729.0,
            10241 => 9986.0,
            10242 | 10243 => 10497.0,
            34046 => 1.0,
            _ if !self.webgl2 => return None,
            32882 => 10497.0,
            33082 => -1000.0,
            33083 | 33085 => 1000.0,
            33084 | 34892 | 33503 | 37167 => 0.0,
            34893 => 515.0,
            _ => return None,
        })
    }

    /// 校验纹理参数取值，返回应记录的错误码。
    fn texture_value_error(&self, pname: u32, value: f64) -> Option<u32> {
        let code = value as u32;
        let valid = match pname {
            10240 => matches!(code, 9728 | 9729),
            10241 => matches!(code, 9728 | 9729 | 9984..=9987),
            10242 | 10243 | 32882 => matches!(code, 33071 | 33648 | 10497),
            34892 => matches!(code, 0 | 34894),
            34893 => (512..=519).contains(&code),
            34046 => return (value.is_nan() || value < 1.0).then_some(INVALID_VALUE),
            33084 | 33085 => return (value < 0.0).then_some(INVALID_VALUE),
            37167 | 33503 => false,
            _ => true,
        };
        (!valid).then_some(INVALID_ENUM)
    }

    fn tex_parameter(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let (target, pname, value) = (self.u32(scope, 0), self.u32(scope, 1), self.args.get(2).number_value(scope).unwrap_or(0.0));
        if self.texture_target(target).is_none() || self.texture_default(pname).is_none() { self.error(scope, INVALID_ENUM); return Err(()); }
        let Some(texture) = self.bound_texture(scope, target) else { self.error(scope, INVALID_OPERATION); return Err(()); };
        if let Some(code) = self.texture_value_error(pname, value) { self.error(scope, code); return Err(()); }
        let info = state(scope, texture);
        write_number(scope, info, pname, value);
        Ok(())
    }

    fn get_tex_parameter(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let (target, pname) = (self.u32(scope, 0), self.u32(scope, 1));
        self.rv.set_null();
        if self.texture_target(target).is_none() { self.error(scope, INVALID_ENUM); return Err(()); }
        let Some(texture) = self.bound_texture(scope, target) else { self.error(scope, INVALID_OPERATION); return Err(()); };
        let Some(default) = self.texture_default(pname) else { self.error(scope, INVALID_ENUM); return Err(()); };
        let info = state(scope, texture);
        let value = read_number(scope, info, pname).unwrap_or(default);
        self.rv.set(if pname == 37167 { v8::Boolean::new(scope, value != 0.0).into() } else { v8::Number::new(scope, value).into() });
        Ok(())
    }

    fn sampler_parameter(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let sampler = self.live(scope, 0, api::WebGLSampler::DESCRIPTOR)?;
        let (pname, value) = (self.u32(scope, 1), self.args.get(2).number_value(scope).unwrap_or(0.0));
        if !matches!(pname, 10240..=10243 | 32882 | 33082 | 33083 | 34892 | 34893 | 34046) { self.error(scope, INVALID_ENUM); return Err(()); }
        if let Some(code) = self.texture_value_error(pname, value) { self.error(scope, code); return Err(()); }
        let info = state(scope, sampler);
        write_number(scope, info, pname, value);
        Ok(())
    }

    fn get_sampler_parameter(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        self.rv.set_null();
        let sampler = self.live(scope, 0, api::WebGLSampler::DESCRIPTOR)?;
        let pname = self.u32(scope, 1);
        let Some(default) = self.texture_default(pname).filter(|_| !matches!(pname, 33084 | 33085 | 33503 | 37167)) else { self.error(scope, INVALID_ENUM); return Err(()); };
        let info = state(scope, sampler);
        let value = read_number(scope, info, pname).unwrap_or(default);
        self.rv.set(v8::Number::new(scope, value).into());
        Ok(())
    }

    fn renderbuffer_storage(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let (format, width, height) = (self.u32(scope, 1), self.i32(scope, 2), self.i32(scope, 3));
        if self.u32(scope, 0) != 36161 { self.error(scope, INVALID_ENUM); return Err(()); }
        let table = state(scope, self.context);
        let Some(buffer) = read_object(scope, table, 36007) else { self.error(scope, INVALID_OPERATION); return Err(()); };
        if width < 0 || height < 0 { self.error(scope, INVALID_VALUE); return Err(()); }
        if renderbuffer_bits(format).is_none() { self.error(scope, INVALID_ENUM); return Err(()); }
        let info = state(scope, buffer);
        write_number(scope, info, 36162, f64::from(width));
        write_number(scope, info, 36163, f64::from(height));
        write_number(scope, info, 36164, f64::from(format));
        Ok(())
    }

    fn get_renderbuffer_parameter(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let pname = self.u32(scope, 1);
        self.rv.set_null();
        if self.u32(scope, 0) != 36161 || !matches!(pname, 36162..=36164 | 36176..=36181 | 36011) || (pname == 36011 && !self.webgl2) { self.error(scope, INVALID_ENUM); return Err(()); }
        let table = state(scope, self.context);
        let Some(buffer) = read_object(scope, table, 36007) else { self.error(scope, INVALID_OPERATION); return Err(()); };
        let info = state(scope, buffer);
        let stored = read_number(scope, info, pname);
        let value = match pname {
            36176..=36181 => read_number(scope, info, 36164).and_then(|format| renderbuffer_bits(format as u32)).map_or(0, |bits| bits[(pname - 36176) as usize]).into(),
            36164 => stored.unwrap_or(32854.0),
            _ => stored.unwrap_or(0.0),
        };
        self.rv.set(v8::Number::new(scope, value).into());
        Ok(())
    }

    /// 目标对应的当前帧缓冲；非法目标返回 Err，默认帧缓冲返回 Ok(None)。
    fn framebuffer(&self, scope: Scope<'_, 's, '_>) -> Handle<'s> {
        let key = match self.u32(scope, 0) { 36160 => 36006, 36009 if self.webgl2 => 36006, 36008 if self.webgl2 => 36010, _ => { self.error(scope, INVALID_ENUM); return Err(()); } };
        let table = state(scope, self.context);
        Ok(read_object(scope, table, key))
    }

    fn valid_attachment(attachment: u32) -> bool { matches!(attachment, 36064..=36079 | 36096 | 36128 | 33306) }

    fn framebuffer_attach(&mut self, scope: Scope<'_, 's, '_>, texture: bool) -> Result<(), ()> {
        let object = if texture { self.handle(scope, 3, api::WebGLTexture::DESCRIPTOR, true)? } else { self.handle(scope, 3, api::WebGLRenderbuffer::DESCRIPTOR, true)? };
        let framebuffer = self.framebuffer(scope)?;
        let attachment = self.u32(scope, 1);
        if !Self::valid_attachment(attachment) { self.error(scope, INVALID_ENUM); return Err(()); }
        let Some(framebuffer) = framebuffer else { self.error(scope, INVALID_OPERATION); return Err(()); };
        let info = state(scope, framebuffer);
        let value = object.map_or_else(|| v8::null(scope).into(), Into::into);
        write(scope, info, attachment, value);
        let face = if texture { self.u32(scope, 2) } else { 0 };
        write_number(scope, info, attachment + 0x1_0000, if (34069..=34074).contains(&face) { f64::from(face) } else { 0.0 });
        let level = if texture { f64::from(self.i32(scope, 4)) } else { 0.0 };
        write_number(scope, info, attachment + 0x2_0000, level);
        Ok(())
    }

    fn get_attachment_parameter(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        self.rv.set_null();
        let framebuffer = self.framebuffer(scope)?;
        let (attachment, pname) = (self.u32(scope, 1), self.u32(scope, 2));
        let Some(framebuffer) = framebuffer else {
            // 默认帧缓冲：WebGL1 不允许查询，WebGL2 只接受 BACK/DEPTH/STENCIL。
            if self.webgl2 && matches!(attachment, 1029 | 6145 | 6146) {
                if pname == 36048 { self.rv.set(v8::Integer::new(scope, 33304).into()); } else { self.error(scope, INVALID_ENUM); }
            } else { self.error(scope, if self.webgl2 { INVALID_ENUM } else { INVALID_OPERATION }); }
            return Err(());
        };
        if !Self::valid_attachment(attachment) { self.error(scope, INVALID_ENUM); return Err(()); }
        let info = state(scope, framebuffer);
        let object = read_object(scope, info, attachment);
        let is_texture = object.is_some_and(|object| api::WebGLTexture::is_instance(scope, object));
        let value: Value<'s> = match (pname, object) {
            (36048, None) => v8::Integer::new(scope, 0).into(),
            (36048, Some(_)) => v8::Integer::new(scope, if is_texture { 5890 } else { 36161 }).into(),
            (36049, Some(object)) => object.into(),
            (36049, None) if self.webgl2 => v8::null(scope).into(),
            (36050, Some(_)) if is_texture => { let value = read_number(scope, info, attachment + 0x2_0000).unwrap_or(0.0); v8::Number::new(scope, value).into() }
            (36051, Some(_)) if is_texture => { let value = read_number(scope, info, attachment + 0x1_0000).unwrap_or(0.0); v8::Number::new(scope, value).into() }
            _ => { self.error(scope, INVALID_ENUM); return Err(()); }
        };
        self.rv.set(value);
        Ok(())
    }

    fn check_framebuffer(&mut self, scope: Scope<'_, 's, '_>) {
        let status = match self.framebuffer(scope) {
            Err(()) => 0,
            Ok(None) => 36053,
            Ok(Some(framebuffer)) => {
                let info = state(scope, framebuffer);
                let attached = (36064..=36079).chain([36096, 36128, 33306]).any(|attachment| read_object(scope, info, attachment).is_some());
                if attached { 36053 } else { 36055 }
            }
        };
        self.rv.set(v8::Integer::new(scope, status).into());
    }

    fn create_shader(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        let kind = self.u32(scope, 0);
        if !matches!(kind, 35632 | 35633) { self.error(scope, INVALID_ENUM); self.rv.set_null(); return Err(()); }
        if let Some(shader) = self.create(scope, api::WebGLShader::DESCRIPTOR) { let info = state(scope, shader); write_number(scope, info, 35663, f64::from(kind)); }
        Ok(())
    }

    fn text(&self, scope: Scope<'_, 's, '_>, table: Object<'s>, key: &str) -> String {
        text_key(scope, table, key).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default()
    }

    fn set_text(&self, scope: Scope<'_, 's, '_>, table: Object<'s>, key: &str, value: &str) {
        if let Some(value) = v8_string(scope, value) { set_text_key(scope, table, key, value.into()); }
    }

    fn shader(&mut self, scope: Scope<'_, 's, '_>, method: Method) -> Result<(), ()> {
        if self.name.starts_with("get") { self.rv.set_null(); }
        let shader = self.live(scope, 0, api::WebGLShader::DESCRIPTOR)?;
        let info = state(scope, shader);
        match method {
            Method::ShaderSource => {
                let Some(source) = self.args.get(1).to_string(scope) else { return Err(()); };
                set_text_key(scope, info, "source", source.into());
            }
            Method::CompileShader => {
                let source = self.text(scope, info, "source");
                let vertex = read_number(scope, info, 35663) == Some(35633.0);
                let (compiled, log, interface) = match webgl_glsl::compile(&source, vertex, self.webgl2) {
                    Ok(interface) => (true, String::new(), serde_json::to_string(&interface).unwrap_or_default()),
                    Err(log) => (false, log, String::new()),
                };
                write_bool(scope, info, 35713, compiled);
                self.set_text(scope, info, "log", &log);
                self.set_text(scope, info, "interface", &interface);
            }
            Method::GetShaderSource | Method::GetShaderInfoLog => {
                let value = self.text(scope, info, if method == Method::GetShaderSource { "source" } else { "log" });
                if let Some(value) = v8_string(scope, &value) { self.rv.set(value.into()); }
            }
            _ => {
                let pname = self.u32(scope, 1);
                let value: Value<'s> = match pname {
                    DELETE_STATUS | 35713 => read(scope, info, pname).unwrap_or_else(|| v8::Boolean::new(scope, false).into()),
                    35663 => read(scope, info, pname).unwrap_or_else(|| v8::null(scope).into()),
                    37297 => v8::Boolean::new(scope, true).into(),
                    _ => { self.error(scope, INVALID_ENUM); return Err(()); }
                };
                self.rv.set(value);
            }
        }
        Ok(())
    }

    /// 程序上附着的两个着色器：0 为顶点，1 为片段。
    fn attached(&self, scope: Scope<'_, 's, '_>, info: Object<'s>) -> [Option<Object<'s>>; 2] { [read_object(scope, info, 1), read_object(scope, info, 2)] }

    fn attachments(&mut self, scope: Scope<'_, 's, '_>, method: Method) -> Result<(), ()> {
        if method == Method::GetAttachedShaders { self.rv.set_null(); }
        let program = self.live(scope, 0, api::WebGLProgram::DESCRIPTOR)?;
        let info = state(scope, program);
        if method == Method::GetAttachedShaders {
            let shaders = self.attached(scope, info).into_iter().flatten().map(Into::into).collect::<Vec<Value<'s>>>();
            self.rv.set(v8::Array::new_with_elements(scope, &shaders).into());
            return Ok(());
        }
        let shader = self.live(scope, 1, api::WebGLShader::DESCRIPTOR)?;
        let kind = state(scope, shader);
        let slot = if read_number(scope, kind, 35663) == Some(35633.0) { 1 } else { 2 };
        let current = read_object(scope, info, slot);
        if method == Method::AttachShader {
            if current.is_some() { self.error(scope, INVALID_OPERATION); return Err(()); }
            write(scope, info, slot, shader.into());
            self.adjust_references(scope, shader, 1.0);
        } else if current.is_some_and(|current| current.strict_equals(shader.into())) {
            let null = v8::null(scope).into();
            write(scope, info, slot, null);
            self.adjust_references(scope, shader, -1.0);
        } else { self.error(scope, INVALID_OPERATION); return Err(()); }
        Ok(())
    }

    /// 链接：检查两个着色器，合并活动变量并分配 attribute 位置；返回失败日志。
    fn link(&self, scope: Scope<'_, 's, '_>, info: Object<'s>) -> Result<Linked, &'static str> {
        let shaders = self.attached(scope, info);
        if shaders.iter().all(Option::is_none) { return Err("No compiled shaders.\n"); }
        let [Some(vertex), Some(fragment)] = shaders else { return Err("The program must contain objects to form both a vertex and fragment shader.\n"); };
        let mut parts = Vec::new();
        for (shader, log) in [(vertex, "Vertex shader is not compiled.\n"), (fragment, "Fragment shader is not compiled.\n")] {
            let table = state(scope, shader);
            if !read(scope, table, 35713).is_some_and(|value| value.is_true()) { return Err(log); }
            parts.push(serde_json::from_str::<Interface>(&self.text(scope, table, "interface")).unwrap_or_default());
        }
        let fragment = parts.pop().unwrap_or_default();
        let mut merged = parts.pop().unwrap_or_default();
        for uniform in fragment.uniforms { if !merged.uniforms.iter().any(|known| known.name == uniform.name) { merged.uniforms.push(uniform); } }
        merged.uniforms.sort_by_key(|uniform| webgl_glsl::is_sampler(uniform.kind));
        for block in fragment.blocks { if !merged.blocks.contains(&block) { merged.blocks.push(block); } }
        let requested = serde_json::from_str::<Vec<(String, u32)>>(&self.text(scope, info, "locations")).unwrap_or_default();
        let mut locations = merged.attributes.iter().map(|attribute| requested.iter().rev().find(|(name, _)| *name == attribute.name).map(|(_, location)| *location)).collect::<Vec<_>>();
        for index in 0..locations.len() {
            if locations[index].is_none() { locations[index] = (0..VERTEX_ATTRIBUTES).find(|candidate| !locations.contains(&Some(*candidate))); }
        }
        Ok(Linked { interface: merged, locations: locations.into_iter().map(|location| location.unwrap_or(0)).collect() })
    }

    fn linked(&self, scope: Scope<'_, 's, '_>, info: Object<'s>) -> Option<Linked> {
        if !read(scope, info, 35714).is_some_and(|value| value.is_true()) { return None; }
        serde_json::from_str(&self.text(scope, info, "linked")).ok()
    }

    fn program(&mut self, scope: Scope<'_, 's, '_>, method: Method) -> Result<(), ()> {
        if self.name.starts_with("get") { self.rv.set_null(); }
        if method == Method::UseProgram {
            let program = self.handle(scope, 0, api::WebGLProgram::DESCRIPTOR, true)?;
            if let Some(program) = program {
                let info = state(scope, program);
                if read(scope, info, DELETE_STATUS).is_some_and(|value| value.is_true()) || self.linked(scope, info).is_none() { self.error(scope, INVALID_OPERATION); return Err(()); }
            }
            let table = state(scope, self.context);
            let previous = read_object(scope, table, 35725);
            let value = program.map_or_else(|| v8::null(scope).into(), Into::into);
            write(scope, table, 35725, value);
            // 先增后减，重复设置同一程序时计数不变。
            if let Some(program) = program { self.adjust_references(scope, program, 1.0); }
            if let Some(previous) = previous { self.adjust_references(scope, previous, -1.0); }
            return Ok(());
        }
        let program = self.live(scope, 0, api::WebGLProgram::DESCRIPTOR)?;
        let info = state(scope, program);
        let linked = self.linked(scope, info);
        match method {
            Method::LinkProgram => {
                let result = self.link(scope, info);
                write_bool(scope, info, 35714, result.is_ok());
                self.set_text(scope, info, "log", result.as_ref().err().copied().unwrap_or_default());
                self.set_text(scope, info, "linked", &result.ok().and_then(|linked| serde_json::to_string(&linked).ok()).unwrap_or_default());
                // 重新链接会清空 uniform 值。
                let values = new_null_prototype_object(scope).into();
                set_text_key(scope, info, "uniforms", values);
            }
            Method::ValidateProgram => write_bool(scope, info, 35715, linked.is_some()),
            Method::GetProgramInfoLog => { let log = self.text(scope, info, "log"); if let Some(log) = v8_string(scope, &log) { self.rv.set(log.into()); } }
            Method::GetProgramParameter => {
                let interface = linked.map(|linked| linked.interface).unwrap_or_default();
                let shaders = self.attached(scope, info).iter().flatten().count();
                let value: Value<'s> = match self.u32(scope, 1) {
                    pname @ (DELETE_STATUS | 35714 | 35715) => read(scope, info, pname).unwrap_or_else(|| v8::Boolean::new(scope, false).into()),
                    35717 => v8::Integer::new(scope, shaders as i32).into(),
                    35721 => v8::Integer::new(scope, interface.attributes.len() as i32).into(),
                    35718 => v8::Integer::new(scope, interface.uniforms.len() as i32).into(),
                    35382 if self.webgl2 => v8::Integer::new(scope, interface.blocks.len() as i32).into(),
                    35971 if self.webgl2 => v8::Integer::new(scope, 0).into(),
                    35967 if self.webgl2 => v8::Integer::new(scope, 35980).into(),
                    37297 => v8::Boolean::new(scope, true).into(),
                    _ => { self.error(scope, INVALID_ENUM); return Err(()); }
                };
                self.rv.set(value);
            }
            Method::BindAttribLocation => {
                let location = self.u32(scope, 1);
                if location >= VERTEX_ATTRIBUTES { self.error(scope, INVALID_VALUE); return Err(()); }
                let name = self.args.get(2).to_rust_string_lossy(scope);
                let mut locations = serde_json::from_str::<Vec<(String, u32)>>(&self.text(scope, info, "locations")).unwrap_or_default();
                locations.retain(|(known, _)| *known != name);
                locations.push((name, location));
                self.set_text(scope, info, "locations", &serde_json::to_string(&locations).unwrap_or_default());
            }
            Method::GetAttribLocation => {
                self.rv.set(v8::Integer::new(scope, -1).into());
                let Some(linked) = linked else { self.error(scope, INVALID_OPERATION); return Err(()); };
                let name = self.args.get(1).to_rust_string_lossy(scope);
                if let Some(index) = linked.interface.attributes.iter().position(|attribute| attribute.name == name) { self.rv.set(v8::Integer::new_from_unsigned(scope, linked.locations[index]).into()); }
            }
            Method::GetUniformLocation => {
                let Some(linked) = linked else { self.error(scope, INVALID_OPERATION); return Err(()); };
                let name = self.args.get(1).to_rust_string_lossy(scope);
                let Some((uniform, element)) = find_uniform(&linked.interface.uniforms, &name) else { return Ok(()); };
                let location = v8::Object::new(scope);
                if let Some(prototype) = global_constructor_prototype(scope, "WebGLUniformLocation") { location.set_prototype(scope, prototype.into()); }
                if api::WebGLUniformLocation::DESCRIPTOR.initialize(scope, location).is_err() { return Err(()); }
                set_private_value(scope, location, OWNER_SLOT, program.into());
                let table = state(scope, location);
                self.set_text(scope, table, "name", &uniform.name);
                write_number(scope, table, 0, f64::from(element));
                write_number(scope, table, 1, f64::from(uniform.kind));
                write_number(scope, table, 2, f64::from(uniform.size));
                self.rv.set(location.into());
            }
            Method::GetActiveAttrib | Method::GetActiveUniform => {
                let interface = linked.map(|linked| linked.interface).unwrap_or_default();
                let list = if method == Method::GetActiveAttrib { interface.attributes } else { interface.uniforms };
                let Some(item) = list.get(self.u32(scope, 1) as usize) else { self.error(scope, INVALID_VALUE); return Err(()); };
                if let Some(value) = super::webgl::webgl_active_info(scope, &item.name, item.kind, item.size) { self.rv.set(value.into()); }
            }
            _ => {
                let Some(linked) = linked else { self.error(scope, INVALID_OPERATION); return Err(()); };
                let name = self.args.get(1).to_rust_string_lossy(scope);
                let index = linked.interface.blocks.iter().position(|block| *block == name).map_or(u32::MAX, |index| index as u32);
                self.rv.set(v8::Integer::new_from_unsigned(scope, index).into());
            }
        }
        Ok(())
    }

    /// 写 uniform；空位置静默忽略，程序或类型不符记录 INVALID_OPERATION。
    fn set_uniform(&mut self, scope: Scope<'_, 's, '_>, shape: UniformShape) -> Result<(), ()> {
        let value = self.args.get(0);
        if value.is_null_or_undefined() { return Ok(()); }
        let Some(location) = Object::try_from(value).ok().filter(|object| api::WebGLUniformLocation::is_instance(scope, *object)) else {
            throw_type_error(scope, &format!("Failed to execute '{}' on '{}': parameter 1 is not of type 'WebGLUniformLocation'.", self.name, interface_name(self.webgl2)));
            return Err(());
        };
        let table = state(scope, self.context);
        let current = read_object(scope, table, 35725);
        let owner = get_private_value(scope, location, OWNER_SLOT);
        let info = state(scope, location);
        let kind = read_number(scope, info, 1).unwrap_or(0.0) as u32;
        let same = current.zip(owner).is_some_and(|(current, owner)| owner.strict_equals(current.into()));
        if !same || !shape.accepts(kind) { self.error(scope, INVALID_OPERATION); return Err(()); }
        let numbers = match (shape.matrix, shape.vector) {
            (true, _) => array_numbers(scope, self.args.get(2)),
            (_, true) => array_numbers(scope, self.args.get(1)),
            _ => (0..shape.count as i32).map(|index| self.args.get(index + 1).number_value(scope).unwrap_or(0.0)).collect(),
        };
        let count = shape.count as usize;
        if numbers.len() < count || numbers.len() % count != 0 { self.error(scope, INVALID_VALUE); return Err(()); }
        let Some(program) = current else { return Err(()); };
        let program = state(scope, program);
        let Some(values) = text_key(scope, program, "uniforms").and_then(|value| Object::try_from(value).ok()) else { return Err(()); };
        let (name, element, size) = (self.text(scope, info, "name"), read_number(scope, info, 0).unwrap_or(0.0) as u32, read_number(scope, info, 2).unwrap_or(1.0) as u32);
        for (index, chunk) in numbers.chunks(count).enumerate().take_while(|(index, _)| element + (*index as u32) < size) {
            let chunk = chunk.iter().map(|value| v8::Number::new(scope, *value).into()).collect::<Vec<_>>();
            let array = v8::Array::new_with_elements(scope, &chunk).into();
            set_text_key(scope, values, &format!("{name}#{}", element + index as u32), array);
        }
        Ok(())
    }

    fn get_uniform(&mut self, scope: Scope<'_, 's, '_>) -> Result<(), ()> {
        self.rv.set_null();
        let program = self.live(scope, 0, api::WebGLProgram::DESCRIPTOR)?;
        let Some(location) = Object::try_from(self.args.get(1)).ok().filter(|object| api::WebGLUniformLocation::is_instance(scope, *object)) else {
            throw_type_error(scope, &format!("Failed to execute '{}' on '{}': parameter 2 is not of type 'WebGLUniformLocation'.", self.name, interface_name(self.webgl2)));
            return Err(());
        };
        if !get_private_value(scope, location, OWNER_SLOT).is_some_and(|owner| owner.strict_equals(program.into())) { self.error(scope, INVALID_OPERATION); return Err(()); }
        let info = state(scope, location);
        let kind = read_number(scope, info, 1).unwrap_or(0.0) as u32;
        let key = format!("{}#{}", self.text(scope, info, "name"), read_number(scope, info, 0).unwrap_or(0.0) as u32);
        let table = state(scope, program);
        let stored = text_key(scope, table, "uniforms").and_then(|value| Object::try_from(value).ok()).and_then(|values| text_key(scope, values, &key)).map(|value| array_numbers(scope, value));
        let numbers = stored.unwrap_or_else(|| vec![0.0; uniform_components(kind).0 as usize]);
        let value = match (uniform_components(kind).1, numbers.as_slice()) {
            (UniformClass::Bool, [single]) => v8::Boolean::new(scope, *single != 0.0).into(),
            (UniformClass::Bool, many) => { let items = many.iter().map(|value| v8::Boolean::new(scope, *value != 0.0).into()).collect::<Vec<_>>(); v8::Array::new_with_elements(scope, &items).into() }
            (UniformClass::Float, [single]) => v8::Number::new(scope, f64::from(*single as f32)).into(),
            (_, [single]) => v8::Number::new(scope, *single).into(),
            (UniformClass::Float, many) => webgl_array(scope, WebGlArrayKind::Float32, many),
            (UniformClass::Unsigned, many) => webgl_array(scope, WebGlArrayKind::Uint32, many),
            (_, many) => webgl_array(scope, WebGlArrayKind::Int32, many),
        };
        self.rv.set(value);
        Ok(())
    }

    /// 顶点属性键：每个属性占 16 个键，低位沿用枚举末位区分字段。
    fn vertex_key(index: u32, field: u32) -> u32 { ATTRIBUTE_KEY + index * 16 + field }

    fn vertex_attribute(&mut self, scope: Scope<'_, 's, '_>, method: Method) {
        let index = self.u32(scope, 0);
        let query = matches!(method, Method::GetVertexAttrib | Method::GetVertexAttribOffset);
        if query { if method == Method::GetVertexAttrib { self.rv.set_null(); } else { self.rv.set(v8::Integer::new(scope, 0).into()); } }
        if index >= VERTEX_ATTRIBUTES { self.error(scope, INVALID_VALUE); return; }
        let table = self.vertex_state(scope);
        match method {
            Method::EnableVertexAttribArray | Method::DisableVertexAttribArray => write_bool(scope, table, Self::vertex_key(index, 0), method == Method::EnableVertexAttribArray),
            Method::VertexAttribDivisor => { let divisor = self.u32(scope, 1); write_number(scope, table, Self::vertex_key(index, 7), f64::from(divisor)); }
            Method::VertexAttribPointer | Method::VertexAttribIPointer => {
                let integer = method == Method::VertexAttribIPointer;
                let (size, kind) = (self.i32(scope, 1), self.u32(scope, 2));
                let (stride, offset) = if integer { (self.i32(scope, 3), self.args.get(4).number_value(scope).unwrap_or(0.0)) } else { (self.i32(scope, 4), self.args.get(5).number_value(scope).unwrap_or(0.0)) };
                let width = match kind { 5120 | 5121 => 1, 5122 | 5123 => 2, 5126 if !integer => 4, 5124 | 5125 if self.webgl2 => 4, 5131 if self.webgl2 && !integer => 2, 33640 | 36255 if self.webgl2 && !integer => 4, _ => { self.error(scope, INVALID_ENUM); return; } };
                if !(1..=4).contains(&size) || !(0..=255).contains(&stride) || offset < 0.0 { self.error(scope, INVALID_VALUE); return; }
                let global = state(scope, self.context);
                let buffer = read_object(scope, global, 34964);
                if stride % width != 0 || offset as i64 % i64::from(width) != 0 || (buffer.is_none() && offset != 0.0) { self.error(scope, INVALID_OPERATION); return; }
                let normalized = !integer && self.bool(scope, 3);
                write_number(scope, table, Self::vertex_key(index, 1), f64::from(size));
                write_number(scope, table, Self::vertex_key(index, 2), f64::from(stride));
                write_number(scope, table, Self::vertex_key(index, 3), f64::from(kind));
                write_bool(scope, table, Self::vertex_key(index, 4), normalized);
                let value = buffer.map_or_else(|| v8::null(scope).into(), Into::into);
                write(scope, table, Self::vertex_key(index, 5), value);
                write_bool(scope, table, Self::vertex_key(index, 6), integer);
                write_number(scope, table, Self::vertex_key(index, 8), offset);
            }
            Method::GetVertexAttribOffset => {
                if self.u32(scope, 1) != 34373 { self.error(scope, INVALID_ENUM); return; }
                let offset = read_number(scope, table, Self::vertex_key(index, 8)).unwrap_or(0.0);
                self.rv.set(v8::Number::new(scope, offset).into());
            }
            _ => {
                let pname = self.u32(scope, 1);
                let field = match pname { 34338 => 0, 34339 => 1, 34340 => 2, 34341 => 3, 34922 => 4, 34975 => 5, 35069 if self.webgl2 => 6, 35070 if self.webgl2 => 7, 34342 => 9, _ => { self.error(scope, INVALID_ENUM); return; } };
                if field == 9 {
                    let global = state(scope, self.context);
                    let numbers = read(scope, global, Self::vertex_key(index, 9)).map_or_else(|| vec![0.0, 0.0, 0.0, 1.0], |value| array_numbers(scope, value));
                    let value = webgl_array(scope, WebGlArrayKind::Float32, &numbers);
                    self.rv.set(value);
                    return;
                }
                let value = read(scope, table, Self::vertex_key(index, field)).unwrap_or_else(|| match field {
                    0 | 4 | 6 => v8::Boolean::new(scope, false).into(),
                    1 => v8::Integer::new(scope, 4).into(),
                    3 => v8::Integer::new(scope, 5126).into(),
                    5 => v8::null(scope).into(),
                    _ => v8::Integer::new(scope, 0).into(),
                });
                self.rv.set(value);
            }
        }
    }

    /// `vertexAttrib{1,2,3,4}f[v]`：缺省分量为 0、0、1；当前值属于上下文而非顶点数组。
    fn vertex_value(&mut self, scope: Scope<'_, 's, '_>, count: usize, vector: bool) {
        let index = self.u32(scope, 0);
        let numbers = if vector { array_numbers(scope, self.args.get(1)) } else { (0..count as i32).map(|item| self.f32(scope, item + 1)).collect() };
        if index >= VERTEX_ATTRIBUTES || numbers.len() < count { self.error(scope, INVALID_VALUE); return; }
        let mut value = [0.0, 0.0, 0.0, 1.0];
        value[..count].copy_from_slice(&numbers[..count]);
        let table = state(scope, self.context);
        write_numbers(scope, table, Self::vertex_key(index, 9), &value);
    }

    fn draw(&mut self, scope: Scope<'_, 's, '_>) {
        if self.u32(scope, 0) > 6 { self.error(scope, INVALID_ENUM); return; }
        let table = state(scope, self.context);
        if read_object(scope, table, 35725).is_none() { self.error(scope, INVALID_OPERATION); return; }
        // 不做光栅化，画过之后读回只能依赖配置。
        let null = v8::null(scope).into();
        set_text_key(scope, table, "clear", null);
    }

    /// 只有一个取值或一组数值的固定功能状态。
    fn fixed_state(&mut self, scope: Scope<'_, 's, '_>, method: Method) {
        use Method as M;
        let table = state(scope, self.context);
        let blend_factor = |factor: u32| matches!(factor, 0 | 1 | 768..=776 | 32769..=32772);
        let blend_equation = |mode: u32| matches!(mode, 32774 | 32778 | 32779) || (self.webgl2 && matches!(mode, 32775 | 32776));
        let faces = |face: u32| match face { 1028 => Some((true, false)), 1029 => Some((false, true)), 1032 => Some((true, true)), _ => None };
        match method {
            M::Enable | M::Disable | M::IsEnabled => {
                let capability = self.u32(scope, 0);
                let known = matches!(capability, 2884 | 2929 | 2960 | 3024 | 3042 | 3089 | 32823 | 32926 | 32928) || (self.webgl2 && capability == 35977);
                if !known { self.error(scope, INVALID_ENUM); }
                if method == M::IsEnabled {
                    let enabled = known && read(scope, table, capability).map_or(capability == 3024, |value| value.is_true());
                    self.rv.set(v8::Boolean::new(scope, enabled).into());
                } else if known { write_bool(scope, table, capability, method == M::Enable); }
            }
            M::ActiveTexture => { let unit = self.u32(scope, 0); if (33984..33984 + TEXTURE_UNITS).contains(&unit) { write_number(scope, table, 34016, f64::from(unit)); } else { self.error(scope, INVALID_ENUM); } }
            M::BlendColor => { let values = [0, 1, 2, 3].map(|index| if self.webgl2 { self.f32(scope, index) } else { self.unit(scope, index) }); write_numbers(scope, table, 32773, &values); }
            M::ClearColor => { let values = [0, 1, 2, 3].map(|index| { let value = self.f32(scope, index); if value.is_nan() { 0.0 } else { value } }); write_numbers(scope, table, 3106, &values); }
            M::ClearDepth => { let value = self.unit(scope, 0); write_number(scope, table, 2931, value); }
            M::ClearStencil => { let value = self.i32(scope, 0); write_number(scope, table, 2961, f64::from(value)); }
            M::ColorMask => { let values = [0, 1, 2, 3].map(|index| f64::from(self.bool(scope, index) as u8)); write_numbers(scope, table, 3107, &values); }
            M::DepthMask => { let value = self.bool(scope, 0); write_bool(scope, table, 2930, value); }
            M::DepthFunc => { let value = self.u32(scope, 0); if (512..=519).contains(&value) { write_number(scope, table, 2932, f64::from(value)); } else { self.error(scope, INVALID_ENUM); } }
            M::DepthRange => { if self.f32(scope, 0) > self.f32(scope, 1) { self.error(scope, INVALID_OPERATION); return; } let values = [self.unit(scope, 0), self.unit(scope, 1)]; write_numbers(scope, table, 2928, &values); }
            M::CullFace => { let value = self.u32(scope, 0); if faces(value).is_some() { write_number(scope, table, 2885, f64::from(value)); } else { self.error(scope, INVALID_ENUM); } }
            M::FrontFace => { let value = self.u32(scope, 0); if matches!(value, 2304 | 2305) { write_number(scope, table, 2886, f64::from(value)); } else { self.error(scope, INVALID_ENUM); } }
            M::LineWidth => { let value = self.f32(scope, 0); if value > 0.0 { write_number(scope, table, 2849, value); } else { self.error(scope, INVALID_VALUE); } }
            M::PolygonOffset => { let (factor, units) = (self.f32(scope, 0), self.f32(scope, 1)); write_number(scope, table, 32824, factor); write_number(scope, table, 10752, units); }
            M::SampleCoverage => { let (value, invert) = (self.unit(scope, 0), self.bool(scope, 1)); write_number(scope, table, 32938, value); write_bool(scope, table, 32939, invert); }
            M::ReadBuffer => { let value = self.u32(scope, 0); if matches!(value, 0 | 1029 | 36064..=36079) { write_number(scope, table, 3074, f64::from(value)); } else { self.error(scope, INVALID_ENUM); } }
            M::Hint => { let (target, mode) = (self.u32(scope, 0), self.u32(scope, 1)); if (target == 33170 || (target == 35723 && (self.webgl2 || extension_enabled(scope, self.context, "OES_standard_derivatives")))) && (4352..=4354).contains(&mode) { write_number(scope, table, target, f64::from(mode)); } else { self.error(scope, INVALID_ENUM); } }
            M::Scissor => { let values = [0, 1, 2, 3].map(|index| f64::from(self.i32(scope, index))); if values[2] < 0.0 || values[3] < 0.0 { self.error(scope, INVALID_VALUE); } else { write_numbers(scope, table, 3088, &values); } }
            M::BlendFunc | M::BlendFuncSeparate => {
                let factors = if method == M::BlendFunc { let (source, target) = (self.u32(scope, 0), self.u32(scope, 1)); [source, target, source, target] } else { [0, 1, 2, 3].map(|index| self.u32(scope, index)) };
                if !factors.iter().all(|factor| blend_factor(*factor)) { self.error(scope, INVALID_ENUM); return; }
                for (key, factor) in [32969, 32968, 32971, 32970].into_iter().zip(factors) { write_number(scope, table, key, f64::from(factor)); }
            }
            M::BlendEquation | M::BlendEquationSeparate => {
                let rgb = self.u32(scope, 0);
                let alpha = if method == M::BlendEquation { rgb } else { self.u32(scope, 1) };
                if !blend_equation(rgb) || !blend_equation(alpha) { self.error(scope, INVALID_ENUM); return; }
                write_number(scope, table, 32777, f64::from(rgb));
                write_number(scope, table, 34877, f64::from(alpha));
            }
            M::StencilFunc | M::StencilFuncSeparate => {
                let shift = i32::from(method == M::StencilFuncSeparate);
                let Some((front, back)) = (if shift == 0 { Some((true, true)) } else { faces(self.u32(scope, 0)) }) else { self.error(scope, INVALID_ENUM); return; };
                let (function, reference, mask) = (self.u32(scope, shift), self.i32(scope, shift + 1), self.u32(scope, shift + 2));
                if !(512..=519).contains(&function) { self.error(scope, INVALID_ENUM); return; }
                let values = [f64::from(function), f64::from(reference.clamp(0, 255)), f64::from(mask)];
                for (enabled, keys) in [(front, [2962, 2967, 2963]), (back, [34816, 36003, 36004])] { if enabled { for (key, value) in keys.into_iter().zip(values) { write_number(scope, table, key, value); } } }
            }
            M::StencilMask | M::StencilMaskSeparate => {
                let shift = i32::from(method == M::StencilMaskSeparate);
                let Some((front, back)) = (if shift == 0 { Some((true, true)) } else { faces(self.u32(scope, 0)) }) else { self.error(scope, INVALID_ENUM); return; };
                let mask = f64::from(self.u32(scope, shift));
                if front { write_number(scope, table, 2968, mask); }
                if back { write_number(scope, table, 36005, mask); }
            }
            M::StencilOp | M::StencilOpSeparate => {
                let shift = i32::from(method == M::StencilOpSeparate);
                let Some((front, back)) = (if shift == 0 { Some((true, true)) } else { faces(self.u32(scope, 0)) }) else { self.error(scope, INVALID_ENUM); return; };
                let operations = [0, 1, 2].map(|index| self.u32(scope, shift + index));
                if !operations.iter().all(|value| matches!(value, 0 | 5386 | 7680..=7683 | 34055 | 34056)) { self.error(scope, INVALID_ENUM); return; }
                for (enabled, keys) in [(front, [2964, 2965, 2966]), (back, [34817, 34818, 34819])] { if enabled { for (key, value) in keys.into_iter().zip(operations) { write_number(scope, table, key, f64::from(value)); } } }
            }
            M::PixelStorei => {
                let (pname, value) = (self.u32(scope, 0), self.i32(scope, 1));
                match pname {
                    3317 | 3333 => if matches!(value, 1 | 2 | 4 | 8) { write_number(scope, table, pname, f64::from(value)); } else { self.error(scope, INVALID_VALUE); },
                    37440 | 37441 => write_bool(scope, table, pname, value != 0),
                    37443 => if matches!(value, 0 | 37444) { write_number(scope, table, pname, f64::from(value)); } else { self.error(scope, INVALID_VALUE); },
                    3314..=3316 | 3330..=3332 | 32877 | 32878 if self.webgl2 => if value >= 0 { write_number(scope, table, pname, f64::from(value)); } else { self.error(scope, INVALID_VALUE); },
                    _ => self.error(scope, INVALID_ENUM),
                }
            }
            M::Clear => {
                let mask = self.u32(scope, 0);
                if mask & !0x4500 != 0 { self.error(scope, INVALID_VALUE); return; }
                if mask & 0x4000 != 0 { self.record_clear(scope, table); }
            }
            _ => {}
        }
    }

    /// 整个默认帧缓冲被清成纯色时记住颜色，供 `readPixels` 直接返回；其余情况标为未知。
    fn record_clear(&self, scope: Scope<'_, 's, '_>, table: Object<'s>) {
        let partial = read(scope, table, 3089).is_some_and(|value| value.is_true())
            || read_object(scope, table, 36006).is_some()
            || read(scope, table, 3107).is_some_and(|value| array_numbers(scope, value).contains(&0.0));
        let value: Value<'s> = if partial { v8::null(scope).into() } else {
            let mut color = read(scope, table, 3106).map_or_else(|| vec![0.0; 4], |value| array_numbers(scope, value));
            let options = get_private_value(scope, self.context, ATTRIBUTES_SLOT).unwrap_or_else(|| v8::undefined(scope).into());
            if !super::webgl::WebGlContextAttributes::from_options(scope, options).alpha { color[3] = 1.0; }
            let bytes = color.iter().map(|value| v8::Integer::new(scope, (value.clamp(0.0, 1.0) * 255.0).round() as i32).into()).collect::<Vec<_>>();
            v8::Array::new_with_elements(scope, &bytes).into()
        };
        set_text_key(scope, table, "clear", value);
    }
}

/// 链接结果；`locations` 与 `interface.attributes` 一一对应。
#[derive(serde::Serialize, serde::Deserialize)]
struct Linked {
    interface: Interface,
    locations: Vec<u32>,
}

/// 渲染缓冲格式的位深，顺序为红、绿、蓝、透明、深度、模板；不支持的格式返回 None。
fn renderbuffer_bits(format: u32) -> Option<[u32; 6]> {
    Some(match format {
        32854 => [4, 4, 4, 4, 0, 0],
        32855 => [5, 5, 5, 1, 0, 0],
        36194 => [5, 6, 5, 0, 0, 0],
        32856 | 35907 => [8, 8, 8, 8, 0, 0],
        32849 => [8, 8, 8, 0, 0, 0],
        33189 => [0, 0, 0, 0, 16, 0],
        33190 => [0, 0, 0, 0, 24, 0],
        36012 => [0, 0, 0, 0, 32, 0],
        36168 => [0, 0, 0, 0, 0, 8],
        34041 | 35056 => [0, 0, 0, 0, 24, 8],
        36013 => [0, 0, 0, 0, 32, 8],
        33321 => [8, 0, 0, 0, 0, 0],
        33323 => [8, 8, 0, 0, 0, 0],
        32857 => [10, 10, 10, 2, 0, 0],
        34842 => [16, 16, 16, 16, 0, 0],
        34836 => [32, 32, 32, 32, 0, 0],
        33325 => [16, 0, 0, 0, 0, 0],
        33326 => [32, 0, 0, 0, 0, 0],
        _ => return None,
    })
}

/// 按名字查找 uniform，返回变量与数组下标；`f` 等价于 `f[0]`，下标越界返回 None。
fn find_uniform<'v>(uniforms: &'v [Variable], name: &str) -> Option<(&'v Variable, u32)> {
    if let Some(uniform) = uniforms.iter().find(|uniform| uniform.name == name || uniform.name.strip_suffix("[0]") == Some(name)) { return Some((uniform, 0)); }
    let (base, index) = name.strip_suffix(']')?.rsplit_once('[')?;
    let index = index.parse::<u32>().ok()?;
    uniforms.iter().find(|uniform| uniform.name.strip_suffix("[0]") == Some(base) && index < uniform.size).map(|uniform| (uniform, index))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UniformClass { Float, Signed, Unsigned, Bool, Sampler }

/// uniform 类型的分量数与数值类别。
fn uniform_components(kind: u32) -> (u32, UniformClass) {
    use UniformClass as C;
    match kind {
        5126 => (1, C::Float), 35664..=35666 => (kind - 35662, C::Float),
        5124 => (1, C::Signed), 35667..=35669 => (kind - 35665, C::Signed),
        5125 => (1, C::Unsigned), 36294..=36296 => (kind - 36292, C::Unsigned),
        35670 => (1, C::Bool), 35671..=35673 => (kind - 35669, C::Bool),
        35674 => (4, C::Float), 35675 => (9, C::Float), 35676 => (16, C::Float),
        35685 | 35687 => (6, C::Float), 35686 | 35689 => (8, C::Float), 35688 | 35690 => (12, C::Float),
        _ => (1, C::Sampler),
    }
}

/// `uniform*` 方法的参数形状。
#[derive(Clone, Copy)]
struct UniformShape { count: u32, class: UniformClass, vector: bool, matrix: bool, kind: u32 }

impl UniformShape {
    /// 是否可写入该类型的 uniform；布尔接受任意类别，采样器只接受 `uniform1i[v]`。
    fn accepts(self, kind: u32) -> bool {
        if self.matrix { return self.kind == kind; }
        let (count, class) = uniform_components(kind);
        let is_matrix = matches!(kind, 35674..=35676 | 35685..=35690);
        !is_matrix && count == self.count && (class == self.class || class == UniformClass::Bool || (class == UniformClass::Sampler && self.class == UniformClass::Signed))
    }
}

fn uniform_shape(method: Method) -> Option<UniformShape> {
    use Method as M;
    use UniformClass as C;
    let plain = |count, class, vector| Some(UniformShape { count, class, vector, matrix: false, kind: 0 });
    let matrix = |kind| Some(UniformShape { count: uniform_components(kind).0, class: C::Float, vector: false, matrix: true, kind });
    match method {
        M::Uniform1f => plain(1, C::Float, false), M::Uniform2f => plain(2, C::Float, false), M::Uniform3f => plain(3, C::Float, false), M::Uniform4f => plain(4, C::Float, false),
        M::Uniform1fv => plain(1, C::Float, true), M::Uniform2fv => plain(2, C::Float, true), M::Uniform3fv => plain(3, C::Float, true), M::Uniform4fv => plain(4, C::Float, true),
        M::Uniform1i => plain(1, C::Signed, false), M::Uniform2i => plain(2, C::Signed, false), M::Uniform3i => plain(3, C::Signed, false), M::Uniform4i => plain(4, C::Signed, false),
        M::Uniform1iv => plain(1, C::Signed, true), M::Uniform2iv => plain(2, C::Signed, true), M::Uniform3iv => plain(3, C::Signed, true), M::Uniform4iv => plain(4, C::Signed, true),
        M::Uniform1ui => plain(1, C::Unsigned, false), M::Uniform2ui => plain(2, C::Unsigned, false), M::Uniform3ui => plain(3, C::Unsigned, false), M::Uniform4ui => plain(4, C::Unsigned, false),
        M::Uniform1uiv => plain(1, C::Unsigned, true), M::Uniform2uiv => plain(2, C::Unsigned, true), M::Uniform3uiv => plain(3, C::Unsigned, true), M::Uniform4uiv => plain(4, C::Unsigned, true),
        M::UniformMatrix2fv => matrix(35674), M::UniformMatrix3fv => matrix(35675), M::UniformMatrix4fv => matrix(35676),
        M::UniformMatrix2x3fv => matrix(35685), M::UniformMatrix2x4fv => matrix(35686), M::UniformMatrix3x2fv => matrix(35687),
        M::UniformMatrix3x4fv => matrix(35688), M::UniformMatrix4x2fv => matrix(35689), M::UniformMatrix4x3fv => matrix(35690),
        _ => None,
    }
}

/// 参数查询的结果来源。
pub(super) enum Parameter<'s> {
    /// 页面改过的值或对象绑定，优先于配置。
    Current(Value<'s>),
    /// 没有改过；调用方先查配置，再用默认值。
    Unchanged,
    /// 丢失上下文、未启用扩展或枚举无效；应返回 null（错误已记录）。
    Null,
}

/// 读取页面可改变的参数；参数为作用域、合法上下文、版本与枚举。
pub(super) fn current_parameter<'s>(scope: &mut v8::PinScope<'s, '_>, context: Object<'s>, webgl2: bool, pname: u32) -> Parameter<'s> {
    if is_lost(scope, context) { return Parameter::Null; }
    let table = state(scope, context);
    let gated = match pname { 37445 | 37446 => Some("WEBGL_debug_renderer_info"), 35723 if !webgl2 => Some("OES_standard_derivatives"), 34229 if !webgl2 => Some("OES_vertex_array_object"), _ => None };
    if gated.is_some_and(|name| !extension_enabled(scope, context, name)) { record_webgl_error(scope, context, INVALID_ENUM); return Parameter::Null; }
    let null = v8::null(scope).into();
    let unit = |scope: Scope<'_, 's, '_>, index: u32| {
        let active = read_number(scope, table, 34016).map_or(0, |value| value as u32 - 33984);
        read(scope, table, TEXTURE_KEY + active * 8 + index).unwrap_or(null)
    };
    let value = match pname {
        WEBGL_VIEWPORT_PNAME => return Parameter::Unchanged,
        32873 => unit(scope, 0),
        34068 => unit(scope, 1),
        32874 if webgl2 => unit(scope, 2),
        35869 if webgl2 => unit(scope, 3),
        35097 if webgl2 => unit(scope, 7),
        34965 => {
            let vertex = match read_object(scope, table, 34229) { Some(array) => state(scope, array), None => table };
            read(scope, vertex, pname).unwrap_or(null)
        }
        34964 | 35725 | 36006 | 36007 | 34229 => read(scope, table, pname).unwrap_or(null),
        36010 | 36389 | 36662 | 36663 | 35053 | 35055 | 35983 | 35368 if webgl2 => read(scope, table, pname).unwrap_or(null),
        _ => match read(scope, table, pname) {
            None => return Parameter::Unchanged,
            Some(value) if value.is_array() => {
                let numbers = array_numbers(scope, value);
                match pname {
                    3107 => { let items = numbers.iter().map(|value| v8::Boolean::new(scope, *value != 0.0).into()).collect::<Vec<_>>(); v8::Array::new_with_elements(scope, &items).into() }
                    3088 => webgl_array(scope, WebGlArrayKind::Int32, &numbers),
                    _ => webgl_array(scope, WebGlArrayKind::Float32, &numbers),
                }
            }
            Some(value) => value,
        },
    };
    Parameter::Current(value)
}

const WEBGL_VIEWPORT_PNAME: u32 = 0x0BA2;

/// 真 Chrome 的默认参数；依次查 WebGL2 专用表与公共表。
///
/// 位深、采样数和裁剪框随上下文选项与画布尺寸变化；未知枚举记录 INVALID_ENUM 并返回 null。
pub(super) fn default_parameter<'s>(scope: &mut v8::PinScope<'s, '_>, context: Object<'s>, webgl2: bool, pname: u32) -> Value<'s> {
    let options = get_private_value(scope, context, ATTRIBUTES_SLOT).unwrap_or_else(|| v8::undefined(scope).into());
    let attributes = super::webgl::WebGlContextAttributes::from_options(scope, options);
    let number = |scope: Scope<'_, 's, '_>, value: i32| v8::Integer::new(scope, value).into();
    match pname {
        3410..=3412 => return number(scope, 8),
        3413 => return number(scope, if attributes.alpha { 8 } else { 0 }),
        3414 => return number(scope, if attributes.depth || attributes.stencil { 24 } else { 0 }),
        3415 => return number(scope, if attributes.stencil { 8 } else { 0 }),
        32936 => return number(scope, i32::from(attributes.antialias)),
        32937 => return number(scope, if attributes.antialias { 4 } else { 0 }),
        // 裁剪框初值等于创建时的画布尺寸，与初始视口相同。
        3088 => {
            let viewport = get_private_value(scope, context, WEBGL_VIEWPORT_SLOT).map(|value| array_numbers(scope, value)).unwrap_or_else(|| vec![0.0, 0.0, 300.0, 150.0]);
            return webgl_array(scope, WebGlArrayKind::Int32, &viewport);
        }
        _ => {}
    }
    let find = |table: &[(u32, P)]| table.binary_search_by_key(&pname, |(key, _)| *key).ok().map(|index| table[index].1);
    let value = webgl2.then(|| find(DEFAULTS_2)).flatten().or_else(|| find(DEFAULTS));
    match value {
        None => { record_webgl_error(scope, context, INVALID_ENUM); v8::null(scope).into() }
        Some(P::Null) => v8::null(scope).into(),
        Some(P::Bool(value)) => v8::Boolean::new(scope, value).into(),
        Some(P::Number(value)) => v8::Number::new(scope, value).into(),
        Some(P::Floats(values)) => webgl_array(scope, WebGlArrayKind::Float32, &values.iter().map(|value| f64::from(*value)).collect::<Vec<_>>()),
        Some(P::Ints(values)) => webgl_array(scope, WebGlArrayKind::Int32, &values.iter().map(|value| f64::from(*value)).collect::<Vec<_>>()),
        Some(P::Uints(values)) => webgl_array(scope, WebGlArrayKind::Uint32, &values.iter().map(|value| f64::from(*value)).collect::<Vec<_>>()),
        Some(P::Bools(values)) => { let items = values.iter().map(|value| v8::Boolean::new(scope, *value).into()).collect::<Vec<_>>(); v8::Array::new_with_elements(scope, &items).into() }
        Some(P::Text(text)) => v8str(scope, text).into(),
    }
}

/// 没有配置像素时的读回颜色：从未绘制过为透明（或不透明）黑，整屏清除后为清除色，画过则未知返回 None。
pub(crate) fn webgl_known_clear_color<'s>(scope: &mut v8::PinScope<'s, '_>, context: Object<'s>) -> Option<[u8; 4]> {
    let table = state(scope, context);
    let value = text_key(scope, table, "clear")?;
    let numbers = array_numbers(scope, value);
    (numbers.len() == 4).then(|| [0, 1, 2, 3].map(|index| numbers[index] as u8))
}

/// 默认扩展列表。
pub(super) fn default_extensions(webgl2: bool) -> &'static [&'static str] { if webgl2 { SUPPORTED_2 } else { SUPPORTED_1 } }

/// 扩展是否已由页面通过 `getExtension()` 启用。
fn extension_enabled<'s>(scope: Scope<'_, 's, '_>, context: Object<'s>, name: &str) -> bool {
    get_private_value(scope, context, EXTENSIONS_SLOT).and_then(|value| Object::try_from(value).ok()).is_some_and(|cache| text_key(scope, cache, name).is_some())
}

/// 取得扩展对象；名称不区分大小写，同一上下文重复获取返回同一对象。
///
/// `supported` 为当前可用扩展名（配置或默认）。不支持或上下文丢失返回 None。
pub(super) fn extension_object<'s>(scope: &mut v8::PinScope<'s, '_>, context: Object<'s>, requested: &str, supported: &[String]) -> Option<Object<'s>> {
    if is_lost(scope, context) { return None; }
    let name = supported.iter().find(|name| name.eq_ignore_ascii_case(requested))?;
    let cache = match get_private_value(scope, context, EXTENSIONS_SLOT).and_then(|value| Object::try_from(value).ok()) {
        Some(cache) => cache,
        None => { let cache = new_null_prototype_object(scope); set_private_value(scope, context, EXTENSIONS_SLOT, cache.into()); cache }
    };
    if let Some(value) = text_key(scope, cache, name).and_then(|value| Object::try_from(value).ok()) { return Some(value); }
    let object = match name.as_str() {
        "EXT_texture_filter_anisotropic" => super::webgl::build_webgl_anisotropy_extension(scope, context)?,
        name => build_extension(scope, name)?,
    };
    set_private_value(scope, object, OWNER_SLOT, context.into());
    set_text_key(scope, cache, name, object.into());
    Some(object)
}

/// 按静态形状建立扩展对象：常量与方法在原型上，标签与 Chrome 相同；没有登记形状的扩展只带标签。
fn build_extension<'s>(scope: &mut v8::PinScope<'s, '_>, name: &str) -> Option<Object<'s>> {
    let shape = EXTENSIONS.iter().find(|shape| shape.0 == name);
    let prototype = v8::Object::new(scope);
    if let Some((_, _, constants, methods)) = shape {
        for (key, value) in *constants {
            let (key, value) = (v8str(scope, key), v8::Integer::new_from_unsigned(scope, *value));
            prototype.define_own_property(scope, key.into(), value.into(), v8::PropertyAttribute::READ_ONLY | v8::PropertyAttribute::DONT_DELETE)?;
        }
        for (key, length) in *methods {
            let key = v8str(scope, key);
            let function = v8::Function::builder(extension_method_callback).data(key.into()).length(*length).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope)?;
            function.set_name(key);
            prototype.create_data_property(scope, key.into(), function.into())?;
        }
    }
    let tag = v8_string(scope, shape.map_or(name, |shape| shape.1))?;
    prototype.define_own_property(scope, v8::Symbol::get_to_string_tag(scope).into(), tag.into(), v8::PropertyAttribute::DONT_ENUM | v8::PropertyAttribute::READ_ONLY)?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, prototype.into()).unwrap_or(false).then_some(object)
}

/// 扩展方法：有核心等价方法的转到同一状态机，其余没有可读回的效果，返回 undefined。
fn extension_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(context) = get_private_value(scope, args.this(), OWNER_SLOT).and_then(|value| Object::try_from(value).ok()) else { throw_type_error(scope, "Illegal invocation"); return; };
    let name = args.data().to_rust_string_lossy(scope);
    match name.as_str() {
        "loseContext" | "restoreContext" => { change_context_loss(scope, context, name == "loseContext"); return; }
        "getTranslatedShaderSource" => { rv.set_empty_string(); return; }
        "getSupportedProfiles" => { let value = v8str(scope, "ldr").into(); rv.set(v8::Array::new_with_elements(scope, &[value]).into()); return; }
        _ => {}
    }
    let core = ["ANGLE", "OES", "EXT", "WEBGL"].iter().find_map(|suffix| name.strip_suffix(suffix)).unwrap_or(&name);
    let Some((method, js, _)) = METHODS.iter().find(|(_, js, _)| *js == core).copied() else { return; };
    let Some(webgl2) = receiver_version(scope, context) else { return; };
    Call { context, webgl2, name: js, args: &args, rv }.run(scope, method);
}

/// `WEBGL_lose_context.loseContext()` / `restoreContext()`；回调数据为真表示丢失。
pub(crate) fn webgl_lose_context_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(context) = get_private_value(scope, args.this(), OWNER_SLOT).and_then(|value| Object::try_from(value).ok()) else { throw_type_error(scope, "Illegal invocation"); return; };
    let lose = args.data().is_true();
    change_context_loss(scope, context, lose);
}

/// 切换丢失状态：丢失立即生效并异步派发 `webglcontextlost`；恢复要求页面阻止过默认行为，且在任务中生效。
fn change_context_loss<'s>(scope: &mut v8::PinScope<'s, '_>, context: Object<'s>, lose: bool) {
    let lost = is_lost(scope, context);
    let restorable = get_private_value(scope, context, "__moliWebGlRestorable").is_some_and(|value| value.is_true());
    if lose == lost || (!lose && !restorable) { record_webgl_error(scope, context, INVALID_OPERATION); return; }
    if lose {
        let phase = v8::Integer::new_from_unsigned(scope, LOST_ERROR_PENDING).into();
        set_private_value(scope, context, LOST_SLOT, phase);
    }
    let restore = v8::Boolean::new(scope, !lose).into();
    let data = v8::Array::new_with_elements(scope, &[context.into(), restore]);
    if let Some(task) = v8::Function::builder(context_event_task).data(data.into()).build(scope) {
        super::super::file_api::queue_file_reading_task(scope, crate::page_task_queue::RendererPageFileReadingTaskKind::BlobRead, task);
    }
}

/// 在独立任务中派发上下文事件；恢复时先重置状态再派发 `webglcontextrestored`。
fn context_event_task<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Ok(data) = Object::try_from(args.data()) else { return; };
    let Some(context) = data.get_index(scope, 0).and_then(|value| Object::try_from(value).ok()) else { return; };
    let restored = data.get_index(scope, 1).is_some_and(|value| value.is_true());
    if restored {
        let none = v8::Integer::new_from_unsigned(scope, LOST_NONE).into();
        set_private_value(scope, context, LOST_SLOT, none);
        let undefined = v8::undefined(scope).into();
        for slot in [STATE_SLOT, EXTENSIONS_SLOT] { set_private_value(scope, context, slot, undefined); }
    }
    let Some(canvas) = super::backing_store::canvas_owner_from_context(scope, context) else { return; };
    let kind = if restored { "webglcontextrestored" } else { "webglcontextlost" };
    let Some(event) = super::super::events::new_trusted_webgl_context_event(scope, kind, !restored) else { return; };
    let _ = crate::window_host::dispatch_trusted_event_value(scope, canvas, event.into());
    if !restored {
        let prevented = crate::context_bootstrap::event_backing(scope, event).get(scope, v8str(scope, "defaultPrevented").into()).unwrap_or_else(|| v8::Boolean::new(scope, false).into());
        set_private_value(scope, context, "__moliWebGlRestorable", prevented);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 默认参数表必须按枚举升序，否则二分查找会漏项；方法名不得重复。
    #[test]
    fn static_tables_are_searchable() {
        for table in [DEFAULTS, DEFAULTS_2] { assert!(table.windows(2).all(|pair| pair[0].0 < pair[1].0)); }
        for (index, (_, name, _)) in METHODS.iter().enumerate() { assert!(!METHODS[index + 1..].iter().any(|(_, other, _)| other == name), "{name}"); }
        for name in SUPPORTED_1.iter().chain(SUPPORTED_2) { assert!(EXTENSIONS.iter().any(|shape| shape.0 == *name), "{name}"); }
    }

    /// uniform 查名：数组名等价于首元素，越界与未知返回 None。
    #[test]
    fn uniform_names_resolve_like_chrome() {
        let uniforms = [Variable { name: "f[0]".into(), kind: 5126, size: 3 }, Variable { name: "c".into(), kind: 35665, size: 1 }];
        assert_eq!(find_uniform(&uniforms, "f").map(|found| found.1), Some(0));
        assert_eq!(find_uniform(&uniforms, "f[2]").map(|found| found.1), Some(2));
        assert!(find_uniform(&uniforms, "f[9]").is_none());
        assert!(find_uniform(&uniforms, "zz").is_none());
        assert_eq!(find_uniform(&uniforms, "c").map(|found| found.0.kind), Some(35665));
    }

    /// uniform 写入的类型匹配：分量数或类别不符不接受。
    #[test]
    fn uniform_shapes_match_types() {
        let accepts = |method, kind| uniform_shape(method).is_some_and(|shape| shape.accepts(kind));
        assert!(accepts(Method::Uniform3f, 35665));
        assert!(!accepts(Method::Uniform1f, 35665));
        assert!(accepts(Method::Uniform1i, 35678));
        assert!(accepts(Method::Uniform1f, 35670));
        assert!(accepts(Method::UniformMatrix4fv, 35676));
        assert!(!accepts(Method::Uniform4fv, 35674));
    }
}
