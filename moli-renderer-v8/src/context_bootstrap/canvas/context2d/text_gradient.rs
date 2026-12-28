use super::*;

pub(crate) fn canvas_context_fill_text_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else {
        return;
    };
    let Some(parsed) = webidl::parse_args::<CanvasContextFillTextArgs>(scope, &args) else {
        return;
    };
    if let Some(value) = v8::String::new(scope, &super::super::profile::encode_component(&parsed.text)) {
        set_private_value(
            scope,
            args.this(),
            CANVAS_CONTEXT_FILL_TEXT_SLOT,
            value.into(),
        );
    }
    draw_canvas_context_text(scope, args.this(), canvas, &parsed.text, parsed.x, parsed.y);
}

pub(crate) fn canvas_context_stroke_text_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else {
        return;
    };
    let Some(parsed) = webidl::parse_args::<CanvasContextStrokeTextArgs>(scope, &args) else {
        return;
    };
    draw_canvas_context_text(scope, args.this(), canvas, &parsed.text, parsed.x, parsed.y);
}

fn draw_canvas_context_text<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    canvas: v8::Local<'s, v8::Object>,
    text: &str,
    x: f64,
    y: f64,
) {
    if !crate::page_rendering::for_object(scope,canvas).fonts { return; }
    let fill_style = context_string_slot(scope, context, CANVAS_CONTEXT_FILL_STYLE_SLOT)
        .unwrap_or_else(|| DEFAULT_FILL_STYLE.to_owned());
    let font = context_string_slot(scope, context, CANVAS_CONTEXT_FONT_SLOT)
        .unwrap_or_else(|| DEFAULT_FONT.to_owned());
    let color = fill_style_rgba(&fill_style);
    let _ = with_canvas_like_pixels_mut(scope, canvas, |pixels, width, height| {
        draw_text(pixels, width, height, text, x, y, &font, color);
    });
}

pub(crate) fn canvas_context_draw_image_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else {
        return;
    };
    if matches!(args.length(), 4 | 6..=8) {
        crate::util::throw_type_error(scope, "Overload resolution failed.");
        return;
    }
    let Some(image) = super::extended::pattern_source(scope, args.get(0)) else {
        crate::util::throw_type_error(scope, super::extended::IMAGE_SOURCE_TYPE_ERROR);
        return;
    };
    let Some(numbers) = draw_image_numbers(scope, &args) else { return; };
    if !super::extended::image_source_usable(scope, args.get(0), image) { return; }
    let Ok(source) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        return;
    };
    let Some((source_pixels, source_width, source_height)) =
        html_image_pixels_copy(scope, source).or_else(|| super::super::image_bitmap::image_bitmap_pixels_copy(scope, source)).or_else(|| canvas_like_pixels_copy(scope, source))
    else {
        return;
    };
    let Some(blit) =
        draw_image_blit(&numbers, source_width as f64, source_height as f64)
    else {
        return;
    };

    let filter = if context_bool_slot(
        scope,
        args.this(),
        CANVAS_CONTEXT_IMAGE_SMOOTHING_ENABLED_SLOT,
    )
    .unwrap_or(true)
    {
        ScaleFilter::Bilinear
    } else {
        ScaleFilter::Nearest
    };
    let _ = with_canvas_like_pixels_mut(scope, canvas, |pixels, width, height| {
        blit_draw_image_filtered(
            pixels,
            width,
            height,
            &source_pixels,
            source_width,
            source_height,
            blit,
            filter,
        );
    });
}

fn html_image_pixels_copy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: v8::Local<'s, v8::Object>,
) -> Option<(Vec<u8>, u32, u32)> {
    if crate::canvas_backend::profile_only(scope, source) { return None; }
    let src = native_html_image_data_src(scope, source)?;
    data_image_rgba8_pixels(&src)
}

fn native_html_image_data_src<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: v8::Local<'s, v8::Object>,
) -> Option<String> {
    let (runtime_ptr, handle) =
        crate::native_bridge::node_runtime_and_handle_from_object(scope, source).ok()?;
    let runtime = unsafe { &*runtime_ptr };
    image_selected_source(runtime, handle)
}

pub(crate) fn canvas_context_noop_callback(
    _scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
}

pub(crate) fn canvas_context_set_line_dash_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if canvas_owner_from_context(scope, args.this()).is_none() {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    }
    let sequence = match webidl::argument::<webidl::Sequence<webidl::UnrestrictedDouble>>(
        scope,
        &args,
        0,
        webidl::Context::argument("CanvasRenderingContext2D.setLineDash", 1),
    ) {
        Ok(sequence) => sequence,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let mut segments = sequence
        .0
        .into_iter()
        .map(|segment| segment.0)
        .collect::<Vec<_>>();
    if segments
        .iter()
        .any(|segment| !segment.is_finite() || *segment < 0.0)
    {
        return;
    }
    if segments.len() % 2 == 1 {
        let repeated = segments.clone();
        segments.extend(repeated);
    }
    let values = segments
        .into_iter()
        .map(|segment| v8::Number::new(scope, segment).into())
        .collect::<Vec<_>>();
    let line_dash = v8::Array::new_with_elements(scope, &values);
    set_private_value(
        scope,
        args.this(),
        CANVAS_CONTEXT_LINE_DASH_SLOT,
        line_dash.into(),
    );
}

