use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAElement, enumerable)]
struct SvgAElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAElement"))]
    target: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAElement"))]
    download: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAElement"))]
    ping: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAElement"))]
    rel: (),
    #[webapi(accessor_property = "relList", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAElement"))]
    rel_list: (),
    #[webapi(accessor_property = "hreflang", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAElement"))]
    hreflang: (),
    #[webapi(accessor_property = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAElement"))]
    type_: (),
    #[webapi(accessor_property = "referrerPolicy", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAElement"))]
    referrer_policy: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAElement"))]
    href: (),
    #[webapi(accessor_property = "interestForElement", getter = crate::native_bridge::element::html_reflection::getter, setter = crate::native_bridge::element::html_reflection::setter, data = crate::native_bridge::element::html_reflection::data(scope, "SVGAElement.interestForElement"))]
    interest_for_element: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimationElement, enumerable)]
struct SvgAnimationElementPrototypeDeclaration {
    #[webapi(accessor_property = "targetElement", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    target_element: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    onbegin: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    onend: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    onrepeat: (),
    #[webapi(accessor_property = "requiredExtensions", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    required_extensions: (),
    #[webapi(accessor_property = "systemLanguage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    system_language: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    begin_element: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    begin_element_at: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    end_element: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    end_element_at: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    get_current_time: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    get_simple_duration: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGAnimationElement"))]
    get_start_time: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGClipPathElement, enumerable)]
struct SvgClipPathElementPrototypeDeclaration {
    #[webapi(accessor_property = "clipPathUnits", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGClipPathElement"))]
    clip_path_units: (),
    #[webapi(accessor_property, getter = super::callbacks::svg_graphics_transform_getter, receiver = web_api_interfaces::SVGClipPathElement::is_instance)]
    transform: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGComponentTransferFunctionElement, enumerable)]
struct SvgComponentTransferFunctionElementConstructorDeclaration {
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_UNKNOWN", value = 0u32, dont_delete)]
    unknown: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_IDENTITY", value = 1u32, dont_delete)]
    identity: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_TABLE", value = 2u32, dont_delete)]
    table: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_DISCRETE", value = 3u32, dont_delete)]
    discrete: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_LINEAR", value = 4u32, dont_delete)]
    linear: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_GAMMA", value = 5u32, dont_delete)]
    gamma: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGComponentTransferFunctionElement, enumerable)]
struct SvgComponentTransferFunctionElementPrototypeDeclaration {
    #[webapi(accessor_property = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGComponentTransferFunctionElement"))]
    type_: (),
    #[webapi(accessor_property = "tableValues", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGComponentTransferFunctionElement"))]
    table_values: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGComponentTransferFunctionElement"))]
    slope: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGComponentTransferFunctionElement"))]
    intercept: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGComponentTransferFunctionElement"))]
    amplitude: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGComponentTransferFunctionElement"))]
    exponent: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGComponentTransferFunctionElement"))]
    offset: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_UNKNOWN", value = 0u32, dont_delete)]
    unknown: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_IDENTITY", value = 1u32, dont_delete)]
    identity: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_TABLE", value = 2u32, dont_delete)]
    table: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_DISCRETE", value = 3u32, dont_delete)]
    discrete: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_LINEAR", value = 4u32, dont_delete)]
    linear: (),
    #[webapi(constant = "SVG_FECOMPONENTTRANSFER_TYPE_GAMMA", value = 5u32, dont_delete)]
    gamma: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEDiffuseLightingElement, enumerable)]
struct SvgFeDiffuseLightingElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    in1: (),
    #[webapi(accessor_property = "surfaceScale", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    surface_scale: (),
    #[webapi(accessor_property = "diffuseConstant", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    diffuse_constant: (),
    #[webapi(accessor_property = "kernelUnitLengthX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    kernel_unit_length_x: (),
    #[webapi(accessor_property = "kernelUnitLengthY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    kernel_unit_length_y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDiffuseLightingElement"))]
    result: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEDisplacementMapElement, enumerable)]
