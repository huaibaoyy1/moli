use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGLinearGradientElement, enumerable)]
struct SvgLinearGradientElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGLinearGradientElement"))]
    x1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGLinearGradientElement"))]
    y1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGLinearGradientElement"))]
    x2: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGLinearGradientElement"))]
    y2: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGMPathElement, enumerable)]
struct SvgMPathElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGMPathElement"))]
    href: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGPolygonElement, enumerable)]
struct SvgPolygonElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPolygonElement"))]
    points: (),
    #[webapi(accessor_property = "animatedPoints", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPolygonElement"))]
    animated_points: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGPolylineElement, enumerable)]
struct SvgPolylineElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPolylineElement"))]
    points: (),
    #[webapi(accessor_property = "animatedPoints", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPolylineElement"))]
    animated_points: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGPreserveAspectRatio, enumerable)]
struct SvgPreserveAspectRatioConstructorDeclaration {
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_UNKNOWN", value = 0u32, dont_delete)]
    preserve_aspect_ratio_unknown: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_NONE", value = 1u32, dont_delete)]
    preserve_aspect_ratio_none: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMINYMIN", value = 2u32, dont_delete)]
    preserve_aspect_ratio_x_min_y_min: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMIDYMIN", value = 3u32, dont_delete)]
    preserve_aspect_ratio_x_mid_y_min: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMAXYMIN", value = 4u32, dont_delete)]
    preserve_aspect_ratio_x_max_y_min: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMINYMID", value = 5u32, dont_delete)]
    preserve_aspect_ratio_x_min_y_mid: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMIDYMID", value = 6u32, dont_delete)]
    preserve_aspect_ratio_x_mid_y_mid: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMAXYMID", value = 7u32, dont_delete)]
    preserve_aspect_ratio_x_max_y_mid: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMINYMAX", value = 8u32, dont_delete)]
    preserve_aspect_ratio_x_min_y_max: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMIDYMAX", value = 9u32, dont_delete)]
    preserve_aspect_ratio_x_mid_y_max: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMAXYMAX", value = 10u32, dont_delete)]
    preserve_aspect_ratio_x_max_y_max: (),
    #[webapi(constant = "SVG_MEETORSLICE_UNKNOWN", value = 0u32, dont_delete)]
    meet_or_slice_unknown: (),
    #[webapi(constant = "SVG_MEETORSLICE_MEET", value = 1u32, dont_delete)]
    meet_or_slice_meet: (),
    #[webapi(constant = "SVG_MEETORSLICE_SLICE", value = 2u32, dont_delete)]
    meet_or_slice_slice: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGPreserveAspectRatio, enumerable)]
struct SvgPreserveAspectRatioPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGPreserveAspectRatio"))]
    align: (),
    #[webapi(accessor_property = "meetOrSlice", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGPreserveAspectRatio"))]
    meet_or_slice: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_UNKNOWN", value = 0u32, dont_delete)]
    proto_preserve_aspect_ratio_unknown: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_NONE", value = 1u32, dont_delete)]
    proto_preserve_aspect_ratio_none: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMINYMIN", value = 2u32, dont_delete)]
    proto_preserve_aspect_ratio_x_min_y_min: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMIDYMIN", value = 3u32, dont_delete)]
    proto_preserve_aspect_ratio_x_mid_y_min: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMAXYMIN", value = 4u32, dont_delete)]
    proto_preserve_aspect_ratio_x_max_y_min: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMINYMID", value = 5u32, dont_delete)]
    proto_preserve_aspect_ratio_x_min_y_mid: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMIDYMID", value = 6u32, dont_delete)]
    proto_preserve_aspect_ratio_x_mid_y_mid: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMAXYMID", value = 7u32, dont_delete)]
    proto_preserve_aspect_ratio_x_max_y_mid: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMINYMAX", value = 8u32, dont_delete)]
    proto_preserve_aspect_ratio_x_min_y_max: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMIDYMAX", value = 9u32, dont_delete)]
    proto_preserve_aspect_ratio_x_mid_y_max: (),
    #[webapi(constant = "SVG_PRESERVEASPECTRATIO_XMAXYMAX", value = 10u32, dont_delete)]
    proto_preserve_aspect_ratio_x_max_y_max: (),
    #[webapi(constant = "SVG_MEETORSLICE_UNKNOWN", value = 0u32, dont_delete)]
    proto_meet_or_slice_unknown: (),
    #[webapi(constant = "SVG_MEETORSLICE_MEET", value = 1u32, dont_delete)]
    proto_meet_or_slice_meet: (),
    #[webapi(constant = "SVG_MEETORSLICE_SLICE", value = 2u32, dont_delete)]
    proto_meet_or_slice_slice: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGRadialGradientElement, enumerable)]
