//! SVG 元素的反射属性：按“接口.成员”查表得到 attribute 名、类型和缺省值，对象与取值全部以元素 attribute 为准。
//!
//! 缺省值、枚举关键字、解析容错和报错文案均取自正式版 Chrome 154 的实测结果。
//! 页面可能一直持有返回的对象，因此除列表项外都不缓存数值，每次读取时重新解析 attribute。

use super::builders::*;
use super::*;
use crate::native_bridge::node_runtime_and_handle_from_object_or_detached as native_node;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiObject;

/// 反射对象所属的元素。
const OWNER_SLOT: &str = "__moliSvgReflectOwner";
/// 反射对象对应的 `接口::成员`。
const KEY_SLOT: &str = "__moliSvgReflectKey";
/// `animVal` 一侧的对象带有此标记，写入时抛 `NoModificationAllowedError`。
const READ_ONLY_SLOT: &str = "__moliSvgReflectReadOnly";
const BASE_SLOT: &str = "__moliSvgReflectBase";
const ANIM_SLOT: &str = "__moliSvgReflectAnim";
const POINTS_SLOT: &str = "__moliSvgPoints";
const POINTS_TEXT_SLOT: &str = "__moliSvgPointsText";
const POINT_LIST_SLOT: &str = "__moliSvgPointList";
const POINT_X_SLOT: &str = "__moliSvgPointX";
const POINT_Y_SLOT: &str = "__moliSvgPointY";
const STATE_SLOT_PREFIX: &str = "__moliSvgState:";

const UNITS: &[&str] = &["userSpaceOnUse", "objectBoundingBox"];
const CHANNELS: &[&str] = &["R", "G", "B", "A"];
const BLEND_MODES: &[&str] = &["normal", "multiply", "screen", "darken", "lighten", "overlay", "color-dodge", "color-burn", "hard-light", "soft-light", "difference", "exclusion", "hue", "saturation", "color", "luminosity"];
const ALIGNS: &[&str] = &["none", "xMinYMin", "xMidYMin", "xMaxYMin", "xMinYMid", "xMidYMid", "xMaxYMid", "xMinYMax", "xMidYMax", "xMaxYMax"];

/// 反射属性的类型；括号内为缺省值，数对类型另带自己的下标。
#[derive(Clone, Copy)]
enum Kind {
    Length(&'static str),
    Number(f32),
    NumberPair(usize, f32),
    Integer(i32),
    IntegerPair(usize, i32),
    Enumeration(&'static [&'static str], u32),
    OrientType,
    OrientAngle,
    Text,
    Boolean,
    Rect,
    AspectRatio,
    Numbers,
    Strings,
    Points,
}

/// 查询反射属性对应的 attribute 名与类型；不是反射属性时返回 None。
fn reflected(key: &str) -> Option<(&str, Kind)> {
    let (interface, member) = key.split_once("::")?;
    if !interface.starts_with("SVG") || !interface.ends_with("Element") { return None; }
    let filter = interface.starts_with("SVGFE");
    let light = matches!(interface, "SVGFEPointLightElement" | "SVGFESpotLightElement");
    let region = matches!(interface, "SVGMaskElement" | "SVGFilterElement");
    let kind = match member {
        "in1" => return Some(("in", Kind::Text)),
        "in2" | "result" | "href" => Kind::Text,
        "className" => return Some(("class", Kind::Text)),
        "target" if interface == "SVGAElement" => Kind::Text,
        "viewBox" => Kind::Rect,
        "preserveAspectRatio" => Kind::AspectRatio,
        "x" | "y" if light => Kind::Number(0.0),
        "x" | "y" => Kind::Length(if region { "-10%" } else if filter { "0%" } else { "0" }),
        "width" | "height" => Kind::Length(if region { "120%" } else if filter || interface == "SVGSVGElement" { "100%" } else { "0" }),
        "x1" | "y1" | "y2" | "fr" => Kind::Length("0%"),
        "x2" => Kind::Length("100%"),
        "cx" | "cy" | "r" | "fx" | "fy" => Kind::Length("50%"),
        "refX" | "refY" | "startOffset" => Kind::Length("0"),
        "markerWidth" | "markerHeight" => Kind::Length("3"),
        "gradientUnits" | "patternUnits" | "maskUnits" | "filterUnits" => Kind::Enumeration(UNITS, 2),
        "patternContentUnits" | "maskContentUnits" | "primitiveUnits" | "clipPathUnits" => Kind::Enumeration(UNITS, 1),
        "markerUnits" => Kind::Enumeration(&["userSpaceOnUse", "strokeWidth"], 2),
        "spreadMethod" => Kind::Enumeration(&["pad", "reflect", "repeat"], 1),
        "lengthAdjust" => Kind::Enumeration(&["spacing", "spacingAndGlyphs"], 1),
        "method" => Kind::Enumeration(&["align", "stretch"], 1),
        "spacing" => Kind::Enumeration(&["auto", "exact"], 2),
        "mode" => Kind::Enumeration(BLEND_MODES, 1),
        "operator" if interface == "SVGFEMorphologyElement" => Kind::Enumeration(&["erode", "dilate"], 1),
        "operator" => Kind::Enumeration(&["over", "in", "out", "atop", "xor", "arithmetic"], 1),
        "edgeMode" => Kind::Enumeration(&["duplicate", "wrap", "none"], 1),
        "stitchTiles" => Kind::Enumeration(&["stitch", "noStitch"], 2),
        "xChannelSelector" | "yChannelSelector" => Kind::Enumeration(CHANNELS, 4),
        "type" => match interface {
            "SVGFEColorMatrixElement" => Kind::Enumeration(&["matrix", "saturate", "hueRotate", "luminanceToAlpha"], 1),
            "SVGFETurbulenceElement" => Kind::Enumeration(&["fractalNoise", "turbulence"], 2),
            "SVGComponentTransferFunctionElement" => Kind::Enumeration(&["identity", "table", "discrete", "linear", "gamma"], 1),
            _ => return None,
        },
        "orientType" => return Some(("orient", Kind::OrientType)),
        "orientAngle" => return Some(("orient", Kind::OrientAngle)),
        "dx" | "dy" => Kind::Number(if interface == "SVGFEDropShadowElement" { 2.0 } else { 0.0 }),
        "surfaceScale" | "diffuseConstant" | "specularConstant" | "specularExponent" | "slope" | "amplitude" | "exponent" | "divisor" => Kind::Number(1.0),
        "k1" | "k2" | "k3" | "k4" | "bias" | "seed" | "limitingConeAngle" | "offset" | "intercept" | "scale" | "azimuth" | "elevation" | "z" | "pointsAtX" | "pointsAtY" | "pointsAtZ" => Kind::Number(0.0),
        "kernelUnitLengthX" => return Some(("kernelUnitLength", Kind::NumberPair(0, 0.0))),
        "kernelUnitLengthY" => return Some(("kernelUnitLength", Kind::NumberPair(1, 0.0))),
        "stdDeviationX" => return Some(("stdDeviation", Kind::NumberPair(0, if interface == "SVGFEDropShadowElement" { 2.0 } else { 0.0 }))),
        "stdDeviationY" => return Some(("stdDeviation", Kind::NumberPair(1, if interface == "SVGFEDropShadowElement" { 2.0 } else { 0.0 }))),
        "radiusX" => return Some(("radius", Kind::NumberPair(0, 0.0))),
        "radiusY" => return Some(("radius", Kind::NumberPair(1, 0.0))),
        "baseFrequencyX" => return Some(("baseFrequency", Kind::NumberPair(0, 0.0))),
        "baseFrequencyY" => return Some(("baseFrequency", Kind::NumberPair(1, 0.0))),
        "orderX" => return Some(("order", Kind::IntegerPair(0, 3))),
        "orderY" => return Some(("order", Kind::IntegerPair(1, 3))),
        "targetX" | "targetY" => Kind::Integer(0),
        "numOctaves" => Kind::Integer(1),
        "preserveAlpha" => Kind::Boolean,
        "values" | "tableValues" | "kernelMatrix" => Kind::Numbers,
        "requiredExtensions" | "systemLanguage" => Kind::Strings,
        "points" => Kind::Points,
        "animatedPoints" => return Some(("points", Kind::Points)),
        _ => return None,
    };
    Some((member, kind))
}