struct SvgFeDisplacementMapElementConstructorDeclaration {
    #[webapi(constant = "SVG_CHANNEL_UNKNOWN", value = 0u32, dont_delete)]
    unknown: (),
    #[webapi(constant = "SVG_CHANNEL_R", value = 1u32, dont_delete)]
    red: (),
    #[webapi(constant = "SVG_CHANNEL_G", value = 2u32, dont_delete)]
    green: (),
    #[webapi(constant = "SVG_CHANNEL_B", value = 3u32, dont_delete)]
    blue: (),
    #[webapi(constant = "SVG_CHANNEL_A", value = 4u32, dont_delete)]
    alpha: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEDisplacementMapElement, enumerable)]
struct SvgFeDisplacementMapElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    in1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    in2: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    scale: (),
    #[webapi(accessor_property = "xChannelSelector", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    x_channel_selector: (),
    #[webapi(accessor_property = "yChannelSelector", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    y_channel_selector: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDisplacementMapElement"))]
    result: (),
    #[webapi(constant = "SVG_CHANNEL_UNKNOWN", value = 0u32, dont_delete)]
    unknown: (),
    #[webapi(constant = "SVG_CHANNEL_R", value = 1u32, dont_delete)]
    red: (),
    #[webapi(constant = "SVG_CHANNEL_G", value = 2u32, dont_delete)]
    green: (),
    #[webapi(constant = "SVG_CHANNEL_B", value = 3u32, dont_delete)]
    blue: (),
    #[webapi(constant = "SVG_CHANNEL_A", value = 4u32, dont_delete)]
    alpha: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEDistantLightElement, enumerable)]
struct SvgFeDistantLightElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDistantLightElement"))]
    azimuth: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDistantLightElement"))]
    elevation: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEDropShadowElement, enumerable)]
struct SvgFeDropShadowElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    in1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    dx: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    dy: (),
    #[webapi(accessor_property = "stdDeviationX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    std_deviation_x: (),
    #[webapi(accessor_property = "stdDeviationY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    std_deviation_y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    result: (),
    #[webapi(method = "setStdDeviation", length = 2, callback = super::filter_elements::svg_filter_set_std_deviation, data = crate::util::v8str(scope, "SVGFEDropShadowElement"))]
    set_std_deviation: (),
}

/// 按静态原型顺序安装纯占位 SVG 元素成员。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `template`：目标 FunctionTemplate。
/// - `name`：要安装的 SVG 接口名。
/// # 返回
/// 无。
/// # 错误
/// 非法 receiver 由 bulk callback 抛出 TypeError；模板错误沿用现有处理。
/// # 调用注意事项
/// 只处理当前模块列出的接口，不覆盖已有 SVG runtime 实现。
pub(super) fn install<'s>(scope: &mut v8::PinScope<'s, '_, ()>, template: v8::Local<'s, v8::FunctionTemplate>, name: &str) {
    let proto = template.prototype_template(scope);
    match name {
        "SVGAElement" => SvgAElementPrototypeDeclaration::initialize_prototype_template(scope, proto),
        "SVGAnimationElement" => SvgAnimationElementPrototypeDeclaration::initialize_prototype_template(scope, proto),
        "SVGClipPathElement" => SvgClipPathElementPrototypeDeclaration::initialize_prototype_template(scope, proto),
        "SVGComponentTransferFunctionElement" => { SvgComponentTransferFunctionElementConstructorDeclaration::initialize_template(scope, template); SvgComponentTransferFunctionElementPrototypeDeclaration::initialize_prototype_template(scope, proto); }
        "SVGFEDiffuseLightingElement" => SvgFeDiffuseLightingElementPrototypeDeclaration::initialize_prototype_template(scope, proto),
        "SVGFEDisplacementMapElement" => { SvgFeDisplacementMapElementConstructorDeclaration::initialize_template(scope, template); SvgFeDisplacementMapElementPrototypeDeclaration::initialize_prototype_template(scope, proto); }
        "SVGFEDistantLightElement" => SvgFeDistantLightElementPrototypeDeclaration::initialize_prototype_template(scope, proto),
        "SVGFEDropShadowElement" => SvgFeDropShadowElementPrototypeDeclaration::initialize_prototype_template(scope, proto),
        _ => {}
    }
}
