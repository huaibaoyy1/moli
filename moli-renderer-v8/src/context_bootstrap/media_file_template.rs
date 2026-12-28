mod webgl;

use base64::Engine as _;

use super::canvas::{
    canvas_context_arc_callback, canvas_context_arc_to_callback, canvas_context_begin_path_callback,
    canvas_context_bezier_curve_to_callback, canvas_context_clear_rect_callback,
    canvas_context_close_path_callback, canvas_context_canvas_getter_callback,
    canvas_context_create_conic_gradient_callback, canvas_context_create_image_data_callback,
    canvas_context_create_linear_gradient_callback, canvas_context_create_radial_gradient_callback,
    canvas_context_draw_image_callback, canvas_context_ellipse_callback, canvas_context_fill_callback,
    canvas_context_fill_rect_callback, canvas_context_fill_style_getter_callback,
    canvas_context_fill_style_setter_callback, canvas_context_fill_text_callback,
    canvas_context_font_getter_callback, canvas_context_font_setter_callback,
    canvas_context_get_image_data_callback, canvas_context_get_line_dash_callback,
    canvas_context_global_alpha_getter_callback, canvas_context_global_alpha_setter_callback,
    canvas_context_global_composite_operation_getter_callback,
    canvas_context_global_composite_operation_setter_callback,
    canvas_context_image_smoothing_enabled_getter_callback,
    canvas_context_image_smoothing_enabled_setter_callback,
    canvas_context_image_smoothing_quality_getter_callback,
    canvas_context_image_smoothing_quality_setter_callback, canvas_context_line_cap_getter_callback,
    canvas_context_line_cap_setter_callback, canvas_context_line_dash_offset_getter_callback,
    canvas_context_line_dash_offset_setter_callback, canvas_context_line_join_getter_callback,
    canvas_context_line_join_setter_callback, canvas_context_line_to_callback,
    canvas_context_line_width_getter_callback, canvas_context_line_width_setter_callback,
    canvas_context_measure_text_callback, canvas_context_miter_limit_getter_callback,
    canvas_context_miter_limit_setter_callback, canvas_context_move_to_callback, canvas_context_noop_callback,
    canvas_context_put_image_data_callback, canvas_context_quadratic_curve_to_callback,
    canvas_context_rect_callback, canvas_context_reset_transform_callback, canvas_context_rotate_callback,
    canvas_context_scale_callback, canvas_context_set_line_dash_callback,
    canvas_context_set_transform_callback, canvas_context_stroke_callback,
    canvas_context_stroke_rect_callback, canvas_context_stroke_style_getter_callback,
    canvas_context_stroke_style_setter_callback, canvas_context_stroke_text_callback,
    canvas_context_transform_callback, canvas_context_translate_callback, canvas_2d_attribute_getter,
    canvas_2d_attribute_setter, canvas_2d_method_callback, canvas_gradient_add_color_stop_callback,
    install_canvas_template_bindings, webgl_lose_context_callback,
};
use crate::web_api_interfaces;
use crate::{
    util::callback_data_index_value, util::throw_type_error, xml_serializer,
};
use moli_webapi_declare::WebApiFunctionTemplate;