/// 声明只保存所属元素与键的反射对象。
macro_rules! reflected_objects {
    ($($declaration:ident => $interface:ident),* $(,)?) => {
        $(
            #[derive(WebApiObject)]
            #[webapi(interface = web_api_interfaces::$interface)]
            struct $declaration<'scope> {
                #[webapi(slot = OWNER_SLOT)]
                owner: v8::Local<'scope, v8::Object>,
                #[webapi(slot = KEY_SLOT)]
                key: String,
            }
        )*
    };
}

reflected_objects! {
    ReflectedNumber => SVGAnimatedNumber,
    ReflectedInteger => SVGAnimatedInteger,
    ReflectedEnumeration => SVGAnimatedEnumeration,
    ReflectedBoolean => SVGAnimatedBoolean,
    ReflectedString => SVGAnimatedString,
    ReflectedRect => SVGAnimatedRect,
    ReflectedAspectRatio => SVGAnimatedPreserveAspectRatio,
    ReflectedAngle => SVGAnimatedAngle,
    AspectRatioValue => SVGPreserveAspectRatio,
    StringListValue => SVGStringList,
    PointListValue => SVGPointList,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SVGPoint)]
struct PointObject {
    #[webapi(slot = POINT_X_SLOT)]
    x: f64,
    #[webapi(slot = POINT_Y_SLOT)]
    y: f64,
}

/// 创建一个反射对象；`$declaration` 为上面声明的结构体。
macro_rules! build {
    ($scope:expr, $declaration:ident, $owner:expr, $key:expr) => {
        $declaration::new($owner, $key.to_owned()).bind($scope).ok()?
    };
}

fn object_slot<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, slot: &str) -> Option<v8::Local<'s, v8::Object>> {
    get_private_value(scope, object, slot).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

/// 反射对象的所属元素与键；不是反射对象时返回 None。
fn binding<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> Option<(v8::Local<'s, v8::Object>, String)> {
    let owner = object_slot(scope, object, OWNER_SLOT)?;
    Some((owner, get_private_value(scope, object, KEY_SLOT)?.to_rust_string_lossy(scope)))
}

/// 对象为只读一侧时抛出异常并返回 true，调用方必须立即返回。
fn reject_read_only<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> bool {
    let read_only = get_private_value(scope, object, READ_ONLY_SLOT).is_some();
    if read_only { throw_dom_exception(scope, "NoModificationAllowedError", 7, "This object is read-only."); }
    read_only
}

fn write_attribute<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, attribute: &str, value: Option<&str>) {
    let Ok((runtime_ptr, handle)) = native_node(scope, owner) else { return };
    let runtime = unsafe { &mut *runtime_ptr };
    match value {
        Some(value) => runtime.set_attribute(scope, runtime_ptr, handle, attribute, value),
        None => runtime.remove_attribute(scope, runtime_ptr, handle, attribute),
    };
}

fn is_connected<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>) -> bool {
    native_node(scope, owner).is_ok_and(|(runtime, handle)| unsafe { &*runtime }.dom_host().is_connected(handle))
}

/// `href` 缺失时回退到 `xlink:href`；返回实际生效的 attribute 名。
fn text_attribute<'a, 's>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, attribute: &'a str) -> &'a str {
    if attribute == "href" && svg_owner_attribute_value(scope, owner, "href").is_none() && svg_owner_attribute_value(scope, owner, "xlink:href").is_some() { "xlink:href" } else { attribute }
}

fn js_text<'s>(scope: &mut v8::PinScope<'s, '_>, text: &str) -> v8::Local<'s, v8::Value> {
    v8_string(scope, text).unwrap_or_else(|| v8::String::empty(scope)).into()
}

/// 解析一到两个数值；只有一个时两项相同，不合法时返回 None。
fn parse_pair(text: &str) -> Option<[f32; 2]> {
    match svg_geometry::parse_number_list(text)?.as_slice() {
        [both] => Some([*both as f32; 2]),
        [first, second] => Some([*first as f32, *second as f32]),
        _ => None,
    }
}