pub(crate) fn canvas_context_get_line_dash_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if canvas_owner_from_context(scope, args.this()).is_none() {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    }
    let Some(line_dash) = get_private_value(scope, args.this(), CANVAS_CONTEXT_LINE_DASH_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
    else {
        rv.set(v8::Array::new(scope, 0).into());
        return;
    };
    let values = (0..line_dash.length())
        .filter_map(|index| line_dash.get_index(scope, index))
        .collect::<Vec<_>>();
    rv.set(v8::Array::new_with_elements(scope, &values).into());
}

pub(crate) fn canvas_context_create_linear_gradient_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "createLinearGradient") { return; }
    let prefix = "CanvasRenderingContext2D.createLinearGradient";
    let Some(x0) = canvas_required_unrestricted_double_arg(scope, &args, 0, prefix) else {
        return;
    };
    let Some(y0) = canvas_required_unrestricted_double_arg(scope, &args, 1, prefix) else {
        return;
    };
    let Some(x1) = canvas_required_unrestricted_double_arg(scope, &args, 2, prefix) else {
        return;
    };
    let Some(y1) = canvas_required_unrestricted_double_arg(scope, &args, 3, prefix) else {
        return;
    };
    if !x0.is_finite() || !y0.is_finite() || !x1.is_finite() || !y1.is_finite() {
        super::non_finite_error(scope, args.this(), prefix);
        return;
    }

    let Some(gradient) = super::super::objects::build_canvas_gradient_object(scope) else {
        throw_type_error(scope, "Failed to create CanvasGradient");
        return;
    };
    #[cfg(feature = "canvas-tiny-skia")]
    super::gradient::init(scope, args.this(), gradient, [x0, y0, x1, y1]);
    rv.set(gradient.into());
}

pub(crate) fn canvas_context_create_radial_gradient_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "createRadialGradient") || !super::extended::enough_arguments(scope, &args, "createRadialGradient", 6) { return; }
    let prefix = "CanvasRenderingContext2D.createRadialGradient";
    let mut values = [0.0; 6];
    for (index, value) in values.iter_mut().enumerate() {
        let Some(parsed) =
            canvas_required_unrestricted_double_arg(scope, &args, index as i32, prefix)
        else {
            return;
        };
        *value = parsed;
    }
    if values.iter().any(|value| !value.is_finite()) {
        super::non_finite_error(scope, args.this(), prefix);
        return;
    }
    if let Some(name) = [(values[2], "r0"), (values[5], "r1")].into_iter().find(|(radius, _)| *radius < 0.0).map(|(_, name)| name) {
        webidl::throw_dom_exception(scope, "IndexSizeError", &format!("The {name} provided is less than 0."));
        return;
    }
    let Some(gradient) = super::super::objects::build_canvas_gradient_object(scope) else {
        throw_type_error(scope, "Failed to create CanvasGradient");
        return;
    };
    rv.set(gradient.into());
}

/// 校验圆锥渐变坐标并创建带原生品牌的 CanvasGradient。
///
/// 参数为当前 V8 作用域、回调参数和返回槽；合法 context 返回带品牌 gradient，WebIDL 或非有限坐标错误会抛出，创建失败时不设置返回值。此回调建立对象身份，颜色停止点绘制不由它处理。
pub(crate) fn canvas_context_create_conic_gradient_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "createConicGradient") || !super::extended::enough_arguments(scope, &args, "createConicGradient", 3) { return; }
    let prefix = "CanvasRenderingContext2D.createConicGradient";
    let mut values = [0.0; 3];
    for (index, value) in values.iter_mut().enumerate() {
        let Some(parsed) = canvas_required_unrestricted_double_arg(scope, &args, index as i32, prefix) else {
            return;
        };
        *value = parsed;
    }
    if values.iter().any(|value| !value.is_finite()) {
        super::non_finite_error(scope, args.this(), prefix);
        return;
    }
    let Some(gradient) = super::super::objects::build_canvas_gradient_object(scope) else {
        throw_type_error(scope, "Failed to create CanvasGradient");
        return;
    };
    rv.set(gradient.into());
}

pub(crate) fn canvas_gradient_add_color_stop_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::CanvasGradient::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasGradientAddColorStopArgs>(scope, &args) else {
        return;
    };
    if !(0.0..=1.0).contains(&parsed.offset) {
        webidl::throw_dom_exception(scope, "IndexSizeError", &format!("The provided value ({}) is outside the range (0.0, 1.0).", parsed.offset));
        return;
    }
    if canonical_canvas_fill_style(&parsed._color).is_none() {
        webidl::throw_dom_exception(scope, "SyntaxError", &format!("The value provided ('{}') could not be parsed as a color.", parsed._color));
        return;
    }
    #[cfg(feature = "canvas-tiny-skia")]
    super::gradient::add(scope, args.this(), parsed.offset, &parsed._color);
    rv.set_undefined();
}