/// `readPixels()`：不做光栅化，像素依次取自配置、最近一次整屏清除色，最后补零。
///
/// 配置键为 `canvas.webglData`（WebGL1）与 `canvas.webgl2Data`（WebGL2），值是 Base64 的 RGBA 字节。
/// 非法 receiver 或目标不是 ArrayBufferView 时抛 TypeError。
pub(crate) fn webgl_read_pixels_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WebGLRenderingContext::is_instance(scope, args.this())
        && !web_api_interfaces::WebGL2RenderingContext::is_instance(scope, args.this())
    {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(view) = v8::Local::<v8::ArrayBufferView>::try_from(args.get(6)).ok() else {
        // 空目标是 GL 错误；WebGL2 的数字偏移写入像素缓冲，没有页面可读的结果。
        if args.get(6).is_null_or_undefined() { super::canvas::record_webgl_error(scope, args.this(), 0x0501); return; }
        if !args.get(6).is_number() { throw_type_error(scope, "Failed to execute 'readPixels' on 'WebGLRenderingContext': parameter 7 is not of type 'ArrayBufferView'."); }
        return;
    };
    let width = args.get(2).int32_value(scope).unwrap_or(0).max(0) as usize;
    let height = args.get(3).int32_value(scope).unwrap_or(0).max(0) as usize;
    let byte_count = width
        .saturating_mul(height)
        .saturating_mul(4)
        .min(view.byte_length());
    let clear_color = super::canvas::webgl_known_clear_color(scope, args.this());
    let data = view.data();
    if !data.is_null() && byte_count != 0 {
        let key = if web_api_interfaces::WebGL2RenderingContext::is_instance(scope, args.this()) { "webgl2Data" } else { "webglData" };
        let configured = crate::fingerprint_profile::profile(scope)
                .and_then(|profile| profile.section("canvas")?.get(key)?.as_str().map(str::to_owned))
                .and_then(|encoded| {
                    base64::engine::general_purpose::STANDARD
                        .decode(encoded)
                        .ok()
                });
        unsafe {
            if let Some(bytes) = configured {
                std::ptr::copy_nonoverlapping(
                    bytes.as_ptr(),
                    data.cast::<u8>(),
                    byte_count.min(bytes.len()),
                );
                if bytes.len() < byte_count {
                    std::ptr::write_bytes(
                        data.cast::<u8>().add(bytes.len()),
                        0,
                        byte_count - bytes.len(),
                    );
                }
            } else {
                let color = clear_color.unwrap_or([0; 4]);
                for (offset, value) in color.iter().cycle().take(byte_count).enumerate() {
                    data.cast::<u8>().add(offset).write(*value);
                }
            }
        }
    }
    rv.set_undefined();
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XMLSerializer, enumerable)]
struct XmlSerializerTemplateMethodsDeclaration {
    #[webapi(
        method,
        length = 1,
        callback = xml_serializer::xml_serializer_serialize_to_string_callback
    )]
    serialize_to_string: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CanvasRenderingContext2D, enumerable)]
