use super::*;
use crate::util::{callback_data_index_value, get_private_value};
use crate::web_api_interfaces;
use crate::webidl;
use moli_canvas::byte_len as rgba8_byte_len;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};
use std::str::FromStr;

const IMAGE_DATA_WIDTH_SLOT: &str = "__moliImageDataWidth";
const IMAGE_DATA_HEIGHT_SLOT: &str = "__moliImageDataHeight";
const IMAGE_DATA_COLOR_SPACE_SLOT: &str = "__moliImageDataColorSpace";
const IMAGE_DATA_PIXEL_FORMAT_SLOT: &str = "__moliImageDataPixelFormat";
const IMAGE_DATA_DATA_SLOT: &str = "__moliImageDataData";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::ImageData)]
struct ImageDataObjectDeclaration<'s> {
    #[webapi(slot = IMAGE_DATA_WIDTH_SLOT)]
    width: u32,
    #[webapi(slot = IMAGE_DATA_HEIGHT_SLOT)]
    height: u32,
    #[webapi(slot = IMAGE_DATA_COLOR_SPACE_SLOT)]
    color_space: &'static str,
    #[webapi(slot = IMAGE_DATA_PIXEL_FORMAT_SLOT)]
    pixel_format: &'static str,
    #[webapi(slot = IMAGE_DATA_DATA_SLOT)]
    data: v8::Local<'s, v8::Object>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ImageData)]
struct ImageDataPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = image_data_getter_callback,
        data = callback_data_index_value(scope, 0),
        enumerable
    )]
    width: (),
    #[webapi(
        accessor_property,
        getter = image_data_getter_callback,
        data = callback_data_index_value(scope, 1),
        enumerable
    )]
    height: (),
    #[webapi(
        accessor_property,
        getter = image_data_getter_callback,
        data = callback_data_index_value(scope, 3),
        enumerable
    )]
    color_space: (),
    #[webapi(
        accessor_property,
        getter = image_data_getter_callback,
        data = callback_data_index_value(scope, 2),
        enumerable
    )]
    data: (),
    #[webapi(
        accessor_property,
        getter = image_data_getter_callback,
        data = callback_data_index_value(scope, 4),
        enumerable
    )]
    pixel_format: (),
}

#[derive(Clone, Debug)]
pub(crate) struct ImageDataClonePayload {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) color_space: String,
    /// 每个分量是 16 位浮点数；否则为 8 位无符号整数。
    pub(crate) float16: bool,
    /// 按像素格式原样保存的数据。
    pub(crate) bytes: Vec<u8>,
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, strum::EnumString, strum::IntoStaticStr, webidl::WebIdlEnum,
)]
#[webidl(name = "PredefinedColorSpace", parse_with = Self::parse)]
#[strum(serialize_all = "lowercase")]
enum ImageDataColorSpace {
    Srgb,
    #[strum(serialize = "display-p3")]
    DisplayP3,
}

impl ImageDataColorSpace {
    fn parse(value: &str) -> Option<Self> {
        Self::from_str(value).ok()
    }

    fn label(self) -> &'static str {
        self.into()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, strum::EnumString, strum::IntoStaticStr, webidl::WebIdlEnum)]
#[webidl(name = "ImageDataPixelFormat", parse_with = Self::parse)]
enum ImageDataPixelFormat {
    #[strum(serialize = "rgba-unorm8")]
    Unorm8,
    #[strum(serialize = "rgba-float16")]
    Float16,
}

impl ImageDataPixelFormat {
    fn parse(value: &str) -> Option<Self> {
        Self::from_str(value).ok()
    }
}

/// `ImageDataSettings`：颜色空间与像素格式。
///
/// shortcut: 只记录颜色空间，不在 sRGB 与 Display P3 之间换算像素; 画布支持广色域时再换算。
#[derive(Clone, Copy, webidl::WebIdlDictionary)]
#[webidl(prefix = "ImageDataSettings")]
pub(super) struct ImageDataSettings {
    #[webidl(converter = "enum", default = ImageDataColorSpace::Srgb)]
    color_space: ImageDataColorSpace,
    #[webidl(converter = "enum", default = ImageDataPixelFormat::Unorm8)]
    pixel_format: ImageDataPixelFormat,
}

