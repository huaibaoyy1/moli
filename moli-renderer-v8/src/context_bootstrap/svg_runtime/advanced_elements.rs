use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEMergeElement, enumerable)]
struct SvgFeMergeElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMergeElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMergeElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMergeElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMergeElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMergeElement"))]
    result: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEMergeNodeElement, enumerable)]
struct SvgFeMergeNodeElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMergeNodeElement"))]
    in1: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEMorphologyElement, enumerable)]
struct SvgFeMorphologyElementConstructorDeclaration {
    #[webapi(constant = "SVG_MORPHOLOGY_OPERATOR_UNKNOWN", value = 0u32, dont_delete)]
    operator_unknown: (),
    #[webapi(constant = "SVG_MORPHOLOGY_OPERATOR_ERODE", value = 1u32, dont_delete)]
    operator_erode: (),
    #[webapi(constant = "SVG_MORPHOLOGY_OPERATOR_DILATE", value = 2u32, dont_delete)]
    operator_dilate: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEMorphologyElement, enumerable)]
struct SvgFeMorphologyElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMorphologyElement"))]
    in1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMorphologyElement"))]
    operator: (),
    #[webapi(accessor_property = "radiusX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMorphologyElement"))]
    radius_x: (),
    #[webapi(accessor_property = "radiusY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMorphologyElement"))]
    radius_y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMorphologyElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMorphologyElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMorphologyElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMorphologyElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEMorphologyElement"))]
    result: (),
    #[webapi(constant = "SVG_MORPHOLOGY_OPERATOR_UNKNOWN", value = 0u32, dont_delete)]
    proto_operator_unknown: (),
    #[webapi(constant = "SVG_MORPHOLOGY_OPERATOR_ERODE", value = 1u32, dont_delete)]
    proto_operator_erode: (),
    #[webapi(constant = "SVG_MORPHOLOGY_OPERATOR_DILATE", value = 2u32, dont_delete)]
    proto_operator_dilate: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFESpecularLightingElement, enumerable)]
struct SvgFeSpecularLightingElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpecularLightingElement"))]
    in1: (),
    #[webapi(accessor_property = "surfaceScale", getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFESpecularLightingElement::surfaceScale"))]
    surface_scale: (),
    #[webapi(accessor_property = "specularConstant", getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFESpecularLightingElement::specularConstant"))]
    specular_constant: (),
    #[webapi(accessor_property = "specularExponent", getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFESpecularLightingElement::specularExponent"))]
    specular_exponent: (),
    #[webapi(accessor_property = "kernelUnitLengthX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpecularLightingElement"))]
    kernel_unit_length_x: (),
    #[webapi(accessor_property = "kernelUnitLengthY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpecularLightingElement"))]
    kernel_unit_length_y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpecularLightingElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpecularLightingElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpecularLightingElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpecularLightingElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpecularLightingElement"))]
    result: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFESpotLightElement, enumerable)]
struct SvgFeSpotLightElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpotLightElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpotLightElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpotLightElement"))]
    z: (),
    #[webapi(accessor_property = "pointsAtX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpotLightElement"))]
    points_at_x: (),
    #[webapi(accessor_property = "pointsAtY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpotLightElement"))]
    points_at_y: (),
    #[webapi(accessor_property = "pointsAtZ", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFESpotLightElement"))]
    points_at_z: (),
    #[webapi(accessor_property = "specularExponent", getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFESpotLightElement::specularExponent"))]
    specular_exponent: (),
    #[webapi(accessor_property = "limitingConeAngle", getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFESpotLightElement::limitingConeAngle"))]
    limiting_cone_angle: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFETileElement, enumerable)]
struct SvgFeTileElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETileElement"))]
    in1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETileElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETileElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETileElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETileElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETileElement"))]
    result: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFETurbulenceElement, enumerable)]
