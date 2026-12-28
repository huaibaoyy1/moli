//! `Animation.rangeStart`、`rangeEnd` 与 `animate()` 的同名选项。
//!
//! 只保存与返回取值，不参与计时：滚动时间线没有实现。

use cssparser::{Parser, ParserInput, Token};

use super::*;
use crate::context_bootstrap::css_runtime::typed_om::{css_unit_value, math::new_css_unit_value};

const NAMES: [&str; 8] = ["none", "cover", "contain", "entry", "exit", "entry-crossing", "exit-crossing", "scroll"];
const INVALID: &str = "Animation range must be a name <length-percent> pair";

/// 范围一端：名称、偏移量与单位；`None` 是 `normal`。
pub(super) type Range = Option<(String, f64, &'static str)>;

/// 单位换算成像素的系数；相对单位在 Chrome 里得到 0。
fn pixels(unit: &str) -> Option<f64> {
    Some(match unit {
        "px" => 1.0,
        "cm" => 96.0 / 2.54,
        "mm" => 96.0 / 25.4,
        "q" => 96.0 / 101.6,
        "in" => 96.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        _ => return None,
    })
}

/// 解析 `[名称] [长度或百分比]`；写法不对返回 `None`。`default` 是省略偏移量时的百分比。
///
/// shortcut: `calc()` 等函数按 0px 处理, 与 Chrome 对单一单位的结果相同; 混合长度与百分比时才有差别。
fn parse_text(text: &str, default: f64) -> Option<Range> {
    let mut input = ParserInput::new(text);
    let mut parser = Parser::new(&mut input);
    let name = parser.try_parse(|input| input.expect_ident().map(|name| name.to_ascii_lowercase()).map_err(|_| ())).ok();
    if name.as_deref() == Some("normal") { return parser.is_exhausted().then_some(None); }
    if name.as_deref().is_some_and(|name| name == "none" || !NAMES.contains(&name)) { return None; }
    if parser.is_exhausted() { return name.map(|name| Some((name, default, "percent"))); }
    let (value, unit) = match parser.next().ok()?.clone() {
        Token::Number { value: 0.0, .. } => (0.0, "px"),
        Token::Percentage { unit_value, .. } => ((f64::from(unit_value) * 1e8).round() / 1e6, "percent"),
        Token::Dimension { value, unit, .. } => {
            let unit = unit.to_ascii_lowercase();
            let relative = matches!(unit.as_str(), "em" | "rem" | "ex" | "rex" | "ch" | "rch" | "cap" | "rcap" | "ic" | "ric" | "lh" | "rlh" | "vw" | "vh" | "vi" | "vb" | "vmin" | "vmax" | "svw" | "svh" | "lvw" | "lvh" | "dvw" | "dvh" | "cqw" | "cqh" | "cqi" | "cqb" | "cqmin" | "cqmax");
            ((f64::from(value) * 1e6).round() / 1e6 * pixels(&unit).or(relative.then_some(0.0))?, "px")
        }
        Token::Function(name) if matches!(name.to_ascii_lowercase().as_str(), "calc" | "min" | "max" | "clamp") => {
            parser.parse_nested_block(|input| { while input.next().is_ok() {} Ok::<(), cssparser::ParseError<'_, ()>>(()) }).ok()?;
            (0.0, "px")
        }
        _ => return None,
    };
    parser.is_exhausted().then(|| Some((name.unwrap_or_else(|| "none".to_owned()), value, unit)))
}

/// 转换范围的一端；失败时已抛出异常并返回 `None`。`default` 是省略偏移量时的百分比，`has_target` 为假时不能解析文本。
pub(super) fn convert<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, default: f64, has_target: bool) -> Option<Range> {
    if value.is_null_or_undefined() { return Some(Some(("none".to_owned(), default, "percent"))); }
    let Ok(options) = v8::Local::<v8::Object>::try_from(value) else {
        let text = value.to_string(scope)?.to_rust_string_lossy(scope);
        if !has_target {
            crate::context_bootstrap::throw_dom_exception_value(scope, "Unable to parse TimelineOffset from CSS text with a null effect or target", "InvalidStateError");
            return None;
        }
        let range = parse_text(&text, default);
        if range.is_none() { throw_type_error(scope, INVALID); }
        return range;
    };
    let offset = options.get(scope, v8str(scope, "offset").into())?;
    let offset = if offset.is_undefined() { None } else {
        let numeric = v8::Local::<v8::Object>::try_from(offset).ok().filter(|offset| moli_webapi_declare::implements_interface(scope, *offset, "CSSNumericValue"));
        let Some(numeric) = numeric else {
            throw_type_error(scope, "Failed to read the 'offset' property from 'TimelineRangeOffset': Failed to convert value to 'CSSNumericValue'.");
            return None;
        };
        Some(numeric)
    };
    let name = options.get(scope, v8str(scope, "rangeName").into())?;
    let name = if name.is_undefined() { "none".to_owned() } else { name.to_string(scope)?.to_rust_string_lossy(scope) };
    if !NAMES.contains(&name.as_str()) {
        throw_type_error(scope, &format!("Failed to read the 'rangeName' property from 'TimelineRangeOffset': The provided value '{name}' is not a valid enum value of type TimelineRange."));
        return None;
    }
    let Some(offset) = offset else { return Some(Some((name, default, "percent"))) };
    // 数学表达式没有单一单位，按 0px 处理。
    let Some((value, unit)) = css_unit_value(scope, offset) else { return Some(Some((name, 0.0, "px"))) };
    if unit == "percent" { return Some(Some((name, value, "percent"))); }
    let Some(factor) = pixels(&unit.to_ascii_lowercase()) else {
        throw_type_error(scope, "CSSNumericValue must use an absolute length or percentage for animation range.");
        return None;
    };
    Some(Some((name, value * factor, "px")))
}

fn slot(end: bool) -> &'static str { if end { "Animation::rangeEnd" } else { "Animation::rangeStart" } }

pub(super) fn store<'s>(scope: &mut v8::PinScope<'s, '_>, animation: v8::Local<'s, v8::Object>, end: bool, range: Range) {
    let value = match range {
        Some((name, value, unit)) => {
            let Some(name) = v8_string(scope, &name) else { return };
            let value = v8::Number::new(scope, value).into();
            let unit = v8str(scope, unit).into();
            v8::Array::new_with_elements(scope, &[name.into(), value, unit]).into()
        }
        None => v8::null(scope).into(),
    };
    set_bulk_value(scope, animation, slot(end), value);
}

/// 每次读取都返回新对象，与 Chrome 相同；函数 `data` 为真时是终点。
pub(super) fn getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    let end = args.data().is_true();
    let stored = bulk_value(scope, args.this(), slot(end)).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok());
    let Some(stored) = stored else { rv.set(v8str(scope, "normal").into()); return };
    let (Some(name), Some(value), Some(unit)) = (stored.get_index(scope, 0), stored.get_index(scope, 1), stored.get_index(scope, 2)) else { return };
    let (value, unit) = (value.number_value(scope).unwrap_or(0.0), unit.to_rust_string_lossy(scope));
    let offset = new_css_unit_value(scope, value, &unit);
    let range = v8::Object::new(scope);
    let _ = range.create_data_property(scope, v8str(scope, "offset").into(), offset.into());
    let _ = range.create_data_property(scope, v8str(scope, "rangeName").into(), name);
    rv.set(range.into());
}