impl Default for ImageDataSettings {
    fn default() -> Self {
        Self { color_space: ImageDataColorSpace::Srgb, pixel_format: ImageDataPixelFormat::Unorm8 }
    }
}

/// 用尺寸或像素数组构造ImageData；参数为当前作用域、构造调用和返回槽，返回原生实例；非法尺寸/类型由WebIDL转换抛错，必须通过new调用，保留固定像素数组身份。
pub(super) fn image_data_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {

    let Some((data, width, height, settings)) = image_data_constructor_parts(scope, &args)
    else {
        return;
    };
    initialize_image_data(scope, args.this(), data, width, height, settings);
    rv.set(args.this().into());
}

fn initialize_image_data<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, data: v8::Local<'s, v8::Object>, width: u32, height: u32, settings: ImageDataSettings) {
    ImageDataObjectDeclaration::new(width, height, settings.color_space.label(), settings.pixel_format.into(), data)
        .initialize(scope, object)
        .expect("ImageData declaration should initialize object");
    // Chrome将固定像素数组作为可枚举的只读自有值公开，不能套用普通原型属性的去重规则。
    let _ = object.define_own_property(scope, v8str(scope, "data").into(), data.into(), v8::PropertyAttribute::READ_ONLY);
}

pub(in crate::context_bootstrap) fn install_image_data_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    ImageDataPrototypeDeclaration::initialize_prototype_template(scope, prototype);
}

fn image_data_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !image_data_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(slot) = callback_data_item(
        scope,
        &args,
        IMAGE_DATA_ATTRIBUTE_SLOTS,
        "ImageData attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    let value =
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into());
    rv.set(value);
}

fn image_data_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::ImageData::is_instance(scope, receiver)
}

fn image_data_constructor_parts<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<(v8::Local<'s, v8::Object>, u32, u32, ImageDataSettings)> {
    let first = args.get(0);
    let array = if first.is_uint8_clamped_array() { Some(("Uint8ClampedArray", ImageDataPixelFormat::Unorm8, 1)) } else if first.is_float16_array() { Some(("Float16Array", ImageDataPixelFormat::Float16, 2)) } else { None };
    // 参数先全部转换，再检查取值。
    let Some((name, format, element_size)) = array else {
        if args.length() > 3 {
            throw_type_error(scope, "Overload resolution failed.");
            return None;
        }
        let (width, height) = (first.uint32_value(scope)?, args.get(1).uint32_value(scope)?);
        let settings = image_data_settings(scope, args.get(2))?;
        check_image_data_dimension(scope, width, "width")?;
        check_image_data_dimension(scope, height, "height")?;
        let length = image_data_expected_len(scope, width, height)?;
        let data = new_pixel_array(scope, vec![0; length], settings.pixel_format)?;
        return Some((data, width, height, settings));
    };
    if let Some(message) = webidl::fixed_buffer_error(first, name) {
        throw_type_error(scope, &message);
        return None;
    }
    let width = args.get(1).uint32_value(scope)?;
    let height = if args.get(2).is_undefined() { None } else { Some(args.get(2).uint32_value(scope)?) };
    let settings = image_data_settings(scope, args.get(3))?;
    let data = v8::Local::<v8::ArrayBufferView>::try_from(first).ok()?;
    if settings.pixel_format != format {
        let expected: &'static str = format.into();
        crate::context_bootstrap::throw_dom_exception_value(scope, &format!("{name} must use {expected} pixelFormat."), "InvalidStateError");
        return None;
    }
    // 检查顺序与 Blink `ImageData::ValidateConstructorArguments` 一致：先长度，再宽，再整除，最后高。
    let length = data.byte_length() / element_size;
    let length_error = if length == 0 { Some("The input data has zero elements.") } else if length % 4 != 0 { Some("The input data length is not a multiple of 4.") } else { None };
    if let Some(message) = length_error {
        crate::context_bootstrap::throw_dom_exception_value(scope, message, "InvalidStateError");
        return None;
    }
    check_image_data_dimension(scope, width, "width")?;
    let pixels = length / 4;
    if pixels % width as usize != 0 {
        throw_image_data_size_error(scope, "The input data length is not a multiple of (4 * width).");
        return None;
    }
    let height = height.unwrap_or((pixels / width as usize) as u32);
    check_image_data_dimension(scope, height, "height")?;
    if image_data_expected_len(scope, width, height)? != length {
        throw_image_data_size_error(scope, "The input data length is not equal to (4 * width * height).");
        return None;
    }
    Some((data.into(), width, height, settings))
}