/// 写回数对；两项相同时只写一个。
fn serialize_pair([first, second]: [f32; 2]) -> String {
    if first == second { angle::format_svg_number(first) } else { format!("{} {}", angle::format_svg_number(first), angle::format_svg_number(second)) }
}

/// 解析数值；`offset` 等允许百分比的成员按百分之一换算。
fn parse_number(text: &str) -> Option<f32> {
    let text = text.trim();
    match text.strip_suffix('%') {
        Some(percent) => svg_geometry::parse_number(percent).map(|value| (value / 100.0) as f32),
        None => svg_geometry::parse_number(text).map(|value| value as f32),
    }
}

/// 解析整数；空串按 0 处理，带小数或其他字符时视为不合法。
fn parse_integer(text: &str) -> Option<i32> {
    let text = text.trim();
    if text.is_empty() { Some(0) } else { text.parse().ok() }
}

/// 解析 `preserveAspectRatio`；不合法时回到缺省的 `xMidYMid meet`。
fn parse_aspect_ratio(text: &str) -> (u32, u32) {
    let mut words = text.split_ascii_whitespace();
    let align = words.next().and_then(|word| ALIGNS.iter().position(|align| *align == word)).map(|index| index as u32 + 1);
    let slice = match words.next() { None | Some("meet") => Some(1), Some("slice") => Some(2), Some(_) => None };
    match (align, slice, words.next()) { (Some(align), Some(slice), None) => (align, slice), _ => (6, 1) }
}

/// 解析 `viewBox`；数量不是 4 个或含非法字符时四项都为 0。
fn parse_view_box(text: &str) -> [f32; 4] {
    svg_geometry::parse_number_list(text).and_then(|values| <[f64; 4]>::try_from(values).ok()).unwrap_or_default().map(|value| value as f32)
}

/// 解析点列表；落单的末尾坐标丢弃，出现非法字符时整个列表为空。
fn parse_points(text: &str) -> Vec<[f32; 2]> {
    let text = text.trim_end();
    svg_geometry::parse_number_list(text.strip_suffix(',').unwrap_or(text)).unwrap_or_default().chunks_exact(2).map(|pair| [pair[0] as f32, pair[1] as f32]).collect()
}

/// 数值类反射对象当前的取值；整数与枚举同样以 f64 返回。
pub(super) fn number_value<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> Option<f64> {
    let (owner, key) = binding(scope, object)?;
    let (attribute, kind) = reflected(&key)?;
    let text = svg_owner_attribute_value(scope, owner, attribute);
    let text = text.as_deref();
    Some(match kind {
        Kind::Number(default) => f64::from(text.and_then(parse_number).unwrap_or(default)),
        Kind::NumberPair(index, default) => f64::from(text.and_then(parse_pair).map_or(default, |pair| pair[index])),
        Kind::Integer(default) => f64::from(text.and_then(parse_integer).unwrap_or(default)),
        Kind::IntegerPair(index, default) => f64::from(text.and_then(parse_pair).map_or(default, |pair| pair[index] as i32)),
        Kind::Enumeration(keywords, default) => f64::from(text.and_then(|text| keywords.iter().position(|keyword| *keyword == text)).map_or(default, |index| index as u32 + 1)),
        Kind::OrientType => match text { Some("auto") => 1.0, Some("auto-start-reverse") => 0.0, _ => 2.0 },
        _ => return None,
    })
}

/// 写入数值类 `baseVal`；对象不是本模块创建时返回 false，由调用方按原路径处理。
pub(super) fn set_number_value<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, value: f64) -> bool {
    let Some((owner, key)) = binding(scope, object) else { return false };
    let Some((attribute, kind)) = reflected(&key) else { return false };
    let mut pair = |scope: &mut v8::PinScope<'s, '_>, index: usize, default: f32| {
        let mut pair = svg_owner_attribute_value(scope, owner, attribute).as_deref().and_then(parse_pair).unwrap_or([default; 2]);
        pair[index] = value as f32;
        serialize_pair(pair)
    };
    let text = match kind {
        Kind::NumberPair(index, default) => pair(scope, index, default),
        Kind::IntegerPair(index, default) => pair(scope, index, default as f32),
        Kind::Integer(_) => (value as i32).to_string(),
        _ => angle::format_svg_number(value as f32),
    };
    write_attribute(scope, owner, attribute, Some(&text));
    true
}

/// 写入枚举 `baseVal`；0 与超出关键字个数的值抛 TypeError。对象不是本模块创建时返回 false。
pub(super) fn set_enumeration<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, value: u32) -> bool {
    let Some((owner, key)) = binding(scope, object) else { return false };
    let Some((attribute, kind)) = reflected(&key) else { return false };
    let keywords = match kind { Kind::Enumeration(keywords, _) => keywords, Kind::OrientType => &["auto", "0"], _ => return false };
    let text = match value {
        0 => return { webidl::throw_type_error(scope, "The enumeration value provided is 0, which is not settable."); true },
        value if value as usize > keywords.len() => return { webidl::throw_type_error(scope, &format!("The enumeration value provided ({value}) is larger than the largest allowed value ({}).", keywords.len())); true },
        value => keywords[value as usize - 1],
    };
    write_attribute(scope, owner, attribute, Some(text));
    true
}

/// `SVGAnimatedString` 的当前文本；不是本模块创建时返回 None。
pub(super) fn text_value<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> Option<String> {
    let (owner, key) = binding(scope, object)?;
    let (attribute, _) = reflected(&key)?;
    let attribute = text_attribute(scope, owner, attribute);
    Some(svg_owner_attribute_value(scope, owner, attribute).unwrap_or_default())
}

/// 写入 `SVGAnimatedString.baseVal`；不是本模块创建时返回 false。
/// 写入反射对象对应的文字 attribute；`raw` 是网页传入的原值，供可信类型检查。普通对象返回 false。
pub(super) fn set_text_value<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, raw: v8::Local<'s, v8::Value>, value: &str) -> bool {
    let Some((owner, key)) = binding(scope, object) else { return false };
    let Some((attribute, _)) = reflected(&key) else { return false };
    let attribute = text_attribute(scope, owner, attribute);
    let (namespace, local_name) = match attribute.strip_prefix("xlink:") {
        Some(local_name) => (Some("http://www.w3.org/1999/xlink"), local_name),
        None => (None, attribute),
    };
    let Some(value) = crate::native_bridge::element::check_attribute_write_on_object(scope, owner, namespace, local_name, raw, value.to_owned(), "Failed to set the 'baseVal' property on 'SVGAnimatedString'") else {
        return true;
    };
    write_attribute(scope, owner, attribute, Some(&value));
    true
}

