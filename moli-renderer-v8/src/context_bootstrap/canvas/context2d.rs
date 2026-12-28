use super::backing_store::{
    canvas_like_pixels_copy, canvas_owner_from_context, with_canvas_like_pixels_mut,
};
use super::helpers::{canonical_canvas_fill_style, canvas_unrestricted_double_arg, fill_style_rgba};
use super::state::canvas_path_state;
use super::*;
use crate::context_bootstrap::image_data::{
    ImageDataSettings, build_image_data_object, image_data_bytes_from_object, image_data_dimensions_from_object,
    image_data_object_settings, image_data_settings,
};
use crate::native_bridge::element::image_selected_source;
use crate::util::{get_private_value, set_private_value};
use crate::web_api_interfaces;
use crate::webidl;
use moli_canvas::{
    DEFAULT_FILL_STYLE, DEFAULT_FONT, DrawImageBlit, ScaleFilter, blit_draw_image_filtered,
    blit_image_data, byte_len, data_image_rgba8_pixels, draw_text, extract_image_data,
    measure_text_width, normalize_rect as canvas_normalize_rect, paint_rect,
};
use moli_layout::{
    PaintBrush, PaintColor, PaintFragment, PaintLineCap, PaintLineJoin, PaintShape, PaintSnapshot,
    PaintStroke, PaintTransform2D, PaintViewport,
};
use moli_webapi_declare::WebApiObject;
use std::str::FromStr;

const DEFAULT_IMAGE_SMOOTHING_QUALITY: &str = "low";
const CANVAS_CONTEXT_LINE_DASH_SLOT: &str = "__moliCanvasContextLineDash";
const CANVAS_CONTEXT_FILL_TEXT_SLOT: &str = "__moliCanvasContextFillText";
const TEXT_METRICS_WIDTH_SLOT: &str = "__moliTextMetricsWidth";
const TEXT_METRICS_ACTUAL_LEFT_SLOT: &str = "__moliTextMetricsActualLeft";
const TEXT_METRICS_ACTUAL_RIGHT_SLOT: &str = "__moliTextMetricsActualRight";
const TEXT_METRICS_FONT_ASCENT_SLOT: &str = "__moliTextMetricsFontAscent";
const TEXT_METRICS_FONT_DESCENT_SLOT: &str = "__moliTextMetricsFontDescent";
const TEXT_METRICS_ACTUAL_ASCENT_SLOT: &str = "__moliTextMetricsActualAscent";
const TEXT_METRICS_ACTUAL_DESCENT_SLOT: &str = "__moliTextMetricsActualDescent";

pub(super) fn reset_canvas_context_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
) {
    super::helpers::init_canvas_like_context_object(scope, context);
    let dash = v8::Array::new(scope, 0);
    set_private_value(scope, context, CANVAS_CONTEXT_LINE_DASH_SLOT, dash.into());
    set_private_value(scope, context, CANVAS_CONTEXT_FILL_TEXT_SLOT, v8::String::empty(scope).into());
    super::state::reset_canvas_path_state(scope, context);
    extended::reset(scope, context);
}

/// 从 context 私有 owner slot 返回 HTMLCanvasElement 或 OffscreenCanvas。
///
/// 参数为当前 V8 作用域、getter回调参数和返回槽；合法context返回其创建canvas，未关联owner时返回`null`。非法receiver抛`TypeError`；调用注意事项：所属关系从原生私有槽读取，不能复制成实例自有字段。
pub(crate) fn canvas_context_canvas_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::CanvasRenderingContext2D::is_instance(scope, args.this())
        && !web_api_interfaces::OffscreenCanvasRenderingContext2D::is_instance(scope, args.this())
    {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(canvas) = super::backing_store::canvas_owner_from_context(scope, args.this()) {
        rv.set(canvas.into());
    } else {
        rv.set(v8::null(scope).into());
    }
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::TextMetrics)]
struct CanvasTextMetricsDeclaration {
    #[webapi(slot = TEXT_METRICS_WIDTH_SLOT)]
    width: f64,
    #[webapi(slot = TEXT_METRICS_ACTUAL_LEFT_SLOT)]
    actual_bounding_box_left: f64,
    #[webapi(slot = TEXT_METRICS_ACTUAL_RIGHT_SLOT)]
    actual_bounding_box_right: f64,
    #[webapi(slot = TEXT_METRICS_FONT_ASCENT_SLOT)]
    font_bounding_box_ascent: f64,
    #[webapi(slot = TEXT_METRICS_FONT_DESCENT_SLOT)]
    font_bounding_box_descent: f64,
    #[webapi(slot = TEXT_METRICS_ACTUAL_ASCENT_SLOT)]
    actual_bounding_box_ascent: f64,
    #[webapi(slot = TEXT_METRICS_ACTUAL_DESCENT_SLOT)]
    actual_bounding_box_descent: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TextMetrics, enumerable)]