fn check_image_data_dimension(scope: &mut v8::PinScope<'_, '_>, dimension: u32, side: &str) -> Option<()> {
    if dimension == 0 {
        throw_image_data_size_error(scope, &format!("The source {side} is zero or not a number."));
        return None;
    }
    Some(())
}

/// 解析 `ImageDataSettings` 参数；缺省与 null 为 sRGB、8 位，非法时异常已抛出并返回 `None`。
pub(super) fn image_data_settings<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<ImageDataSettings> {
    if value.is_null_or_undefined() { return Some(ImageDataSettings::default()); }
    let Ok(object) = v8::Local::<v8::Object>::try_from(value) else {
        throw_type_error(scope, "The provided value is not of type 'ImageDataSettings'.");
        return None;
    };
    match webidl::parse_dictionary_object::<ImageDataSettings>(scope, object) {
        Ok(settings) => Some(settings),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

/// 已有 `ImageData` 的颜色空间与像素格式。
pub(super) fn image_data_object_settings<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> ImageDataSettings {
    let color_space = image_data_string_from_object_slot(scope, object, IMAGE_DATA_COLOR_SPACE_SLOT).and_then(|text| ImageDataColorSpace::parse(&text));
    let pixel_format = image_data_string_from_object_slot(scope, object, IMAGE_DATA_PIXEL_FORMAT_SLOT).and_then(|text| ImageDataPixelFormat::parse(&text));
    let default = ImageDataSettings::default();
    ImageDataSettings { color_space: color_space.unwrap_or(default.color_space), pixel_format: pixel_format.unwrap_or(default.pixel_format) }
}

const IMAGE_DATA_ATTRIBUTE_SLOTS: &[&str] = &[
    IMAGE_DATA_WIDTH_SLOT,
    IMAGE_DATA_HEIGHT_SLOT,
    IMAGE_DATA_DATA_SLOT,
    IMAGE_DATA_COLOR_SPACE_SLOT,
    IMAGE_DATA_PIXEL_FORMAT_SLOT,
];

fn image_data_expected_len(
    scope: &mut v8::PinScope<'_, '_>,
    width: u32,
    height: u32,
) -> Option<usize> {
    if u128::from(width) * u128::from(height) * 4 > u128::from(u32::MAX) {
        throw_image_data_size_error(scope, "The requested image size exceeds the supported range.");
        return None;
    }
    rgba8_byte_len(width, height).or_else(|| {
        crate::util::throw_range_error(scope, "Out of memory at ImageData creation");
        None
    })
}

pub(in crate::context_bootstrap) fn new_uint8_clamped_array_from_bytes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bytes: Vec<u8>,
) -> Option<v8::Local<'s, v8::Uint8ClampedArray>> {
    let len = bytes.len();
    let backing_store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &backing_store);
    v8::Uint8ClampedArray::new(scope, buffer, 0, len)
}

/// 把 RGBA8 数据放进与像素格式对应的数组；`Float16` 时每个分量除以 255。
fn new_pixel_array<'s>(scope: &mut v8::PinScope<'s, '_>, bytes: Vec<u8>, format: ImageDataPixelFormat) -> Option<v8::Local<'s, v8::Object>> {
    match format {
        ImageDataPixelFormat::Unorm8 => new_uint8_clamped_array_from_bytes(scope, bytes).map(Into::into),
        ImageDataPixelFormat::Float16 => new_float16_array_from_bytes(scope, bytes.into_iter().flat_map(|byte| unorm8_to_half(byte).to_ne_bytes()).collect()),
    }
}

