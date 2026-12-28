use super::backing_store::{canvas_like_has_context, canvas_like_pixels_copy};
use super::offscreen::offscreen_canvas_receiver_branded;
use super::*;
use crate::context_bootstrap::new_dom_exception_value;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_value, set_private_value,
};
use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const IMAGE_BITMAP_WIDTH_SLOT: &str = "__moliImageBitmapWidth";
const IMAGE_BITMAP_HEIGHT_SLOT: &str = "__moliImageBitmapHeight";

const IMAGE_BITMAP_DIMENSION_SLOTS: &[&str] = &[IMAGE_BITMAP_WIDTH_SLOT, IMAGE_BITMAP_HEIGHT_SLOT];

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::ImageBitmap)]
struct ImageBitmapObjectDeclaration {
    #[webapi(slot = IMAGE_BITMAP_WIDTH_SLOT)]
    width: f64,
    #[webapi(slot = IMAGE_BITMAP_HEIGHT_SLOT)]
    height: f64,
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ImageBitmap, enumerable)]
struct ImageBitmapPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = image_bitmap_dimension_getter,
        data = callback_data_index_value(scope, 0)
    )]
    width: (),

    #[webapi(
        accessor_property,
        getter = image_bitmap_dimension_getter,
        data = callback_data_index_value(scope, 1)
    )]
    height: (),

    #[webapi(method, length = 0, callback = image_bitmap_close_callback)]
    close: (),
}

pub(super) fn install_image_bitmap_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    ImageBitmapPrototypeDeclaration::initialize_prototype_template(scope, prototype);
}

/// 位图像素的私有槽；配置后端没有像素时不设置。
const IMAGE_BITMAP_PIXELS_SLOT: &str = "__moliImageBitmapPixels";
const SOURCE_TYPES: &str = "(Blob or HTMLCanvasElement or HTMLImageElement or HTMLVideoElement or ImageBitmap or ImageData or OffscreenCanvas or SVGImageElement or VideoFrame)";

/// 图像源的像素（可能没有）与尺寸。
pub(crate) type Source = (Option<Vec<u8>>, u32, u32);
/// 失败时的异常名与正文；名称为 `TypeError`、`RangeError` 或 DOMException 名称。
type SourceError = (&'static str, String);

/// 窗口与 Worker 共用的 `createImageBitmap()`；所有参数错误都按标准以拒绝的 Promise 返回，不同步抛出。
pub(crate) fn window_create_image_bitmap_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.is_construct_call() {
        throw_type_error(scope, "createImageBitmap is not a constructor");
        return;
    }
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return; };
    rv.set(resolver.get_promise(scope).into());
    let bitmap = resolve_source(scope, &args).and_then(|source| apply_crop_and_resize(scope, &args, source)).and_then(|(pixels, width, height)| {
        build_image_bitmap_object(scope, width, height, pixels).ok_or_else(|| ("InvalidStateError", prefixed("The ImageBitmap could not be allocated.")))
    });
    match bitmap {
        Ok(bitmap) => { let _ = resolver.resolve(scope, bitmap.into()); }
        Err((name, message)) => {
            let in_window = crate::context_bootstrap::exposed_interfaces::current_realm_kind(scope).is_none_or(|kind| kind == crate::context_bootstrap::exposed_interfaces::RealmKind::Window);
            let message = if in_window { message } else { message.replace("' on 'Window'", "' on 'WorkerGlobalScope'") };
            let error = image_error_value(scope, name, &message);
            let _ = resolver.reject(scope, error);
        }
    }
}

fn prefixed(message: &str) -> String { format!("Failed to execute 'createImageBitmap' on 'Window': {message}") }

fn image_error_value<'s>(scope: &mut v8::PinScope<'s, '_>, name: &'static str, message: &str) -> v8::Local<'s, v8::Value> {
    let text = v8_string(scope, message).unwrap_or_else(|| v8::String::empty(scope));
    match name {
        "TypeError" => moli_v8_util::type_error(scope, text),
        "RangeError" => moli_v8_util::range_error(scope, text),
        _ => new_dom_exception_value(scope, message, name),
    }
}

