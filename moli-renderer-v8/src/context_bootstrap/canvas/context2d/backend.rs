//! tiny-skia专属适配；原绘制与页面截图不调用本模块。
use super::*;
use moli_canvas_tiny as tiny;

/// 判断对象创建Realm的后端；scope/object为合法Canvas对象，返回是否tiny-skia，无错误；跨Realm不读取调用者选择。
pub(super) fn enabled(scope: &mut v8::PinScope<'_, '_>, object: v8::Local<'_, v8::Object>) -> bool {
    crate::canvas_backend::for_object(scope, object) == moli_browser_profile::CanvasBackend::TinySkia
}

/// 转换已有几何并绘入Canvas；scope/canvas/context/fragment为创建者及绘制数据，返回是否已由tiny处理；失败抛错，不回退原引擎或保留像素副本。
pub(super) fn render<'s>(scope: &mut v8::PinScope<'s, '_>, canvas: v8::Local<'s, v8::Object>, context: v8::Local<'s, v8::Object>, fragment: &PaintFragment) -> bool {
    if !enabled(scope, canvas) { return false; }
    let result = prepare(scope, context, fragment).and_then(|command| {
        let Some((path, paint, stroke, transform)) = command else { return Ok(()); };
        let mut result = Ok(());
        if !with_canvas_like_pixels_mut(scope, canvas, |pixels, width, height| {
            if width != 0 && height != 0 { result = tiny::draw(pixels, width, height, &path, &paint, stroke.as_ref(), transform); }
        }) { return Err("cannot update Canvas backing store"); }
        result
    });
    if let Err(error) = result { webidl::throw_dom_exception(scope, "NotSupportedError", error); }
    true
}

type Command = (tiny::Path, tiny::Paint<'static>, Option<tiny::Stroke>, tiny::Transform);

/// 准备后端命令；scope/context/fragment为所属context与原生几何，返回可绘命令或空路径，未知命令报错；不改画布。
fn prepare<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, fragment: &PaintFragment) -> Result<Option<Command>, &'static str> {
    let (path, color, stroke, transform, slot) = match fragment {
        PaintFragment::Fill { shape: PaintShape::Path(path), brush: PaintBrush::Solid(color), transform } => (path, *color, None, *transform, CANVAS_CONTEXT_FILL_STYLE_SLOT),
        PaintFragment::Stroke(stroke) => (&stroke.path, stroke.color, Some(stroke), stroke.transform, CANVAS_CONTEXT_STROKE_STYLE_SLOT),
        _ => return Err("unsupported tiny-skia Canvas command"),
    };
    let mut builder = tiny::PathBuilder::new();
    for element in &path.elements {
        match *element {
            moli_layout::PaintPathElement::MoveTo(p) => builder.move_to(p.x, p.y),
            moli_layout::PaintPathElement::LineTo(p) => builder.line_to(p.x, p.y),
            moli_layout::PaintPathElement::QuadTo(c, p) => builder.quad_to(c.x, c.y, p.x, p.y),
            moli_layout::PaintPathElement::CubicTo(a, b, p) => builder.cubic_to(a.x, a.y, b.x, b.y, p.x, p.y),
            moli_layout::PaintPathElement::Close => builder.close(),
        }
    }
    let Some(path) = builder.finish() else { return Ok(None); };
    let [a, b, c, d, e, f] = transform.coefficients.map(|v| v as f32);
    let transform = tiny::Transform::from_row(a, b, c, d, e, f);
    if !transform.is_finite() { return Ok(None); }
    let mut paint = tiny::Paint::default();
    paint.set_color(tiny::Color::from_rgba(color.red, color.green, color.blue, color.alpha).unwrap_or(tiny::Color::TRANSPARENT));
    if let Some(shader) = super::gradient::shader(scope, context, slot, transform)? { paint.shader = shader; }
    let stroke = stroke.map(|s| tiny::Stroke {
        width: s.width, miter_limit: s.miter_limit,
        line_cap: match s.start_cap { PaintLineCap::Butt => tiny::LineCap::Butt, PaintLineCap::Round => tiny::LineCap::Round, PaintLineCap::Square => tiny::LineCap::Square },
        line_join: match s.join { PaintLineJoin::Miter => tiny::LineJoin::Miter, PaintLineJoin::Round => tiny::LineJoin::Round, PaintLineJoin::Bevel => tiny::LineJoin::Bevel },
        dash: tiny::StrokeDash::new(s.dash_pattern.clone(), s.dash_offset),
    });
    Ok(Some((path, paint, stroke, transform)))
}

/// 以tiny处理矩形；参数为当前作用域/原生回调，返回空，WebIDL错误透传；不改变当前路径并使用已存变换。
pub(super) fn fill_rect<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, canvas: v8::Local<'s, v8::Object>) {
    let mut values = [0.0; 4];
    for (i, value) in values.iter_mut().enumerate() {
        let Some(parsed) = canvas_required_unrestricted_double_arg(scope, args, i as i32, "CanvasRenderingContext2D.fillRect") else { return; };
        *value = parsed;
    }
    if values.iter().any(|v| !v.is_finite()) { return; }
    let [x, y, w, h] = values;
    let mut rect = super::super::path::Canvas2dPathState::default(); rect.rect(x, y, w, h);
    let transform = canvas_path_state(scope, args.this()).borrow().transform();
    let fragment = PaintFragment::Fill { shape: PaintShape::Path(rect.paint_path()), brush: PaintBrush::Solid(super::drawing::context_fill_color(scope, args.this())), transform };
    render(scope, canvas, args.this(), &fragment);
}