struct SvgRadialGradientElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGRadialGradientElement"))]
    cx: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGRadialGradientElement"))]
    cy: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGRadialGradientElement"))]
    r: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGRadialGradientElement"))]
    fx: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGRadialGradientElement"))]
    fy: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGRadialGradientElement"))]
    fr: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGSymbolElement, enumerable)]
struct SvgSymbolElementPrototypeDeclaration {
    #[webapi(accessor_property = "viewBox", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGSymbolElement"))]
    view_box: (),
    #[webapi(accessor_property = "preserveAspectRatio", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGSymbolElement"))]
    preserve_aspect_ratio: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGTextPathElement, enumerable)]
struct SvgTextPathElementConstructorDeclaration {
    #[webapi(constant = "TEXTPATH_METHODTYPE_UNKNOWN", value = 0u32, dont_delete)]
    method_type_unknown: (),
    #[webapi(constant = "TEXTPATH_METHODTYPE_ALIGN", value = 1u32, dont_delete)]
    method_type_align: (),
    #[webapi(constant = "TEXTPATH_METHODTYPE_STRETCH", value = 2u32, dont_delete)]
    method_type_stretch: (),
    #[webapi(constant = "TEXTPATH_SPACINGTYPE_UNKNOWN", value = 0u32, dont_delete)]
    spacing_type_unknown: (),
    #[webapi(constant = "TEXTPATH_SPACINGTYPE_AUTO", value = 1u32, dont_delete)]
    spacing_type_auto: (),
    #[webapi(constant = "TEXTPATH_SPACINGTYPE_EXACT", value = 2u32, dont_delete)]
    spacing_type_exact: (),
    #[webapi(constant = "TEXTPATH_SIDETYPE_UNKNOWN", value = 0u32, dont_delete)]
    side_type_unknown: (),
    #[webapi(constant = "TEXTPATH_SIDETYPE_LEFT", value = 1u32, dont_delete)]
    side_type_left: (),
    #[webapi(constant = "TEXTPATH_SIDETYPE_RIGHT", value = 2u32, dont_delete)]
    side_type_right: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGTextPathElement, enumerable)]
struct SvgTextPathElementPrototypeDeclaration {
    #[webapi(accessor_property = "startOffset", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGTextPathElement"))]
    start_offset: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGTextPathElement"))]
    method: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGTextPathElement"))]
    spacing: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGTextPathElement"))]
    href: (),
    #[webapi(constant = "TEXTPATH_METHODTYPE_UNKNOWN", value = 0u32, dont_delete)]
    proto_method_type_unknown: (),
    #[webapi(constant = "TEXTPATH_METHODTYPE_ALIGN", value = 1u32, dont_delete)]
    proto_method_type_align: (),
    #[webapi(constant = "TEXTPATH_METHODTYPE_STRETCH", value = 2u32, dont_delete)]
    proto_method_type_stretch: (),
    #[webapi(constant = "TEXTPATH_SPACINGTYPE_UNKNOWN", value = 0u32, dont_delete)]
    proto_spacing_type_unknown: (),
    #[webapi(constant = "TEXTPATH_SPACINGTYPE_AUTO", value = 1u32, dont_delete)]
    proto_spacing_type_auto: (),
    #[webapi(constant = "TEXTPATH_SPACINGTYPE_EXACT", value = 2u32, dont_delete)]
    proto_spacing_type_exact: (),
    #[webapi(constant = "TEXTPATH_SIDETYPE_UNKNOWN", value = 0u32, dont_delete)]
    proto_side_type_unknown: (),
    #[webapi(constant = "TEXTPATH_SIDETYPE_LEFT", value = 1u32, dont_delete)]
    proto_side_type_left: (),
    #[webapi(constant = "TEXTPATH_SIDETYPE_RIGHT", value = 2u32, dont_delete)]
    proto_side_type_right: (),
}

/// 按 surface_order 基线安装本批 SVG 元素和值接口。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `template`：目标接口模板。
/// - `name`：接口名。
/// # 返回
/// 无；成员直接写入构造器或 prototype。
/// # 错误
/// 非法 receiver 由 bulk callback 抛出 `TypeError`。
/// # 调用注意事项
/// 仅补齐 WebIDL surface，不实现绘制或几何行为。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "SVGLinearGradientElement" => {
            SvgLinearGradientElementPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "SVGMPathElement" => {
            SvgMPathElementPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "SVGPolygonElement" => {
            SvgPolygonElementPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "SVGPolylineElement" => {
            SvgPolylineElementPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "SVGPreserveAspectRatio" => {
            SvgPreserveAspectRatioConstructorDeclaration::initialize_template(scope, template);
            SvgPreserveAspectRatioPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "SVGRadialGradientElement" => {
            SvgRadialGradientElementPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "SVGSymbolElement" => {
            SvgSymbolElementPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "SVGTextPathElement" => {
            SvgTextPathElementConstructorDeclaration::initialize_template(scope, template);
            SvgTextPathElementPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        _ => {}
    }
}
