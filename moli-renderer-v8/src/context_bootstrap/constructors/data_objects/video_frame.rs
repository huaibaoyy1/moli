//! `VideoFrame`：尺寸、时间戳与颜色空间的计算。
//!
//! shortcut: 帧只保存说明信息，`copyTo()` 只返回平面布局、不写像素; 页面需要读回像素时把源像素随帧保存。

use super::signatures::{DURATION, Member, NO, NULL, REQUIRED, TIMESTAMP};
use super::*;

const DATA_FORMATS: &[&str] = &["I420", "I420P10", "I420P12", "I420A", "I420AP10", "I420AP12", "I422", "I422P10", "I422P12", "I422A", "I422AP10", "I422AP12", "I444", "I444P10", "I444P12", "I444A", "I444AP10", "I444AP12", "NV12", "RGBA", "RGBX", "BGRA", "BGRX"];
const RECT: Type = Type::Dictionary("DOMRectInit", &[("DOMRectInit", "height", Type::UnrestrictedDouble, NULL), ("DOMRectInit", "width", Type::UnrestrictedDouble, NULL), ("DOMRectInit", "x", Type::UnrestrictedDouble, NULL), ("DOMRectInit", "y", Type::UnrestrictedDouble, NULL)]);
const SIZE: Type = Type::EnforceRange("unsigned long", 0.0, 4_294_967_295.0);
/// `VideoColorSpaceInit` 的转换类型，编解码器配置也用它校验。
pub(in crate::context_bootstrap) const COLOR_SPACE: Type = Type::Dictionary("VideoColorSpaceInit", COLOR_SPACE_MEMBERS);
const COLOR_SPACE_MEMBERS: &[Member] = &[
    ("VideoColorSpaceInit", "fullRange", Type::Boolean, NULL), ("VideoColorSpaceInit", "matrix", enumeration(MATRIX), NULL),
    ("VideoColorSpaceInit", "primaries", enumeration(PRIMARIES), NULL), ("VideoColorSpaceInit", "transfer", enumeration(TRANSFER), NULL),
];
const PLANE_LAYOUT: Type = Type::SequenceOfDictionary("PlaneLayout", &[("PlaneLayout", "offset", SIZE, REQUIRED), ("PlaneLayout", "stride", SIZE, REQUIRED)]);
const IMAGE_INIT: &[Member] = &[
    ("VideoFrameInit", "alpha", Type::Enum("AlphaOption", &["keep", "discard"]), NULL), ("VideoFrameInit", "displayHeight", SIZE, NULL), ("VideoFrameInit", "displayWidth", SIZE, NULL),
    ("VideoFrameInit", "duration", DURATION, NULL), ("VideoFrameInit", "flip", Type::Boolean, NO), ("VideoFrameInit", "rotation", Type::Double, NULL), ("VideoFrameInit", "timestamp", TIMESTAMP, NULL), ("VideoFrameInit", "visibleRect", RECT, NULL),
];
const BUFFER_INIT: &[Member] = &[
    ("VideoFrameBufferInit", "codedHeight", SIZE, REQUIRED), ("VideoFrameBufferInit", "codedWidth", SIZE, REQUIRED), ("VideoFrameBufferInit", "colorSpace", COLOR_SPACE, NULL),
    ("VideoFrameBufferInit", "displayHeight", SIZE, NULL), ("VideoFrameBufferInit", "displayWidth", SIZE, NULL), ("VideoFrameBufferInit", "duration", DURATION, NULL), ("VideoFrameBufferInit", "flip", Type::Boolean, NO),
    ("VideoFrameBufferInit", "format", Type::Enum("VideoPixelFormat", DATA_FORMATS), REQUIRED), ("VideoFrameBufferInit", "layout", PLANE_LAYOUT, NULL), ("VideoFrameBufferInit", "rotation", Type::Double, NULL), ("VideoFrameBufferInit", "timestamp", TIMESTAMP, REQUIRED),
    ("VideoFrameBufferInit", "transfer", Type::Sequence, NULL), ("VideoFrameBufferInit", "visibleRect", RECT, NULL),
];
const COPY_OPTIONS: &[Member] = &[
    ("VideoFrameCopyToOptions", "colorSpace", Type::Enum("PredefinedColorSpace", &["srgb", "srgb-linear", "display-p3", "display-p3-linear"]), NULL), ("VideoFrameCopyToOptions", "format", Type::Enum("VideoPixelFormat", DATA_FORMATS), NULL),
    ("VideoFrameCopyToOptions", "layout", PLANE_LAYOUT, NULL), ("VideoFrameCopyToOptions", "rect", RECT, NULL),
];
/// 单边像素数的实现上限。
const SIZE_LIMIT: u32 = 32_767;

