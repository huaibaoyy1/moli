use super::super::blob::build_blob_object;
use super::super::native_bridge::element;
use super::super::util::{throw_type_error, v8_string};
use super::shared::{global_constructor_object, global_constructor_prototype};
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::WebApiFunctionTemplate;
use std::str::FromStr;

const OFFSCREEN_CANVAS_WIDTH_SLOT: &str = "__moliOffscreenCanvasWidth";
const OFFSCREEN_CANVAS_HEIGHT_SLOT: &str = "__moliOffscreenCanvasHeight";
const CANVAS_CONTEXT_FILL_STYLE_SLOT: &str = "__moliCanvasContextFillStyle";
const CANVAS_CONTEXT_FONT_SLOT: &str = "__moliCanvasContextFont";
const CANVAS_CONTEXT_IMAGE_SMOOTHING_ENABLED_SLOT: &str =
    "__moliCanvasContextImageSmoothingEnabled";
const CANVAS_CONTEXT_IMAGE_SMOOTHING_QUALITY_SLOT: &str =
    "__moliCanvasContextImageSmoothingQuality";
const CANVAS_CONTEXT_GLOBAL_ALPHA_SLOT: &str = "__moliCanvasContextGlobalAlpha";
const CANVAS_CONTEXT_GLOBAL_COMPOSITE_OPERATION_SLOT: &str =
    "__moliCanvasContextGlobalCompositeOperation";
const CANVAS_CONTEXT_LINE_WIDTH_SLOT: &str = "__moliCanvasContextLineWidth";
const CANVAS_CONTEXT_LINE_CAP_SLOT: &str = "__moliCanvasContextLineCap";
const CANVAS_CONTEXT_LINE_JOIN_SLOT: &str = "__moliCanvasContextLineJoin";
const CANVAS_CONTEXT_MITER_LIMIT_SLOT: &str = "__moliCanvasContextMiterLimit";
const CANVAS_CONTEXT_LINE_DASH_OFFSET_SLOT: &str = "__moliCanvasContextLineDashOffset";
const CANVAS_CONTEXT_STROKE_STYLE_SLOT: &str = "__moliCanvasContextStrokeStyle";

pub(crate) const DEFAULT_GLOBAL_ALPHA: f64 = 1.0;
pub(crate) const DEFAULT_GLOBAL_COMPOSITE_OPERATION: &str = "source-over";
pub(crate) const DEFAULT_LINE_WIDTH: f64 = 1.0;
pub(crate) const DEFAULT_LINE_CAP: &str = "butt";
pub(crate) const DEFAULT_LINE_JOIN: &str = "miter";
pub(crate) const DEFAULT_MITER_LIMIT: f64 = 10.0;
pub(crate) const DEFAULT_LINE_DASH_OFFSET: f64 = 0.0;
pub(crate) const DEFAULT_STROKE_STYLE: &str = "#000000";

/// Composite operations recognised by the HTML Canvas 2D spec.
///
/// Setters that receive any other value (including legacy aliases such as
/// `darker`, `clear`, `highlight`, capitalised variants, and unknown strings)
/// must silently leave the current value unchanged per the spec.
pub(crate) const VALID_GLOBAL_COMPOSITE_OPERATIONS: &[&str] = &[
    "source-over",
    "source-in",
    "source-out",
    "source-atop",
    "destination-over",
    "destination-in",
    "destination-out",
    "destination-atop",
    "lighter",
    "copy",
    "xor",
    "multiply",
    "screen",
    "overlay",
    "darken",
    "lighten",
    "color-dodge",
    "color-burn",
    "hard-light",
    "soft-light",
    "difference",
    "exclusion",
    "hue",
    "saturation",
    "color",
    "luminosity",
    "plus-darker",
];