struct CanvasRenderingContext2dBaselineDeclaration {
    #[webapi(accessor_property, getter = canvas_context_canvas_getter_callback)]
    canvas: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "lang"))]
    lang: (),
    #[webapi(accessor_property, getter = canvas_context_font_getter_callback, setter = canvas_context_font_setter_callback)]
    font: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "textAlign"))]
    text_align: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "textBaseline"))]
    text_baseline: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "direction"))]
    direction: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "fontKerning"))]
    font_kerning: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "fontStretch"))]
    font_stretch: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "fontVariantCaps"))]
    font_variant_caps: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "letterSpacing"))]
    letter_spacing: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "textRendering"))]
    text_rendering: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "wordSpacing"))]
    word_spacing: (),
    #[webapi(accessor_property = "globalCompositeOperation", getter = canvas_context_global_composite_operation_getter_callback, setter = canvas_context_global_composite_operation_setter_callback)]
    global_composite_operation: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "filter"))]
    filter: (),
    #[webapi(accessor_property = "imageSmoothingQuality", getter = canvas_context_image_smoothing_quality_getter_callback, setter = canvas_context_image_smoothing_quality_setter_callback)]
    image_smoothing_quality: (),
    #[webapi(accessor_property = "strokeStyle", getter = canvas_context_stroke_style_getter_callback, setter = canvas_context_stroke_style_setter_callback)]
    stroke_style: (),
    #[webapi(accessor_property = "fillStyle", getter = canvas_context_fill_style_getter_callback, setter = canvas_context_fill_style_setter_callback)]
    fill_style: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "shadowColor"))]
    shadow_color: (),
    #[webapi(accessor_property = "lineCap", getter = canvas_context_line_cap_getter_callback, setter = canvas_context_line_cap_setter_callback)]
    line_cap: (),
    #[webapi(accessor_property = "lineJoin", getter = canvas_context_line_join_getter_callback, setter = canvas_context_line_join_setter_callback)]
    line_join: (),
    #[webapi(accessor_property = "globalAlpha", getter = canvas_context_global_alpha_getter_callback, setter = canvas_context_global_alpha_setter_callback)]
    global_alpha: (),
    #[webapi(accessor_property = "imageSmoothingEnabled", getter = canvas_context_image_smoothing_enabled_getter_callback, setter = canvas_context_image_smoothing_enabled_setter_callback)]
    image_smoothing_enabled: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "shadowOffsetX"))]
    shadow_offset_x: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "shadowOffsetY"))]
    shadow_offset_y: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "shadowBlur"))]
    shadow_blur: (),
    #[webapi(accessor_property = "lineWidth", getter = canvas_context_line_width_getter_callback, setter = canvas_context_line_width_setter_callback)]
    line_width: (),
    #[webapi(accessor_property = "miterLimit", getter = canvas_context_miter_limit_getter_callback, setter = canvas_context_miter_limit_setter_callback)]
    miter_limit: (),
    #[webapi(accessor_property = "lineDashOffset", getter = canvas_context_line_dash_offset_getter_callback, setter = canvas_context_line_dash_offset_setter_callback)]
    line_dash_offset: (),
    #[webapi(method = "clip", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "clip"))]
    clip: (),
    #[webapi(method = "createConicGradient", length = 3, callback = canvas_context_create_conic_gradient_callback)]
    create_conic_gradient: (),
    #[webapi(method = "createImageData", length = 1, callback = canvas_context_create_image_data_callback)]
    create_image_data: (),
    #[webapi(method = "createLinearGradient", length = 4, callback = canvas_context_create_linear_gradient_callback)]
    create_linear_gradient: (),
    #[webapi(method = "createPattern", length = 2, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "createPattern"))]
    create_pattern: (),
    #[webapi(method = "createRadialGradient", length = 6, callback = canvas_context_create_radial_gradient_callback)]
    create_radial_gradient: (),
    #[webapi(method = "drawFocusIfNeeded", length = 1, callback = canvas_context_noop_callback)]
    draw_focus_if_needed: (),
    #[webapi(method = "drawImage", length = 3, callback = canvas_context_draw_image_callback)]
    draw_image: (),
    #[webapi(method, length = 0, callback = canvas_context_fill_callback)]
    fill: (),
    #[webapi(method = "fillText", length = 3, callback = canvas_context_fill_text_callback)]
    fill_text: (),
    #[webapi(method = "getContextAttributes", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "getContextAttributes"))]
    get_context_attributes: (),
    #[webapi(method = "getImageData", length = 4, callback = canvas_context_get_image_data_callback)]
    get_image_data: (),
    #[webapi(method = "getLineDash", length = 0, callback = canvas_context_get_line_dash_callback)]
    get_line_dash: (),
    #[webapi(method = "getTransform", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "getTransform"))]
    get_transform: (),
    #[webapi(method = "isContextLost", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "isContextLost"))]
    is_context_lost: (),
    #[webapi(method = "isPointInPath", length = 2, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "isPointInPath"))]
    is_point_in_path: (),
    #[webapi(method = "isPointInStroke", length = 2, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "isPointInStroke"))]
    is_point_in_stroke: (),
    #[webapi(method = "measureText", length = 1, callback = canvas_context_measure_text_callback)]
    measure_text: (),
    #[webapi(method = "reset", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "reset"))]
    reset: (),
    #[webapi(method = "roundRect", length = 4, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "roundRect"))]
    round_rect: (),
    #[webapi(method = "setLineDash", length = 1, callback = canvas_context_set_line_dash_callback)]
    set_line_dash: (),
    #[webapi(method = "strokeText", length = 3, callback = canvas_context_stroke_text_callback)]
    stroke_text: (),
    #[webapi(method, length = 5, callback = canvas_context_arc_callback)]
    arc: (),
    #[webapi(method = "arcTo", length = 5, callback = canvas_context_arc_to_callback)]
    arc_to: (),
    #[webapi(method = "beginPath", length = 0, callback = canvas_context_begin_path_callback)]
    begin_path: (),
    #[webapi(method = "bezierCurveTo", length = 6, callback = canvas_context_bezier_curve_to_callback)]
    bezier_curve_to: (),
    #[webapi(method = "clearRect", length = 4, callback = canvas_context_clear_rect_callback)]
    clear_rect: (),
    #[webapi(method = "closePath", length = 0, callback = canvas_context_close_path_callback)]
    close_path: (),
    #[webapi(method = "ellipse", length = 7, callback = canvas_context_ellipse_callback)]
    ellipse: (),
    #[webapi(method = "fillRect", length = 4, callback = canvas_context_fill_rect_callback)]
    fill_rect: (),
    #[webapi(method = "lineTo", length = 2, callback = canvas_context_line_to_callback)]
    line_to: (),
    #[webapi(method = "moveTo", length = 2, callback = canvas_context_move_to_callback)]
    move_to: (),
    #[webapi(method = "putImageData", length = 3, callback = canvas_context_put_image_data_callback)]
    put_image_data: (),
    #[webapi(method = "quadraticCurveTo", length = 4, callback = canvas_context_quadratic_curve_to_callback)]
    quadratic_curve_to: (),
    #[webapi(method = "rect", length = 4, callback = canvas_context_rect_callback)]
    rect: (),
    #[webapi(method = "resetTransform", length = 0, callback = canvas_context_reset_transform_callback)]
    reset_transform: (),
    #[webapi(method = "restore", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "restore"))]
    restore: (),
    #[webapi(method = "rotate", length = 1, callback = canvas_context_rotate_callback)]
    rotate: (),
    #[webapi(method = "save", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "save"))]
    save: (),
    #[webapi(method = "scale", length = 2, callback = canvas_context_scale_callback)]
    scale: (),
    #[webapi(method = "setTransform", length = 0, callback = canvas_context_set_transform_callback)]
    set_transform: (),
    #[webapi(method = "stroke", length = 0, callback = canvas_context_stroke_callback)]
    stroke: (),
    #[webapi(method = "strokeRect", length = 4, callback = canvas_context_stroke_rect_callback)]
    stroke_rect: (),
    #[webapi(method = "transform", length = 6, callback = canvas_context_transform_callback)]
    transform: (),
    #[webapi(method = "translate", length = 2, callback = canvas_context_translate_callback)]
    translate: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::OffscreenCanvasRenderingContext2D, enumerable)]