/// 把选项表的枚举换成参数表的类型；只接受枚举。
const fn enumeration(kind: Kind) -> Type {
    match kind { Kind::Enum(label, allowed) => Type::Enum(label, allowed), _ => Type::Any }
}

/// 随帧复制的属性。
const PROPERTIES: [&str; 12] = ["format", "timestamp", "duration", "codedWidth", "codedHeight", "codedRect", "visibleRect", "rotation", "flip", "displayWidth", "displayHeight", "colorSpace"];

type Values<'s> = Vec<(&'static str, v8::Local<'s, v8::Value>)>;

fn value_of<'s>(values: &Values<'s>, name: &str) -> Option<v8::Local<'s, v8::Value>> {
    values.iter().find(|(key, _)| *key == name).map(|(_, value)| *value).filter(|value| !value.is_null_or_undefined())
}

fn number_of<'s>(scope: &mut v8::PinScope<'s, '_>, values: &Values<'s>, name: &str) -> Option<f64> {
    value_of(values, name).and_then(|value| value.number_value(scope))
}

/// 每像素各平面的字节布局：平面数据的行字节数与行数。
fn planes(format: &str, width: u32, height: u32) -> Vec<(u32, u32)> {
    if matches!(format, "RGBA" | "RGBX" | "BGRA" | "BGRX") { return vec![(width * 4, height)]; }
    let sample = if format.contains("P1") { 2 } else { 1 };
    if format == "NV12" { return vec![(width, height), (width.div_ceil(2) * 2, height.div_ceil(2))]; }
    let chroma = if format.starts_with("I420") { (width.div_ceil(2) * sample, height.div_ceil(2)) } else if format.starts_with("I422") { (width.div_ceil(2) * sample, height) } else { (width * sample, height) };
    let mut planes = vec![(width * sample, height), chroma, chroma];
    if format[4..].starts_with('A') { planes.push((width * sample, height)); }
    planes
}

/// `new VideoFrame(image, init)` 与 `new VideoFrame(data, init)`；参数错误时异常已抛出并返回 `None`。
pub(super) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let first = args.get(0);
    let image = v8::Local::<v8::Object>::try_from(first).ok().filter(|object| crate::context_bootstrap::canvas::is_canvas_image_source(scope, *object));
    if let Some(image) = image { return construct_from_image(scope, args, image); }
    if args.length() < 2 { throw_type_error(scope, "The provided value is not of type '(CSSImageValue or HTMLCanvasElement or HTMLImageElement or HTMLVideoElement or ImageBitmap or OffscreenCanvas or SVGImageElement or VideoFrame)'."); return None; }
    let Some(length) = signatures::buffer_length(first) else { throw_type_error(scope, "Overload resolution failed."); return None; };
    let options = required_dictionary(scope, args.get(1), "VideoFrameBufferInit")?;
    let values = signatures::read_members(scope, Some(options), BUFFER_INIT)?;
    let format = value_of(&values, "format")?.to_rust_string_lossy(scope);
    let (width, height) = (number_of(scope, &values, "codedWidth")? as u32, number_of(scope, &values, "codedHeight")? as u32);
    for (size, name) in [(width, "codedWidth"), (height, "codedHeight")] {
        if size == 0 { throw_type_error(scope, &format!("{name} must be nonzero.")); return None; }
    }
    if width > SIZE_LIMIT || height > SIZE_LIMIT { throw_type_error(scope, &format!("Coded size {width} x {height} exceeds implementation limit.")); return None; }
    let visible = visible_rect(scope, &values, width, height)?;
    let display = display_size(scope, &values)?;
    let (_, size) = plane_layout(scope, &values, &planes(&format, width, height))?;
    if (length as u64) < size { throw_type_error(scope, "data is not large enough."); return None; }
    if let Some(list) = value_of(&values, "transfer") { signatures::detach_buffers(scope, list); }
    let is_rgb = is_rgb(&format);
    let color_space = match value_of(&values, "colorSpace") {
        Some(init) => color_space_from(scope, v8::Local::<v8::Object>::try_from(init).ok()?)?,
        None => color_space(scope, if is_rgb { RGB_COLOR_SPACE } else { [Some("bt709"); 3] }, Some(is_rgb))?,
    };
    initialize(scope, args.this(), &values, &format, (width, height), visible, display, color_space)
}

