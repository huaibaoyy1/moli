use super::*;

pub(crate) fn canvas_context_fill_rect_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else {
        return;
    };
    #[cfg(feature = "canvas-tiny-skia")]
    if super::backend::enabled(scope, canvas) { super::backend::fill_rect(scope, &args, canvas); return; }
    let Some(rect) = normalized_rect(scope, &args, "CanvasRenderingContext2D.fillRect") else {
        return;
    };
    let fill_style = context_string_slot(scope, args.this(), CANVAS_CONTEXT_FILL_STYLE_SLOT)
        .unwrap_or_else(|| DEFAULT_FILL_STYLE.to_owned());
    let color = fill_style_rgba(&fill_style);
    let _ = with_canvas_like_pixels_mut(scope, canvas, |pixels, width, height| {
        paint_rect(pixels, width, height, rect, color);
    });
}

pub(crate) fn canvas_context_clear_rect_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else {
        return;
    };
    let Some(rect) = normalized_rect(scope, &args, "CanvasRenderingContext2D.clearRect") else {
        return;
    };
    let _ = with_canvas_like_pixels_mut(scope, canvas, |pixels, width, height| {
        paint_rect(pixels, width, height, rect, [0, 0, 0, 0]);
    });
}

pub(crate) fn canvas_context_rect_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "rect") {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasContextRectPathArgs>(scope, &args) else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| {
        state.rect(parsed.x, parsed.y, parsed.width, parsed.height);
    });
}

pub(crate) fn canvas_context_begin_path_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "beginPath") {
        return;
    }
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| state.begin_path());
}

pub(crate) fn canvas_context_close_path_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "closePath") {
        return;
    }
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| state.close_path());
}

pub(crate) fn canvas_context_move_to_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "moveTo") {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasContextMoveToArgs>(scope, &args) else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| state.move_to(parsed.x, parsed.y));
}

pub(crate) fn canvas_context_line_to_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "lineTo") {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasContextLineToArgs>(scope, &args) else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| state.line_to(parsed.x, parsed.y));
}

pub(crate) fn canvas_context_quadratic_curve_to_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "quadraticCurveTo") {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasContextQuadraticCurveToArgs>(scope, &args) else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| {
        state.quadratic_curve_to(parsed.cpx, parsed.cpy, parsed.x, parsed.y);
    });
}

pub(crate) fn canvas_context_bezier_curve_to_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "bezierCurveTo") {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasContextBezierCurveToArgs>(scope, &args) else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| {
        state.bezier_curve_to(
            parsed.cp1x,
            parsed.cp1y,
            parsed.cp2x,
            parsed.cp2y,
            parsed.x,
            parsed.y,
        );
    });
}

pub(crate) fn canvas_context_arc_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "arc") {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasContextArcArgs>(scope, &args) else {
        return;
    };
    if ![
        parsed.x,
        parsed.y,
        parsed.radius,
        parsed.start_angle,
        parsed.end_angle,
    ]
    .into_iter()
    .all(f64::is_finite)
    {
        return;
    }
    if parsed.radius < 0.0 {
        webidl::throw_dom_exception(scope, "IndexSizeError", &format!("The radius provided ({}) is negative.", parsed.radius));
        rv.set_undefined();
        return;
    }
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| {
        state.arc(
            parsed.x,
            parsed.y,
            parsed.radius,
            parsed.start_angle,
            parsed.end_angle,
            parsed.counterclockwise,
        );
    });
    rv.set_undefined();
}

pub(crate) fn canvas_context_arc_to_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "arcTo") {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasContextArcToArgs>(scope, &args) else {
        return;
    };
    if ![parsed.x1, parsed.y1, parsed.x2, parsed.y2, parsed.radius]
        .into_iter()
        .all(f64::is_finite)
    {
        return;
    }
    if parsed.radius < 0.0 {
        webidl::throw_dom_exception(scope, "IndexSizeError", &format!("The radius provided ({}) is negative.", parsed.radius));
        rv.set_undefined();
        return;
    }
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| {
        state.arc_to(parsed.x1, parsed.y1, parsed.x2, parsed.y2, parsed.radius);
    });
    rv.set_undefined();
}

