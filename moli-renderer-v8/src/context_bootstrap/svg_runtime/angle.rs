//! `SVGAngle` 的数值状态与成员回调；换算用 f32 系数，和 Blink 的 `Rad2deg`/`Grad2deg` 逐位一致。

use super::*;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiObject;

const ANGLE_UNIT_SLOT: &str = "__moliSvgAngleUnit";
const ANGLE_VALUE_SLOT: &str = "__moliSvgAngleValue";
const DEGREES_PER_RADIAN: f32 = 180.0 / std::f32::consts::PI;
const DEGREES_PER_GRAD: f32 = 360.0 / 400.0;

/// 角度对象；`value` 为所选单位下的数值。
#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SVGAngle)]
struct SvgAngleObjectDeclaration {
    #[webapi(slot = ANGLE_UNIT_SLOT)]
    unit: u32,
    #[webapi(slot = ANGLE_VALUE_SLOT)]
    value: f64,
}

/// `SVGSVGElement.createSVGAngle()`：返回未挂到元素上的 0 度角。
pub(super) fn create_svg_angle<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    rv.set(new_angle(scope).into());
}

/// 创建 0 度角；调用方可再挂上所属元素使其反映 `orient`。
pub(super) fn new_angle<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Object> {
    SvgAngleObjectDeclaration::new(SVG_ANGLE_TYPE_UNSPECIFIED, 0.0).bind(scope).expect("SVGAngle declaration should bind")
}

/// 角度的 `valueAsString`。
pub(super) fn text<'s>(scope: &mut v8::PinScope<'s, '_>, angle: v8::Local<'s, v8::Object>) -> String {
    let (unit, value) = angle_state(scope, angle);
    serialize_angle(unit, value)
}

fn serialize_angle(unit: u32, value: f32) -> String {
    format!("{}{}", format_svg_number(value), unit_suffix(unit))
}

/// 读取单位与该单位下的数值；没有状态时视为 0。
fn angle_state(scope: &mut v8::PinScope<'_, '_>, angle: v8::Local<'_, v8::Object>) -> (u32, f32) {
    let angle = v8::Local::new(scope, angle);
    if let Some(text) = super::reflected::angle_text(scope, angle) { return parse_angle(&text).unwrap_or((SVG_ANGLE_TYPE_UNSPECIFIED, 0.0)); }
    let mut slot = |name| get_private_value(scope, angle, name).and_then(|value| value.number_value(scope));
    (slot(ANGLE_UNIT_SLOT).unwrap_or(1.0) as u32, slot(ANGLE_VALUE_SLOT).unwrap_or(0.0) as f32)
}

/// 写入单位与数值。
fn set_angle_state(scope: &mut v8::PinScope<'_, '_>, angle: v8::Local<'_, v8::Object>, unit: u32, value: f32) {
    let angle = v8::Local::new(scope, angle);
    if super::reflected::set_angle_text(scope, angle, &serialize_angle(unit, value)) { return; }
    let (unit, value) = (v8::Integer::new_from_unsigned(scope, unit), v8::Number::new(scope, f64::from(value)));
    set_private_value(scope, angle, ANGLE_UNIT_SLOT, unit.into());
    set_private_value(scope, angle, ANGLE_VALUE_SLOT, value.into());
}

fn to_degrees(unit: u32, value: f32) -> f32 {
    match unit { SVG_ANGLE_TYPE_RAD => value * DEGREES_PER_RADIAN, SVG_ANGLE_TYPE_GRAD => value * DEGREES_PER_GRAD, _ => value }
}

fn from_degrees(unit: u32, degrees: f32) -> f32 {
    match unit { SVG_ANGLE_TYPE_RAD => degrees * (std::f32::consts::PI / 180.0), SVG_ANGLE_TYPE_GRAD => degrees * (400.0 / 360.0), _ => degrees }
}

fn unit_suffix(unit: u32) -> &'static str {
    match unit { SVG_ANGLE_TYPE_DEG => "deg", SVG_ANGLE_TYPE_RAD => "rad", SVG_ANGLE_TYPE_GRAD => "grad", _ => "" }
}

/// 解析 `valueAsString`；允许首尾空白，单位区分大小写，空串等于 0。不合法时返回 None。
fn parse_angle(text: &str) -> Option<(u32, f32)> {
    let text = text.trim_matches([' ', '\t', '\n', '\r', '\u{c}']);
    if text.is_empty() { return Some((SVG_ANGLE_TYPE_UNSPECIFIED, 0.0)); }
    // “grad” 以 “rad” 结尾，必须先比较较长的后缀。
    let (unit, number) = [SVG_ANGLE_TYPE_GRAD, SVG_ANGLE_TYPE_RAD, SVG_ANGLE_TYPE_DEG].into_iter()
        .find_map(|unit| text.strip_suffix(unit_suffix(unit)).map(|number| (unit, number)))
        .unwrap_or((SVG_ANGLE_TYPE_UNSPECIFIED, text));
    if number.ends_with(char::is_whitespace) { return None; }
    svg_geometry::parse_number(number).map(|value| (unit, value as f32))
}