struct TextMetricsPrototypeDeclaration {
    #[webapi(accessor_property, getter = text_metrics_width_getter)]
    width: (),

    #[webapi(accessor_property, getter = text_metrics_actual_left_getter)]
    actual_bounding_box_left: (),
    #[webapi(accessor_property, getter = text_metrics_actual_right_getter)]
    actual_bounding_box_right: (),
    #[webapi(accessor_property, getter = text_metrics_font_ascent_getter)]
    font_bounding_box_ascent: (),
    #[webapi(accessor_property, getter = text_metrics_font_descent_getter)]
    font_bounding_box_descent: (),
    #[webapi(accessor_property, getter = text_metrics_actual_ascent_getter)]
    actual_bounding_box_ascent: (),
    #[webapi(accessor_property, getter = text_metrics_actual_descent_getter)]
    actual_bounding_box_descent: (),
    #[webapi(accessor_property, getter = text_metrics_empty_getter)]
    hanging_baseline: (),
    #[webapi(accessor_property, getter = text_metrics_empty_getter)]
    alphabetic_baseline: (),
    #[webapi(accessor_property, getter = text_metrics_empty_getter)]
    ideographic_baseline: (),
}

pub(super) fn install_text_metrics_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    TextMetricsPrototypeDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
}

fn text_metrics_width_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(width) = get_private_value(scope, args.this(), TEXT_METRICS_WIDTH_SLOT) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(width);
}

fn text_metrics_value_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    slot: &'static str,
) {
    if !web_api_interfaces::TextMetrics::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(
        get_private_value(scope, args.this(), slot)
            .unwrap_or_else(|| v8::Number::new(scope, 0.0).into()),
    );
}

fn text_metrics_actual_left_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    text_metrics_value_getter(scope, args, rv, TEXT_METRICS_ACTUAL_LEFT_SLOT);
}

fn text_metrics_actual_right_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    text_metrics_value_getter(scope, args, rv, TEXT_METRICS_ACTUAL_RIGHT_SLOT);
}

fn text_metrics_font_ascent_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    text_metrics_value_getter(scope, args, rv, TEXT_METRICS_FONT_ASCENT_SLOT);
}

fn text_metrics_font_descent_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    text_metrics_value_getter(scope, args, rv, TEXT_METRICS_FONT_DESCENT_SLOT);
}

fn text_metrics_actual_ascent_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    text_metrics_value_getter(scope, args, rv, TEXT_METRICS_ACTUAL_ASCENT_SLOT);
}

fn text_metrics_actual_descent_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    text_metrics_value_getter(scope, args, rv, TEXT_METRICS_ACTUAL_DESCENT_SLOT);
}

fn text_metrics_empty_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::TextMetrics::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_undefined();
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, strum::EnumString, strum::IntoStaticStr, webidl::WebIdlEnum,
)]
#[webidl(name = "ImageSmoothingQuality", parse_with = Self::parse)]
#[strum(serialize_all = "lowercase")]
enum ImageSmoothingQuality {
    Low,
    Medium,
    High,
}

impl ImageSmoothingQuality {
    fn parse(value: &str) -> Option<Self> {
        Self::from_str(value).ok()
    }