/// `viewBox` 矩形的四个当前值；普通矩形返回 None。
pub(super) fn rect_values<'s>(scope: &mut v8::PinScope<'s, '_>, rect: v8::Local<'s, v8::Object>) -> Option<[f32; 4]> {
    let (owner, _) = binding(scope, rect)?;
    Some(svg_owner_attribute_value(scope, owner, "viewBox").map(|text| parse_view_box(&text)).unwrap_or_default())
}

/// 写入 `viewBox` 矩形的一项。返回 true 表示已处理（含只读一侧抛错），普通矩形返回 false。
pub(super) fn set_rect_value<'s>(scope: &mut v8::PinScope<'s, '_>, rect: v8::Local<'s, v8::Object>, index: usize, value: f32) -> bool {
    let Some(mut values) = rect_values(scope, rect) else { return false };
    if reject_read_only(scope, rect) { return true; }
    values[index] = value;
    let Some((owner, _)) = binding(scope, rect) else { return false };
    write_attribute(scope, owner, "viewBox", Some(&values.map(angle::format_svg_number).join(" ")));
    true
}

/// `orientAngle` 的 attribute 文本；普通角度对象返回 None，`auto` 与缺失都按空串处理。
pub(super) fn angle_text<'s>(scope: &mut v8::PinScope<'s, '_>, angle: v8::Local<'s, v8::Object>) -> Option<String> {
    let (owner, _) = binding(scope, angle)?;
    Some(svg_owner_attribute_value(scope, owner, "orient").unwrap_or_default())
}

/// 把角度文本写回 `orient`；普通角度对象返回 false。
pub(super) fn set_angle_text<'s>(scope: &mut v8::PinScope<'s, '_>, angle: v8::Local<'s, v8::Object>, text: &str) -> bool {
    let Some((owner, _)) = binding(scope, angle) else { return false };
    if !reject_read_only(scope, angle) { write_attribute(scope, owner, "orient", Some(text)); }
    true
}

/// 给已有的矩形或角度对象挂上所属元素，使其读写都落到 attribute；`read_only` 用于 `animVal`。
fn attach<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, owner: v8::Local<'s, v8::Object>, key: &str, read_only: bool) {
    set_private_value(scope, object, OWNER_SLOT, owner.into());
    let key = js_text(scope, key);
    set_private_value(scope, object, KEY_SLOT, key);
    if read_only { mark_read_only(scope, object); }
}

fn mark_read_only<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) {
    let marker = v8::Boolean::new(scope, true);
    set_private_value(scope, object, READ_ONLY_SLOT, marker.into());
}

/// 取元素上某个反射属性的对象；同一属性始终返回同一个对象。`key` 不是反射属性时返回 None。
pub(super) fn element_value<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, key: &str) -> Option<v8::Local<'s, v8::Value>> {
    let (attribute, kind) = reflected(key)?;
    let slot = format!("{STATE_SLOT_PREFIX}{key}");
    let cached = object_slot(scope, owner, &slot);
    let object: v8::Local<'s, v8::Object> = match (cached, kind) {
        (Some(object), Kind::Length(_)) => { sync_svg_animated_length_from_owner_attribute(scope, object, owner, attribute); object }
        (Some(object), Kind::Numbers) => { sync_svg_animated_value_list_from_owner_attribute(scope, object, owner, attribute, SvgListKind::Number); object }
        (Some(object), _) => object,
        (None, Kind::Length(_)) => build_svg_animated_length_for_attribute(scope, owner, attribute),
        (None, Kind::Numbers) => v8::Local::<v8::Object>::try_from(build_svg_animated_value_list_for_attribute(scope, owner, attribute, SvgListKind::Number)).ok()?,
        (None, Kind::Number(_) | Kind::NumberPair(..)) => build!(scope, ReflectedNumber, owner, key),
        (None, Kind::Integer(_) | Kind::IntegerPair(..)) => build!(scope, ReflectedInteger, owner, key),
        (None, Kind::Enumeration(..) | Kind::OrientType) => build!(scope, ReflectedEnumeration, owner, key),
        (None, Kind::Boolean) => build!(scope, ReflectedBoolean, owner, key),
        (None, Kind::Text) => build!(scope, ReflectedString, owner, key),
        (None, Kind::Rect) => build!(scope, ReflectedRect, owner, key),
        (None, Kind::AspectRatio) => build!(scope, ReflectedAspectRatio, owner, key),
        (None, Kind::OrientAngle) => build!(scope, ReflectedAngle, owner, key),
        (None, Kind::Strings) => { let list = build!(scope, StringListValue, owner, key); list_template::with_indices(scope, list)? }
        (None, Kind::Points) => {
            let list = build!(scope, PointListValue, owner, key);
            if key.ends_with("::animatedPoints") { mark_read_only(scope, list); }
            list_template::with_indices(scope, list)?
        }
    };
    if let Kind::Length(default) = kind {
        let valid = svg_owner_attribute_value(scope, owner, attribute).as_deref().and_then(parse_svg_length_value).is_some();
        if !valid && let Some(parsed) = parse_svg_length_value(default) {
            for side in [SVG_ANIMATED_LENGTH_BASE_VAL_SLOT, SVG_ANIMATED_LENGTH_ANIM_VAL_SLOT] {
                if let Some(length) = object_slot(scope, object, side) { set_svg_length_parsed_value(scope, length, parsed); }
            }
        }
    }
    if cached.is_none() { set_private_value(scope, owner, &slot, object.into()); }
    Some(object.into())
}

