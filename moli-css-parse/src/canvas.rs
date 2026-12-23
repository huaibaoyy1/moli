//! Canvas 2D 的颜色与字体赋值：由 stylo 解析，按 Chrome 画布的格式输出。
//!
//! 与 CSSOM 的区别：旧式不透明颜色写成 `#rrggbb`；字体只保留样式、变体、字重、字号与字体族。

use crate::color::{parse_absolute_color, system_color_absolute};
use crate::{CssDeclarationBlock, CssSetResult, font_load_query_contains_css_wide_keyword};
use style::color::{ColorFlags, ColorSpace};
use style_traits::ToCss;

/// 解析 `fillStyle`、`strokeStyle`、`shadowColor` 与渐变色标的颜色。
///
/// 返回画布序列化文本与用于绘制的 sRGB 字节；`currentcolor` 按黑色处理。无法解析返回 None，调用方保留旧值。
pub fn parse_canvas_color(value: &str) -> Option<(String, [u8; 4])> {
    let color = parse_absolute_color(value)?;
    let bytes = color.to_nscolor().to_le_bytes();
    let legacy = matches!(color.color_space, ColorSpace::Srgb | ColorSpace::Hsl | ColorSpace::Hwb) && color.flags.contains(ColorFlags::IS_LEGACY_SRGB);
    let [red, green, blue, alpha] = bytes;
    let text = if legacy && alpha == u8::MAX { format!("#{red:02x}{green:02x}{blue:02x}") } else if legacy { format!("rgba({red}, {green}, {blue}, {})", legacy_alpha(alpha)) } else { color.to_css_string() };
    Some((text, bytes))
}

/// 旧式颜色的透明度：两位小数能还原原字节时用两位，否则用三位（CSS Color 4 的规定）。
fn legacy_alpha(alpha: u8) -> String {
    let value = f64::from(alpha) / 255.0;
    let short = (value * 100.0).round() / 100.0;
    if (short * 255.0).round() == f64::from(alpha) { short.to_string() } else { ((value * 1000.0).round() / 1000.0).to_string() }
}

/// 系统颜色的 sRGB 分量；供需要透明度的调用方使用，非系统颜色返回 None。
pub fn system_color_bytes(value: &str) -> Option<[u8; 4]> {
    match crate::color::parse_specified_color(value)? {
        style::values::specified::color::Color::System(system) => Some(system_color_absolute(system).to_nscolor().to_le_bytes()),
        _ => None,
    }
}

/// 解析并规范化 `font` 赋值；相对字号以 10px 为基准。语法错误或含全局关键字返回 None，调用方保留旧值。
pub fn normalize_canvas_font(value: &str) -> Option<String> {
    let trimmed = value.trim();
    // 系统字体关键字取 Windows 版 Chrome 的界面字体；stylo 的 Servo 配置不解析它们。
    match trimmed.to_ascii_lowercase().as_str() {
        "caption" | "icon" | "menu" | "message-box" | "status-bar" => return Some("12px \"Segoe UI\"".to_owned()),
        "small-caption" => return Some("12px \"Segoe UI\"".to_owned()),
        _ => {}
    }
    if trimmed.is_empty() || font_load_query_contains_css_wide_keyword(trimmed) { return None; }
    let mut block = CssDeclarationBlock::default();
    let projection = block.set_property_with_projection("font", trimmed, false);
    if projection.set_result == CssSetResult::ParseError || projection.has_unresolved_value || block.is_empty() { return None; }
    let longhand = |name: &str| block.property_value(name).unwrap_or_default();
    let mut parts = Vec::new();
    let style = longhand("font-style");
    if style == "italic" { parts.push(style); }
    if longhand("font-variant-caps") == "small-caps" { parts.push("small-caps".to_owned()); }
    match longhand("font-weight").as_str() {
        "" | "normal" | "400" => {}
        "bold" | "700" => parts.push("bold".to_owned()),
        "bolder" => parts.push("bold".to_owned()),
        "lighter" => parts.push("100".to_owned()),
        weight => parts.push(weight.to_owned()),
    }
    parts.push(format!("{}px", font_size_px(&longhand("font-size"))?));
    parts.push(longhand("font-family").split(',').map(|family| normalize_family(family.trim())).collect::<Vec<_>>().join(", "));
    Some(parts.join(" "))
}

