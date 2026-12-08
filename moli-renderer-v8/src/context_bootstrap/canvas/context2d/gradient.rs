//! 新后端使用的渐变状态，全部保存在原生私有槽，不增加JS可见自有键。
use super::*;
use moli_canvas_tiny as tiny;
const COORDS: &str = "moliCanvasTinyGradientCoords";
const STOPS: &str = "moliCanvasTinyGradientStops";
const FILL: &str = "moliCanvasTinyFillGradient";
const STROKE: &str = "moliCanvasTinyStrokeGradient";

/// 返回渐变私有槽；slot为标准样式槽名，返回私有键，无错误；仅内部调用。
fn key(slot: &str) -> &'static str { if slot == CANVAS_CONTEXT_FILL_STYLE_SLOT { FILL } else { STROKE } }

/// 保存线性渐变；scope/context/gradient为所属对象，coords为四个坐标，无返回/错误；只对tiny上下文初始化。
pub(super) fn init<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, gradient: v8::Local<'s, v8::Object>, coords: [f64; 4]) {
    if !super::backend::enabled(scope, context) { return; }
    let transform = canvas_path_state(scope, context).borrow().transform();
    let [a, b, c, d, e, f] = transform.coefficients;
    let [x, y, u, v] = coords;
    let values = [a*x+c*y+e, b*x+d*y+f, a*u+c*v+e, b*u+d*v+f].map(|n| v8::Number::new(scope, n).into());
    let values = v8::Array::new_with_elements(scope, &values);
    set_private_value(scope, gradient, COORDS, values.into());
    let stops = v8::Array::new(scope, 0); set_private_value(scope, gradient, STOPS, stops.into());
}

/// 追加经过校验的色标；scope/gradient/offset/color为所属对象和输入，无返回；颜色错误抛SyntaxError，只更新由本模块创建的渐变。
pub(super) fn add<'s>(scope: &mut v8::PinScope<'s, '_>, gradient: v8::Local<'s, v8::Object>, offset: f64, color: &str) {
    let Some(stops) = get_private_value(scope, gradient, STOPS).and_then(|v| v8::Local::<v8::Array>::try_from(v).ok()) else { return; };
    let Some(color) = canonical_canvas_fill_style(color) else { webidl::throw_dom_exception(scope, "SyntaxError", "Invalid Canvas gradient color"); return; };
    let Some(color) = v8::String::new(scope, &color) else { return; };
    let offset = v8::Number::new(scope, offset);
    let pair = v8::Array::new_with_elements(scope, &[offset.into(), color.into()]);
    stops.set_index(scope, stops.length(), pair.into());
}

/// 处理tiny样式赋值；scope/context/value/slot为合法上下文与值，返回是否已消费，无异常；有效颜色清除旧渐变，非法颜色保留旧样式。
pub(super) fn assign<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, value: v8::Local<'s, v8::Value>, slot: &'static str) -> bool {
    if !super::backend::enabled(scope, context) { return false; }
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
        if web_api_interfaces::CanvasGradient::is_instance(scope, object) { set_private_value(scope, context, key(slot), object.into()); return true; }
    }
    false
}

/// 返回当前渐变对象；scope/context/slot为所属对象和样式，返回原对象或空，无异常；不会将私有状态变成公开键。
pub(super) fn value<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, slot: &str) -> Option<v8::Local<'s, v8::Value>> {
    if !super::backend::enabled(scope, context) { return None; }
    get_private_value(scope, context, key(slot)).filter(|value| value.is_object())
}

/// 有效颜色赋值后清除渐变；scope/context/slot为所属对象和样式，无返回/错误；调用方必须已确认颜色有效。
pub(super) fn clear(scope: &mut v8::PinScope<'_, '_>, context: v8::Local<'_, v8::Object>, slot: &str) {
    let empty = v8::undefined(scope); set_private_value(scope, context, key(slot), empty.into());
}

/// 建立画笔shader；scope/context/slot/transform为所属样式和路径变换，返回可选shader；未支持的渐变返回错误，不伪装成纯色。
pub(super) fn shader<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, slot: &str, transform: tiny::Transform) -> Result<Option<tiny::Shader<'static>>, &'static str> {
    let Some(gradient) = value(scope, context, slot).and_then(|v| v8::Local::<v8::Object>::try_from(v).ok()) else { return Ok(None); };
    let coords = get_private_value(scope, gradient, COORDS).and_then(|v| v8::Local::<v8::Array>::try_from(v).ok()).ok_or("tiny-skia currently supports linear Canvas gradients only")?;
    let stops = get_private_value(scope, gradient, STOPS).and_then(|v| v8::Local::<v8::Array>::try_from(v).ok()).ok_or("missing Canvas gradient stops")?;
    let mut points = [0.0; 4];
    for (i, n) in points.iter_mut().enumerate() { *n = coords.get_index(scope, i as u32).and_then(|v| v.number_value(scope)).ok_or("invalid Canvas gradient coordinate")? as f32; }
    let alpha = context_number_slot(scope, context, CANVAS_CONTEXT_GLOBAL_ALPHA_SLOT).unwrap_or(1.0) as f32;
    let mut colors = Vec::with_capacity(stops.length() as usize);
    for i in 0..stops.length() {
        let pair = stops.get_index(scope, i).and_then(|v| v8::Local::<v8::Array>::try_from(v).ok()).ok_or("invalid Canvas gradient stop")?;
        let offset = pair.get_index(scope, 0).and_then(|v| v.number_value(scope)).ok_or("invalid gradient offset")?;
        let color = pair.get_index(scope, 1).and_then(|v| v.to_string(scope)).ok_or("invalid gradient color")?.to_rust_string_lossy(scope);
        let [r,g,b,a] = fill_style_rgba(&color);
        colors.push((offset as f32, tiny::Color::from_rgba(r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0*alpha).unwrap_or(tiny::Color::TRANSPARENT)));
    }
    colors.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    if colors.is_empty() { return Ok(Some(tiny::Shader::SolidColor(tiny::Color::TRANSPARENT))); }
    let Some(inverse) = transform.invert() else { return Ok(Some(tiny::Shader::SolidColor(tiny::Color::TRANSPARENT))); };
    Ok(Some(tiny::LinearGradient::new(tiny::Point::from_xy(points[0], points[1]), tiny::Point::from_xy(points[2], points[3]), colors.into_iter().map(|(offset, color)| tiny::GradientStop::new(offset, color)).collect(), tiny::SpreadMode::Pad, inverse).unwrap_or(tiny::Shader::SolidColor(tiny::Color::TRANSPARENT))))
}