pub(crate) fn canvas_context_measure_text_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "measureText") {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasContextMeasureTextArgs>(scope, &args) else {
        return;
    };
    let font = context_string_slot(scope, args.this(), CANVAS_CONTEXT_FONT_SLOT)
        .unwrap_or_else(|| DEFAULT_FONT.to_owned());
    let profile = profile_text_metrics(scope, args.this(), &parsed.text);
    let profile_only = canvas_owner_from_context(scope, args.this()).is_some_and(|canvas|crate::canvas_backend::profile_only(scope, canvas)||!crate::page_rendering::for_object(scope,canvas).fonts);
    let declaration = CanvasTextMetricsDeclaration {
        width: profile.as_ref().and_then(|v| v.width).unwrap_or_else(|| if profile_only { 0.0 } else { measure_text_width(&parsed.text, &font) }),
        actual_bounding_box_left: profile.as_ref().and_then(|v| v.actual_left).unwrap_or(0.0),
        actual_bounding_box_right: profile.as_ref().and_then(|v| v.actual_right).unwrap_or_else(|| if profile_only { 0.0 } else { measure_text_width(&parsed.text, &font) }),
        font_bounding_box_ascent: profile.as_ref().and_then(|v| v.font_ascent).unwrap_or_else(|| if profile_only { 0.0 } else { text_metrics_font_size(&font) * 0.8 }),
        font_bounding_box_descent: profile.as_ref().and_then(|v| v.font_descent).unwrap_or_else(|| if profile_only { 0.0 } else { text_metrics_font_size(&font) * 0.2 }),
        actual_bounding_box_ascent: profile.as_ref().map_or_else(|| {
                if profile_only || parsed.text.is_empty() {
                    0.0
                } else {
                    text_metrics_font_size(&font) * 0.7
                }
            }, |v| v.actual_ascent.unwrap_or(0.0)),
        actual_bounding_box_descent: profile.as_ref().map_or_else(|| {
                if profile_only || parsed.text.is_empty() {
                    0.0
                } else {
                    text_metrics_font_size(&font) * 0.2
                }
            }, |v| v.actual_descent.unwrap_or(0.0)),
    };
    let relevant_context = canvas_context_relevant_context(scope, args.this())
        .unwrap_or_else(|| scope.get_current_context());
    let target_scope = &mut v8::ContextScope::new(scope, relevant_context);
    let Ok(metrics) = declaration.bind(target_scope) else {
        return;
    };
    rv.set(metrics.into());
}

struct ProfileTextMetrics {
    width: Option<f64>,
    actual_ascent: Option<f64>,
    actual_descent: Option<f64>,
    actual_left: Option<f64>,
    actual_right: Option<f64>,
    font_ascent: Option<f64>,
    font_descent: Option<f64>,
}

/// 从当前选中 cap 读取一条 Canvas/OffscreenCanvas TextMetrics 记录。
///
/// 参数为当前作用域、context 和测量文本；返回匹配字体/文本记录中存在的数值成员，缺失成员保留为空供回调回退。函数借用已解析 profile，不转换整个表到 V8。
fn profile_text_metrics<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    text: &str,
) -> Option<ProfileTextMetrics> {
    let key = canvas_owner_from_context(scope, context)
        .filter(|canvas| web_api_interfaces::OffscreenCanvas::is_instance(scope, *canvas))
        .map(|_| "ofcanvasText")
        .unwrap_or("canvasText");
    let profile = crate::fingerprint_profile::for_object(scope, context)?;
    let table = profile.cap_value("canvas", key)?;
    let text = super::super::profile::encode_component(text);
    let metrics = super::extended::font_keys(scope, context).into_iter().find_map(|font| table.get(format!("{font}{text}"))?.as_object())?;
    Some(ProfileTextMetrics {
        width: metrics.get("width").and_then(serde_json::Value::as_f64),
        actual_ascent: metrics.get("abba").and_then(serde_json::Value::as_f64),
        actual_descent: metrics.get("abbd").and_then(serde_json::Value::as_f64),
        actual_left: metrics.get("abbl").and_then(serde_json::Value::as_f64),
        actual_right: metrics.get("abbr").and_then(serde_json::Value::as_f64),
        font_ascent: metrics.get("fbba").and_then(serde_json::Value::as_f64),
        font_descent: metrics.get("fbbd").and_then(serde_json::Value::as_f64),
    })
}

/// 从 CSS 字体字符串提取像素字号；当前绘制后端使用固定 8x8 字形，缺省字号保持 10px。
fn text_metrics_font_size(font: &str) -> f64 {
    font.split_whitespace()
        .find_map(|part| part.strip_suffix("px"))
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(10.0)
}

fn canvas_context_relevant_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Context>> {
    canvas_owner_from_context(scope, context)
        .and_then(|canvas| {
            crate::context_bootstrap::shared::node_owner_document_or_self(scope, canvas)
        })
        .and_then(|document| crate::native_bridge::node_relevant_context(scope, document))
        .or_else(|| context.get_creation_context(scope))
}