pub(crate) fn canvas_composite_operation_canonical(value: &str) -> Option<&'static str> {
    VALID_GLOBAL_COMPOSITE_OPERATIONS
        .iter()
        .copied()
        .find(|candidate| *candidate == value)
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLCanvasElement, enumerable, receiver)]
struct HtmlCanvasElementPrototypeAccessorsDeclaration {
    #[webapi(
        accessor_property,
        enumerable,
        getter = element::html_canvas_width_getter_callback,
        setter = element::html_canvas_width_setter_callback
    )]
    width: (),

    #[webapi(
        accessor_property,
        enumerable,
        getter = element::html_canvas_height_getter_callback,
        setter = element::html_canvas_height_setter_callback
    )]
    height: (),

    #[webapi(method, length = 0, callback = html_canvas_capture_stream_callback)]
    capture_stream: (),

    #[webapi(method = "getContext", length = 1, callback = element::canvas_get_context_callback)]
    get_context: (),

    #[webapi(method, length = 1, callback = blob_output::to_blob_callback)]
    to_blob: (),

    #[webapi(method = "toDataURL", length = 0, callback = element::canvas_to_data_url_callback)]
    to_data_url: (),

    #[webapi(
        method = "transferControlToOffscreen",
        length = 0,
        callback = element::canvas_transfer_control_to_offscreen_callback
    )]
    transfer_control_to_offscreen: (),
}

/// `canvas.captureStream()`；非 HTMLCanvasElement receiver 抛 TypeError。
fn html_canvas_capture_stream_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::HTMLCanvasElement::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(stream) = super::constructors::data_objects::media::canvas_capture_stream(scope, args.this(), args.get(0)) {
        rv.set(stream.into());
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr, webidl::WebIdlEnum,
)]
#[webidl(name = "CanvasContextId", parse_with = Self::parse)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum CanvasContextKind {
    #[strum(serialize = "2d")]
    TwoD,
    WebGl,
    #[strum(serialize = "webgl2")]
    WebGl2,
    BitmapRenderer,
}

impl CanvasContextKind {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        Self::from_str(value).ok()
    }

    pub(crate) fn label(self) -> &'static str {
        self.into()
    }
}

#[cfg(test)]
mod canvas_context_kind_tests {
    use super::CanvasContextKind;

    #[test]
    fn canvas_context_kind_parses_supported_context_ids() {
        assert_eq!(
            CanvasContextKind::parse("2d"),
            Some(CanvasContextKind::TwoD)
        );
        assert_eq!(
            CanvasContextKind::parse("webgl"),
            Some(CanvasContextKind::WebGl)
        );
        assert_eq!(
            CanvasContextKind::parse("webgl2"),
            Some(CanvasContextKind::WebGl2)
        );
        assert_eq!(CanvasContextKind::parse("WebGL"), None);
        assert_eq!(
            CanvasContextKind::parse("bitmaprenderer"),
            Some(CanvasContextKind::BitmapRenderer)
        );
    }
}

mod backing_store;
mod bitmap_renderer;
mod blob_output;
mod constructors;
mod context2d;
mod helpers;
mod image_bitmap;
mod objects;
mod offscreen;
mod path;
mod profile;
mod state;
mod transform;
pub(in crate::context_bootstrap) use transform::canvas_pattern_set_transform_callback;
mod webgl;
mod webgl_glsl;
mod webgl_state;
mod webgl_tables;