/// 由图像源构造；`VideoFrame` 源复制其全部属性，其他源必须给出时间戳。
fn construct_from_image<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, image: v8::Local<'s, v8::Object>) -> Option<()> {
    let options = dictionary_object(scope, args.get(1), "VideoFrameInit")?;
    let values = signatures::read_members(scope, options, IMAGE_INIT)?;
    let opaque = value_of(&values, "alpha").is_some_and(|alpha| alpha.to_rust_string_lossy(scope) == "discard");
    if web_api_interfaces::VideoFrame::is_instance(scope, image) {
        if is_closed(scope, image) { throw_dom_exception_value(scope, "The VideoFrame has been closed", "InvalidStateError"); return None; }
        return copy_with_options(scope, args.this(), image, &values, opaque);
    }
    if value_of(&values, "timestamp").is_none() { throw_type_error(scope, "VideoFrameInit must provide timestamp"); return None; }
    let Some((width, height)) = crate::context_bootstrap::canvas::image_source_size(scope, image) else {
        throw_dom_exception_value(scope, "Invalid source state", "InvalidStateError");
        return None;
    };
    let visible = visible_rect(scope, &values, width, height)?;
    let display = display_size(scope, &values)?;
    let color_space = color_space(scope, RGB_COLOR_SPACE, Some(true))?;
    initialize(scope, args.this(), &values, if opaque { "BGRX" } else { "BGRA" }, (width, height), visible, display, color_space)
}

/// 从另一帧构造；`values` 给出的选项覆盖原值。
fn copy_with_options<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>, source: v8::Local<'s, v8::Object>, values: &Values<'s>, opaque: bool) -> Option<()> {
    let size = |scope: &mut v8::PinScope<'s, '_>, name: &str| bulk_value(scope, source, &format!("VideoFrame::{name}")).and_then(|value| value.uint32_value(scope)).unwrap_or(0);
    let (width, height) = (size(scope, "codedWidth"), size(scope, "codedHeight"));
    let has_rect = value_of(values, "visibleRect").is_some();
    let visible = visible_rect(scope, values, width, height)?;
    let display = display_size(scope, values)?;
    copy_frame(scope, target, source)?;
    for name in ["timestamp", "duration"] { if let Some(value) = value_of(values, name) { set(scope, target, name, value); } }
    if opaque {
        let format = bulk_value(scope, source, "VideoFrame::format")?.to_rust_string_lossy(scope);
        let format = match format.as_str() { "BGRA" => "BGRX".to_owned(), "RGBA" => "RGBX".to_owned(), other => if is_rgb(other) { other.to_owned() } else { other.replacen('A', "", 1) } };
        let format = text_value(scope, &format);
        set(scope, target, "format", format);
    }
    if has_rect {
        let rect = crate::context_bootstrap::build_dom_rect_clone_object(scope, false, visible).into();
        set(scope, target, "visibleRect", rect);
    }
    let display = display.or(has_rect.then_some([visible[2], visible[3]]));
    if let Some(display) = display { set_numbers(scope, target, [("displayWidth", display[0]), ("displayHeight", display[1])]); }
    Some(())
}