struct OffscreenCanvasRenderingContext2dDeclaration {
    #[webapi(accessor_property, getter = canvas_context_canvas_getter_callback)]
    canvas: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "lang"))]
    lang: (),
    #[webapi(accessor_property, getter = canvas_context_font_getter_callback, setter = canvas_context_font_setter_callback)]
    font: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "textAlign"))]
    text_align: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "textBaseline"))]
    text_baseline: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "direction"))]
    direction: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "fontKerning"))]
    font_kerning: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "fontStretch"))]
    font_stretch: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "fontVariantCaps"))]
    font_variant_caps: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "letterSpacing"))]
    letter_spacing: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "textRendering"))]
    text_rendering: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "wordSpacing"))]
    word_spacing: (),
    #[webapi(accessor_property = "globalCompositeOperation", getter = canvas_context_global_composite_operation_getter_callback, setter = canvas_context_global_composite_operation_setter_callback)]
    global_composite_operation: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "filter"))]
    filter: (),
    #[webapi(accessor_property = "imageSmoothingQuality", getter = canvas_context_image_smoothing_quality_getter_callback, setter = canvas_context_image_smoothing_quality_setter_callback)]
    image_smoothing_quality: (),
    #[webapi(accessor_property = "strokeStyle", getter = canvas_context_stroke_style_getter_callback, setter = canvas_context_stroke_style_setter_callback)]
    stroke_style: (),
    #[webapi(accessor_property = "fillStyle", getter = canvas_context_fill_style_getter_callback, setter = canvas_context_fill_style_setter_callback)]
    fill_style: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "shadowColor"))]
    shadow_color: (),
    #[webapi(accessor_property = "lineCap", getter = canvas_context_line_cap_getter_callback, setter = canvas_context_line_cap_setter_callback)]
    line_cap: (),
    #[webapi(accessor_property = "lineJoin", getter = canvas_context_line_join_getter_callback, setter = canvas_context_line_join_setter_callback)]
    line_join: (),
    #[webapi(accessor_property = "globalAlpha", getter = canvas_context_global_alpha_getter_callback, setter = canvas_context_global_alpha_setter_callback)]
    global_alpha: (),
    #[webapi(accessor_property = "imageSmoothingEnabled", getter = canvas_context_image_smoothing_enabled_getter_callback, setter = canvas_context_image_smoothing_enabled_setter_callback)]
    image_smoothing_enabled: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "shadowOffsetX"))]
    shadow_offset_x: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "shadowOffsetY"))]
    shadow_offset_y: (),
    #[webapi(accessor_property, getter = canvas_2d_attribute_getter, setter = canvas_2d_attribute_setter, data = crate::util::v8str(scope, "shadowBlur"))]
    shadow_blur: (),
    #[webapi(accessor_property = "lineWidth", getter = canvas_context_line_width_getter_callback, setter = canvas_context_line_width_setter_callback)]
    line_width: (),
    #[webapi(accessor_property = "miterLimit", getter = canvas_context_miter_limit_getter_callback, setter = canvas_context_miter_limit_setter_callback)]
    miter_limit: (),
    #[webapi(accessor_property = "lineDashOffset", getter = canvas_context_line_dash_offset_getter_callback, setter = canvas_context_line_dash_offset_setter_callback)]
    line_dash_offset: (),
    #[webapi(method = "clip", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "clip"))]
    clip: (),
    #[webapi(method = "createConicGradient", length = 3, callback = canvas_context_create_conic_gradient_callback)]
    create_conic_gradient: (),
    #[webapi(method = "createImageData", length = 1, callback = canvas_context_create_image_data_callback)]
    create_image_data: (),
    #[webapi(method = "createLinearGradient", length = 4, callback = canvas_context_create_linear_gradient_callback)]
    create_linear_gradient: (),
    #[webapi(method = "createPattern", length = 2, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "createPattern"))]
    create_pattern: (),
    #[webapi(method = "createRadialGradient", length = 6, callback = canvas_context_create_radial_gradient_callback)]
    create_radial_gradient: (),
    #[webapi(method = "drawImage", length = 3, callback = canvas_context_draw_image_callback)]
    draw_image: (),
    #[webapi(method, length = 0, callback = canvas_context_fill_callback)]
    fill: (),
    #[webapi(method = "fillText", length = 3, callback = canvas_context_fill_text_callback)]
    fill_text: (),
    #[webapi(method = "getImageData", length = 4, callback = canvas_context_get_image_data_callback)]
    get_image_data: (),
    #[webapi(method = "getLineDash", length = 0, callback = canvas_context_get_line_dash_callback)]
    get_line_dash: (),
    #[webapi(method = "getTransform", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "getTransform"))]
    get_transform: (),
    #[webapi(method = "isContextLost", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "isContextLost"))]
    is_context_lost: (),
    #[webapi(method = "isPointInPath", length = 2, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "isPointInPath"))]
    is_point_in_path: (),
    #[webapi(method = "isPointInStroke", length = 2, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "isPointInStroke"))]
    is_point_in_stroke: (),
    #[webapi(method = "measureText", length = 1, callback = canvas_context_measure_text_callback)]
    measure_text: (),
    #[webapi(method = "reset", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "reset"))]
    reset: (),
    #[webapi(method = "roundRect", length = 4, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "roundRect"))]
    round_rect: (),
    #[webapi(method = "setLineDash", length = 1, callback = canvas_context_set_line_dash_callback)]
    set_line_dash: (),
    #[webapi(method = "strokeText", length = 3, callback = canvas_context_stroke_text_callback)]
    stroke_text: (),
    #[webapi(method, length = 5, callback = canvas_context_arc_callback)]
    arc: (),
    #[webapi(method = "arcTo", length = 5, callback = canvas_context_arc_to_callback)]
    arc_to: (),
    #[webapi(method = "beginPath", length = 0, callback = canvas_context_begin_path_callback)]
    begin_path: (),
    #[webapi(method = "bezierCurveTo", length = 6, callback = canvas_context_bezier_curve_to_callback)]
    bezier_curve_to: (),
    #[webapi(method = "clearRect", length = 4, callback = canvas_context_clear_rect_callback)]
    clear_rect: (),
    #[webapi(method = "closePath", length = 0, callback = canvas_context_close_path_callback)]
    close_path: (),
    #[webapi(method = "ellipse", length = 7, callback = canvas_context_ellipse_callback)]
    ellipse: (),
    #[webapi(method = "fillRect", length = 4, callback = canvas_context_fill_rect_callback)]
    fill_rect: (),
    #[webapi(method = "lineTo", length = 2, callback = canvas_context_line_to_callback)]
    line_to: (),
    #[webapi(method = "moveTo", length = 2, callback = canvas_context_move_to_callback)]
    move_to: (),
    #[webapi(method = "putImageData", length = 3, callback = canvas_context_put_image_data_callback)]
    put_image_data: (),
    #[webapi(method = "quadraticCurveTo", length = 4, callback = canvas_context_quadratic_curve_to_callback)]
    quadratic_curve_to: (),
    #[webapi(method = "rect", length = 4, callback = canvas_context_rect_callback)]
    rect: (),
    #[webapi(method = "resetTransform", length = 0, callback = canvas_context_reset_transform_callback)]
    reset_transform: (),
    #[webapi(method = "restore", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "restore"))]
    restore: (),
    #[webapi(method = "rotate", length = 1, callback = canvas_context_rotate_callback)]
    rotate: (),
    #[webapi(method = "save", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "save"))]
    save: (),
    #[webapi(method = "scale", length = 2, callback = canvas_context_scale_callback)]
    scale: (),
    #[webapi(method = "setTransform", length = 0, callback = canvas_context_set_transform_callback)]
    set_transform: (),
    #[webapi(method = "stroke", length = 0, callback = canvas_context_stroke_callback)]
    stroke: (),
    #[webapi(method = "strokeRect", length = 4, callback = canvas_context_stroke_rect_callback)]
    stroke_rect: (),
    #[webapi(method = "transform", length = 6, callback = canvas_context_transform_callback)]
    transform: (),
    #[webapi(method = "translate", length = 2, callback = canvas_context_translate_callback)]
    translate: (),
    #[webapi(method = "getContextAttributes", length = 0, callback = canvas_2d_method_callback, data = crate::util::v8str(scope, "getContextAttributes"))]
    get_context_attributes: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CanvasGradient, enumerable)]