pub(crate) use backing_store::{
    attach_canvas_like_context_object, canvas_like_to_data_url,
    reset_html_canvas_backing_store_for_dimension_assignment,
};
pub(crate) use constructors::offscreen_canvas_constructor_callback;
pub(in crate::context_bootstrap) use context2d::is_canvas_image_source;
pub(crate) use context2d::{
    canvas_context_arc_callback, canvas_context_arc_to_callback,
    canvas_context_canvas_getter_callback,
    canvas_context_begin_path_callback, canvas_context_bezier_curve_to_callback,
    canvas_context_clear_rect_callback, canvas_context_close_path_callback,
    canvas_context_create_conic_gradient_callback, canvas_context_create_radial_gradient_callback, canvas_context_create_image_data_callback,
    canvas_context_create_linear_gradient_callback,
    canvas_context_draw_image_callback, canvas_context_ellipse_callback,
    canvas_context_fill_callback, canvas_context_fill_rect_callback,
    canvas_context_fill_style_getter_callback, canvas_context_fill_style_setter_callback,
    canvas_context_fill_text_callback, canvas_context_font_getter_callback,
    canvas_context_font_setter_callback, canvas_context_get_image_data_callback,
    canvas_context_get_line_dash_callback, canvas_context_global_alpha_getter_callback,
    canvas_context_global_alpha_setter_callback,
    canvas_context_global_composite_operation_getter_callback,
    canvas_context_global_composite_operation_setter_callback,
    canvas_context_image_smoothing_enabled_getter_callback,
    canvas_context_image_smoothing_enabled_setter_callback,
    canvas_context_image_smoothing_quality_getter_callback,
    canvas_context_image_smoothing_quality_setter_callback,
    canvas_context_line_cap_getter_callback,
    canvas_context_line_cap_setter_callback, canvas_context_line_dash_offset_getter_callback,
    canvas_context_line_dash_offset_setter_callback, canvas_context_line_join_getter_callback,
    canvas_context_line_join_setter_callback, canvas_context_line_to_callback,
    canvas_context_line_width_getter_callback, canvas_context_line_width_setter_callback,
    canvas_context_measure_text_callback, canvas_context_miter_limit_getter_callback,
    canvas_context_miter_limit_setter_callback, canvas_context_move_to_callback,
    canvas_context_noop_callback, 
    canvas_context_put_image_data_callback,
    canvas_context_quadratic_curve_to_callback, canvas_context_rect_callback,
    canvas_context_reset_transform_callback, canvas_context_rotate_callback,
    canvas_context_scale_callback, canvas_context_set_line_dash_callback,
    canvas_context_set_transform_callback, canvas_context_stroke_callback,
    canvas_context_stroke_rect_callback, canvas_context_stroke_style_getter_callback,
    canvas_context_stroke_style_setter_callback, canvas_context_stroke_text_callback,
    canvas_context_transform_callback, canvas_context_translate_callback,
    canvas_2d_attribute_getter, canvas_2d_attribute_setter, canvas_2d_method_callback,
    canvas_gradient_add_color_stop_callback, initialize_2d_context_attributes, path_2d_constructor_callback, path_2d_method_callback,
};
pub(crate) use image_bitmap::{build_image_bitmap_object, image_source_size, detach_image_bitmap, image_bitmap_clone_payload, window_create_image_bitmap_callback};
pub(crate) use offscreen::{build_transferred_offscreen_canvas, detach_offscreen_canvas, offscreen_canvas_transfer_size, OffscreenCanvasTransferError};
pub(crate) use objects::{
    build_canvas_rendering_context_2d_object, build_offscreen_canvas_object,
    build_webgl_context_object, build_webgl2_context_object,
};
pub(crate) use webgl::{
    webgl_canvas_getter_callback, webgl_get_error_callback, webgl_get_extension_callback, webgl_get_parameter_callback,
    webgl_get_shader_precision_format_callback, webgl_get_supported_extensions_callback, webgl_is_context_lost_callback,
    webgl_viewport_callback, webgl2_color_space_getter_callback, webgl2_color_space_setter_callback,
    webgl2_get_extension_callback, webgl2_get_internalformat_parameter_callback, webgl2_get_parameter_callback,
    webgl2_get_shader_precision_format_callback, webgl2_get_supported_extensions_callback,
};
pub(crate) use bitmap_renderer::{
    bitmap_renderer_canvas_getter_callback, bitmap_renderer_transfer_callback, build_bitmap_renderer_context_object,
};
pub(crate) use webgl::{record_webgl_error, webgl_drawing_buffer_size_getter_callback};
pub(crate) use webgl_state::{
    initialize_webgl_context_attributes, webgl_get_context_attributes_callback, webgl_known_clear_color,
    webgl_lose_context_callback, webgl_method_data, webgl_state_method_callback,
};

pub(super) fn install_canvas_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    webgl::install_value_template_bindings(scope, template, interface_name);
    match interface_name {
        "HTMLCanvasElement" => {
            let prototype = template.prototype_template(scope);
            HtmlCanvasElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "OffscreenCanvas" => {
            offscreen::install_offscreen_canvas_template_bindings(scope, template);
        }
        "ImageBitmap" => {
            image_bitmap::install_image_bitmap_template_bindings(scope, template);
        }
        "TextMetrics" => {
            context2d::install_text_metrics_template_bindings(scope, template);
        }
        _ => {}
    }
}