fn new_float16_array_from_bytes<'s>(scope: &mut v8::PinScope<'s, '_>, bytes: Vec<u8>) -> Option<v8::Local<'s, v8::Object>> {
    let length = bytes.len() / 2;
    let backing_store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &backing_store);
    // `rusty_v8` 没有提供 `Float16Array` 的向上转换。
    let array = v8::Float16Array::new(scope, buffer, 0, length)?;
    v8::Local::<v8::Object>::try_from(unsafe { v8::Local::<v8::Value>::cast_unchecked(array) }).ok()
}

/// `value / 255` 的半精度浮点位。
fn unorm8_to_half(value: u8) -> u16 {
    if value == 0 { return 0; }
    let bits = (f32::from(value) / 255.0).to_bits();
    let exponent = ((bits >> 23) as i32 - 127 + 15) as u32;
    let mantissa = bits & 0x007f_ffff;
    // 最小的 1/255 仍是规格化数；按就近取偶舍入，进位可直接带入指数。
    let half = (exponent << 10) | (mantissa >> 13);
    let rest = mantissa & 0x1fff;
    (half + u32::from(rest > 0x1000 || (rest == 0x1000 && half & 1 == 1))) as u16
}

/// 半精度浮点位换成 8 位分量；超出 0 到 1 的值取端点，NaN 取 0。
fn half_to_unorm8(bits: u16) -> u8 {
    let (exponent, mantissa) = (i32::from(bits >> 10 & 0x1f), f32::from(bits & 0x3ff));
    let value = if exponent == 0 { mantissa * 2f32.powi(-24) } else if exponent == 0x1f { if mantissa == 0.0 { f32::INFINITY } else { 0.0 } } else { (1.0 + mantissa / 1024.0) * 2f32.powi(exponent - 15) };
    if bits & 0x8000 != 0 { 0 } else { (value.min(1.0) * 255.0).round() as u8 }
}

/// 创建 `ImageData`，不经过页面可见的构造函数；`bytes` 为 RGBA8 像素，缺省时全透明。尺寸溢出已抛异常时返回 `None`。
pub(super) fn build_image_data_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    width: u32,
    height: u32,
    bytes: Option<Vec<u8>>,
    settings: ImageDataSettings,
) -> Option<v8::Local<'s, v8::Object>> {
    let bytes = match bytes { Some(bytes) => bytes, None => vec![0; image_data_expected_len(scope, width, height)?] };
    let data = new_pixel_array(scope, bytes, settings.pixel_format)?;
    new_image_data(scope, data, width, height, settings)
}

fn new_image_data<'s>(scope: &mut v8::PinScope<'s, '_>, data: v8::Local<'s, v8::Object>, width: u32, height: u32, settings: ImageDataSettings) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = super::exposed_interfaces::ensure_intrinsic_interface_prototype(scope, "ImageData").ok()?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, prototype.into())?;
    initialize_image_data(scope, object, data, width, height, settings);
    Some(object)
}

pub(crate) fn build_image_data_object_from_clone_payload<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    payload: ImageDataClonePayload,
) -> Option<v8::Local<'s, v8::Object>> {
    let pixel_format = if payload.float16 { ImageDataPixelFormat::Float16 } else { ImageDataPixelFormat::Unorm8 };
    if payload.bytes.len() != rgba8_byte_len(payload.width, payload.height)? * if payload.float16 { 2 } else { 1 } { return None; }
    let data = if payload.float16 { new_float16_array_from_bytes(scope, payload.bytes)? } else { new_uint8_clamped_array_from_bytes(scope, payload.bytes)?.into() };
    let color_space = ImageDataColorSpace::parse(&payload.color_space).unwrap_or(ImageDataColorSpace::Srgb);
    new_image_data(scope, data, payload.width, payload.height, ImageDataSettings { color_space, pixel_format })
}