/// `SVGAnimatedRect`、`SVGAnimatedPreserveAspectRatio`、`SVGAnimatedAngle` 的 `baseVal`/`animVal` 子对象。
fn animated_side<'s>(scope: &mut v8::PinScope<'s, '_>, animated: v8::Local<'s, v8::Object>, interface: &str, read_only: bool) -> Option<v8::Local<'s, v8::Value>> {
    let slot = if read_only { ANIM_SLOT } else { BASE_SLOT };
    if let Some(side) = get_private_value(scope, animated, slot) { return Some(side); }
    let (owner, key) = binding(scope, animated)?;
    let side = match interface {
        "SVGAnimatedRect" => rect::new_rect(scope),
        "SVGAnimatedAngle" => angle::new_angle(scope),
        _ => build!(scope, AspectRatioValue, owner, key),
    };
    attach(scope, side, owner, &key, read_only);
    set_private_value(scope, animated, slot, side.into());
    Some(side.into())
}

fn state<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &str) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, object, &format!("{STATE_SLOT_PREFIX}{name}"))
}

fn set_state<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &str, value: v8::Local<'s, v8::Value>) {
    set_private_value(scope, object, &format!("{STATE_SLOT_PREFIX}{name}"), value);
}

/// 占位成员读取时先走这里；返回 None 表示该成员没有实际行为，由调用方给出占位值。
pub(in crate::context_bootstrap) fn get<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, key: &str) -> Option<v8::Local<'s, v8::Value>> {
    if !key.starts_with("SVG") { return None; }
    if let Some(value) = element_value(scope, object, key) { return Some(value); }
    let (interface, member) = key.split_once("::")?;
    Some(match (interface, member) {
        ("SVGAnimatedInteger", _) => { let value = number_value(scope, object)?; v8::Number::new(scope, value).into() }
        ("SVGAnimatedBoolean", _) => { let value = text_value(scope, object)? == "true"; v8::Boolean::new(scope, value).into() }
        ("SVGAnimatedRect" | "SVGAnimatedPreserveAspectRatio" | "SVGAnimatedAngle", _) => animated_side(scope, object, interface, member == "animVal")?,
        ("SVGPreserveAspectRatio", _) => {
            let (align, slice) = parse_aspect_ratio(&text_value(scope, object)?);
            v8::Integer::new_from_unsigned(scope, if member == "align" { align } else { slice }).into()
        }
        ("SVGPoint", "x" | "y") => get_private_value(scope, object, if member == "x" { POINT_X_SLOT } else { POINT_Y_SLOT })?,
        ("SVGPointList" | "SVGStringList", "length" | "numberOfItems") => { let length = list_length(scope, object); v8::Integer::new_from_unsigned(scope, length).into() }
        ("SVGSVGElement", "currentScale") => state(scope, object, member).unwrap_or_else(|| v8::Number::new(scope, 1.0).into()),
        ("SVGSVGElement", "currentTranslate") => match state(scope, object, member) {
            Some(point) => point,
            None => { let point = new_point(scope, 0.0, 0.0)?; set_state(scope, object, member, point.into()); point.into() }
        },
        ("SVGSVGElement" | "SVGViewElement", "zoomAndPan") => match state(scope, object, member) {
            Some(value) => value,
            None => { let value = match svg_owner_attribute_value(scope, object, member).as_deref() { Some("disable") => 1, None | Some("magnify") => 2, _ => 0 }; v8::Integer::new(scope, value).into() }
        },
        ("SVGAElement", "download" | "ping" | "rel" | "hreflang" | "type" | "referrerPolicy") => { let text = svg_owner_attribute_value(scope, object, &member.to_ascii_lowercase()).unwrap_or_default(); js_text(scope, &text) }
        ("SVGAElement", "relList") => {
            let (runtime_ptr, handle) = native_node(scope, object).ok()?;
            unsafe { &mut *runtime_ptr }.native_bridge_mut().wrap_token_list(scope, runtime_ptr, handle, crate::native_bridge::DomTokenListKind::Rel)?.into()
        }
        ("SVGImageElement", "decoding") => { let text = svg_owner_attribute_value(scope, object, member).map(|text| text.to_ascii_lowercase()).filter(|text| matches!(text.as_str(), "sync" | "async")); js_text(scope, text.as_deref().unwrap_or("auto")) }
        ("SVGScriptElement", "async") => { let present = svg_owner_attribute_value(scope, object, member).is_some(); v8::Boolean::new(scope, present).into() }
        _ => return None,
    })
}

/// 占位成员写入时先走这里；返回 false 表示该成员没有实际行为。
pub(in crate::context_bootstrap) fn set<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, key: &str, value: v8::Local<'s, v8::Value>) -> bool {
    let Some((interface, member)) = key.split_once("::").filter(|(interface, _)| interface.starts_with("SVG")) else { return false };
    match (interface, member) {
        ("SVGAnimatedInteger", _) => { if let Some(value) = value.int32_value(scope) { set_number_value(scope, object, f64::from(value)); } }
        ("SVGAnimatedBoolean", _) => { let text = if value.boolean_value(scope) { "true" } else { "false" }; set_text_value(scope, object, value, text); }
        ("SVGPreserveAspectRatio", _) => set_aspect_ratio(scope, object, member, value),
        ("SVGPoint", "x" | "y") => set_point_member(scope, object, member, value),
        ("SVGSVGElement", "currentScale") => { if let Some(value) = float_argument(scope, value) && is_connected(scope, object) { let value = v8::Number::new(scope, f64::from(value)); set_state(scope, object, member, value.into()); } }
        ("SVGSVGElement" | "SVGViewElement", "zoomAndPan") => { let Some(value) = value.uint32_value(scope) else { return true }; let value = v8::Integer::new(scope, if matches!(value as u16, 1 | 2) { value as i32 } else { 0 }); set_state(scope, object, member, value.into()); }
        ("SVGAElement", "download" | "ping" | "rel" | "hreflang" | "type" | "referrerPolicy") | ("SVGImageElement", "decoding") => { if let Some(text) = value.to_string(scope).map(|text| text.to_rust_string_lossy(scope)) { write_attribute(scope, object, &member.to_ascii_lowercase(), Some(&text)); } }
        ("SVGAElement", "relList") => { if let Some(text) = value.to_string(scope).map(|text| text.to_rust_string_lossy(scope)) { write_attribute(scope, object, "rel", Some(&text)); } }
        ("SVGScriptElement", "async") => { let present = value.boolean_value(scope); write_attribute(scope, object, member, present.then_some("")); }
        _ => return false,
    }
    true
}