pub(super) fn setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    let end = args.data().is_true();
    let has_target = get_private_object(scope, args.this(), ANIMATION_EFFECT_SLOT).is_some_and(|effect| get_private_object(scope, effect, KEYFRAME_EFFECT_TARGET_SLOT).is_some());
    // Chrome 给 `rangeEnd` 赋值时省略的偏移量是 1%，不是 100%。
    let default = if end { 1.0 } else { 0.0 };
    if let Some(range) = convert(scope, args.get(0), default, has_target) { store(scope, args.this(), end, range); }
}

#[cfg(test)]
mod tests {
    use super::parse_text;

    /// 期望结果来自 Chrome 156 的 `rangeEnd`。
    #[test]
    fn range_text_matches_chrome() {
        let text = |text: &str| match parse_text(text, 1.0) { None => "无效".to_owned(), Some(None) => "normal".to_owned(), Some(Some((name, value, unit))) => format!("{name} {value}{unit}") };
        for (input, expected) in [("normal", "normal"), ("cover", "cover 1percent"), ("cover 10%", "cover 10percent"), ("10%", "none 10percent"), ("  COVER  5px", "cover 5px"), ("0", "none 0px"),
            ("exit-crossing 1em", "exit-crossing 0px"), ("cover calc(5%)", "cover 0px"), ("cover -3.50px", "cover -3.5px"), ("1e2%", "none 100percent"), ("", "无效"), ("none", "无效"), ("none 5%", "无效"),
            ("normal 5%", "无效"), ("5% cover", "无效"), ("cover 1px 2px", "无效"), ("cover 5", "无效"), ("cover auto", "无效"), ("1deg", "无效"), ("cover 1fr", "无效"), ("x", "无效")] {
            assert_eq!(text(input), expected, "{input}");
        }
    }
}