/// 读取图像源；错误文本与真 Chrome 154 一致。
fn resolve_source<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Result<Source, SourceError> {
    if args.length() == 0 { return Err(("TypeError", prefixed("1 argument required, but only 0 present."))); }
    if (3..=4).contains(&args.length()) { return Err(("TypeError", prefixed("Overload resolution failed."))); }
    let wrong_type = || ("TypeError", prefixed(&format!("The provided value is not of type '{SOURCE_TYPES}'.")));
    let unusable = || ("InvalidStateError", prefixed("The image source is not usable."));
    let source = v8::Local::<v8::Object>::try_from(args.get(0)).map_err(|_| wrong_type())?;
    let is_offscreen = offscreen_canvas_receiver_branded(scope, source);
    if is_offscreen || web_api_interfaces::HTMLCanvasElement::is_instance(scope, source) {
        let (width, height) = super::backing_store::canvas_like_dimensions(scope, source).ok_or_else(unusable)?;
        for (size, label) in [(height, "height"), (width, "width")] { if size == 0 { return Err(("InvalidStateError", prefixed(&format!("The image source's {label} is 0.")))); } }
        if is_offscreen && !canvas_like_has_context(scope, source) { return Err(("InvalidStateError", prefixed("The ImageBitmap could not be allocated."))); }
        return Ok((canvas_like_pixels_copy(scope, source).map(|copy| copy.0), width, height));
    }
    if image_bitmap_receiver_branded(scope, source) {
        let [width, height] = [IMAGE_BITMAP_WIDTH_SLOT, IMAGE_BITMAP_HEIGHT_SLOT].map(|slot| get_private_value(scope, source, slot).and_then(|value| value.uint32_value(scope)).unwrap_or(0));
        if width == 0 || height == 0 { return Err(unusable()); }
        return Ok((image_bitmap_pixels(scope, source), width, height));
    }
    if web_api_interfaces::ImageData::is_instance(scope, source) {
        let (width, height) = crate::context_bootstrap::image_data::image_data_dimensions_from_object(scope, source).ok_or_else(unusable)?;
        return Ok((crate::context_bootstrap::image_data::image_data_bytes_from_object(scope, source), width, height));
    }
    if web_api_interfaces::Blob::is_instance(scope, source) {
        let bytes = crate::blob::blob_bytes_from_object(scope, source).unwrap_or_default();
        let (width, height) = moli_canvas::image_dimensions_from_bytes(&bytes).ok_or_else(|| ("InvalidStateError", "The source image could not be decoded.".to_owned()))?;
        return Ok((None, width, height));
    }
    if web_api_interfaces::HTMLImageElement::is_instance(scope, source) {
        let size = crate::native_bridge::node_runtime_and_handle_from_object(scope, source).ok().and_then(|(runtime, handle)| crate::native_bridge::element::image_intrinsic_dimensions(unsafe { &*runtime }, handle));
        return size.filter(|(width, height)| *width > 0 && *height > 0).map(|(width, height)| (None, width, height)).ok_or_else(unusable);
    }
    if web_api_interfaces::SVGImageElement::is_instance(scope, source) || web_api_interfaces::HTMLVideoElement::is_instance(scope, source) { return Err(unusable()); }
    Err(wrong_type())
}