pub(crate) fn canvas_context_ellipse_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "ellipse") {
        return;
    }
    let Some(parsed) = webidl::parse_args::<CanvasContextEllipseArgs>(scope, &args) else {
        return;
    };
    if ![
        parsed.x,
        parsed.y,
        parsed.radius_x,
        parsed.radius_y,
        parsed.rotation,
        parsed.start_angle,
        parsed.end_angle,
    ]
    .into_iter()
    .all(f64::is_finite)
    {
        return;
    }
    if parsed.radius_x < 0.0 || parsed.radius_y < 0.0 {
        let (label, radius) = if parsed.radius_x < 0.0 { ("major", parsed.radius_x) } else { ("minor", parsed.radius_y) };
        webidl::throw_dom_exception(scope, "IndexSizeError", &format!("The {label}-axis radius provided ({radius}) is negative."));
        rv.set_undefined();
        return;
    }
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| {
        state.ellipse(
            parsed.x,
            parsed.y,
            parsed.radius_x,
            parsed.radius_y,
            parsed.rotation,
            parsed.start_angle,
            parsed.end_angle,
            parsed.counterclockwise,
        );
    });
    rv.set_undefined();
}

pub(crate) fn canvas_context_translate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "translate") {
        return;
    }
    let prefix = "CanvasRenderingContext2D.translate";
    let Some(x) = canvas_required_unrestricted_double_arg(scope, &args, 0, prefix) else {
        return;
    };
    let Some(y) = canvas_required_unrestricted_double_arg(scope, &args, 1, prefix) else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| state.translate(x, y));
}

pub(crate) fn canvas_context_scale_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "scale") {
        return;
    }
    let prefix = "CanvasRenderingContext2D.scale";
    let Some(x) = canvas_required_unrestricted_double_arg(scope, &args, 0, prefix) else {
        return;
    };
    let Some(y) = canvas_required_unrestricted_double_arg(scope, &args, 1, prefix) else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| state.scale(x, y));
}

pub(crate) fn canvas_context_rotate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "rotate") {
        return;
    }
    let prefix = "CanvasRenderingContext2D.rotate";
    let Some(angle) = canvas_required_unrestricted_double_arg(scope, &args, 0, prefix) else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| state.rotate(angle));
}

pub(crate) fn canvas_context_transform_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "transform") {
        return;
    }
    let Some([a, b, c, d, e, f]) =
        super::transform::transform_arguments(scope, &args, "CanvasRenderingContext2D.transform")
    else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| {
        state.concatenate_transform(a, b, c, d, e, f);
    });
}

pub(crate) fn canvas_context_set_transform_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "setTransform") {
        return;
    }
    let Some([a, b, c, d, e, f]) = super::transform::set_transform_arguments(scope, &args) else {
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| {
        state.set_transform(a, b, c, d, e, f);
    });
}

pub(crate) fn canvas_context_reset_transform_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "resetTransform") {
        return;
    }
    let path_state = canvas_path_state(scope, args.this());
    with_path_state(&path_state, |state| state.reset_transform());
}

pub(crate) fn canvas_context_fill_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "fill") {
        return;
    }
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else {
        return;
    };
    let Some(state) = super::extended::drawing_path(scope, &args, "fill", true) else { return; };
    let path_state = std::cell::RefCell::new(state);
    let fragment = with_path_state(&path_state, |state| {
        if state.is_empty() || state.inverse_transform().is_none() {
            return None;
        }
        Some(PaintFragment::Fill {
            shape: PaintShape::Path(state.paint_path()),
            brush: PaintBrush::Solid(context_fill_color(scope, args.this())),
            transform: PaintTransform2D::IDENTITY,
        })
    });
    if let Some(fragment) = fragment {
        rasterize_canvas_fragment(scope, canvas, args.this(), fragment);
    }
    rv.set_undefined();
}

pub(crate) fn canvas_context_stroke_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "stroke") {
        return;
    }
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else {
        return;
    };
    let Some(state) = super::extended::drawing_path(scope, &args, "stroke", false) else { return; };
    let path_state = std::cell::RefCell::new(state);
    let fragment = with_path_state(&path_state, |state| {
        if state.is_empty() {
            return None;
        }
        Some(PaintFragment::Stroke(context_stroke(
            scope,
            args.this(),
            state.stroke_path()?,
            state.transform(),
        )))
    });
    if let Some(fragment) = fragment {
        rasterize_canvas_fragment(scope, canvas, args.this(), fragment);
    }
    rv.set_undefined();
}