    fn label(self) -> &'static str {
        self.into()
    }
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.fillText")]
struct CanvasContextFillTextArgs {
    #[webidl(required)]
    text: String,
    #[webidl(required)]
    x: f64,
    #[webidl(required)]
    y: f64,
    #[webidl(name = "maxWidth")]
    _max_width: Option<f64>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.strokeText")]
struct CanvasContextStrokeTextArgs {
    #[webidl(required)]
    text: String,
    #[webidl(required)]
    x: f64,
    #[webidl(required)]
    y: f64,
    #[webidl(name = "maxWidth")]
    _max_width: Option<f64>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.measureText")]
struct CanvasContextMeasureTextArgs {
    #[webidl(required)]
    text: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasGradient.addColorStop")]
struct CanvasGradientAddColorStopArgs {
    #[webidl(required, converter = "double")]
    offset: f64,
    #[webidl(required)]
    _color: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.createImageData")]
struct CanvasContextCreateImageDataSizeArgs {
    #[webidl(required, converter = "enforce_range_long")]
    sw: i32,
    #[webidl(required, converter = "enforce_range_long")]
    sh: i32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.getImageData")]
struct CanvasContextGetImageDataArgs {
    #[webidl(required, converter = "enforce_range_long")]
    sx: i32,
    #[webidl(required, converter = "enforce_range_long")]
    sy: i32,
    #[webidl(required, converter = "enforce_range_long")]
    sw: i32,
    #[webidl(required, converter = "enforce_range_long")]
    sh: i32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.putImageData")]
struct CanvasContextPutImageDataArgs<'s> {
    #[webidl(required, interface = web_api_interfaces::ImageData)]
    image_data: v8::Local<'s, v8::Object>,
    #[webidl(required, converter = "enforce_range_long")]
    dx: i32,
    #[webidl(required, converter = "enforce_range_long")]
    dy: i32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.putImageData")]
struct CanvasContextPutImageDataDirtyArgs<'s> {
    #[webidl(required, interface = web_api_interfaces::ImageData)]
    image_data: v8::Local<'s, v8::Object>,
    #[webidl(required, converter = "enforce_range_long")]
    dx: i32,
    #[webidl(required, converter = "enforce_range_long")]
    dy: i32,
    #[webidl(required, converter = "enforce_range_long", name = "dirtyX")]
    dirty_x: i32,
    #[webidl(required, converter = "enforce_range_long", name = "dirtyY")]
    dirty_y: i32,
    #[webidl(required, converter = "enforce_range_long", name = "dirtyWidth")]
    dirty_width: i32,
    #[webidl(required, converter = "enforce_range_long", name = "dirtyHeight")]
    dirty_height: i32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.moveTo")]
struct CanvasContextMoveToArgs {
    #[webidl(required)]
    x: f64,
    #[webidl(required)]
    y: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.lineTo")]
struct CanvasContextLineToArgs {
    #[webidl(required)]
    x: f64,
    #[webidl(required)]
    y: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.quadraticCurveTo")]
struct CanvasContextQuadraticCurveToArgs {
    #[webidl(required)]
    cpx: f64,
    #[webidl(required)]
    cpy: f64,
    #[webidl(required)]
    x: f64,
    #[webidl(required)]
    y: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.bezierCurveTo")]
struct CanvasContextBezierCurveToArgs {
    #[webidl(required)]
    cp1x: f64,
    #[webidl(required)]
    cp1y: f64,
    #[webidl(required)]
    cp2x: f64,
    #[webidl(required)]
    cp2y: f64,
    #[webidl(required)]
    x: f64,
    #[webidl(required)]
    y: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.rect")]
struct CanvasContextRectPathArgs {
    #[webidl(required)]
    x: f64,
    #[webidl(required)]
    y: f64,
    #[webidl(required)]
    width: f64,
    #[webidl(required)]
    height: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.arc")]
struct CanvasContextArcArgs {
    #[webidl(required)]
    x: f64,
    #[webidl(required)]
    y: f64,
    #[webidl(required)]
    radius: f64,
    #[webidl(required, name = "startAngle")]
    start_angle: f64,
    #[webidl(required, name = "endAngle")]
    end_angle: f64,
    #[webidl(default = false)]
    counterclockwise: bool,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.arcTo")]
struct CanvasContextArcToArgs {
    #[webidl(required)]
    x1: f64,
    #[webidl(required)]
    y1: f64,
    #[webidl(required)]
    x2: f64,
    #[webidl(required)]
    y2: f64,
    #[webidl(required)]
    radius: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CanvasRenderingContext2D.ellipse")]
struct CanvasContextEllipseArgs {
    #[webidl(required)]
    x: f64,
    #[webidl(required)]
    y: f64,
    #[webidl(required, name = "radiusX")]
    radius_x: f64,
    #[webidl(required, name = "radiusY")]
    radius_y: f64,
    #[webidl(required)]
    rotation: f64,
    #[webidl(required, name = "startAngle")]
    start_angle: f64,
    #[webidl(required, name = "endAngle")]
    end_angle: f64,
    #[webidl(default = false)]
    counterclockwise: bool,
}

fn require_canvas_context_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    _member: &str,
) -> bool {
    if web_api_interfaces::CanvasRenderingContext2D::is_instance(scope, receiver)
        || web_api_interfaces::OffscreenCanvasRenderingContext2D::is_instance(scope, receiver)
    {
        return true;
    }
    throw_type_error(
        scope,
        "Illegal invocation",
    );
    false
}

/// 抛出渐变坐标非有限的 TypeError；`prefix` 形如 `接口.方法`，接口名按实际 receiver 取。
fn non_finite_error<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>, prefix: &str) {
    let interface = if web_api_interfaces::OffscreenCanvasRenderingContext2D::is_instance(scope, receiver) { "OffscreenCanvasRenderingContext2D" } else { "CanvasRenderingContext2D" };
    let method = prefix.rsplit('.').next().unwrap_or(prefix);
    throw_type_error(scope, &format!("Failed to execute '{method}' on '{interface}': The provided double value is non-finite."));
}

pub(crate) fn canvas_context_fill_style_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "fillStyle getter") {
        return;
    }
    if let Some(value) = extended::style_object(scope, args.this(), CANVAS_CONTEXT_FILL_STYLE_SLOT) { rv.set(value); return; }
    let value = context_string_slot(scope, args.this(), CANVAS_CONTEXT_FILL_STYLE_SLOT)
        .unwrap_or_else(|| "#000000".to_owned());
    if let Some(value) = v8_string(scope, &value) {
        rv.set(value.into());
    } else {
        rv.set(v8::String::empty(scope).into());
    }
}

pub(crate) fn canvas_context_fill_style_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "fillStyle setter") {
        return;
    }
    if extended::assign_style_object(scope, args.this(), args.get(0), CANVAS_CONTEXT_FILL_STYLE_SLOT) { return; }
    let Some(raw) = canvas_context_dom_string_value(
        scope,
        args.get(0),
        "CanvasRenderingContext2D",
        "fillStyle",
    ) else {
        rv.set_undefined();
        return;
    };
    let Some(canonical) = canonical_canvas_fill_style(&raw) else {
        rv.set_undefined();
        return;
    };
    extended::clear_style_object(scope, args.this(), CANVAS_CONTEXT_FILL_STYLE_SLOT);
    set_context_string_slot(
        scope,
        args.this(),
        CANVAS_CONTEXT_FILL_STYLE_SLOT,
        &canonical,
    );
    rv.set_undefined();
}

pub(crate) fn canvas_context_font_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "font getter") {
        return;
    }
    let value = context_string_slot(scope, args.this(), CANVAS_CONTEXT_FONT_SLOT)
        .unwrap_or_else(|| "10px sans-serif".to_owned());
    if let Some(value) = v8_string(scope, &value) {
        rv.set(value.into());
    } else {
        rv.set(v8::String::empty(scope).into());
    }
}

pub(crate) fn canvas_context_font_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "font setter") {
        return;
    }
    let Some(font) =
        canvas_context_dom_string_value(scope, args.get(0), "CanvasRenderingContext2D", "font")
    else {
        rv.set_undefined();
        return;
    };
    extended::assign_font(scope, args.this(), &font);
    rv.set_undefined();
}

pub(crate) fn canvas_context_image_smoothing_enabled_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "imageSmoothingEnabled getter") {
        return;
    }
    let value = context_bool_slot(
        scope,
        args.this(),
        CANVAS_CONTEXT_IMAGE_SMOOTHING_ENABLED_SLOT,
    )
    .unwrap_or(true);
    rv.set(v8::Boolean::new(scope, value).into());
}

pub(crate) fn canvas_context_image_smoothing_enabled_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "imageSmoothingEnabled setter") {
        return;
    }
    let Some(value) = canvas_context_boolean_value(
        scope,
        args.get(0),
        "CanvasRenderingContext2D",
        "imageSmoothingEnabled",
    ) else {
        rv.set_undefined();
        return;
    };
    set_context_bool_slot(
        scope,
        args.this(),
        CANVAS_CONTEXT_IMAGE_SMOOTHING_ENABLED_SLOT,
        value,
    );
    rv.set_undefined();
}