/// 把字号换算成像素；基准为 10px，关键字按 Chrome 默认字号表。
fn font_size_px(value: &str) -> Option<f64> {
    let keyword = match value {
        "xx-small" => Some(9.0), "x-small" => Some(10.0), "small" => Some(13.0), "medium" => Some(16.0), "large" => Some(18.0),
        "x-large" => Some(24.0), "xx-large" => Some(32.0), "xxx-large" => Some(48.0), "smaller" => Some(10.0 / 1.2), "larger" => Some(12.0),
        _ => None,
    };
    if keyword.is_some() { return keyword; }
    let split = value.find(|ch: char| !(ch.is_ascii_digit() || matches!(ch, '.' | '-' | '+')))?;
    let (number, unit) = value.split_at(split);
    let number = number.parse::<f64>().ok()?;
    let factor = match unit {
        "px" => 1.0, "pt" => 96.0 / 72.0, "pc" => 16.0, "in" => 96.0, "cm" => 96.0 / 2.54, "mm" => 96.0 / 25.4, "q" | "Q" => 96.0 / 101.6,
        "em" => 10.0, "rem" => 16.0, "%" => 0.1, "ex" | "ch" => 5.0,
        _ => return None,
    };
    Some((number * factor * 1e4).round() / 1e4)
}

/// 去掉没有必要的引号：多词或含特殊字符的字体名保留双引号。
fn normalize_family(family: &str) -> String {
    let name = family.trim_matches(|ch| matches!(ch, '"' | '\''));
    let plain = !name.is_empty() && name.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '_')) && !name.starts_with(|ch: char| ch.is_ascii_digit());
    if plain { name.to_owned() } else { format!("\"{name}\"") }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 期望值来自 Google Chrome 154.0.8037.92 实测。
    #[test]
    fn colors_serialize_like_chrome_canvas() {
        for (value, expected) in [
            ("RED", "#ff0000"), ("#ABC", "#aabbcc"), ("#abcd", "rgba(170, 187, 204, 0.867)"), ("rgb(1 2 3 / 50%)", "rgba(1, 2, 3, 0.5)"),
            ("hsl(120 100% 50%)", "#00ff00"), ("hsla(0,100%,50%,.3)", "rgba(255, 0, 0, 0.3)"), ("hwb(120 0% 0%)", "#00ff00"),
            ("color(srgb 1 0 0)", "color(srgb 1 0 0)"), ("color(display-p3 1 .5 0 / .5)", "color(display-p3 1 0.5 0 / 0.5)"),
            ("oklch(0.6 0.2 30)", "oklch(0.6 0.2 30)"), ("oklab(0.6 0.1 0.1)", "oklab(0.6 0.1 0.1)"), ("lab(50 40 30)", "lab(50 40 30)"), ("lch(50% 40 30deg)", "lch(50 40 30)"),
            ("color-mix(in srgb, red, blue)", "color(srgb 0.5 0 0.5)"), ("color-mix(in srgb, red, color(srgb 0 1 0))", "color(srgb 0.5 0.5 0)"),
            ("currentcolor", "#000000"), ("transparent", "rgba(0, 0, 0, 0)"), ("ButtonFace", "#efefef"), ("Canvas", "#ffffff"),
            ("color(xyz .1 .2 .3)", "color(xyz-d65 0.1 0.2 0.3)"), ("rgb(300 -5 1.6)", "#ff0002"), ("rgba(0,0,0,0.123)", "rgba(0, 0, 0, 0.12)"),
            ("#12345678", "rgba(18, 52, 86, 0.47)"), ("oklch(60% 0.2 30 / 0)", "oklch(0.6 0.2 30 / 0)"), ("rgb(from red r g b)", "color(srgb 1 0 0)"),
        ] {
            assert_eq!(parse_canvas_color(value).map(|found| found.0).as_deref(), Some(expected), "{value}");
        }
        assert!(parse_canvas_color("bad").is_none());
        assert_eq!(parse_canvas_color("rgb(1 2 3 / 50%)").map(|found| found.1), Some([1, 2, 3, 128]));
    }

    /// 期望值来自 Google Chrome 154.0.8037.92 实测；None 表示赋值被忽略。
    #[test]
    fn fonts_normalize_like_chrome_canvas() {
        for (value, expected) in [
            ("normal normal 16px Arial", Some("16px Arial")), ("italic bold 16px/2 Arial", Some("italic bold 16px Arial")),
            ("16PX  arial , \"Foo Bar\"", Some("16px arial, \"Foo Bar\"")), ("bold 1em Arial", Some("bold 10px Arial")), ("small-caps 12pt serif", Some("small-caps 16px serif")),
            ("condensed 20px sans-serif", Some("20px sans-serif")), ("500 14px \"A\"", Some("500 14px A")), ("16px Arial, sans-serif", Some("16px Arial, sans-serif")),
            ("oblique 10deg 12px A", Some("12px A")), ("700 12px a", Some("bold 12px a")), ("normal 400 12.50px A", Some("12.5px A")),
            ("bad", None), ("", None), ("10px", None), ("inherit", None), ("bold italic small-caps 900 5px x", None),
        ] {
            assert_eq!(normalize_canvas_font(value).as_deref(), expected, "{value}");
        }
    }
}
