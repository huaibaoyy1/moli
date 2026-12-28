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
type SourceError = (&'static str, &'static str);

/// 已完成转换的 `createImageBitmap()` 参数。
struct Request<'s> {
    source: v8::Local<'s, v8::Object>,
    /// 裁剪矩形 `sx, sy, sw, sh`。
    crop: Option<[i32; 4]>,
    /// `resizeWidth` 与 `resizeHeight`。
    resize: [Option<u32>; 2],
    flip: bool,
    pixelated: bool,
}

/// 窗口与 Worker 共用的 `createImageBitmap()`；抛出的错误由返回 Promise 的包装补前缀并转为拒绝。
pub(crate) fn window_create_image_bitmap_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.is_construct_call() {
        throw_type_error(scope, "createImageBitmap is not a constructor");
        return;
    }
    let Some(request) = parse_request(scope, &args) else { return; };
    let bitmap = check_request(&request).and_then(|()| resolve_source(scope, request.source)).and_then(|source| {
        let (pixels, width, height) = crop_and_resize(&request, source);
        build_image_bitmap_object(scope, width, height, pixels).ok_or(("InvalidStateError", "The ImageBitmap could not be allocated."))
    });
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return; };
    match bitmap {
        Ok(bitmap) => { let _ = resolver.resolve(scope, bitmap.into()); }
        Err((name, message)) if message == UNDECODABLE => {
            // 解码在后台进行，失败时的错误没有调用位置前缀。
            let error = new_dom_exception_value(scope, message, name);
            let _ = resolver.reject(scope, error);
        }
        Err(("TypeError", message)) => { throw_type_error(scope, message); return; }
        Err(("RangeError", message)) => { crate::util::throw_range_error(scope, message); return; }
        Err((name, message)) => { webidl::throw_dom_exception(scope, name, message); return; }
    }
    rv.set(resolver.get_promise(scope).into());
}

const UNDECODABLE: &str = "The source image could not be decoded.";
const UNUSABLE: SourceError = ("InvalidStateError", "The image source is not usable.");

/// 按 WebIDL 顺序转换参数：图像源类型、裁剪矩形、选项；失败时异常已抛出。
fn parse_request<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<Request<'s>> {
    let reason = match args.length() {
        0 => "1 argument required, but only 0 present.".to_owned(),
        3 | 4 => "Overload resolution failed.".to_owned(),
        _ => match v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|source| is_bitmap_source(scope, *source)) {
            Some(source) => return parse_options(scope, args, source),
            None => format!("The provided value is not of type '{SOURCE_TYPES}'."),
        },
    };
    throw_type_error(scope, &reason);
    None
}

fn is_bitmap_source<'s>(scope: &mut v8::PinScope<'s, '_>, source: v8::Local<'s, v8::Object>) -> bool {
    super::context2d::is_canvas_image_source(scope, source) || web_api_interfaces::Blob::is_instance(scope, source) || web_api_interfaces::ImageData::is_instance(scope, source)
}

fn parse_options<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, source: v8::Local<'s, v8::Object>) -> Option<Request<'s>> {
    let mut request = Request { source, crop: None, resize: [None, None], flip: false, pixelated: false };
    let options = if args.length() >= 5 {
        let mut crop = [0; 4];
        for (index, value) in crop.iter_mut().enumerate() { *value = args.get(index as i32 + 1).int32_value(scope)?; }
        request.crop = Some(crop);
        args.get(5)
    } else {
        args.get(1)
    };
    if options.is_null_or_undefined() { return Some(request); }
    let Ok(options) = v8::Local::<v8::Object>::try_from(options) else {
        throw_type_error(scope, "The provided value is not of type 'ImageBitmapOptions'.");
        return None;
    };
    // shortcut: 颜色空间与预乘选项只校验，像素始终按 sRGB、非预乘保存; 画布支持广色域时再处理。
    const MEMBERS: [(&str, &str, &[&str]); 6] = [
        ("colorSpaceConversion", "ColorSpaceConversion", &["none", "default"]),
        ("imageOrientation", "ImageOrientation", &["none", "from-image", "flipY"]),
        ("premultiplyAlpha", "PremultiplyAlpha", &["none", "premultiply", "default"]),
        ("resizeHeight", "", &[]),
        ("resizeQuality", "ResizeQuality", &["pixelated", "low", "medium", "high"]),
        ("resizeWidth", "", &[]),
    ];
    for (name, label, allowed) in MEMBERS {
        let value = options.get(scope, crate::util::v8str(scope, name).into())?;
        if value.is_undefined() { continue; }
        if allowed.is_empty() {
            match webidl::convert::<webidl::EnforceRangeUnsignedLong>(scope, value, webidl::Context::member("ImageBitmapOptions", name)) {
                Ok(size) => request.resize[usize::from(name == "resizeHeight")] = Some(size.0),
                Err(error) => { webidl::throw_error(scope, &error); return None; }
            }
            continue;
        }
        let kind = crate::context_bootstrap::constructors::data_objects::Type::Enum(label, allowed);
        let value = crate::context_bootstrap::constructors::data_objects::convert(scope, value, kind, &format!("Failed to read the '{name}' property from 'ImageBitmapOptions': "), None)?.to_rust_string_lossy(scope);
        request.flip |= value == "flipY";
        request.pixelated |= value == "pixelated";
    }
    Some(request)
}