/// 应用裁剪矩形与 `resizeWidth`/`resizeHeight`；尺寸变化时不再保留像素，后续绘制由配置提供。
fn apply_crop_and_resize<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, source: Source) -> Result<Source, SourceError> {
    let (pixels, mut width, mut height) = source;
    let original = (width, height);
    let options = if args.length() >= 5 {
        for (index, label) in [(3, "width"), (4, "height")] {
            let size = args.get(index).int32_value(scope).unwrap_or(0);
            if size == 0 { return Err(("RangeError", prefixed(&format!("The crop rect {label} is 0.")))); }
            if label == "width" { width = size.unsigned_abs(); } else { height = size.unsigned_abs(); }
        }
        args.get(5)
    } else { args.get(1) };
    let mut requested = [None, None];
    if let Ok(options) = v8::Local::<v8::Object>::try_from(options) {
        for (slot, name) in requested.iter_mut().zip(["resizeWidth", "resizeHeight"]) {
            *slot = options.get(scope, crate::util::v8str(scope, name).into()).filter(|value| !value.is_undefined()).and_then(|value| value.uint32_value(scope));
            if *slot == Some(0) { return Err(("InvalidStateError", prefixed("The options's resizeWidth or resizeHeight is 0."))); }
        }
    }
    let scaled = |size: u32, numerator: u32, denominator: u32| (f64::from(size) * f64::from(numerator) / f64::from(denominator)).ceil() as u32;
    (width, height) = match requested { [Some(w), Some(h)] => (w, h), [Some(w), None] => (w, scaled(height, w, width)), [None, Some(h)] => (scaled(width, h, height), h), [None, None] => (width, height) };
    let kept = args.length() < 5 && (width, height) == original;
    Ok((pixels.filter(|_| kept), width, height))
}

/// 位图保存的 RGBA 像素；没有真实像素时返回 None。
pub(super) fn image_bitmap_pixels<'s>(scope: &mut v8::PinScope<'s, '_>, bitmap: v8::Local<'s, v8::Object>) -> Option<Vec<u8>> {
    let view = get_private_value(scope, bitmap, IMAGE_BITMAP_PIXELS_SLOT).and_then(|value| v8::Local::<v8::ArrayBufferView>::try_from(value).ok())?;
    let mut bytes = vec![0; view.byte_length()];
    view.copy_contents(&mut bytes);
    Some(bytes)
}

/// 取走位图的像素与尺寸并把它标记为已分离（尺寸归零）；位图已经分离或关闭时返回 None。
pub(crate) fn detach_image_bitmap<'s>(scope: &mut v8::PinScope<'s, '_>, bitmap: v8::Local<'s, v8::Object>) -> Option<Source> {
    let [width, height] = [IMAGE_BITMAP_WIDTH_SLOT, IMAGE_BITMAP_HEIGHT_SLOT].map(|slot| get_private_value(scope, bitmap, slot).and_then(|value| value.uint32_value(scope)).unwrap_or(0));
    if width == 0 || height == 0 { return None; }
    let pixels = image_bitmap_pixels(scope, bitmap);
    for slot in IMAGE_BITMAP_DIMENSION_SLOTS { set_private_value(scope, bitmap, slot, v8::Number::new(scope, 0.0).into()); }
    set_private_value(scope, bitmap, IMAGE_BITMAP_PIXELS_SLOT, v8::undefined(scope).into());
    Some((pixels, width, height))
}

/// 结构化克隆所需的位图内容；已分离或关闭时返回 None。
pub(crate) fn image_bitmap_clone_payload<'s>(scope: &mut v8::PinScope<'s, '_>, bitmap: v8::Local<'s, v8::Object>) -> Option<Source> {
    let (width, height) = image_bitmap_dimensions(scope, bitmap);
    if width == 0 || height == 0 { return None; }
    Some((image_bitmap_pixels(scope, bitmap), width, height))
}

/// 位图的宽高；已分离或关闭时为零。
pub(super) fn image_bitmap_dimensions<'s>(scope: &mut v8::PinScope<'s, '_>, bitmap: v8::Local<'s, v8::Object>) -> (u32, u32) {
    let [width, height] = [IMAGE_BITMAP_WIDTH_SLOT, IMAGE_BITMAP_HEIGHT_SLOT].map(|slot| get_private_value(scope, bitmap, slot).and_then(|value| value.uint32_value(scope)).unwrap_or(0));
    (width, height)
}