/// 按 WebIDL `float` 转换参数；NaN 与无穷抛 TypeError 并返回 None。
fn float_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<f32> {
    match webidl::convert::<webidl::Float>(scope, value, webidl::Context::member("SVGPoint", "x")) {
        Ok(value) => Some(value.0),
        Err(webidl_error) => {
            if webidl_error.is_pending_exception() { webidl::throw_error(scope, &webidl_error); } else { webidl::throw_type_error(scope, "The provided float value is non-finite."); }
            None
        }
    }
}

fn set_aspect_ratio<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, member: &str, value: v8::Local<'s, v8::Value>) {
    let Some(value) = value.uint32_value(scope).map(|value| u32::from(value as u16)) else { return };
    if reject_read_only(scope, object) { return; }
    let Some((mut align, mut slice)) = text_value(scope, object).map(|text| parse_aspect_ratio(&text)) else { return };
    let (target, limit, message) = if member == "align" { (&mut align, ALIGNS.len() as u32, "The alignment provided is invalid.") } else { (&mut slice, 2, "The meetOrSlice provided is invalid.") };
    if !(1..=limit).contains(&value) { return throw_dom_exception(scope, "NotSupportedError", 9, message); }
    *target = value;
    let raw = v8::undefined(scope).into();
    set_text_value(scope, object, raw, &format!("{} {}", ALIGNS[align as usize - 1], if slice == 1 { "meet" } else { "slice" }));
}

/// 创建未挂到列表上的 `SVGPoint`。
fn new_point<'s>(scope: &mut v8::PinScope<'s, '_>, x: f32, y: f32) -> Option<v8::Local<'s, v8::Object>> {
    PointObject::new(f64::from(x), f64::from(y)).bind(scope).ok()
}

/// 点的坐标；对象不是 `SVGPoint` 时返回 None。
fn point_values<'s>(scope: &mut v8::PinScope<'s, '_>, point: v8::Local<'s, v8::Object>) -> Option<[f32; 2]> {
    let mut read = |slot| get_private_value(scope, point, slot).and_then(|value| value.number_value(scope)).map(|value| value as f32);
    Some([read(POINT_X_SLOT)?, read(POINT_Y_SLOT)?])
}

/// 修改点坐标；点仍在某个列表里时同步写回该列表的 attribute。
fn set_point_member<'s>(scope: &mut v8::PinScope<'s, '_>, point: v8::Local<'s, v8::Object>, member: &str, value: v8::Local<'s, v8::Value>) {
    let Some(value) = float_argument(scope, value) else { return };
    let list = object_slot(scope, point, POINT_LIST_SLOT);
    // 先按 attribute 刷新列表：脚本改过 attribute 时旧点已经脱离列表，不能再写回。
    let items = list.map(|list| point_items(scope, list)).unwrap_or_default();
    let attached = items.iter().any(|item| item.strict_equals(point.into()));
    if let Some(list) = list.filter(|_| attached) && reject_read_only(scope, list) { return; }
    let value = v8::Number::new(scope, f64::from(value));
    set_private_value(scope, point, if member == "x" { POINT_X_SLOT } else { POINT_Y_SLOT }, value.into());
    if let Some(list) = list.filter(|_| attached) { write_points(scope, list, &items); }
}

/// 点列表的当前项；attribute 与上次同步的文本不同时整体重建，因此旧的点对象会脱离列表。
fn point_items<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>) -> Vec<v8::Local<'s, v8::Object>> {
    let Some((owner, _)) = binding(scope, list) else { return Vec::new() };
    let text = svg_owner_attribute_value(scope, owner, "points").unwrap_or_default();
    let synced = get_private_value(scope, list, POINTS_TEXT_SLOT).map(|value| value.to_rust_string_lossy(scope));
    if synced.as_deref() == Some(text.as_str())
        && let Some(items) = get_private_value(scope, list, POINTS_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
    {
        return (0..items.length()).filter_map(|index| items.get_index(scope, index).and_then(|item| v8::Local::<v8::Object>::try_from(item).ok())).collect();
    }
    let items = parse_points(&text).into_iter().filter_map(|[x, y]| new_point(scope, x, y)).collect::<Vec<_>>();
    store_points(scope, list, &items, &text);
    items
}

fn store_points<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>, items: &[v8::Local<'s, v8::Object>], text: &str) {
    for item in items { set_private_value(scope, *item, POINT_LIST_SLOT, list.into()); }
    let values = items.iter().map(|item| (*item).into()).collect::<Vec<v8::Local<v8::Value>>>();
    let array = v8::Array::new_with_elements(scope, &values);
    set_private_value(scope, list, POINTS_SLOT, array.into());
    let text = js_text(scope, text);
    set_private_value(scope, list, POINTS_TEXT_SLOT, text);
}

/// 保存列表项并写回 `points`；列表为空时移除该 attribute。
fn write_points<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>, items: &[v8::Local<'s, v8::Object>]) {
    let Some((owner, _)) = binding(scope, list) else { return };
    let text = items.iter().filter_map(|item| point_values(scope, *item)).map(|[x, y]| format!("{} {}", angle::format_svg_number(x), angle::format_svg_number(y))).collect::<Vec<_>>().join(" ");
    store_points(scope, list, items, &text);
    write_attribute(scope, owner, "points", (!items.is_empty()).then_some(text.as_str()));
}

/// 字符串列表的 attribute 名与分隔符；`systemLanguage` 用逗号，其余用空白。
fn string_items<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>) -> Vec<String> {
    let Some((owner, key)) = binding(scope, list) else { return Vec::new() };
    let Some((attribute, _)) = reflected(&key) else { return Vec::new() };
    let text = svg_owner_attribute_value(scope, owner, attribute).unwrap_or_default();
    let comma = attribute == "systemLanguage";
    text.split(|c: char| if comma { c == ',' } else { c.is_ascii_whitespace() }).map(str::trim).filter(|item| !item.is_empty()).map(str::to_owned).collect()
}