pub(crate) fn canvas_context_image_smoothing_quality_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "imageSmoothingQuality getter") {
        return;
    }
    let value = context_string_slot(
        scope,
        args.this(),
        CANVAS_CONTEXT_IMAGE_SMOOTHING_QUALITY_SLOT,
    )
    .unwrap_or_else(|| DEFAULT_IMAGE_SMOOTHING_QUALITY.to_owned());
    rv.set(
        v8_string(scope, &value)
            .unwrap_or_else(|| v8::String::empty(scope))
            .into(),
    );
}

pub(crate) fn canvas_context_image_smoothing_quality_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "imageSmoothingQuality setter") {
        return;
    }
    let Some(quality) = canvas_context_image_smoothing_quality_value(scope, args.get(0)) else {
        rv.set_undefined();
        return;
    };
    set_context_string_slot(
        scope,
        args.this(),
        CANVAS_CONTEXT_IMAGE_SMOOTHING_QUALITY_SLOT,
        quality.label(),
    );
    rv.set_undefined();
}

fn canvas_context_dom_string_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    owner: &'static str,
    property: &'static str,
) -> Option<String> {
    match webidl::convert::<webidl::DomString>(
        scope,
        value,
        webidl::Context::member(owner, property),
    ) {
        Ok(value) => Some(value.0),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

fn canvas_required_unrestricted_double_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    prefix: &'static str,
) -> Option<f64> {
    match webidl::argument::<webidl::UnrestrictedDouble>(
        scope,
        args,
        index,
        webidl::Context::argument(prefix, (index + 1) as usize),
    ) {
        Ok(value) => Some(f64::from(value)),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

fn canvas_context_boolean_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    owner: &'static str,
    property: &'static str,
) -> Option<bool> {
    match webidl::convert::<webidl::Boolean>(scope, value, webidl::Context::member(owner, property))
    {
        Ok(value) => Some(value.0),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

fn canvas_context_image_smoothing_quality_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<ImageSmoothingQuality> {
    // WebIDL 属性 setter 忽略非法枚举值；只有字符串转换本身的异常会抛给页面。
    let text = value.to_string(scope)?;
    let context = webidl::Context::member("CanvasRenderingContext2D", "imageSmoothingQuality");
    webidl::convert::<webidl::EnumValue<ImageSmoothingQuality>>(scope, text.into(), context).ok().map(|value| value.0)
}

pub(crate) fn canvas_context_global_alpha_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "globalAlpha getter") {
        return;
    }
    let value = context_number_slot(scope, args.this(), CANVAS_CONTEXT_GLOBAL_ALPHA_SLOT)
        .unwrap_or(DEFAULT_GLOBAL_ALPHA);
    rv.set(v8::Number::new(scope, value).into());
}

pub(crate) fn canvas_context_global_alpha_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "globalAlpha setter") {
        return;
    }
    canvas_context_global_alpha_assign(scope, args.this(), args.get(0));
    rv.set_undefined();
}