/// 写入品牌与全部属性；旋转 90 或 270 度且未指定显示尺寸时宽高互换。
#[allow(clippy::too_many_arguments)]
fn initialize<'s>(scope: &mut v8::PinScope<'s, '_>, frame: v8::Local<'s, v8::Object>, values: &Values<'s>, format: &str, (width, height): (u32, u32), visible: [f64; 4], display: Option<[f64; 2]>, color_space: v8::Local<'s, v8::Value>) -> Option<()> {
    let rotation = (number_of(scope, values, "rotation").unwrap_or(0.0) / 90.0).round().rem_euclid(4.0) * 90.0;
    let [display_width, display_height] = display.unwrap_or(if rotation % 180.0 == 0.0 { [visible[2], visible[3]] } else { [visible[3], visible[2]] });
    let timestamp = number_of(scope, values, "timestamp").unwrap_or(0.0);
    initialize_instance(scope, frame, "VideoFrame");
    set_numbers(scope, frame, [("codedWidth", f64::from(width)), ("codedHeight", f64::from(height)), ("displayWidth", display_width), ("displayHeight", display_height), ("timestamp", timestamp), ("rotation", rotation)]);
    let duration = value_of(values, "duration").unwrap_or_else(|| v8::null(scope).into());
    let flip = v8::Boolean::new(scope, value_of(values, "flip").is_some_and(|flip| flip.is_true())).into();
    let format = text_value(scope, format);
    for (name, value) in [("duration", duration), ("flip", flip), ("format", format), ("colorSpace", color_space)] { set(scope, frame, name, value); }
    for (name, rect) in [("codedRect", [0.0, 0.0, f64::from(width), f64::from(height)]), ("visibleRect", visible)] {
        let rect = crate::context_bootstrap::build_dom_rect_clone_object(scope, false, rect).into();
        set(scope, frame, name, rect);
    }
    Some(())
}

fn set<'s>(scope: &mut v8::PinScope<'s, '_>, frame: v8::Local<'s, v8::Object>, name: &str, value: v8::Local<'s, v8::Value>) {
    set_bulk_value(scope, frame, &format!("VideoFrame::{name}"), value);
}

fn set_numbers<'s, const N: usize>(scope: &mut v8::PinScope<'s, '_>, frame: v8::Local<'s, v8::Object>, numbers: [(&str, f64); N]) {
    for (name, number) in numbers { let number = v8::Number::new(scope, number).into(); set(scope, frame, name, number); }
}

/// 显示尺寸必须成对给出且不为零；没有给出时返回 `Some(None)`。
fn display_size<'s>(scope: &mut v8::PinScope<'s, '_>, values: &Values<'s>) -> Option<Option<[f64; 2]>> {
    let message = match (number_of(scope, values, "displayWidth"), number_of(scope, values, "displayHeight")) {
        (None, None) => return Some(None),
        (Some(_), None) => "displayWidth specified without displayHeight.",
        (None, Some(_)) => "displayHeight specified without displayWidth.",
        (Some(width), _) if width == 0.0 => "displayWidth must be nonzero.",
        (_, Some(height)) if height == 0.0 => "displayHeight must be nonzero.",
        (Some(width), Some(height)) => return Some(Some([width, height])),
    };
    throw_type_error(scope, message);
    None
}

/// 读取并检查 `visibleRect`，坐标取整；缺省为整个编码区域。
fn visible_rect<'s>(scope: &mut v8::PinScope<'s, '_>, values: &Values<'s>, width: u32, height: u32) -> Option<[f64; 4]> {
    let Some(rect) = value_of(values, "visibleRect").and_then(|rect| v8::Local::<v8::Object>::try_from(rect).ok()) else { return Some([0.0, 0.0, f64::from(width), f64::from(height)]) };
    checked_rect(scope, rect, "visibleRect", width, height)
}

fn checked_rect<'s>(scope: &mut v8::PinScope<'s, '_>, rect: v8::Local<'s, v8::Object>, label: &str, width: u32, height: u32) -> Option<[f64; 4]> {
    let mut parts = [0.0; 4];
    for (part, name) in parts.iter_mut().zip(["x", "y", "width", "height"]) {
        let value = member(scope, rect, name)?.and_then(|value| value.number_value(scope)).unwrap_or(0.0);
        let problem = if !value.is_finite() { "must be finite" } else if value < 0.0 { "cannot be negative" } else { *part = value.trunc(); continue };
        throw_type_error(scope, &format!("Invalid {label}. {name} {problem}."));
        return None;
    }
    for (part, name) in [(parts[2], "width"), (parts[3], "height")] {
        if part == 0.0 { throw_type_error(scope, &format!("Invalid {label}. {name} must be nonzero.")); return None; }
    }
    for (edge, name, limit, limit_name) in [(parts[0] + parts[2], "right", width, "codedWidth"), (parts[1] + parts[3], "bottom", height, "codedHeight")] {
        if edge > f64::from(limit) { throw_type_error(scope, &format!("Invalid {label}. {name} {edge} exceeds {limit_name} {limit}.")); return None; }
    }
    Some(parts)
}