fn write_strings<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>, items: &[String]) {
    let Some((owner, key)) = binding(scope, list) else { return };
    let Some((attribute, _)) = reflected(&key) else { return };
    let text = items.join(if attribute == "systemLanguage" { "," } else { " " });
    write_attribute(scope, owner, attribute, (!items.is_empty()).then_some(text.as_str()));
}

fn is_point_list<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>) -> bool {
    web_api_interfaces::SVGPointList::is_instance(scope, list)
}

fn list_length<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>) -> u32 {
    (if is_point_list(scope, list) { point_items(scope, list).len() } else { string_items(scope, list).len() }) as u32
}

/// 按下标取列表项；越界返回 None。
fn list_item<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>, index: u32) -> Option<v8::Local<'s, v8::Value>> {
    if is_point_list(scope, list) { return point_items(scope, list).get(index as usize).map(|item| (*item).into()); }
    let text = string_items(scope, list).into_iter().nth(index as usize)?;
    Some(js_text(scope, &text))
}

/// 对列表的一次修改；下标均已校验。
#[derive(Clone, Copy)]
enum Edit { Initialize, Append, Insert(usize), Replace(usize), Remove(usize) }

fn edit_items<T: Clone>(items: &mut Vec<T>, edit: Edit, item: Option<T>) -> Option<T> {
    match edit {
        Edit::Remove(index) => return Some(items.remove(index)),
        Edit::Initialize => *items = vec![item.clone()?],
        Edit::Append => items.push(item.clone()?),
        Edit::Insert(index) => items.insert(index.min(items.len()), item.clone()?),
        Edit::Replace(index) => items[index] = item.clone()?,
    }
    item
}

/// 执行修改并返回受影响的项；新项类型不符时抛 TypeError 并返回 None。已在列表中的点按副本加入。
fn edit_list<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>, edit: Edit, item: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Value>> {
    let removing = matches!(edit, Edit::Remove(_));
    if !is_point_list(scope, list) {
        let item = if removing { None } else { Some(item.to_string(scope)?.to_rust_string_lossy(scope)) };
        let mut items = string_items(scope, list);
        let changed = edit_items(&mut items, edit, item)?;
        write_strings(scope, list, &items);
        return Some(js_text(scope, &changed));
    }
    let mut item = v8::Local::<v8::Object>::try_from(item).ok().filter(|_| !removing);
    if let Some(point) = item && object_slot(scope, point, POINT_LIST_SLOT).is_some() {
        let [x, y] = point_values(scope, point)?;
        item = Some(new_point(scope, x, y)?);
    }
    let mut items = point_items(scope, list);
    let changed = edit_items(&mut items, edit, item)?;
    write_points(scope, list, &items);
    Some(changed.into())
}

/// `SVGPointList` 与 `SVGStringList` 的方法；依次检查参数个数、只读、参数类型与下标。
fn list_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s>, member: &str) {
    let (required, item_at, index_at) = match member {
        "clear" => (0, None, None),
        "initialize" | "appendItem" => (1, Some(0), None),
        "getItem" | "removeItem" => (1, None, Some(0)),
        _ => (2, Some(0), Some(1)),
    };
    if args.length() < required { return moli_webapi_declare::__private::throw_missing_arguments(scope, required, args.length()); }
    let list = args.this();
    let points = is_point_list(scope, list);
    if points && let Some(at) = item_at {
        let valid = v8::Local::<v8::Object>::try_from(args.get(at)).is_ok_and(|item| web_api_interfaces::SVGPoint::is_instance(scope, item));
        if !valid { return webidl::throw_type_error(scope, "parameter 1 is not of type 'SVGPoint'."); }
    }
    let Some(index) = index_at.map_or(Some(0), |at| args.get(at).uint32_value(scope)) else { return };
    if member != "getItem" && reject_read_only(scope, list) { return; }
    let length = list_length(scope, list);
    if index_at.is_some() && member != "insertItemBefore" && index >= length {
        return throw_dom_exception(scope, "IndexSizeError", 1, format!("The index provided ({index}) is greater than or equal to the maximum bound ({length})."));
    }
    let edit = match member {
        "getItem" => { if let Some(item) = list_item(scope, list, index) { rv.set(item); } return; }
        "clear" => { if points { write_points(scope, list, &[]) } else { write_strings(scope, list, &[]) } return; }
        "initialize" => Edit::Initialize,
        "appendItem" => Edit::Append,
        "insertItemBefore" => Edit::Insert(index as usize),
        "replaceItem" => Edit::Replace(index as usize),
        _ => Edit::Remove(index as usize),
    };
    if let Some(changed) = edit_list(scope, list, edit, args.get(item_at.unwrap_or(0))) { rv.set(changed); }
}

/// `dur` 的秒数；只支持单个数值加可选单位（h/min/s/ms），其余写法视为没有简单时长。
///
/// shortcut: 不支持 `hh:mm:ss` 时钟写法, 出现真实用例时改用完整的 SMIL 时间解析。
fn simple_duration(text: &str) -> Option<f64> {
    let text = text.trim();
    let (number, scale) = [("min", 60.0), ("ms", 0.001), ("h", 3600.0), ("s", 1.0)].into_iter().find_map(|(unit, scale)| text.strip_suffix(unit).map(|number| (number, scale))).unwrap_or((text, 1.0));
    number.parse::<f64>().ok().filter(|value| *value > 0.0).map(|value| value * scale)
}