/// 读属性：`unitType`、`value`（度）、`valueInSpecifiedUnits`、`valueAsString`；成员名由声明的 `data` 传入。
pub(super) fn angle_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let (unit, value) = angle_state(scope, args.this());
    match args.data().to_rust_string_lossy(scope).as_str() {
        "unitType" => rv.set_uint32(unit),
        "value" => rv.set_double(f64::from(to_degrees(unit, value))),
        "valueInSpecifiedUnits" => rv.set_double(f64::from(value)),
        _ => { let text = v8_string(scope, &serialize_angle(unit, value)).unwrap_or_else(|| v8::String::empty(scope)); rv.set(text.into()); }
    }
}

/// 写属性；两个数值属性保持当前单位，`valueAsString` 同时替换单位。
pub(super) fn angle_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let member = args.data().to_rust_string_lossy(scope);
    if member == "valueAsString" {
        let Some(text) = args.get(0).to_string(scope).map(|text| text.to_rust_string_lossy(scope)) else { return };
        match parse_angle(&text) {
            Some((unit, value)) => set_angle_state(scope, args.this(), unit, value),
            None => throw_dom_exception(scope, "SyntaxError", 12, format!("The value provided ('{text}') is invalid.")),
        }
        return;
    }
    let value = match webidl::convert::<webidl::Float>(scope, args.get(0), webidl::Context::member("SVGAngle", "value")) {
        Ok(value) => value.0,
        Err(error) => return webidl::throw_error(scope, &error),
    };
    let (unit, _) = angle_state(scope, args.this());
    set_angle_state(scope, args.this(), unit, if member == "value" { from_degrees(unit, value) } else { value });
}

/// `newValueSpecifiedUnits(unitType, value)`；未知单位抛 `NotSupportedError`。
pub(super) fn angle_new_value<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(parsed) = webidl::parse_args::<SvgLengthNewValueSpecifiedUnitsArgs>(scope, &args) else { return };
    let unit = u32::from(parsed.unit_type);
    if !(SVG_ANGLE_TYPE_UNSPECIFIED..=SVG_ANGLE_TYPE_GRAD).contains(&unit) { return throw_unknown_unit(scope, "set value with", unit); }
    if !(parsed.value as f32).is_finite() { return webidl::throw_type_error(scope, "The provided float value is non-finite."); }
    set_angle_state(scope, args.this(), unit, parsed.value as f32);
}

/// `convertToSpecifiedUnits(unitType)`：保持角度大小，换算到新单位；未知单位抛 `NotSupportedError`。
pub(super) fn angle_convert<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(parsed) = webidl::parse_args::<SvgLengthConvertToSpecifiedUnitsArgs>(scope, &args) else { return };
    let unit = u32::from(parsed.unit_type);
    if !(SVG_ANGLE_TYPE_UNSPECIFIED..=SVG_ANGLE_TYPE_GRAD).contains(&unit) { return throw_unknown_unit(scope, "convert to", unit); }
    let (current, value) = angle_state(scope, args.this());
    if current != unit { set_angle_state(scope, args.this(), unit, from_degrees(unit, to_degrees(current, value))); }
}

/// 抛出未知单位的 `NotSupportedError`；`action` 为 “set value with” 或 “convert to”，供角度与长度共用。
pub(super) fn throw_unknown_unit(scope: &mut v8::PinScope<'_, '_>, action: &str, unit: u32) {
    throw_dom_exception(scope, "NotSupportedError", 9, format!("Cannot {action} unknown or invalid units ({unit})."));
}

/// 按 C 语言 `%g`（6 位有效数字）输出数值，和 Blink 序列化 SVG 数值一致。
///
/// shortcut: 指数超出 `%g` 定点范围时仍输出定点形式，出现真实用例再补指数写法。
pub(super) fn format_svg_number(value: f32) -> String {
    format!("{value:.5e}").parse::<f64>().unwrap_or(0.0).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 数值取自正式版 Chrome 154 的实测结果。
    #[test]
    fn angle_conversion_matches_chrome() {
        assert_eq!(to_degrees(SVG_ANGLE_TYPE_RAD, 45.5), 2606.957763671875);
        assert_eq!(to_degrees(SVG_ANGLE_TYPE_GRAD, 45.5), 40.95000076293945);
        assert_eq!(from_degrees(SVG_ANGLE_TYPE_RAD, 45.5), 0.7941247820854187);
        assert_eq!(format_svg_number(2606.957763671875), "2606.96");
        assert_eq!(format_svg_number(0.7941247820854187), "0.794125");
        assert_eq!(parse_angle("100grad"), Some((SVG_ANGLE_TYPE_GRAD, 100.0)));
        assert_eq!(parse_angle(" 5deg "), Some((SVG_ANGLE_TYPE_DEG, 5.0)));
        assert!(["0.25turn", "x", "5DEG", "90 deg"].iter().all(|text| parse_angle(text).is_none()));
    }
}
