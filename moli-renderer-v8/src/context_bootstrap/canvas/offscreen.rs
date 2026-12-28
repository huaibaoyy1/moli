use super::backing_store::{attach_canvas_like_context_object, reset_canvas_like_backing_store};
use super::objects::{
    build_offscreen_2d_context_object, build_webgl_context_object, build_webgl2_context_object,
};
use super::*;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_value, set_private_value, v8str,
};
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const OFFSCREEN_CANVAS_CONTEXT_SLOT: &str = "__moliOffscreenCanvasContext";
const OFFSCREEN_CANVAS_CONTEXT_KIND_SLOT: &str = "__moliOffscreenCanvasContextKind";
/// 画布转移给别处后置真；此后不能再取上下文或输出图像。
const OFFSCREEN_CANVAS_DETACHED_SLOT: &str = "__moliOffscreenCanvasDetached";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::OffscreenCanvas)]
struct OffscreenCanvasObjectDeclaration {
    #[webapi(slot = OFFSCREEN_CANVAS_WIDTH_SLOT)]
    width: f64,
    #[webapi(slot = OFFSCREEN_CANVAS_HEIGHT_SLOT)]
    height: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::OffscreenCanvas, enumerable)]
struct OffscreenCanvasPrototypeAccessorsDeclaration {
    #[webapi(
        accessor_property,
        getter = offscreen_canvas_attribute_getter_callback,
        setter = offscreen_canvas_attribute_setter_callback,
        data = callback_data_index_value(scope, 0),
        enumerable
    )]
    width: (),
    #[webapi(
        accessor_property,
        getter = offscreen_canvas_attribute_getter_callback,
        setter = offscreen_canvas_attribute_setter_callback,
        data = callback_data_index_value(scope, 1),
        enumerable
    )]
    height: (),

    #[webapi(
        accessor_property,
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback,
        data = crate::util::v8str(scope, "OffscreenCanvas"),
        enumerable
    )]
    oncontextlost: (),

    #[webapi(
        accessor_property,
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback,
        data = crate::util::v8str(scope, "OffscreenCanvas"),
        enumerable
    )]
    oncontextrestored: (),

    #[webapi(method, length = 0, callback = offscreen_canvas_convert_to_blob_callback, returns_promise)]
    convert_to_blob: (),

    #[webapi(method, length = 1, callback = offscreen_canvas_get_context_callback)]
    get_context: (),

    #[webapi(method, length = 0, callback = super::image_bitmap::offscreen_canvas_transfer_to_image_bitmap_callback)]
    transfer_to_image_bitmap: (),
}

pub(super) fn install_offscreen_canvas_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    OffscreenCanvasPrototypeAccessorsDeclaration::initialize_prototype_template(scope, prototype);
}

fn offscreen_canvas_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        OFFSCREEN_CANVAS_ATTRIBUTE_SLOTS,
        "OffscreenCanvas attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    if !offscreen_canvas_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let value = get_private_value(scope, args.this(), slot)
        .and_then(|value| value.number_value(scope))
        .unwrap_or(0.0) as u32;
    rv.set_uint32(value);
}

fn offscreen_canvas_attribute_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        OFFSCREEN_CANVAS_ATTRIBUTE_SLOTS,
        "OffscreenCanvas attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    if !offscreen_canvas_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(name) = offscreen_canvas_attribute_name_for_slot(slot) else {
        rv.set_undefined();
        return;
    };
    let value = match webidl::convert::<webidl::EnforceRangeUnsignedLong>(
        scope,
        args.get(0),
        webidl::Context::member("OffscreenCanvas", name),
    ) {
        Ok(value) => value.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            rv.set_undefined();
            return;
        }
    };
    set_private_value(
        scope,
        args.this(),
        slot,
        v8::Number::new(scope, value as f64).into(),
    );
    reset_canvas_like_backing_store(scope, args.this());
    rv.set_undefined();
}

fn offscreen_canvas_attribute_name_for_slot(slot: &str) -> Option<&'static str> {
    match slot {
        OFFSCREEN_CANVAS_WIDTH_SLOT => Some("width"),
        OFFSCREEN_CANVAS_HEIGHT_SLOT => Some("height"),
        _ => None,
    }
}