struct CanvasGradientTemplateMethodsDeclaration {
    #[webapi(
        method = "addColorStop",
        length = 2,
        callback = canvas_gradient_add_color_stop_callback
    )]
    add_color_stop: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaRecorder, enumerable)]
struct MediaRecorderPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    stream: (),
    #[webapi(accessor_property = "mimeType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    mime_type: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    state: (),
    #[webapi(accessor_property = "onstart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    onstart: (),
    #[webapi(accessor_property = "onstop", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    onstop: (),
    #[webapi(accessor_property = "ondataavailable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    ondataavailable: (),
    #[webapi(accessor_property = "onpause", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    onpause: (),
    #[webapi(accessor_property = "onresume", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    onresume: (),
    #[webapi(accessor_property = "onerror", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    onerror: (),
    #[webapi(accessor_property = "videoBitsPerSecond", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    video_bits_per_second: (),
    #[webapi(accessor_property = "audioBitsPerSecond", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    audio_bits_per_second: (),
    #[webapi(accessor_property = "audioBitrateMode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    audio_bitrate_mode: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    pause: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    request_data: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    resume: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    start: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "MediaRecorder"))]
    stop: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaRecorder, enumerable)]
struct MediaRecorderStaticDeclaration {
    #[webapi(static_method = "isTypeSupported", length = 1, callback = media_recorder_is_type_supported)]
    is_type_supported: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WEBGLLoseContext, enumerable)]