pub(crate) fn canvas_context_stroke_rect_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "strokeRect") {
        return;
    }
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else {
        return;
    };
    let prefix = "CanvasRenderingContext2D.strokeRect";
    let Some(x) = canvas_required_unrestricted_double_arg(scope, &args, 0, prefix) else {
        rv.set_undefined();
        return;
    };
    let Some(y) = canvas_required_unrestricted_double_arg(scope, &args, 1, prefix) else {
        rv.set_undefined();
        return;
    };
    let Some(width) = canvas_required_unrestricted_double_arg(scope, &args, 2, prefix) else {
        rv.set_undefined();
        return;
    };
    let Some(height) = canvas_required_unrestricted_double_arg(scope, &args, 3, prefix) else {
        rv.set_undefined();
        return;
    };
    let path_state = canvas_path_state(scope, args.this());
    // strokeRect must not alter the current default path.
    let path = with_path_state(&path_state, |state| {
        let mut rect_path = super::path::Canvas2dPathState::default();
        rect_path.rect(x, y, width, height);
        state.inverse_transform()?;
        Some((rect_path.paint_path(), state.transform()))
    });
    let Some((path, transform)) = path else {
        return;
    };
    let stroke = context_stroke(scope, args.this(), path, transform);
    rasterize_canvas_fragment(scope, canvas, args.this(), PaintFragment::Stroke(stroke));
    rv.set_undefined();
}

pub(crate) fn canvas_context_line_width_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "lineWidth getter") {
        return;
    }
    let value = context_number_slot(scope, args.this(), CANVAS_CONTEXT_LINE_WIDTH_SLOT)
        .unwrap_or(DEFAULT_LINE_WIDTH);
    rv.set(v8::Number::new(scope, value).into());
}

pub(crate) fn canvas_context_line_width_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "lineWidth setter") {
        return;
    }
    canvas_context_positive_number_assign(
        scope,
        args.this(),
        args.get(0),
        CANVAS_CONTEXT_LINE_WIDTH_SLOT,
    );
    rv.set_undefined();
}

pub(crate) fn canvas_context_miter_limit_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "miterLimit getter") {
        return;
    }
    let value = context_number_slot(scope, args.this(), CANVAS_CONTEXT_MITER_LIMIT_SLOT)
        .unwrap_or(DEFAULT_MITER_LIMIT);
    rv.set(v8::Number::new(scope, value).into());
}

pub(crate) fn canvas_context_miter_limit_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "miterLimit setter") {
        return;
    }
    canvas_context_positive_number_assign(
        scope,
        args.this(),
        args.get(0),
        CANVAS_CONTEXT_MITER_LIMIT_SLOT,
    );
    rv.set_undefined();
}

pub(crate) fn canvas_context_line_dash_offset_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "lineDashOffset getter") {
        return;
    }
    let value = context_number_slot(scope, args.this(), CANVAS_CONTEXT_LINE_DASH_OFFSET_SLOT)
        .unwrap_or(DEFAULT_LINE_DASH_OFFSET);
    rv.set(v8::Number::new(scope, value).into());
}

pub(crate) fn canvas_context_line_dash_offset_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "lineDashOffset setter") {
        return;
    }
    // A non-finite value is ignored per the canvas setter semantics.
    let value = webidl::convert::<webidl::UnrestrictedDouble>(
        scope,
        args.get(0),
        webidl::Context::member("CanvasRenderingContext2D", "lineDashOffset"),
    );
    if let Ok(value) = value {
        let value = f64::from(value);
        if value.is_finite() {
            set_context_number_slot(
                scope,
                args.this(),
                CANVAS_CONTEXT_LINE_DASH_OFFSET_SLOT,
                value,
            );
        }
    }
    rv.set_undefined();
}

pub(crate) fn canvas_context_line_cap_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "lineCap getter") {
        return;
    }
    let value = context_string_slot(scope, args.this(), CANVAS_CONTEXT_LINE_CAP_SLOT)
        .unwrap_or_else(|| DEFAULT_LINE_CAP.to_owned());
    rv.set(
        v8_string(scope, &value)
            .unwrap_or_else(|| v8::String::empty(scope))
            .into(),
    );
}

pub(crate) fn canvas_context_line_cap_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "lineCap setter") {
        return;
    }
    canvas_context_enum_string_assign(
        scope,
        args.this(),
        args.get(0),
        CANVAS_CONTEXT_LINE_CAP_SLOT,
        &["butt", "round", "square"],
    );
    rv.set_undefined();
}