/// 各平面的 `(offset, stride)` 与所需总字节数；`values` 带 `layout` 时按它检查，否则紧密排列。
fn plane_layout<'s>(scope: &mut v8::PinScope<'s, '_>, values: &Values<'s>, planes: &[(u32, u32)]) -> Option<(Vec<(u64, u64)>, u64)> {
    let mut layout = Vec::with_capacity(planes.len());
    if let Some(given) = value_of(values, "layout").and_then(|layout| v8::Local::<v8::Array>::try_from(layout).ok()) {
        if given.length() as usize != planes.len() { throw_type_error(scope, &format!("Invalid layout. Expected {} planes, found {}.", planes.len(), given.length())); return None; }
        for (index, (row, _)) in planes.iter().enumerate() {
            let plane = v8::Local::<v8::Object>::try_from(given.get_index(scope, index as u32)?).ok()?;
            let mut read = |name: &'static str| member(scope, plane, name).flatten().and_then(|value| value.uint32_value(scope)).unwrap_or(0);
            let (offset, stride) = (read("offset"), read("stride"));
            if stride < *row { throw_type_error(scope, &format!("Invalid layout. Expected plane {index} to have stride at least {row}, found {stride}.")); return None; }
            layout.push((u64::from(offset), u64::from(stride)));
        }
    } else {
        let mut offset = 0;
        for (stride, rows) in planes { layout.push((offset, u64::from(*stride))); offset += u64::from(*stride) * u64::from(*rows); }
    }
    let size = layout.iter().zip(planes).map(|((offset, stride), (_, rows))| offset + stride * u64::from(*rows)).max().unwrap_or(0);
    Some((layout, size))
}

/// RGB 帧的矩阵、基色与传递函数。
const RGB_COLOR_SPACE: [Option<&str>; 3] = [Some("rgb"), Some("bt709"), Some("iec61966-2-1")];

fn is_rgb(format: &str) -> bool { matches!(format, "RGBA" | "RGBX" | "BGRA" | "BGRX") }

/// 建立 `VideoColorSpace`；`texts` 依次为矩阵、基色、传递函数，`None` 表示 null。
fn color_space<'s>(scope: &mut v8::PinScope<'s, '_>, texts: [Option<&'static str>; 3], full_range: Option<bool>) -> Option<v8::Local<'s, v8::Value>> {
    let object = new_instance(scope, "VideoColorSpace")?;
    let range = match full_range { Some(range) => v8::Boolean::new(scope, range).into(), None => v8::null(scope).into() };
    set_bulk_value(scope, object, "VideoColorSpace::fullRange", range);
    for (key, text) in ["VideoColorSpace::matrix", "VideoColorSpace::primaries", "VideoColorSpace::transfer"].into_iter().zip(texts) {
        let value = match text { Some(text) => v8str(scope, text).into(), None => v8::null(scope).into() };
        set_bulk_value(scope, object, key, value);
    }
    Some(object.into())
}

/// 由已校验的 `VideoColorSpaceInit` 建立 `VideoColorSpace`。
fn color_space_from<'s>(scope: &mut v8::PinScope<'s, '_>, init: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Value>> {
    let object = new_instance(scope, "VideoColorSpace")?;
    for name in ["fullRange", "matrix", "primaries", "transfer"] {
        let value = member(scope, init, name)?.unwrap_or_else(|| v8::null(scope).into());
        set_bulk_value(scope, object, &format!("VideoColorSpace::{name}"), value);
    }
    Some(object.into())
}

/// 从另一帧复制全部属性。
fn copy_frame<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>, source: v8::Local<'s, v8::Object>) -> Option<()> {
    initialize_instance(scope, target, "VideoFrame");
    for name in PROPERTIES {
        if let Some(value) = bulk_value(scope, source, &format!("VideoFrame::{name}")) { set(scope, target, name, value); }
    }
    Some(())
}