pub(crate) fn image_data_clone_payload_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<ImageDataClonePayload> {
    let (width, height) = image_data_dimensions_from_object(scope, object)?;
    let settings = image_data_object_settings(scope, object);
    let float16 = settings.pixel_format == ImageDataPixelFormat::Float16;
    let bytes = image_data_raw_bytes(scope, object)?;
    if bytes.len() != rgba8_byte_len(width, height)? * if float16 { 2 } else { 1 } {
        return None;
    }
    Some(ImageDataClonePayload {
        width,
        height,
        color_space: settings.color_space.label().to_owned(),
        float16,
        bytes,
    })
}

pub(super) fn image_data_dimensions_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<(u32, u32)> {
    Some((
        image_data_dimension_from_object_slot(scope, object, IMAGE_DATA_WIDTH_SLOT)?,
        image_data_dimension_from_object_slot(scope, object, IMAGE_DATA_HEIGHT_SLOT)?,
    ))
}

fn image_data_dimension_from_object_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<u32> {
    let value = get_private_value(scope, object, slot)?.number_value(scope)?;
    if !value.is_finite() || value <= 0.0 || value > u32::MAX as f64 {
        return None;
    }
    Some(value as u32)
}

fn image_data_string_from_object_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<String> {
    get_private_value(scope, object, slot).and_then(|value| {
        value
            .to_string(scope)
            .map(|value| value.to_rust_string_lossy(scope))
    })
}

/// `ImageData` 的 RGBA8 像素；数组已分离时长度为 0。
pub(super) fn image_data_bytes_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<Vec<u8>> {
    let bytes = image_data_raw_bytes(scope, object)?;
    if image_data_object_settings(scope, object).pixel_format == ImageDataPixelFormat::Unorm8 { return Some(bytes); }
    Some(bytes.chunks_exact(2).map(|half| half_to_unorm8(u16::from_ne_bytes([half[0], half[1]]))).collect())
}

fn image_data_raw_bytes<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> Option<Vec<u8>> {
    let view = get_private_value(scope, object, IMAGE_DATA_DATA_SLOT)
        .and_then(|value| v8::Local::<v8::ArrayBufferView>::try_from(value).ok())?;
    let mut bytes = vec![0; view.byte_length()];
    let written = view.copy_contents(&mut bytes);
    bytes.truncate(written);
    Some(bytes)
}

/// 抛出尺寸类 `IndexSizeError`；前缀由传播回调补全。
fn throw_image_data_size_error(scope: &mut v8::PinScope<'_, '_>, message: &str) {
    crate::context_bootstrap::throw_dom_exception_value(scope, message, "IndexSizeError");
}

#[cfg(test)]
mod image_data_color_space_tests {
    use super::{ImageDataColorSpace, half_to_unorm8, unorm8_to_half};

    #[test]
    fn half_precision_components_round_trip() {
        assert_eq!((unorm8_to_half(0), unorm8_to_half(255)), (0, 0x3c00));
        assert!((0..=255).all(|value| half_to_unorm8(unorm8_to_half(value)) == value));
        // 负数、NaN 取 0，大于 1 取 255。
        assert_eq!([0xbc00, 0x7e00, 0x4000, 0x7c00].map(half_to_unorm8), [0, 0, 255, 255]);
    }

    #[test]
    fn image_data_color_space_parses_supported_settings_token() {
        assert_eq!(
            ImageDataColorSpace::parse("srgb"),
            Some(ImageDataColorSpace::Srgb)
        );
        assert_eq!(ImageDataColorSpace::parse("SRGB"), None);
        assert_eq!(
            ImageDataColorSpace::parse("display-p3"),
            Some(ImageDataColorSpace::DisplayP3)
        );
    }

    #[test]
    fn image_data_color_space_label_uses_web_exposed_token() {
        assert_eq!(ImageDataColorSpace::Srgb.label(), "srgb");
        assert_eq!(ImageDataColorSpace::DisplayP3.label(), "display-p3");
    }
}