fn canvas_context_global_alpha_assign<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
) {
    // Per HTML spec: globalAlpha is an `unrestricted double`. The WebIDL
    // conversion itself must throw TypeError on values that aren't
    // convertible (e.g. Symbol) — only AFTER coercion succeeds do we
    // silently ignore non-finite / out-of-range numbers per the canvas
    // setter semantics.
    let unrestricted = match webidl::convert::<webidl::UnrestrictedDouble>(
        scope,
        value,
        webidl::Context::member("CanvasRenderingContext2D", "globalAlpha"),
    ) {
        Ok(value) => value,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let raw = f64::from(unrestricted);
    if !raw.is_finite() || !(0.0..=1.0).contains(&raw) {
        return;
    }
    set_context_number_slot(scope, holder, CANVAS_CONTEXT_GLOBAL_ALPHA_SLOT, raw);
}

pub(crate) fn canvas_context_global_composite_operation_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "globalCompositeOperation getter") {
        return;
    }
    let value = context_string_slot(
        scope,
        args.this(),
        CANVAS_CONTEXT_GLOBAL_COMPOSITE_OPERATION_SLOT,
    )
    .unwrap_or_else(|| DEFAULT_GLOBAL_COMPOSITE_OPERATION.to_owned());
    rv.set(
        v8_string(scope, &value)
            .unwrap_or_else(|| v8::String::empty(scope))
            .into(),
    );
}