struct WebGlLoseContextTemplateMethodsDeclaration {
    #[webapi(method = "loseContext", length = 0, callback = webgl_lose_context_callback, data = v8::Boolean::new(scope, true))]
    lose_context: (),

    #[webapi(method = "restoreContext", length = 0, callback = webgl_lose_context_callback, data = v8::Boolean::new(scope, false))]
    restore_context: (),
}

pub(super) fn install_media_file_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    spec_name: &str,
) {
    install_canvas_template_bindings(scope, template, spec_name);
    match spec_name {
        "Blob" => {}
        "ImageData" => {}
        "CanvasGradient" => {
            let proto = template.prototype_template(scope);
            CanvasGradientTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
        }
        "OffscreenCanvas" => {}
        "CanvasRenderingContext2D" => {
            let proto = template.prototype_template(scope);
            CanvasRenderingContext2dBaselineDeclaration::initialize_prototype_template(
                scope, proto,
            );
        }
        "OffscreenCanvasRenderingContext2D" => {
            let proto = template.prototype_template(scope);
            OffscreenCanvasRenderingContext2dDeclaration::initialize_prototype_template(
                scope, proto,
            );
        }
        "MediaRecorder" => {
            MediaRecorderStaticDeclaration::initialize_template(scope, template);
            MediaRecorderPrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "WebGLRenderingContext" | "WebGL2RenderingContext" => {
            webgl::install(scope, template, spec_name)
        }
        "WEBGL_lose_context" => {
            let proto = template.prototype_template(scope);
            WebGlLoseContextTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
        }
        "XMLSerializer" => {
            let proto = template.prototype_template(scope);
            XmlSerializerTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
        }
        _ => {}
    }
}

/// 判断录制类型是否受支持；配置 `media.types[类型].mediaRecorder` 优先，否则按 Chrome 默认规则。
fn media_recorder_is_type_supported<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if args.length() == 0 { throw_type_error(scope, "Failed to execute 'isTypeSupported' on 'MediaRecorder': 1 argument required, but only 0 present."); return; }
    let Some(media_type) = args.get(0).to_string(scope).map(|value| value.to_rust_string_lossy(scope)) else { return; };
    let configured = crate::fingerprint_profile::media_type_value(scope, &media_type, "mediaRecorder").and_then(|value| value.as_bool());
    rv.set_bool(configured.unwrap_or_else(|| moli_web_mime::is_media_recorder_type_supported(&media_type)));
}
