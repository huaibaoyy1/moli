use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGMarkerElement, enumerable)]
struct SvgMarkerElementConstructorDeclaration {
    #[webapi(constant = "SVG_MARKERUNITS_UNKNOWN", value = 0u32, dont_delete)]
    marker_units_unknown: (),
    #[webapi(constant = "SVG_MARKERUNITS_USERSPACEONUSE", value = 1u32, dont_delete)]
    marker_units_user_space_on_use: (),
    #[webapi(constant = "SVG_MARKERUNITS_STROKEWIDTH", value = 2u32, dont_delete)]
    marker_units_stroke_width: (),
    #[webapi(constant = "SVG_MARKER_ORIENT_UNKNOWN", value = 0u32, dont_delete)]
    marker_orient_unknown: (),
    #[webapi(constant = "SVG_MARKER_ORIENT_AUTO", value = 1u32, dont_delete)]
    marker_orient_auto: (),
    #[webapi(constant = "SVG_MARKER_ORIENT_ANGLE", value = 2u32, dont_delete)]
    marker_orient_angle: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGMarkerElement, enumerable)]
struct SvgMarkerElementPrototypeDeclaration {
    #[webapi(accessor_property = "refX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    ref_x: (),
    #[webapi(accessor_property = "refY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    ref_y: (),
    #[webapi(accessor_property = "markerUnits", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    marker_units: (),
    #[webapi(accessor_property = "markerWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    marker_width: (),
    #[webapi(accessor_property = "markerHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    marker_height: (),
    #[webapi(accessor_property = "orientType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    orient_type: (),
    #[webapi(accessor_property = "orientAngle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    orient_angle: (),
    #[webapi(accessor_property = "viewBox", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    view_box: (),
    #[webapi(accessor_property = "preserveAspectRatio", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    preserve_aspect_ratio: (),
    #[webapi(constant = "SVG_MARKERUNITS_UNKNOWN", value = 0u32, dont_delete)]
    proto_marker_units_unknown: (),
    #[webapi(constant = "SVG_MARKERUNITS_USERSPACEONUSE", value = 1u32, dont_delete)]
    proto_marker_units_user_space_on_use: (),
    #[webapi(constant = "SVG_MARKERUNITS_STROKEWIDTH", value = 2u32, dont_delete)]
    proto_marker_units_stroke_width: (),
    #[webapi(constant = "SVG_MARKER_ORIENT_UNKNOWN", value = 0u32, dont_delete)]
    proto_marker_orient_unknown: (),
    #[webapi(constant = "SVG_MARKER_ORIENT_AUTO", value = 1u32, dont_delete)]
    proto_marker_orient_auto: (),
    #[webapi(constant = "SVG_MARKER_ORIENT_ANGLE", value = 2u32, dont_delete)]
    proto_marker_orient_angle: (),
    #[webapi(method = "setOrientToAngle", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    set_orient_to_angle: (),
    #[webapi(method = "setOrientToAuto", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGMarkerElement"))]
    set_orient_to_auto: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGMaskElement, enumerable)]
struct SvgMaskElementPrototypeDeclaration {
    #[webapi(accessor_property = "maskUnits", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMaskElement"))]
    mask_units: (),
    #[webapi(accessor_property = "maskContentUnits", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMaskElement"))]
    mask_content_units: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMaskElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMaskElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMaskElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMaskElement"))]
    height: (),
    #[webapi(accessor_property = "requiredExtensions", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMaskElement"))]
    required_extensions: (),
    #[webapi(accessor_property = "systemLanguage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMaskElement"))]
    system_language: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGStopElement, enumerable)]
struct SvgStopElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGStopElement"))]
    offset: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGViewElement, enumerable)]
struct SvgViewElementConstructorDeclaration {
    #[webapi(constant = "SVG_ZOOMANDPAN_UNKNOWN", value = 0u32, dont_delete)]
    zoom_and_pan_unknown: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_DISABLE", value = 1u32, dont_delete)]
    zoom_and_pan_disable: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_MAGNIFY", value = 2u32, dont_delete)]
    zoom_and_pan_magnify: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGViewElement, enumerable)]
struct SvgViewElementPrototypeDeclaration {
    #[webapi(accessor_property = "viewBox", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGViewElement"))]
    view_box: (),
    #[webapi(accessor_property = "preserveAspectRatio", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGViewElement"))]
    preserve_aspect_ratio: (),
    #[webapi(accessor_property = "zoomAndPan", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGViewElement"))]
    zoom_and_pan: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_UNKNOWN", value = 0u32, dont_delete)]
    proto_zoom_and_pan_unknown: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_DISABLE", value = 1u32, dont_delete)]
    proto_zoom_and_pan_disable: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_MAGNIFY", value = 2u32, dont_delete)]
    proto_zoom_and_pan_magnify: (),
}

/// 按 surface_order 基线安装 Marker、Mask、Stop、View 四类 SVG 元素的源码顺序成员。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `template`：目标 SVG 元素的 FunctionTemplate。
/// - `name`：接口名，用于选择声明。
/// # 返回
/// 无；成员直接写入构造器或 prototype。
/// # 错误
/// 非法 receiver 由 bulk callback 抛出 `TypeError`；模板安装错误沿用声明层处理。
/// # 调用注意事项
/// 当前仅补齐 API shape 和顺序，不实现 SVG 绘制逻辑。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "SVGMarkerElement" => {
            SvgMarkerElementConstructorDeclaration::initialize_template(scope, template);
            SvgMarkerElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGMaskElement" => {
            SvgMaskElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGStopElement" => {
            SvgStopElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGViewElement" => {
            SvgViewElementConstructorDeclaration::initialize_template(scope, template);
            SvgViewElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}