/// `drawImage` 使用的位图数据：像素与尺寸；不是位图或没有像素时返回 None。
pub(super) fn image_bitmap_pixels_copy<'s>(scope: &mut v8::PinScope<'s, '_>, bitmap: v8::Local<'s, v8::Object>) -> Option<(Vec<u8>, u32, u32)> {
    if !image_bitmap_receiver_branded(scope, bitmap) { return None; }
    let [width, height] = [IMAGE_BITMAP_WIDTH_SLOT, IMAGE_BITMAP_HEIGHT_SLOT].map(|slot| get_private_value(scope, bitmap, slot).and_then(|value| value.uint32_value(scope)).unwrap_or(0));
    Some((image_bitmap_pixels(scope, bitmap)?, width, height))
}

/// `OffscreenCanvas.transferToImageBitmap()`：取走当前内容并清空画布；没有上下文或尺寸为 0 时抛 DOMException。
pub(super) fn offscreen_canvas_transfer_to_image_bitmap_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let canvas = args.this();
    if !offscreen_canvas_receiver_branded(scope, canvas) { throw_type_error(scope, "Illegal invocation"); return; }
    if super::offscreen::offscreen_canvas_is_detached(scope, canvas) {
        webidl::throw_dom_exception(scope, "InvalidStateError", "Cannot transfer an ImageBitmap from a detached OffscreenCanvas");
        return;
    }
    if !canvas_like_has_context(scope, canvas) {
        webidl::throw_dom_exception(scope, "InvalidStateError", "Cannot transfer an ImageBitmap from an OffscreenCanvas with no context");
        return;
    }
    let (width, height) = super::backing_store::canvas_like_dimensions(scope, canvas).unwrap_or((0, 0));
    if width == 0 || height == 0 { webidl::throw_dom_exception(scope, "UnknownError", "ImageBitmap construction failed"); return; }
    let pixels = canvas_like_pixels_copy(scope, canvas).map(|copy| copy.0);
    let Some(realm) = canvas.get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let Some(bitmap) = build_image_bitmap_object(scope, width, height, pixels) else { return; };
    super::backing_store::with_canvas_like_pixels_mut(scope, canvas, |pixels, _, _| pixels.fill(0));
    rv.set(bitmap.into());
}

pub(crate) fn build_image_bitmap_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    width: u32,
    height: u32,
    pixels: Option<Vec<u8>>,
) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = crate::context_bootstrap::exposed_interfaces::ensure_intrinsic_interface_prototype(scope, "ImageBitmap").ok()?;
    let bitmap = v8::Object::new(scope);
    if bitmap.set_prototype(scope, prototype.into()) != Some(true) {
        return None;
    }
    ImageBitmapObjectDeclaration::new(width as f64, height as f64)
        .initialize(scope, bitmap)
        .ok()?;
    if let Some(pixels) = pixels {
        let length = pixels.len();
        let store = v8::ArrayBuffer::new_backing_store_from_vec(pixels).make_shared();
        let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
        let view = v8::Uint8Array::new(scope, buffer, 0, length)?;
        set_private_value(scope, bitmap, IMAGE_BITMAP_PIXELS_SLOT, view.into());
    }
    Some(bitmap)
}

fn image_bitmap_dimension_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !image_bitmap_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(slot) = callback_data_item(
        scope,
        &args,
        IMAGE_BITMAP_DIMENSION_SLOTS,
        "ImageBitmap dimension slots",
    ) else {
        rv.set_uint32(0);
        return;
    };
    let value = get_private_value(scope, args.this(), slot)
        .and_then(|value| value.number_value(scope))
        .unwrap_or(0.0);
    rv.set_uint32(value.max(0.0) as u32);
}

fn image_bitmap_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !image_bitmap_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    for slot in IMAGE_BITMAP_DIMENSION_SLOTS {
        set_private_value(scope, args.this(), slot, v8::Number::new(scope, 0.0).into());
    }
    rv.set_undefined();
}

fn image_bitmap_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::ImageBitmap::is_instance(scope, receiver)
}