/// 与图像源内容无关的取值检查；先裁剪矩形，后缩放尺寸。
fn check_request(request: &Request<'_>) -> Result<(), SourceError> {
    if let Some([_, _, width, height]) = request.crop {
        if width == 0 { return Err(("RangeError", "The crop rect width is 0.")); }
        if height == 0 { return Err(("RangeError", "The crop rect height is 0.")); }
    }
    if request.resize.contains(&Some(0)) { return Err(("InvalidStateError", "The options's resizeWidth or resizeHeight is 0.")); }
    Ok(())
}

/// 读取图像源的像素与尺寸；没有可用内容时返回与 Chrome 相同的错误。
fn resolve_source<'s>(scope: &mut v8::PinScope<'s, '_>, source: v8::Local<'s, v8::Object>) -> Result<Source, SourceError> {
    let is_offscreen = offscreen_canvas_receiver_branded(scope, source);
    if is_offscreen || web_api_interfaces::HTMLCanvasElement::is_instance(scope, source) {
        let (width, height) = super::backing_store::canvas_like_dimensions(scope, source).ok_or(UNUSABLE)?;
        if height == 0 { return Err(("InvalidStateError", "The image source's height is 0.")); }
        if width == 0 { return Err(("InvalidStateError", "The image source's width is 0.")); }
        if is_offscreen && !canvas_like_has_context(scope, source) { return Err(("InvalidStateError", "The ImageBitmap could not be allocated.")); }
        return Ok((canvas_like_pixels_copy(scope, source).map(|copy| copy.0), width, height));
    }
    if image_bitmap_receiver_branded(scope, source) { return image_bitmap_clone_payload(scope, source).ok_or(UNUSABLE); }
    if web_api_interfaces::ImageData::is_instance(scope, source) {
        let (width, height) = crate::context_bootstrap::image_data::image_data_dimensions_from_object(scope, source).ok_or(UNUSABLE)?;
        return Ok((crate::context_bootstrap::image_data::image_data_bytes_from_object(scope, source), width, height));
    }
    if web_api_interfaces::Blob::is_instance(scope, source) {
        let bytes = crate::blob::blob_bytes_from_object(scope, source).unwrap_or_default();
        let (width, height) = moli_canvas::image_dimensions_from_bytes(&bytes).ok_or(("InvalidStateError", UNDECODABLE))?;
        return Ok((None, width, height));
    }
    if web_api_interfaces::HTMLImageElement::is_instance(scope, source) {
        let size = crate::native_bridge::node_runtime_and_handle_from_object(scope, source).ok().and_then(|(runtime, handle)| crate::native_bridge::element::image_intrinsic_dimensions(unsafe { &*runtime }, handle));
        return size.filter(|(width, height)| *width > 0 && *height > 0).map(|(width, height)| (None, width, height)).ok_or(UNUSABLE);
    }
    Err(UNUSABLE)
}

/// 图像源的宽高；没有可用内容时返回 None。
pub(crate) fn image_source_size<'s>(scope: &mut v8::PinScope<'s, '_>, source: v8::Local<'s, v8::Object>) -> Option<(u32, u32)> {
    resolve_source(scope, source).ok().map(|(_, width, height)| (width, height))
}

/// 应用裁剪矩形、缩放与上下翻转；图像源没有真实像素时只计算尺寸。
fn crop_and_resize(request: &Request<'_>, (pixels, source_width, source_height): Source) -> Source {
    // 负的宽高表示矩形向左、向上延伸。
    let [x, y, crop_width, crop_height] = request.crop.map_or([0.0, 0.0, f64::from(source_width), f64::from(source_height)], |[x, y, width, height]| {
        [f64::from(x) + f64::from(width.min(0)), f64::from(y) + f64::from(height.min(0)), f64::from(width).abs(), f64::from(height).abs()]
    });
    let scaled = |size: f64, numerator: u32, denominator: f64| (size * f64::from(numerator) / denominator).ceil() as u32;
    let (width, height) = match request.resize {
        [Some(width), Some(height)] => (width, height),
        [Some(width), None] => (width, scaled(crop_height, width, crop_width)),
        [None, Some(height)] => (scaled(crop_width, height, crop_height), height),
        [None, None] => (crop_width as u32, crop_height as u32),
    };
    if request.crop.is_none() && (width, height) == (source_width, source_height) && !request.flip { return (pixels, width, height); }
    let pixels = pixels.and_then(|source| {
        let mut target = vec![0; moli_canvas::byte_len(width, height)?];
        let unscaled = (f64::from(width), f64::from(height)) == (crop_width, crop_height);
        let filter = if unscaled || request.pixelated { moli_canvas::ScaleFilter::Nearest } else { moli_canvas::ScaleFilter::Bilinear };
        let blit = moli_canvas::DrawImageBlit::new(x, y, crop_width, crop_height, 0.0, 0.0, f64::from(width), f64::from(height))?;
        moli_canvas::blit_draw_image_filtered(&mut target, width, height, &source, source_width, source_height, blit, filter);
        if request.flip { target = target.chunks_exact(width as usize * 4).rev().flatten().copied().collect(); }
        Some(target)
    });
    (pixels, width, height)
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
