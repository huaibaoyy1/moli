fn resolve_computed_line_height_with_resolution(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("normal") || parse_css_px(value).is_some() {
        return None;
    }
    let font_size =
        computed_font_size_px_with_resolution(runtime, handle, resolution).unwrap_or(16.0);
    if let Some(percent) = parse_css_percent(value) {
        return Some(format_css_px(font_size * percent / 100.0));
    }
    let multiplier = moli_css_parse::parse_number(value)?;
    Some(format_css_px(font_size * multiplier))
}

pub(super) fn computed_line_height_px_with_resolution(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> Option<f64> {
    let value = resolution.raw_property(runtime, handle, "line-height");
    if let Some(px) = parse_css_px(&value) {
        return Some(px);
    }
    resolve_computed_line_height_with_resolution(runtime, handle, &value, resolution)
        .and_then(|value| parse_css_px(&value))
}

fn computed_font_size_px(runtime: &JsContextHost, handle: DomHandle) -> Option<f64> {
    let read = ComputedStyleRead::new(runtime, handle);
    computed_font_size_px_with_resolution(runtime, handle, read.resolution_context())
}

pub(super) fn inline_font_size_px(runtime: &JsContextHost, handle: DomHandle) -> Option<f64> {
    parse_css_px(&style_property_value(
        runtime,
        handle,
        StyleMode::Inline,
        "font-size",
    ))
}

pub(super) fn computed_font_size_px_with_resolution(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> Option<f64> {
    computed_font_size_px_with_resolution_and_depth(runtime, handle, resolution, 0)
}

fn computed_font_size_px_with_resolution_and_depth(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
    depth: usize,
) -> Option<f64> {
    if depth > 32 {
        return None;
    }
    parse_css_px(&resolution.computed_property(runtime, handle, "font-size")).or_else(|| {
        inherited_style_parent(runtime, handle)
            .filter(|parent| *parent != handle)
            .and_then(|parent| {
                computed_font_size_px_with_resolution_and_depth(
                    runtime,
                    parent,
                    resolution,
                    depth + 1,
                )
            })
    })
}

fn resolve_computed_width(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    if element_has_no_used_width(runtime, handle, resolution) {
        return None;
    }
    let viewport = context.viewport();
    let parent_width =
        containing_block_width_with_resolution(runtime, handle, context, resolution, 0)?;
    let resolved = resolve_length_percentage_with_context(
        value,
        parent_width,
        css_numeric_context_with_viewport_and_resolution(runtime, handle, viewport, resolution),
    )?;
    Some(format_non_negative_used_css_px(resolved))
}

fn resolve_computed_width_with_inline_fallback(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    if computed_length_percentage_value_needs_moli_context(value) {
        inline_style_entry_for_inline_style(runtime, handle, "width")
            .and_then(|entry| {
                resolve_computed_width(runtime, handle, &entry.value, context, resolution)
            })
            .or_else(|| resolve_computed_width(runtime, handle, value, context, resolution))
    } else {
        resolve_computed_width(runtime, handle, value, context, resolution).or_else(|| {
            inline_style_entry_for_inline_style(runtime, handle, "width").and_then(|entry| {
                resolve_computed_width(runtime, handle, &entry.value, context, resolution)
            })
        })
    }
}

fn element_has_no_used_width(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> bool {
    matches!(
        resolution
            .computed_property(runtime, handle, "display")
            .as_str(),
        "none" | "contents" | "inline"
    )
}

fn element_has_no_used_height(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> bool {
    matches!(
        resolution
            .computed_property(runtime, handle, "display")
            .as_str(),
        "none" | "contents" | "inline"
    )
}

fn containing_block_width_with_resolution(
    runtime: &JsContextHost,
    handle: DomHandle,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
    depth: usize,
) -> Option<f64> {
    if depth > 32 {
        return None;
    }
    let parent = runtime
        .dom_host()
        .node(handle)
        .and_then(Node::parent_node)?;
    if let Some(width) = raw_computed_width_px(runtime, parent, resolution) {
        return Some(width);
    }
    let parent_is_viewport_box = runtime.dom_host().node(parent).is_some_and(|node| {
        node.is_html_element_named("body") || node.is_html_element_named("html")
    });
    if let Some(percent) = raw_computed_width_percent(runtime, parent, resolution) {
        let viewport_width = context.viewport_width();
        let parent_parent_width = if parent_is_viewport_box {
            viewport_width
                .unwrap_or(moli_browser_profile::DEFAULT_WINDOW_SURFACE_PROFILE.inner_width)
        } else {
            containing_block_width_with_resolution(runtime, parent, context, resolution, depth + 1)?
        };
        return Some(parent_parent_width * percent / 100.0);
    }
    if parent_is_viewport_box {
        return Some(
            context
                .viewport_width()
                .unwrap_or(moli_browser_profile::DEFAULT_WINDOW_SURFACE_PROFILE.inner_width),
        );
    }
    containing_block_width_with_resolution(runtime, parent, context, resolution, depth + 1)
}

fn resolve_computed_height(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    if element_has_no_used_height(runtime, handle, resolution) {
        return None;
    }
    if value.eq_ignore_ascii_case("auto") {
        return None;
    }
    let viewport = context.viewport();
    let parent_height = containing_block_height(runtime, handle, context, resolution, 0)?;
    let resolved = resolve_length_percentage_with_context(
        value,
        parent_height,
        css_numeric_context_with_viewport_and_resolution(runtime, handle, viewport, resolution),
    )?;
    Some(format_non_negative_used_css_px(resolved))
}

fn resolve_computed_height_with_inline_fallback(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
) -> Option<String> {
    if computed_length_percentage_value_needs_moli_context(value) {
        inline_style_entry_for_inline_style(runtime, handle, "height")
            .and_then(|entry| {
                resolve_computed_height(runtime, handle, &entry.value, context, resolution)
            })
            .or_else(|| resolve_computed_height(runtime, handle, value, context, resolution))
    } else {
        resolve_computed_height(runtime, handle, value, context, resolution).or_else(|| {
            inline_style_entry_for_inline_style(runtime, handle, "height").and_then(|entry| {
                resolve_computed_height(runtime, handle, &entry.value, context, resolution)
            })
        })
    }
}

fn computed_length_percentage_value_needs_moli_context(value: &str) -> bool {
    value.contains('%')
}

fn resolve_length_percentage_with_context(
    value: &str,
    basis: f64,
    context: moli_css_parse::CssNumericContext,
) -> Option<f64> {
    moli_css_parse::resolve_css_numeric(
        value,
        moli_css_parse::CssNumericKind::LengthPercentage {
            basis,
            unitless: moli_css_parse::UnitlessLength::ZeroOnly,
        },
        context,
    )?
    .px_length()
}

fn containing_block_height(
    runtime: &JsContextHost,
    handle: DomHandle,
    context: StyleComputationContext,
    resolution: StyleResolutionContext<'_>,
    depth: usize,
) -> Option<f64> {
    if depth > 32 {
        return None;
    }
    let parent = runtime
        .dom_host()
        .node(handle)
        .and_then(Node::parent_node)?;
    if let Some(height) = raw_computed_height_px(runtime, parent, resolution) {
        return Some(height);
    }
    let parent_is_viewport_box = runtime.dom_host().node(parent).is_some_and(|node| {
        node.is_html_element_named("body") || node.is_html_element_named("html")
    });
    if let Some(percent) = raw_computed_height_percent(runtime, parent, resolution) {
        let viewport_height = context
            .viewport()
            .height
            .unwrap_or(moli_browser_profile::DEFAULT_WINDOW_SURFACE_PROFILE.inner_height);
        let parent_parent_height = if parent_is_viewport_box {
            viewport_height
        } else {
            containing_block_height(runtime, parent, context, resolution, depth + 1)?
        };
        return Some(parent_parent_height * percent / 100.0);
    }
    if parent_is_viewport_box {
        return Some(
            context
                .viewport()
                .height
                .unwrap_or(moli_browser_profile::DEFAULT_WINDOW_SURFACE_PROFILE.inner_height),
        );
    }
    containing_block_height(runtime, parent, context, resolution, depth + 1)
}

fn raw_computed_width_px(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> Option<f64> {
    parse_css_px(&resolution.raw_property(runtime, handle, "width"))
}

fn raw_computed_width_percent(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> Option<f64> {
    parse_css_percent(&resolution.raw_property(runtime, handle, "width"))
}

fn raw_computed_height_px(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> Option<f64> {
    parse_css_px(&resolution.raw_property(runtime, handle, "height"))
}

fn raw_computed_height_percent(
    runtime: &JsContextHost,
    handle: DomHandle,
    resolution: StyleResolutionContext<'_>,
) -> Option<f64> {
    parse_css_percent(&resolution.raw_property(runtime, handle, "height"))
}

fn parse_css_px(value: &str) -> Option<f64> {
    let value = value.trim();
    if value == "0" {
        return Some(0.0);
    }
    value
        .strip_suffix("px")?
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

fn parse_css_percent(value: &str) -> Option<f64> {
    value
        .trim()
        .strip_suffix('%')?
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

pub(super) fn format_css_px(value: f64) -> String {
    format!("{}px", format_css_numeric_literal(value))
}

/// Matches Blink's `CSSNumericLiteralValue` serialization, which uses `%g`
/// with six significant digits for finite non-integer dimensions.
fn format_css_numeric_literal(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    if !value.is_finite() {
        return value.to_string();
    }

    // Formatting in scientific notation first gives us both the six-digit
    // rounding and the post-rounding exponent without reimplementing floating
    // point decimal conversion.
    let scientific = format!("{value:.5e}");
    let (mantissa, exponent) = scientific
        .rsplit_once('e')
        .expect("finite f64 scientific formatting must contain an exponent");
    let exponent = exponent
        .parse::<i32>()
        .expect("f64 scientific formatting must contain a decimal exponent");
    if (-4..6).contains(&exponent) {
        let fractional_digits = usize::try_from((5 - exponent).max(0)).unwrap_or(0);
        let mut serialized = format!("{value:.fractional_digits$}");
        trim_decimal_zeros(&mut serialized);
        return serialized;
    }

    let mut mantissa = mantissa.to_owned();
    trim_decimal_zeros(&mut mantissa);
    format!("{mantissa}e{exponent:+03}")
}

fn trim_decimal_zeros(serialized: &mut String) {
    if !serialized.contains('.') {
        return;
    }
    while serialized.ends_with('0') {
        serialized.pop();
    }
    if serialized.ends_with('.') {
        serialized.pop();
    }
}

fn format_non_negative_used_css_px(value: f64) -> String {
    if value.is_nan() || value.is_sign_negative() {
        return "0px".to_owned();
    }
    if value == f64::INFINITY {
        return format!("{}px", i64::MAX);
    }
    format_css_px(value)
}

fn resolve_computed_background_image(
    runtime: &JsContextHost,
    handle: DomHandle,
    value: &str,
) -> String {
    resolve_background_image_url(value, &style_base_url(runtime, handle))
}

fn resolve_background_image_url(value: &str, base_url: &url::Url) -> String {
    resolve_css_url_function(value, base_url)
}

pub(super) fn compress_box_shorthand_value(value: &str) -> String {
    box_shorthand_value_components(value)
        .and_then(|values| compress_box_components(&values))
        .unwrap_or_else(|| value.to_owned())
}

pub(super) fn compress_box_components(values: &[String]) -> Option<String> {
    match values {
        [start, end] if start == end => Some(start.clone()),
        [start, end] => Some(format!("{start} {end}")),
        [top, right, bottom, left] if top == right && top == bottom && top == left => {
            Some(top.clone())
        }
        [top, right, bottom, left] if top == bottom && right == left => {
            Some(format!("{top} {right}"))
        }
        [top, right, bottom, left] if right == left => Some(format!("{top} {right} {bottom}")),
        [top, right, bottom, left] => Some(format!("{top} {right} {bottom} {left}")),
        _ => None,
    }
}

fn normalize_computed_color(value: &str) -> String {
    let value = value.trim();
    if let Some((red, green, blue)) = system_color_rgb(value) {
        return format!("rgb({red}, {green}, {blue})");
    }
    if let Some((red, green, blue)) = css_named_color_rgb(value) {
        return format!("rgb({red}, {green}, {blue})");
    }
    if value.eq_ignore_ascii_case("currentcolor") {
        return "rgb(0, 0, 0)".to_owned();
    }
    if value.eq_ignore_ascii_case("transparent") {
        return "rgba(0, 0, 0, 0)".to_owned();
    }
    if let Some((red, green, blue)) = css_hex_color_rgb(value) {
        return format!("rgb({red}, {green}, {blue})");
    }
    value.to_owned()
}

pub(super) fn resolve_computed_color_property_value(
    runtime: &JsContextHost,
    handle: DomHandle,
    property: &str,
    value: &str,
    resolution: StyleResolutionContext<'_>,
) -> String {
    if value.eq_ignore_ascii_case("currentcolor") && property != "color" {
        return resolution.computed_property(runtime, handle, "color");
    }
    normalize_computed_color(value)
}

pub(super) fn normalize_computed_color_functions(
    value: &str,
    current_color: Option<&str>,
) -> String {
    top_level_comma_separated_component_values(value)
        .map(|layers| {
            layers
                .into_iter()
                .map(|layer| normalize_computed_color_function_layer(&layer, current_color))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_else(|| normalize_computed_color_function_layer(value, current_color))
}

fn normalize_computed_color_function_layer(value: &str, current_color: Option<&str>) -> String {
    let Some(components) = box_shorthand_value_components(value) else {
        return value.to_owned();
    };
    let mut color_component_index = None;
    let mut normalized = components
        .into_iter()
        .enumerate()
        .map(|(index, component)| {
            system_color_rgb(&component)
                .map(|(red, green, blue)| {
                    color_component_index.get_or_insert(index);
                    format!("rgb({red}, {green}, {blue})")
                })
                .or_else(|| {
                    component.eq_ignore_ascii_case("currentcolor").then(|| {
                        color_component_index.get_or_insert(index);
                        current_color.unwrap_or(&component).to_owned()
                    })
                })
                .unwrap_or(component)
        })
        .collect::<Vec<_>>();
    if let Some(index) = color_component_index
        && index > 0
        && index < normalized.len()
    {
        let color = normalized.remove(index);
        normalized.insert(0, color);
    }
    normalized.join(" ")
}

pub(super) fn css_hex_color_rgb(value: &str) -> Option<(u8, u8, u8)> {
    let hex = value.strip_prefix('#')?;
    if !hex.as_bytes().iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    match hex.len() {
        3 => {
            let mut chars = hex.chars();
            let red = chars.next()?.to_digit(16)? as u8;
            let green = chars.next()?.to_digit(16)? as u8;
            let blue = chars.next()?.to_digit(16)? as u8;
            Some((red * 17, green * 17, blue * 17))
        }
        6 => {
            let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some((red, green, blue))
        }
        _ => None,
    }
}

pub(super) fn css_named_color_rgb(value: &str) -> Option<(u8, u8, u8)> {
    Some(match value.to_ascii_lowercase().as_str() {
        "aliceblue" => (240, 248, 255),
        "antiquewhite" => (250, 235, 215),
        "aqua" => (0, 255, 255),
        "aquamarine" => (127, 255, 212),
        "azure" => (240, 255, 255),
        "beige" => (245, 245, 220),
        "bisque" => (255, 228, 196),
        "black" => (0, 0, 0),
        "blanchedalmond" => (255, 235, 205),
        "blue" => (0, 0, 255),
        "blueviolet" => (138, 43, 226),
        "brown" => (165, 42, 42),
        "burlywood" => (222, 184, 135),
        "cadetblue" => (95, 158, 160),
        "chartreuse" => (127, 255, 0),
        "chocolate" => (210, 105, 30),
        "coral" => (255, 127, 80),
        "cornflowerblue" => (100, 149, 237),
        "cornsilk" => (255, 248, 220),
        "crimson" => (220, 20, 60),
        "cyan" => (0, 255, 255),
        "darkblue" => (0, 0, 139),
        "darkcyan" => (0, 139, 139),
        "darkgoldenrod" => (184, 134, 11),
        "darkgray" | "darkgrey" => (169, 169, 169),
        "darkgreen" => (0, 100, 0),
        "darkkhaki" => (189, 183, 107),
        "darkmagenta" => (139, 0, 139),
        "darkolivegreen" => (85, 107, 47),
        "darkorange" => (255, 140, 0),
        "darkorchid" => (153, 50, 204),
        "darkred" => (139, 0, 0),
        "darksalmon" => (233, 150, 122),
        "darkseagreen" => (143, 188, 143),
        "darkslateblue" => (72, 61, 139),
        "darkslategray" | "darkslategrey" => (47, 79, 79),
        "darkturquoise" => (0, 206, 209),
        "darkviolet" => (148, 0, 211),
        "deeppink" => (255, 20, 147),
        "deepskyblue" => (0, 191, 255),
        "dimgray" | "dimgrey" => (105, 105, 105),
        "dodgerblue" => (30, 144, 255),
        "firebrick" => (178, 34, 34),
        "floralwhite" => (255, 250, 240),
        "forestgreen" => (34, 139, 34),
        "fuchsia" => (255, 0, 255),
        "gainsboro" => (220, 220, 220),
        "ghostwhite" => (248, 248, 255),
        "gold" => (255, 215, 0),
        "goldenrod" => (218, 165, 32),
        "gray" | "grey" => (128, 128, 128),
        "green" => (0, 128, 0),
        "greenyellow" => (173, 255, 47),
        "honeydew" => (240, 255, 240),
        "hotpink" => (255, 105, 180),
        "indianred" => (205, 92, 92),
        "indigo" => (75, 0, 130),
        "ivory" => (255, 255, 240),
        "khaki" => (240, 230, 140),
        "lavender" => (230, 230, 250),
        "lavenderblush" => (255, 240, 245),
        "lawngreen" => (124, 252, 0),
        "lemonchiffon" => (255, 250, 205),
        "lightblue" => (173, 216, 230),
        "lightcoral" => (240, 128, 128),
        "lightcyan" => (224, 255, 255),
        "lightgoldenrodyellow" => (250, 250, 210),
        "lightgray" | "lightgrey" => (211, 211, 211),
        "lightgreen" => (144, 238, 144),
        "lightpink" => (255, 182, 193),
        "lightsalmon" => (255, 160, 122),
        "lightseagreen" => (32, 178, 170),
        "lightskyblue" => (135, 206, 250),
        "lightslategray" | "lightslategrey" => (119, 136, 153),
        "lightsteelblue" => (176, 196, 222),
        "lightyellow" => (255, 255, 224),
        "lime" => (0, 255, 0),
        "limegreen" => (50, 205, 50),
        "linen" => (250, 240, 230),
        "magenta" => (255, 0, 255),
        "maroon" => (128, 0, 0),
        "mediumaquamarine" => (102, 205, 170),
        "mediumblue" => (0, 0, 205),
        "mediumorchid" => (186, 85, 211),
        "mediumpurple" => (147, 112, 219),
        "mediumseagreen" => (60, 179, 113),
        "mediumslateblue" => (123, 104, 238),
        "mediumspringgreen" => (0, 250, 154),
        "mediumturquoise" => (72, 209, 204),
        "mediumvioletred" => (199, 21, 133),
        "midnightblue" => (25, 25, 112),
        "mintcream" => (245, 255, 250),
        "mistyrose" => (255, 228, 225),
        "moccasin" => (255, 228, 181),
        "navajowhite" => (255, 222, 173),
        "navy" => (0, 0, 128),
        "oldlace" => (253, 245, 230),
        "olive" => (128, 128, 0),
        "olivedrab" => (107, 142, 35),
        "orange" => (255, 165, 0),
        "orangered" => (255, 69, 0),
        "orchid" => (218, 112, 214),
        "palegoldenrod" => (238, 232, 170),
        "palegreen" => (152, 251, 152),
        "paleturquoise" => (175, 238, 238),
        "palevioletred" => (219, 112, 147),
        "papayawhip" => (255, 239, 213),
        "peachpuff" => (255, 218, 185),
        "peru" => (205, 133, 63),
        "pink" => (255, 192, 203),
        "plum" => (221, 160, 221),
        "powderblue" => (176, 224, 230),
        "purple" => (128, 0, 128),
        "rebeccapurple" => (102, 51, 153),
        "red" => (255, 0, 0),
        "rosybrown" => (188, 143, 143),
        "royalblue" => (65, 105, 225),
        "saddlebrown" => (139, 69, 19),
        "salmon" => (250, 128, 114),
        "sandybrown" => (244, 164, 96),
        "seagreen" => (46, 139, 87),
        "seashell" => (255, 245, 238),
        "sienna" => (160, 82, 45),
        "silver" => (192, 192, 192),
        "skyblue" => (135, 206, 235),
        "slateblue" => (106, 90, 205),
        "slategray" | "slategrey" => (112, 128, 144),
        "snow" => (255, 250, 250),
        "springgreen" => (0, 255, 127),
        "steelblue" => (70, 130, 180),
        "tan" => (210, 180, 140),
        "teal" => (0, 128, 128),
        "thistle" => (216, 191, 216),
        "tomato" => (255, 99, 71),
        "turquoise" => (64, 224, 208),
        "violet" => (238, 130, 238),
        "wheat" => (245, 222, 179),
        "white" => (255, 255, 255),
        "whitesmoke" => (245, 245, 245),
        "yellow" => (255, 255, 0),
        "yellowgreen" => (154, 205, 50),
        _ => return None,
    })
}