pub(crate) fn canvas_context_line_join_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "lineJoin getter") {
        return;
    }
    let value = context_string_slot(scope, args.this(), CANVAS_CONTEXT_LINE_JOIN_SLOT)
        .unwrap_or_else(|| DEFAULT_LINE_JOIN.to_owned());
    rv.set(
        v8_string(scope, &value)
            .unwrap_or_else(|| v8::String::empty(scope))
            .into(),
    );
}

pub(crate) fn canvas_context_line_join_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "lineJoin setter") {
        return;
    }
    canvas_context_enum_string_assign(
        scope,
        args.this(),
        args.get(0),
        CANVAS_CONTEXT_LINE_JOIN_SLOT,
        &["miter", "round", "bevel"],
    );
    rv.set_undefined();
}

pub(crate) fn canvas_context_stroke_style_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "strokeStyle getter") {
        return;
    }
    if let Some(value) = super::extended::style_object(scope, args.this(), CANVAS_CONTEXT_STROKE_STYLE_SLOT) { rv.set(value); return; }
    let value = context_string_slot(scope, args.this(), CANVAS_CONTEXT_STROKE_STYLE_SLOT)
        .unwrap_or_else(|| DEFAULT_STROKE_STYLE.to_owned());
    rv.set(
        v8_string(scope, &value)
            .unwrap_or_else(|| v8::String::empty(scope))
            .into(),
    );
}

pub(crate) fn canvas_context_stroke_style_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "strokeStyle setter") {
        return;
    }
    if super::extended::assign_style_object(scope, args.this(), args.get(0), CANVAS_CONTEXT_STROKE_STYLE_SLOT) { return; }
    let Some(raw) = canvas_context_dom_string_value(
        scope,
        args.get(0),
        "CanvasRenderingContext2D",
        "strokeStyle",
    ) else {
        rv.set_undefined();
        return;
    };
    let Some(canonical) = canonical_canvas_fill_style(&raw) else {
        rv.set_undefined();
        return;
    };
    super::extended::clear_style_object(scope, args.this(), CANVAS_CONTEXT_STROKE_STYLE_SLOT);
    set_context_string_slot(
        scope,
        args.this(),
        CANVAS_CONTEXT_STROKE_STYLE_SLOT,
        &canonical,
    );
    rv.set_undefined();
}

fn canvas_context_positive_number_assign<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
    slot: &'static str,
) {
    let value = webidl::convert::<webidl::UnrestrictedDouble>(
        scope,
        value,
        webidl::Context::member("CanvasRenderingContext2D", slot),
    );
    if let Ok(value) = value {
        let value = f64::from(value);
        if value.is_finite() && value > 0.0 {
            set_context_number_slot(scope, holder, slot, value);
        }
    }
}

fn canvas_context_enum_string_assign<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
    slot: &'static str,
    accepted: &[&'static str],
) {
    let Some(string) =
        canvas_context_dom_string_value(scope, value, "CanvasRenderingContext2D", slot)
    else {
        return;
    };
    if accepted.contains(&string.as_str()) {
        set_context_string_slot(scope, holder, slot, &string);
    }
}

fn with_path_state<T>(
    state: &std::cell::RefCell<super::path::Canvas2dPathState>,
    update: impl FnOnce(&mut super::path::Canvas2dPathState) -> T,
) -> T {
    update(&mut state.borrow_mut())
}

pub(super) fn context_fill_color<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
) -> PaintColor {
    let fill_style = context_string_slot(scope, context, CANVAS_CONTEXT_FILL_STYLE_SLOT)
        .unwrap_or_else(|| DEFAULT_FILL_STYLE.to_owned());
    color_with_global_alpha(
        fill_style_rgba(&fill_style),
        context_global_alpha(scope, context),
    )
}

fn context_global_alpha<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
) -> f64 {
    context_number_slot(scope, context, CANVAS_CONTEXT_GLOBAL_ALPHA_SLOT)
        .unwrap_or(DEFAULT_GLOBAL_ALPHA)
}

fn color_with_global_alpha(rgba: [u8; 4], global_alpha: f64) -> PaintColor {
    let alpha = (f64::from(rgba[3]) / 255.0 * global_alpha).clamp(0.0, 1.0) as f32;
    PaintColor::new(
        f64::from(rgba[0]) as f32 / 255.0,
        f64::from(rgba[1]) as f32 / 255.0,
        f64::from(rgba[2]) as f32 / 255.0,
        alpha,
    )
}