struct SvgFeTurbulenceElementConstructorDeclaration {
    #[webapi(constant = "SVG_TURBULENCE_TYPE_UNKNOWN", value = 0u32, dont_delete)]
    turbulence_type_unknown: (),
    #[webapi(constant = "SVG_TURBULENCE_TYPE_FRACTALNOISE", value = 1u32, dont_delete)]
    turbulence_type_fractal_noise: (),
    #[webapi(constant = "SVG_TURBULENCE_TYPE_TURBULENCE", value = 2u32, dont_delete)]
    turbulence_type_turbulence: (),
    #[webapi(constant = "SVG_STITCHTYPE_UNKNOWN", value = 0u32, dont_delete)]
    stitch_type_unknown: (),
    #[webapi(constant = "SVG_STITCHTYPE_STITCH", value = 1u32, dont_delete)]
    stitch_type_stitch: (),
    #[webapi(constant = "SVG_STITCHTYPE_NOSTITCH", value = 2u32, dont_delete)]
    stitch_type_no_stitch: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFETurbulenceElement, enumerable)]
struct SvgFeTurbulenceElementPrototypeDeclaration {
    #[webapi(accessor_property = "baseFrequencyX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETurbulenceElement"))]
    base_frequency_x: (),
    #[webapi(accessor_property = "baseFrequencyY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETurbulenceElement"))]
    base_frequency_y: (),
    #[webapi(accessor_property = "numOctaves", getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFETurbulenceElement::numOctaves"))]
    num_octaves: (),
    #[webapi(accessor_property, getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFETurbulenceElement::seed"))]
    seed: (),
    #[webapi(accessor_property = "stitchTiles", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETurbulenceElement"))]
    stitch_tiles: (),
    #[webapi(accessor_property = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETurbulenceElement"))]
    type_value: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETurbulenceElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETurbulenceElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETurbulenceElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETurbulenceElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFETurbulenceElement"))]
    result: (),
    #[webapi(constant = "SVG_TURBULENCE_TYPE_UNKNOWN", value = 0u32, dont_delete)]
    proto_turbulence_type_unknown: (),
    #[webapi(constant = "SVG_TURBULENCE_TYPE_FRACTALNOISE", value = 1u32, dont_delete)]
    proto_turbulence_type_fractal_noise: (),
    #[webapi(constant = "SVG_TURBULENCE_TYPE_TURBULENCE", value = 2u32, dont_delete)]
    proto_turbulence_type_turbulence: (),
    #[webapi(constant = "SVG_STITCHTYPE_UNKNOWN", value = 0u32, dont_delete)]
    proto_stitch_type_unknown: (),
    #[webapi(constant = "SVG_STITCHTYPE_STITCH", value = 1u32, dont_delete)]
    proto_stitch_type_stitch: (),
    #[webapi(constant = "SVG_STITCHTYPE_NOSTITCH", value = 2u32, dont_delete)]
    proto_stitch_type_no_stitch: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFilterElement, enumerable)]
struct SvgFilterElementPrototypeDeclaration {
    #[webapi(accessor_property = "filterUnits", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFilterElement"))]
    filter_units: (),
    #[webapi(accessor_property = "primitiveUnits", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFilterElement"))]
    primitive_units: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFilterElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFilterElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFilterElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFilterElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFilterElement"))]
    href: (),
}

/// 按源码基线顺序安装本批 SVG filter 元素模板。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `template`：目标接口模板。
/// - `name`：接口名。
/// # 返回
/// 无；成员直接安装到构造器或 prototype。
/// # 错误
/// 占位 callback 在非法 receiver 上抛出 `TypeError`。
/// # 调用注意事项
/// 仅提供缺失的 WebIDL surface，不实现滤镜行为。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "SVGFEMergeElement" => {
            SvgFeMergeElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEMergeNodeElement" => {
            SvgFeMergeNodeElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEMorphologyElement" => {
            SvgFeMorphologyElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeMorphologyElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFESpecularLightingElement" => {
            SvgFeSpecularLightingElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFESpotLightElement" => {
            SvgFeSpotLightElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFETileElement" => {
            SvgFeTileElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFETurbulenceElement" => {
            SvgFeTurbulenceElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeTurbulenceElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFilterElement" => {
            SvgFilterElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}
