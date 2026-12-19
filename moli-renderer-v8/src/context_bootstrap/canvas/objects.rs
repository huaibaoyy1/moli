use super::*;

pub(crate) fn build_offscreen_canvas_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    width: u32,
    height: u32,
) -> Option<v8::Local<'s, v8::Object>> {
    let ctor =
        v8::Local::<v8::Function>::try_from(global_constructor_object(scope, "OffscreenCanvas")?)
            .ok()?;
    let object = ctor.new_instance(
        scope,
        &[
            v8::Integer::new(scope, width as i32).into(),
            v8::Integer::new(scope, height as i32).into(),
        ],
    )?;
    Some(object)
}

/// 创建 `getContext("2d")` 返回的 CanvasRenderingContext2D。
///
/// 参数为当前 V8 作用域；返回带原生品牌并完成 2D 状态初始化的对象，原型或品牌无法安装时返回 `None`。
/// 该接口是非法构造（与 Chromium 一致），因此按原型 + 品牌直接创建，不调用公开构造器，也不执行页面 JavaScript。
pub(crate) fn build_canvas_rendering_context_2d_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    let object = build_branded_object(scope, "CanvasRenderingContext2D", web_api_interfaces::CanvasRenderingContext2D::DESCRIPTOR)?;
    super::helpers::init_canvas_like_context_object(scope, object);
    Some(object)
}

/// 创建 `OffscreenCanvas.getContext("2d")` 返回的 OffscreenCanvasRenderingContext2D；参数、返回与失败同上。
pub(super) fn build_offscreen_2d_context_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    let object = build_branded_object(scope, "OffscreenCanvasRenderingContext2D", web_api_interfaces::OffscreenCanvasRenderingContext2D::DESCRIPTOR)?;
    super::helpers::init_canvas_like_context_object(scope, object);
    Some(object)
}

/// 按当前 Realm 登记的接口原型创建对象并写入原生品牌。
///
/// 参数为作用域、接口名与接口描述；返回新对象，接口原型不存在（例如该 Realm 未暴露此接口）或品牌写入失败时返回 `None`。
/// 原型取自 Realm 内部登记，页面替换全局构造器不影响结果；本函数不执行页面 JavaScript。
fn build_branded_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    interface: &str,
    descriptor: moli_webapi_declare::WebApiInterfaceDescriptor,
) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = global_constructor_prototype(scope, interface)?;
    let object = v8::Object::new(scope);
    if object.set_prototype(scope, prototype.into()) != Some(true) {
        return None;
    }
    descriptor.initialize(scope, object).ok()?;
    Some(object)
}

/// 创建同时具有原生 prototype 和 brand descriptor 的 CanvasGradient。
///
/// 参数为当前 V8 作用域；返回带品牌的 gradient，prototype 或 descriptor 无法安装时返回 `None`。本函数不执行页面 JavaScript；调用方须传播失败，不能返回无品牌对象。
pub(super) fn build_canvas_gradient_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = global_constructor_prototype(scope, "CanvasGradient")?;
    let object = v8::Object::new(scope);
    if object.set_prototype(scope, prototype.into()) != Some(true) {
        return None;
    }
    web_api_interfaces::CanvasGradient::DESCRIPTOR.initialize(scope, object).ok()?;
    Some(object)
}

/// 创建 `getContext("webgl")` 返回的 WebGLRenderingContext；带原生品牌并完成 WebGL 状态初始化，失败返回 `None`。
pub(crate) fn build_webgl_context_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    let object = build_branded_object(scope, "WebGLRenderingContext", web_api_interfaces::WebGLRenderingContext::DESCRIPTOR)?;
    super::webgl::init_webgl_context_object(scope, object);
    Some(object)
}

pub(crate) fn build_webgl2_context_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = global_constructor_prototype(scope, "WebGL2RenderingContext")?;
    let object = v8::Object::new(scope);
    if object.set_prototype(scope, prototype.into()) != Some(true) {
        return None;
    }
    if web_api_interfaces::WebGL2RenderingContext::DESCRIPTOR
        .initialize(scope, object)
        .is_err()
    {
        return None;
    }
    super::webgl::init_webgl2_context_object(scope, object);
    Some(object)
}

#[derive(moli_webapi_declare::WebApiObject)]
#[webapi(interface = web_api_interfaces::WEBGLDebugRendererInfo)]
struct WebGlDebugRendererInfoObjectDeclaration {
    #[webapi(data_property = "UNMASKED_VENDOR_WEBGL")]
    unmasked_vendor_webgl: f64,
    #[webapi(data_property = "UNMASKED_RENDERER_WEBGL")]
    unmasked_renderer_webgl: f64,
}

/// 创建 `getExtension("WEBGL_debug_renderer_info")` 返回的扩展对象。
///
/// 参数为当前作用域；返回带品牌及 `UNMASKED_*` 常量的对象，失败返回 `None`。Window Realm 按原型 + 品牌创建；
/// Worker Realm 不暴露该接口（与 Chromium 一致），退回无原型品牌的普通对象，常量仍可读取。
pub(super) fn build_webgl_debug_renderer_info_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    if let Some(prototype) = global_constructor_prototype(scope, "WEBGL_debug_renderer_info") {
        let object = v8::Object::new(scope);
        if object.set_prototype(scope, prototype.into()) != Some(true) {
            return None;
        }
        WebGlDebugRendererInfoObjectDeclaration::new(0x9245 as f64, 0x9246 as f64)
            .initialize(scope, object)
            .ok()?;
        return Some(object);
    }

    // Extension interfaces are not exposed as Worker globals in Chromium.
    // Construct the extension object directly when WebGL is running in a
    // worker realm, where no public constructor exists to instantiate.
    let object = v8::Object::new(scope);
    for (name, value) in [
        ("UNMASKED_VENDOR_WEBGL", 0x9245),
        ("UNMASKED_RENDERER_WEBGL", 0x9246),
    ] {
        let name = v8::String::new(scope, name)?;
        let defined = object.define_own_property(
            scope,
            name.into(),
            v8::Integer::new(scope, value).into(),
            v8::PropertyAttribute::READ_ONLY
                | v8::PropertyAttribute::DONT_DELETE
                | v8::PropertyAttribute::DONT_ENUM,
        );
        if defined != Some(true) {
            return None;
        }
    }
    Some(object)
}

/// 创建 `getExtension("WEBGL_lose_context")` 返回的扩展对象；带原生品牌，接口不存在或品牌失败时返回 `None`。
pub(super) fn build_webgl_lose_context_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    build_branded_object(scope, "WEBGL_lose_context", web_api_interfaces::WEBGLLoseContext::DESCRIPTOR)
}