pub(crate) fn offscreen_canvas_get_context_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !offscreen_canvas_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let kind = if args.length() == 0 { Err("1 argument required, but only 0 present.".to_owned()) } else {
        let Some(name) = args.get(0).to_string(scope) else { return; };
        let name = name.to_rust_string_lossy(scope);
        CanvasContextKind::parse(&name).ok_or_else(|| format!("The provided value '{name}' is not a valid enum value of type OffscreenRenderingContextType."))
    };
    let kind = match kind {
        Ok(kind) => kind,
        Err(message) => { throw_type_error(scope, &format!("Failed to execute 'getContext' on 'OffscreenCanvas': {message}")); return; }
    };
    if offscreen_canvas_is_detached(scope, args.this()) {
        webidl::throw_dom_exception(scope, "InvalidStateError", "OffscreenCanvas object is detached");
        return;
    }
    if let Some(context) = get_private_value(scope, args.this(), OFFSCREEN_CANVAS_CONTEXT_SLOT) {
        let same_kind = get_private_value(scope, args.this(), OFFSCREEN_CANVAS_CONTEXT_KIND_SLOT)
            .and_then(|value| value.to_string(scope))
            .is_some_and(|value| value.to_rust_string_lossy(scope) == kind.label());
        if same_kind {
            rv.set(context);
        } else {
            rv.set_null();
        }
        return;
    }
    let Some(realm) = args.this().get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let context = match kind {
        CanvasContextKind::TwoD => build_offscreen_2d_context_object(scope),
        CanvasContextKind::WebGl => build_webgl_context_object(scope),
        CanvasContextKind::WebGl2 => build_webgl2_context_object(scope),
        CanvasContextKind::BitmapRenderer => super::build_bitmap_renderer_context_object(scope),
    };
    let Some(context) = context else {
        rv.set_null();
        return;
    };
    if kind == CanvasContextKind::TwoD && !super::initialize_2d_context_attributes(scope, context, args.get(1), "OffscreenCanvas") { return; }
    // Reacquiring a context must retain its GL state, and an OffscreenCanvas
    // cannot switch context modes after the first successful acquisition.
    set_private_value(
        scope,
        args.this(),
        OFFSCREEN_CANVAS_CONTEXT_SLOT,
        context.into(),
    );
    let label = v8str(scope, kind.label());
    set_private_value(
        scope,
        args.this(),
        OFFSCREEN_CANVAS_CONTEXT_KIND_SLOT,
        label.into(),
    );
    attach_canvas_like_context_object(scope, args.this(), context);
    if matches!(kind, CanvasContextKind::WebGl | CanvasContextKind::WebGl2) {
        super::initialize_webgl_context_attributes(scope, context, args.get(1));
    }
    rv.set(context.into());
}

/// 将配置URL或显式后端编码为Blob；参数为options与receiver，返回Promise；非法receiver/选项报错，零尺寸拒绝IndexSizeError；不创建像素后备。
pub(crate) fn offscreen_canvas_convert_to_blob_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !offscreen_canvas_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    let promise = resolver.get_promise(scope);
    let canvas=args.this();
    let Some(realm)=canvas.get_creation_context(scope) else { return; };
    let scope=&mut v8::ContextScope::new(scope,realm);
    let mime = if args.get(0).is_null_or_undefined() { None } else if let Ok(options)=v8::Local::<v8::Object>::try_from(args.get(0)) {
        let key=v8str(scope,"type");let Some(value)=options.get(scope,key.into()) else { return; };
        if value.is_undefined() { None } else { let Some(value)=value.to_string(scope) else { return; };Some(value.to_rust_string_lossy(scope).to_ascii_lowercase()) }
    } else { throw_type_error(scope,"Failed to execute 'convertToBlob' on 'OffscreenCanvas': The provided value is not of type 'ImageEncodeOptions'.");return; };
    if offscreen_canvas_is_detached(scope, canvas) {
        let error=crate::context_bootstrap::new_dom_exception_value(scope,"Failed to execute 'convertToBlob' on 'OffscreenCanvas': OffscreenCanvas object is detached.","InvalidStateError");
        let _=resolver.reject(scope,error);rv.set(promise.into());return;
    }
    if super::backing_store::canvas_like_dimensions(scope,canvas).is_some_and(|(w,h)|w==0||h==0) {
        let error=crate::context_bootstrap::new_dom_exception_value(scope,"Failed to execute 'convertToBlob' on 'OffscreenCanvas': The size of the OffscreenCanvas is zero.","IndexSizeError");
        let _=resolver.reject(scope,error);rv.set(promise.into());return;
    }
    if get_private_value(scope,canvas,OFFSCREEN_CANVAS_CONTEXT_SLOT).is_none() {
        let error=crate::context_bootstrap::new_dom_exception_value(scope,"Failed to execute 'convertToBlob' on 'OffscreenCanvas': The OffscreenCanvas has no rendering context.","InvalidStateError");
        let _=resolver.reject(scope,error);rv.set(promise.into());return;
    }
    let (bytes,mime)=super::blob_output::blob_bytes(scope,canvas,mime.as_deref());
    let value=build_blob_object(scope,bytes,mime).map(Into::into).unwrap_or_else(||v8::undefined(scope).into());
    let _ = resolver.resolve(scope, value);
    rv.set(promise.into());
}