fn context_stroke<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    path: moli_layout::PaintPath,
    transform: PaintTransform2D,
) -> PaintStroke {
    let stroke_style = context_string_slot(scope, context, CANVAS_CONTEXT_STROKE_STYLE_SLOT)
        .unwrap_or_else(|| DEFAULT_STROKE_STYLE.to_owned());
    let join = match context_string_slot(scope, context, CANVAS_CONTEXT_LINE_JOIN_SLOT).as_deref() {
        Some("round") => PaintLineJoin::Round,
        Some("bevel") => PaintLineJoin::Bevel,
        _ => PaintLineJoin::Miter,
    };
    let cap = match context_string_slot(scope, context, CANVAS_CONTEXT_LINE_CAP_SLOT).as_deref() {
        Some("round") => PaintLineCap::Round,
        Some("square") => PaintLineCap::Square,
        _ => PaintLineCap::Butt,
    };
    PaintStroke {
        path,
        color: color_with_global_alpha(
            fill_style_rgba(&stroke_style),
            context_global_alpha(scope, context),
        ),
        width: context_number_slot(scope, context, CANVAS_CONTEXT_LINE_WIDTH_SLOT)
            .unwrap_or(DEFAULT_LINE_WIDTH) as f32,
        join,
        start_cap: cap,
        end_cap: cap,
        miter_limit: context_number_slot(scope, context, CANVAS_CONTEXT_MITER_LIMIT_SLOT)
            .unwrap_or(DEFAULT_MITER_LIMIT) as f32,
        dash_pattern: context_line_dash(scope, context),
        dash_offset: context_number_slot(scope, context, CANVAS_CONTEXT_LINE_DASH_OFFSET_SLOT)
            .unwrap_or(DEFAULT_LINE_DASH_OFFSET) as f32,
        transform,
    }
}

fn context_line_dash<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
) -> Vec<f32> {
    let Some(array) = get_private_value(scope, context, CANVAS_CONTEXT_LINE_DASH_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
    else {
        return Vec::new();
    };
    (0..array.length())
        .filter_map(|index| array.get_index(scope, index))
        .filter_map(|value| value.number_value(scope))
        .map(|value| value as f32)
        .collect()
}

fn rasterize_canvas_fragment<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    canvas: v8::Local<'s, v8::Object>,
    _context: v8::Local<'s, v8::Object>,
    fragment: PaintFragment,
) {
    #[cfg(feature = "canvas-tiny-skia")]
    if super::backend::render(scope, canvas, _context, &fragment) { return; }
    let _ = with_canvas_like_pixels_mut(scope, canvas, |pixels, width, height| {
        if width == 0 || height == 0 {
            return;
        }
        let mut snapshot = PaintSnapshot::new(
            PaintViewport::new(width, height, 1.0),
            PaintColor::new(0.0, 0.0, 0.0, 0.0),
        );
        snapshot.push_fragment(fragment);
        if let Ok(raster) = moli_paint::raster_snapshot(&snapshot)
            && raster.width == width
            && raster.height == height
        {
            composite_rgba8_over(pixels, &raster.rgba);
        }
    });
}

/// Composites straight-alpha RGBA8 source and destination using source-over.
fn composite_rgba8_over(destination: &mut [u8], source: &[u8]) {
    for (dst, src) in destination.chunks_exact_mut(4).zip(source.chunks_exact(4)) {
        let src_alpha = u32::from(src[3]);
        if src_alpha == 0 {
            continue;
        }
        let dst_alpha = u32::from(dst[3]);
        if src_alpha == 255 {
            dst.copy_from_slice(src);
            continue;
        }
        let out_alpha = src_alpha + dst_alpha * (255 - src_alpha) / 255;
        if out_alpha == 0 {
            dst.copy_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        for channel in 0..3 {
            let src_premultiplied = (u32::from(src[channel]) * src_alpha + 127) / 255;
            let dst_premultiplied = u32::from(dst[channel]) * dst_alpha / 255;
            let out_premultiplied = src_premultiplied + dst_premultiplied * (255 - src_alpha) / 255;
            dst[channel] = ((out_premultiplied * 255 + out_alpha / 2) / out_alpha) as u8;
        }
        dst[3] = out_alpha as u8;
    }
}