pub(crate) fn canvas_context_global_composite_operation_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_canvas_context_receiver(scope, args.this(), "globalCompositeOperation setter") {
        return;
    }
    canvas_context_global_composite_operation_assign(scope, args.this(), args.get(0));
    rv.set_undefined();
}

fn canvas_context_global_composite_operation_assign<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
) {
    // Per HTML spec: setting an unrecognised value for globalCompositeOperation
    // (legacy aliases like `darker`/`clear`/`highlight`, capitalised variants,
    // unknown strings) must leave the property unchanged. Only the canonical
    // lowercase tokens listed in VALID_GLOBAL_COMPOSITE_OPERATIONS are accepted.
    let Some(string) = canvas_context_dom_string_value(
        scope,
        value,
        "CanvasRenderingContext2D",
        "globalCompositeOperation",
    ) else {
        return;
    };
    let Some(canonical) = canvas_composite_operation_canonical(&string) else {
        return;
    };
    set_context_string_slot(
        scope,
        holder,
        CANVAS_CONTEXT_GLOBAL_COMPOSITE_OPERATION_SLOT,
        canonical,
    );
}

fn context_string_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<String> {
    get_private_value(scope, object, slot)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

fn context_bool_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<bool> {
    get_private_value(scope, object, slot).map(|value| value.boolean_value(scope))
}

fn context_number_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<f64> {
    get_private_value(scope, object, slot).and_then(|value| value.number_value(scope))
}

fn set_context_string_slot(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    slot: &'static str,
    value: &str,
) {
    if let Some(value) = v8_string(scope, value) {
        set_private_value(scope, object, slot, value.into());
    }
}

fn set_context_bool_slot(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    slot: &'static str,
    value: bool,
) {
    let value = v8::Boolean::new(scope, value);
    set_private_value(scope, object, slot, value.into());
}

fn set_context_number_slot(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    slot: &'static str,
    value: f64,
) {
    let value = v8::Number::new(scope, value);
    set_private_value(scope, object, slot, value.into());
}

#[cfg(feature = "canvas-tiny-skia")]
mod backend;
#[cfg(feature = "canvas-tiny-skia")]
mod gradient;
mod drawing;
mod extended;
mod image_data;
mod text_gradient;

pub(crate) use drawing::*;
pub(in crate::context_bootstrap) use extended::is_canvas_image_source;
pub(crate) use extended::{canvas_2d_attribute_getter, canvas_2d_attribute_setter, canvas_2d_method_callback, initialize_2d_context_attributes, path_2d_constructor_callback, path_2d_method_callback};
pub(crate) use image_data::{canvas_context_create_image_data_callback, canvas_context_get_image_data_callback, canvas_context_put_image_data_callback};
pub(crate) use text_gradient::{canvas_context_create_conic_gradient_callback, canvas_context_create_radial_gradient_callback, canvas_context_draw_image_callback, canvas_context_fill_text_callback, canvas_context_measure_text_callback, canvas_context_noop_callback, canvas_context_set_line_dash_callback, canvas_context_get_line_dash_callback, canvas_context_stroke_text_callback, canvas_gradient_add_color_stop_callback, canvas_context_create_linear_gradient_callback};
use image_data::{draw_image_blit, draw_image_numbers, normalized_rect};