/// 占位方法调用时先走这里；返回 false 表示该方法没有实际行为。
pub(in crate::context_bootstrap) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s>, key: &str) -> bool {
    let Some((interface, member)) = key.split_once("::").filter(|(interface, _)| interface.starts_with("SVG")) else { return false };
    let this = args.this();
    match (interface, member) {
        ("SVGPointList" | "SVGStringList", "getItem" | "removeItem" | "clear" | "initialize" | "appendItem" | "insertItemBefore" | "replaceItem") => list_method(scope, args, rv, member),
        ("SVGSVGElement", "createSVGPoint") => { if let Some(point) = new_point(scope, 0.0, 0.0) { rv.set(point.into()); } }
        ("SVGPoint", "matrixTransform") => {
            if args.length() < 1 { moli_webapi_declare::__private::throw_missing_arguments(scope, 1, 0); return true; }
            let matrix = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|matrix| web_api_interfaces::SVGMatrix::is_instance(scope, *matrix));
            let Some(matrix) = matrix else { webidl::throw_type_error(scope, "parameter 1 is not of type 'SVGMatrix'."); return true; };
            let m = svg_matrix_components(scope, matrix);
            let [x, y] = point_values(scope, this).unwrap_or_default().map(f64::from);
            if let Some(point) = new_point(scope, (m.a * x + m.c * y + m.e) as f32, (m.b * x + m.d * y + m.f) as f32) { rv.set(point.into()); }
        }
        ("SVGSVGElement", "suspendRedraw") => rv.set_uint32(1),
        ("SVGSVGElement", "pauseAnimations" | "unpauseAnimations") => { let paused = v8::Boolean::new(scope, member == "pauseAnimations"); set_state(scope, this, "paused", paused.into()); }
        ("SVGSVGElement", "animationsPaused") => { let paused = state(scope, this, "paused").is_some_and(|value| value.is_true()); rv.set_bool(paused); }
        // shortcut: 不运行 SMIL 时间线, 时间恒为 0；需要真实动画进度时再接入文档时间线。
        ("SVGSVGElement" | "SVGAnimationElement", "getCurrentTime") => rv.set_uint32(0),
        ("SVGAnimationElement", "getStartTime") => throw_dom_exception(scope, "InvalidStateError", 11, "No current interval."),
        ("SVGAnimationElement", "getSimpleDuration") => match svg_owner_attribute_value(scope, this, "dur").as_deref().and_then(simple_duration) {
            Some(duration) => rv.set_double(duration),
            None => throw_dom_exception(scope, "NotSupportedError", 9, "No simple duration defined."),
        },
        ("SVGMarkerElement", "setOrientToAuto") => write_attribute(scope, this, "orient", Some("auto")),
        ("SVGMarkerElement", "setOrientToAngle") => {
            if args.length() < 1 { moli_webapi_declare::__private::throw_missing_arguments(scope, 1, 0); return true; }
            match v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|angle| web_api_interfaces::SVGAngle::is_instance(scope, *angle)) {
                Some(angle) => { let text = angle::text(scope, angle); write_attribute(scope, this, "orient", Some(&text)); }
                None => webidl::throw_type_error(scope, "parameter 1 is not of type 'SVGAngle'."),
            }
        }
        _ => return false,
    }
    true
}

/// 列表对象的下标访问：`list[0]`、`Object.keys(list)`、`list[0] = item`。
mod list_template {
    use super::*;

    /// 把列表状态搬到带下标拦截器的对象上并返回该对象。
    pub(super) fn with_indices<'s>(scope: &mut v8::PinScope<'s, '_>, list: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
        let template = v8::ObjectTemplate::new(scope);
        template.set_indexed_property_handler(v8::IndexedPropertyHandlerConfiguration::new().getter(getter).setter(setter).query(query).enumerator(enumerator));
        let object = template.new_instance(scope)?;
        let prototype = list.get_prototype(scope)?;
        object.set_prototype(scope, prototype)?;
        let (owner, key) = binding(scope, list)?;
        let read_only = get_private_value(scope, list, READ_ONLY_SLOT).is_some();
        if is_point_list(scope, list) { PointListValue::new(owner, key).bind_into(scope, object).ok()?; } else { StringListValue::new(owner, key).bind_into(scope, object).ok()?; }
        if read_only { mark_read_only(scope, object); }
        Some(object)
    }

    fn getter<'s>(scope: &mut v8::PinScope<'s, '_>, index: u32, args: v8::PropertyCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) -> v8::Intercepted {
        let Some(item) = list_item(scope, args.holder(), index) else { return v8::Intercepted::kNo };
        rv.set(item);
        v8::Intercepted::kYes
    }

    fn query<'s>(scope: &mut v8::PinScope<'s, '_>, index: u32, args: v8::PropertyCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Integer>) -> v8::Intercepted {
        if index >= list_length(scope, args.holder()) { return v8::Intercepted::kNo; }
        rv.set_int32(v8::PropertyAttribute::NONE.as_u32() as i32);
        v8::Intercepted::kYes
    }

    /// 赋值等同于 `replaceItem`；越界的下标忽略。
    fn setter<'s>(scope: &mut v8::PinScope<'s, '_>, index: u32, value: v8::Local<'s, v8::Value>, args: v8::PropertyCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Boolean>) -> v8::Intercepted {
        let list = args.holder();
        if index < list_length(scope, list) && !reject_read_only(scope, list) { let _ = edit_list(scope, list, Edit::Replace(index as usize), value); }
        rv.set_bool(true);
        v8::Intercepted::kYes
    }

    fn enumerator<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::PropertyCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Array>) {
        let keys = (0..list_length(scope, args.holder())).map(|index| v8::Integer::new_from_unsigned(scope, index).into()).collect::<Vec<_>>();
        rv.set(v8::Array::new_with_elements(scope, &keys));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 期望值取自正式版 Chrome 154 的实测结果。
    #[test]
    fn attribute_parsing_matches_chrome() {
        assert_eq!(parse_view_box(" 1 2 3 4 "), [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(parse_view_box("1 2 3"), [0.0; 4]);
        assert_eq!(parse_aspect_ratio("xMinYMin slice"), (2, 2));
        assert_eq!(parse_aspect_ratio("xMinYMax bad"), (6, 1));
        assert_eq!(parse_points("1,2,"), [[1.0, 2.0]]);
        assert_eq!(parse_points("1 2 3"), [[1.0, 2.0]]);
        assert!(parse_points("1 2 x").is_empty());
        assert_eq!(["2.9", "", " 6", "-3"].map(parse_integer), [None, Some(0), Some(6), Some(-3)]);
        assert_eq!(serialize_pair([9.0, 9.0]), "9");
        assert_eq!(serialize_pair([2.0, 0.0]), "2 0");
        assert_eq!(simple_duration("2s"), Some(2.0));
        assert_eq!(simple_duration("indefinite"), None);
        assert!(matches!(reflected("SVGMaskElement::x"), Some(("x", Kind::Length("-10%")))));
        assert!(reflected("SVGPoint::x").is_none());
    }
}