pub(super) fn is_closed<'s>(scope: &mut v8::PinScope<'s, '_>, frame: v8::Local<'s, v8::Object>) -> bool {
    bulk_value(scope, frame, "VideoFrame::format").is_none_or(|format| format.is_null())
}

/// 执行方法；抛错时返回 `None`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    let closed = is_closed(scope, this);
    match method {
        "close" => {
            if !closed {
                for name in ["format", "codedRect", "visibleRect"] { let null = v8::null(scope).into(); set(scope, this, name, null); }
                set_numbers(scope, this, [("codedWidth", 0.0), ("codedHeight", 0.0), ("displayWidth", 0.0), ("displayHeight", 0.0), ("rotation", 0.0)]);
                let empty = color_space(scope, [None; 3], None)?;
                set(scope, this, "colorSpace", empty);
            }
            Some(v8::undefined(scope).into())
        }
        "clone" => {
            if closed { throw_dom_exception_value(scope, "Cannot clone closed VideoFrame.", "InvalidStateError"); return None; }
            let copy = new_instance(scope, "VideoFrame")?;
            copy_frame(scope, copy, this)?;
            Some(copy.into())
        }
        "metadata" => {
            if closed { throw_dom_exception_value(scope, "VideoFrame is closed.", "InvalidStateError"); return None; }
            Some(v8::Object::new(scope).into())
        }
        "allocationSize" | "copyTo" => copy_layout(scope, args, method == "copyTo", closed),
        _ => Some(v8::undefined(scope).into()),
    }
}

/// `allocationSize()` 返回字节数，`copyTo()` 返回各平面布局。
fn copy_layout<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, copy: bool, closed: bool) -> Option<v8::Local<'s, v8::Value>> {
    if copy && !require_arguments(scope, args, 1) { return None; }
    let destination = if copy {
        let Some(length) = signatures::buffer_length(args.get(0)) else { throw_type_error(scope, "The provided value is not of type '([AllowShared] ArrayBuffer or [AllowShared] ArrayBufferView)'."); return None; };
        Some(length as u64)
    } else { None };
    let options = dictionary_object(scope, args.get(i32::from(copy)), "VideoFrameCopyToOptions")?;
    let values = signatures::read_members(scope, options, COPY_OPTIONS)?;
    if closed { throw_dom_exception_value(scope, if copy { "Cannot copy closed VideoFrame." } else { "VideoFrame is closed." }, "InvalidStateError"); return None; }
    let this = args.this();
    let mut format = bulk_value(scope, this, "VideoFrame::format")?.to_rust_string_lossy(scope);
    if let Some(requested) = value_of(&values, "format") {
        format = requested.to_rust_string_lossy(scope);
        if !is_rgb(&format) { throw_dom_exception_value(scope, "copyTo() doesn't support explicit copy to non-RGB formats. Remove format parameter to use VideoFrame's pixel format.", "NotSupportedError"); return None; }
    }
    let [_, _, width, height] = match value_of(&values, "rect").and_then(|rect| v8::Local::<v8::Object>::try_from(rect).ok()) {
        Some(rect) => {
            let mut coded = |name: &str| bulk_value(scope, this, name).and_then(|value| value.uint32_value(scope)).unwrap_or(0);
            let (width, height) = (coded("VideoFrame::codedWidth"), coded("VideoFrame::codedHeight"));
            checked_rect(scope, rect, "rect", width, height)?
        }
        None => { let rect = v8::Local::<v8::Object>::try_from(bulk_value(scope, this, "VideoFrame::visibleRect")?).ok()?; crate::context_bootstrap::dom_rect_clone_data(scope, rect)?.1 }
    };
    let (layout, size) = plane_layout(scope, &values, &planes(&format, width as u32, height as u32))?;
    let Some(destination) = destination else { return Some(v8::Number::new(scope, size as f64).into()) };
    if destination < size { throw_type_error(scope, "destination is not large enough."); return None; }
    let mut planes = Vec::with_capacity(layout.len());
    for (offset, stride) in layout {
        let plane = v8::Object::new(scope);
        for (name, number) in [("offset", offset), ("stride", stride)] {
            let number = v8::Number::new(scope, number as f64).into();
            let _ = plane.create_data_property(scope, v8str(scope, name).into(), number);
        }
        planes.push(plane.into());
    }
    Some(v8::Array::new_with_elements(scope, &planes).into())
}