const OFFSCREEN_CANVAS_ATTRIBUTE_SLOTS: &[&str] =
    &[OFFSCREEN_CANVAS_WIDTH_SLOT, OFFSCREEN_CANVAS_HEIGHT_SLOT];

pub(super) fn init_offscreen_canvas_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    width: u32,
    height: u32,
) {
    OffscreenCanvasObjectDeclaration::new(width as f64, height as f64)
        .bind_into(scope, object)
        .expect("OffscreenCanvas declaration should initialize object");
    reset_canvas_like_backing_store(scope, object);
}

pub(super) fn offscreen_canvas_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::OffscreenCanvas::is_instance(scope, receiver)
}

/// 不能转移 OffscreenCanvas 的原因。
pub(crate) enum OffscreenCanvasTransferError {
    Detached,
    HasContext,
}

pub(super) fn offscreen_canvas_is_detached<'s>(scope: &mut v8::PinScope<'s, '_>, canvas: v8::Local<'s, v8::Object>) -> bool {
    get_private_value(scope, canvas, OFFSCREEN_CANVAS_DETACHED_SLOT).is_some_and(|value| value.is_true())
}

/// 返回可转移画布的宽高；已转移过或已有绘图上下文时返回原因。
pub(crate) fn offscreen_canvas_transfer_size<'s>(scope: &mut v8::PinScope<'s, '_>, canvas: v8::Local<'s, v8::Object>) -> Result<(u32, u32), OffscreenCanvasTransferError> {
    if offscreen_canvas_is_detached(scope, canvas) { return Err(OffscreenCanvasTransferError::Detached); }
    if get_private_value(scope, canvas, OFFSCREEN_CANVAS_CONTEXT_SLOT).is_some() { return Err(OffscreenCanvasTransferError::HasContext); }
    Ok(super::backing_store::canvas_like_dimensions(scope, canvas).unwrap_or((0, 0)))
}

/// 把画布标记为已转移，宽高归零。
pub(crate) fn detach_offscreen_canvas<'s>(scope: &mut v8::PinScope<'s, '_>, canvas: v8::Local<'s, v8::Object>) {
    let detached = v8::Boolean::new(scope, true).into();
    set_private_value(scope, canvas, OFFSCREEN_CANVAS_DETACHED_SLOT, detached);
    for slot in OFFSCREEN_CANVAS_ATTRIBUTE_SLOTS {
        let zero = v8::Number::new(scope, 0.0).into();
        set_private_value(scope, canvas, slot, zero);
    }
    reset_canvas_like_backing_store(scope, canvas);
}

/// 在接收方建立转移来的画布；反序列化期间不允许执行脚本，因此不经过构造函数。
pub(crate) fn build_transferred_offscreen_canvas<'s>(scope: &mut v8::PinScope<'s, '_>, width: u32, height: u32) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = crate::context_bootstrap::exposed_interfaces::ensure_intrinsic_interface_prototype(scope, "OffscreenCanvas").ok()?;
    let canvas = v8::Object::new(scope);
    if canvas.set_prototype(scope, prototype.into()) != Some(true) { return None; }
    init_offscreen_canvas_object(scope, canvas, width, height);
    Some(canvas)
}
