use crate::{native_bridge::node_runtime_and_handle_from_object_or_detached, web_api_interfaces, webidl};
use moli_webapi_declare::{WebApiFunctionTemplate, implements_interface};

const SVG_FILTER_STD_DEVIATION_X_SLOT: &str = "__moliSvgFilterStdDeviationX";
const SVG_FILTER_STD_DEVIATION_Y_SLOT: &str = "__moliSvgFilterStdDeviationY";
const SVG_FILTER_STD_DEVIATION_INDEX_SLOT: &str = "__moliSvgFilterStdDeviationIndex";
const SVG_FILTER_NUMBER_SLOT_PREFIX: &str = "__moliSvgFilterNumber:";

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "setStdDeviation")]
struct SetStdDeviationArgs {
    #[webidl(required, converter = "raw")]
    x: webidl::Float,
    #[webidl(required, converter = "raw")]
    y: webidl::Float,
}

/// 读取单值SVG滤镜属性并返回绑定到原生attribute的SVGAnimatedNumber对象。
///
/// # 参数
/// - `scope`：当前V8作用域。
/// - `args`：包含合法SVG滤镜receiver和`接口名::attribute`元数据。
/// - `rv`：接收稳定的animated-number对象。
///
/// # 返回
/// 返回与receiver和attribute绑定的`SVGAnimatedNumber`；同一属性重复读取保持对象身份。
///
/// # 错误
/// receiver不是声明接口时抛出`TypeError: Illegal invocation`；元数据缺失时返回`undefined`。
///
/// # 调用注意事项
/// 该回调只用于单一数值attribute；列表、枚举和颜色属性必须使用各自的typed实现。
pub(super) fn svg_filter_animated_number_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let metadata = args.data().to_rust_string_lossy(scope);
    let Some((interface, attribute)) = metadata.split_once("::") else {
        rv.set_undefined();
        return;
    };
    if !implements_interface(scope, args.this(), interface) {
        webidl::throw_type_error(scope, "Illegal invocation");
        return;
    }
    let slot = format!("{SVG_FILTER_NUMBER_SLOT_PREFIX}{interface}::{attribute}");
    let animated = crate::util::get_private_value(scope, args.this(), &slot)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .unwrap_or_else(|| {
            let animated = super::builders::build_svg_animated_number_for_attribute(
                scope,
                args.this(),
                attribute,
            );
            crate::util::set_private_value(scope, args.this(), &slot, animated.into());
            animated
        });
    super::builders::sync_svg_animated_number_from_owner_attribute(
        scope,
        animated,
        args.this(),
        attribute,
    );
    rv.set(animated.into());
}

/// 更新 SVG 滤镜的 stdDeviation 属性，并保留现有原型绑定。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `args`：包含 SVG 滤镜 receiver 和两个受限浮点参数。
/// - `_rv`：方法返回值槽；该方法无返回值。
///
/// # 返回
/// 无；两个参数转换成功后一次性写回 `stdDeviation` 属性。
///
/// # 错误
/// 参数转换失败或 receiver 无法映射为 SVG 原生节点时，沿用 WebIDL/原生节点现有错误处理。
///
/// # 调用注意事项
/// 函数只替换原有占位 callback，不改变原型顺序、描述符、方法归属或非法 receiver 合同。
pub(super) fn svg_filter_set_std_deviation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !implements_interface(scope, args.this(), "SVGFEGaussianBlurElement")
        && !implements_interface(scope, args.this(), "SVGFEDropShadowElement")
    {
        webidl::throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<SetStdDeviationArgs>(scope, &args) else {
        return;
    };
    let value = format!("{} {}", f64::from(parsed.x.0), f64::from(parsed.y.0));
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, args.this()) else {
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    let _ = runtime.set_attribute(scope, runtime_ptr, handle, "stdDeviation", &value);
    sync_std_deviation_objects(scope, args.this());
}

fn std_deviation_value(raw: Option<String>, index: usize) -> f64 {
    let values = raw
        .as_deref()
        .unwrap_or_default()
        .split(|value: char| value.is_ascii_whitespace() || value == ',')
        .filter(|value| !value.is_empty())
        .filter_map(super::builders::parse_svg_number_value)
        .collect::<Vec<_>>();
    values.get(index).copied().or_else(|| values.first().copied()).unwrap_or(0.0)
}

/// 读取元素的 `stdDeviation` 文本；`feDropShadow` 缺省为 2，其余缺省为 0。
fn std_deviation_text<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>) -> Option<String> {
    super::builders::svg_owner_attribute_value(scope, owner, "stdDeviation").or_else(|| implements_interface(scope, owner, "SVGFEDropShadowElement").then(|| "2".to_owned()))
}

fn sync_std_deviation_objects<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
) {
    let raw = std_deviation_text(scope, owner);
    let x = std_deviation_value(raw.clone(), 0);
    let y = std_deviation_value(raw, 1);
    for (slot, value) in [
        (SVG_FILTER_STD_DEVIATION_X_SLOT, x),
        (SVG_FILTER_STD_DEVIATION_Y_SLOT, y),
    ] {
        if let Some(animated) = crate::util::get_private_value(scope, owner, slot)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        {
            crate::util::set_private_value(scope, animated, super::SVG_ANIMATED_NUMBER_BASE_VAL_SLOT, v8::Number::new(scope, value).into());
            crate::util::set_private_value(scope, animated, super::SVG_ANIMATED_NUMBER_ANIM_VAL_SLOT, v8::Number::new(scope, value).into());
        }
    }
}

pub(super) fn sync_filter_std_deviation_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
) -> Option<f64> {
    let index = crate::util::get_private_value(scope, animated, SVG_FILTER_STD_DEVIATION_INDEX_SLOT)
        .and_then(|value| value.to_uint32(scope))
        .map(|value| value.value() as usize)?;
    let owner = crate::util::get_private_value(scope, animated, super::SVG_ANIMATED_NUMBER_OWNER_ELEMENT_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    let raw = std_deviation_text(scope, owner);
    let value = std_deviation_value(raw, index);
    let number = v8::Number::new(scope, value).into();
    crate::util::set_private_value(scope, animated, super::SVG_ANIMATED_NUMBER_BASE_VAL_SLOT, number);
    crate::util::set_private_value(scope, animated, super::SVG_ANIMATED_NUMBER_ANIM_VAL_SLOT, number);
    Some(value)
}

pub(super) fn reflect_filter_std_deviation_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    animated: v8::Local<'s, v8::Object>,
    value: f64,
) -> bool {
    let Some(index) = crate::util::get_private_value(scope, animated, SVG_FILTER_STD_DEVIATION_INDEX_SLOT)
        .and_then(|value| value.to_uint32(scope))
        .map(|value| value.value() as usize)
    else { return false; };
    let Some(owner) = crate::util::get_private_value(scope, animated, super::SVG_ANIMATED_NUMBER_OWNER_ELEMENT_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else { return false; };
    let raw = std_deviation_text(scope, owner);
    let mut values = [std_deviation_value(raw.clone(), 0), std_deviation_value(raw, 1)];
    values[index.min(1)] = value;
    let text = format!("{} {}", values[0], values[1]);
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, owner) else { return false; };
    let runtime = unsafe { &mut *runtime_ptr };
    let _ = runtime.set_attribute(scope, runtime_ptr, handle, "stdDeviation", &text);
    sync_std_deviation_objects(scope, owner);
    true
}

fn std_deviation_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    slot: &str,
    index: usize,
) {
    if !implements_interface(scope, args.this(), "SVGFEGaussianBlurElement")
        && !implements_interface(scope, args.this(), "SVGFEDropShadowElement")
    {
        webidl::throw_type_error(scope, "Illegal invocation");
        return;
    }
    let owner = args.this();
    let animated = crate::util::get_private_value(scope, owner, slot)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .unwrap_or_else(|| {
            let raw = std_deviation_text(scope, owner);
            let value = std_deviation_value(raw, index);
            let animated = super::builders::build_svg_animated_number(scope, value);
            super::builders::set_svg_animated_number_owner_attribute(scope, animated, owner, "stdDeviation");
            crate::util::set_private_value(scope, animated, SVG_FILTER_STD_DEVIATION_INDEX_SLOT, v8::Integer::new_from_unsigned(scope, index as u32).into());
            crate::util::set_private_value(scope, owner, slot, animated.into());
            animated
        });
    rv.set(animated.into());
}

pub(super) fn svg_filter_std_deviation_x_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>,
) { std_deviation_getter(scope, args, rv, SVG_FILTER_STD_DEVIATION_X_SLOT, 0); }

pub(super) fn svg_filter_std_deviation_y_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'_, v8::Value>,
) { std_deviation_getter(scope, args, rv, SVG_FILTER_STD_DEVIATION_Y_SLOT, 1); }

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEBlendElement, enumerable)]
struct SvgFeBlendElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEBlendElement"))]
    in1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEBlendElement"))]
    in2: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEBlendElement"))]
    mode: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEBlendElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEBlendElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEBlendElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEBlendElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEBlendElement"))]
    result: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_UNKNOWN", value = 0u32, dont_delete)]
    mode_unknown: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_NORMAL", value = 1u32, dont_delete)]
    mode_normal: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_MULTIPLY", value = 2u32, dont_delete)]
    mode_multiply: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_SCREEN", value = 3u32, dont_delete)]
    mode_screen: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_DARKEN", value = 4u32, dont_delete)]
    mode_darken: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_LIGHTEN", value = 5u32, dont_delete)]
    mode_lighten: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_OVERLAY", value = 6u32, dont_delete)]
    mode_overlay: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_COLOR_DODGE", value = 7u32, dont_delete)]
    mode_color_dodge: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_COLOR_BURN", value = 8u32, dont_delete)]
    mode_color_burn: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_HARD_LIGHT", value = 9u32, dont_delete)]
    mode_hard_light: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_SOFT_LIGHT", value = 10u32, dont_delete)]
    mode_soft_light: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_DIFFERENCE", value = 11u32, dont_delete)]
    mode_difference: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_EXCLUSION", value = 12u32, dont_delete)]
    mode_exclusion: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_HUE", value = 13u32, dont_delete)]
    mode_hue: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_SATURATION", value = 14u32, dont_delete)]
    mode_saturation: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_COLOR", value = 15u32, dont_delete)]
    mode_color: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_LUMINOSITY", value = 16u32, dont_delete)]
    mode_luminosity: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEColorMatrixElement, enumerable)]
struct SvgFeColorMatrixElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEColorMatrixElement"))]
    in1: (),
    #[webapi(accessor_property = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEColorMatrixElement"))]
    type_: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEColorMatrixElement"))]
    values: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEColorMatrixElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEColorMatrixElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEColorMatrixElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEColorMatrixElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEColorMatrixElement"))]
    result: (),
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_UNKNOWN", value = 0u32, dont_delete)]
    type_unknown: (),
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_MATRIX", value = 1u32, dont_delete)]
    type_matrix: (),
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_SATURATE", value = 2u32, dont_delete)]
    type_saturate: (),
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_HUEROTATE", value = 3u32, dont_delete)]
    type_huerotate: (),
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_LUMINANCETOALPHA", value = 4u32, dont_delete)]
    type_luminance_to_alpha: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFECompositeElement, enumerable)]
struct SvgFeCompositeElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFECompositeElement"))]
    in2: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFECompositeElement"))]
    in1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFECompositeElement"))]
    operator: (),
    #[webapi(accessor_property, getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFECompositeElement::k1"))]
    k1: (),
    #[webapi(accessor_property, getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFECompositeElement::k2"))]
    k2: (),
    #[webapi(accessor_property, getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFECompositeElement::k3"))]
    k3: (),
    #[webapi(accessor_property, getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFECompositeElement::k4"))]
    k4: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFECompositeElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFECompositeElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFECompositeElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFECompositeElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFECompositeElement"))]
    result: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_UNKNOWN", value = 0u32, dont_delete)]
    operator_unknown: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_OVER", value = 1u32, dont_delete)]
    operator_over: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_IN", value = 2u32, dont_delete)]
    operator_in: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_OUT", value = 3u32, dont_delete)]
    operator_out: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_ATOP", value = 4u32, dont_delete)]
    operator_atop: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_XOR", value = 5u32, dont_delete)]
    operator_xor: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_ARITHMETIC", value = 6u32, dont_delete)]
    operator_arithmetic: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEConvolveMatrixElement, enumerable)]
struct SvgFeConvolveMatrixElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    in1: (),
    #[webapi(accessor_property = "orderX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    order_x: (),
    #[webapi(accessor_property = "orderY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    order_y: (),
    #[webapi(accessor_property = "kernelMatrix", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    kernel_matrix: (),
    #[webapi(accessor_property, getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement::divisor"))]
    divisor: (),
    #[webapi(accessor_property, getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement::bias"))]
    bias: (),
    #[webapi(accessor_property = "targetX", getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement::targetX"))]
    target_x: (),
    #[webapi(accessor_property = "targetY", getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement::targetY"))]
    target_y: (),
    #[webapi(accessor_property = "edgeMode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    edge_mode: (),
    #[webapi(accessor_property = "kernelUnitLengthX", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    kernel_unit_length_x: (),
    #[webapi(accessor_property = "kernelUnitLengthY", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    kernel_unit_length_y: (),
    #[webapi(accessor_property = "preserveAlpha", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    preserve_alpha: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEConvolveMatrixElement"))]
    result: (),
    #[webapi(constant = "SVG_EDGEMODE_UNKNOWN", value = 0u32, dont_delete)]
    edge_mode_unknown: (),
    #[webapi(constant = "SVG_EDGEMODE_DUPLICATE", value = 1u32, dont_delete)]
    edge_mode_duplicate: (),
    #[webapi(constant = "SVG_EDGEMODE_WRAP", value = 2u32, dont_delete)]
    edge_mode_wrap: (),
    #[webapi(constant = "SVG_EDGEMODE_NONE", value = 3u32, dont_delete)]
    edge_mode_none: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEGaussianBlurElement, enumerable)]
struct SvgFeGaussianBlurElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEGaussianBlurElement"))]
    in1: (),
    #[webapi(accessor_property = "stdDeviationX", getter = super::filter_elements::svg_filter_std_deviation_x_getter)]
    std_deviation_x: (),
    #[webapi(accessor_property = "stdDeviationY", getter = super::filter_elements::svg_filter_std_deviation_y_getter)]
    std_deviation_y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEGaussianBlurElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEGaussianBlurElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEGaussianBlurElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEGaussianBlurElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEGaussianBlurElement"))]
    result: (),
    #[webapi(method = "setStdDeviation", length = 2, callback = super::filter_elements::svg_filter_set_std_deviation, data = crate::util::v8str(scope, "SVGFEGaussianBlurElement"))]
    set_std_deviation: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEOffsetElement, enumerable)]
struct SvgFeOffsetElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEOffsetElement"))]
    in1: (),
    #[webapi(accessor_property, getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFEOffsetElement::dx"))]
    dx: (),
    #[webapi(accessor_property, getter = super::filter_elements::svg_filter_animated_number_getter, data = crate::util::v8str(scope, "SVGFEOffsetElement::dy"))]
    dy: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEOffsetElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEOffsetElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEOffsetElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEOffsetElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEOffsetElement"))]
    result: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEPointLightElement, enumerable)]
struct SvgFePointLightElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEPointLightElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEPointLightElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEPointLightElement"))]
    z: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEFloodElement, enumerable)]
struct SvgFeFloodElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEFloodElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEFloodElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEFloodElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEFloodElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEFloodElement"))]
    result: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEImageElement, enumerable)]
struct SvgFeImageElementPrototypeDeclaration {
    #[webapi(accessor_property = "preserveAspectRatio", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEImageElement"))]
    preserve_aspect_ratio: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEImageElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEImageElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEImageElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEImageElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEImageElement"))]
    result: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEImageElement"))]
    href: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEComponentTransferElement, enumerable)]
struct SvgFeComponentTransferElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEComponentTransferElement"))]
    in1: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEComponentTransferElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEComponentTransferElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEComponentTransferElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEComponentTransferElement"))]
    height: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGFEComponentTransferElement"))]
    result: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEBlendElement, enumerable)]
struct SvgFeBlendElementConstructorDeclaration {
    #[webapi(constant = "SVG_FEBLEND_MODE_UNKNOWN", value = 0u32, dont_delete)]
    mode_unknown: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_NORMAL", value = 1u32, dont_delete)]
    mode_normal: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_MULTIPLY", value = 2u32, dont_delete)]
    mode_multiply: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_SCREEN", value = 3u32, dont_delete)]
    mode_screen: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_DARKEN", value = 4u32, dont_delete)]
    mode_darken: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_LIGHTEN", value = 5u32, dont_delete)]
    mode_lighten: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_OVERLAY", value = 6u32, dont_delete)]
    mode_overlay: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_COLOR_DODGE", value = 7u32, dont_delete)]
    mode_color_dodge: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_COLOR_BURN", value = 8u32, dont_delete)]
    mode_color_burn: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_HARD_LIGHT", value = 9u32, dont_delete)]
    mode_hard_light: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_SOFT_LIGHT", value = 10u32, dont_delete)]
    mode_soft_light: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_DIFFERENCE", value = 11u32, dont_delete)]
    mode_difference: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_EXCLUSION", value = 12u32, dont_delete)]
    mode_exclusion: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_HUE", value = 13u32, dont_delete)]
    mode_hue: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_SATURATION", value = 14u32, dont_delete)]
    mode_saturation: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_COLOR", value = 15u32, dont_delete)]
    mode_color: (),
    #[webapi(constant = "SVG_FEBLEND_MODE_LUMINOSITY", value = 16u32, dont_delete)]
    mode_luminosity: (),
}

macro_rules! empty_constructor {
    ($name:ident, $interface:ident) => {
        #[derive(WebApiFunctionTemplate)]
        #[webapi(interface = web_api_interfaces::$interface, enumerable)]
        struct $name {}
    };
}

empty_constructor!(SvgFeComponentTransferElementConstructorDeclaration, SVGFEComponentTransferElement);
empty_constructor!(SvgFeGaussianBlurElementConstructorDeclaration, SVGFEGaussianBlurElement);
empty_constructor!(SvgFeOffsetElementConstructorDeclaration, SVGFEOffsetElement);
empty_constructor!(SvgFePointLightElementConstructorDeclaration, SVGFEPointLightElement);
empty_constructor!(SvgFeFloodElementConstructorDeclaration, SVGFEFloodElement);
empty_constructor!(SvgFeImageElementConstructorDeclaration, SVGFEImageElement);

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEColorMatrixElement, enumerable)]
struct SvgFeColorMatrixElementConstructorDeclaration {
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_UNKNOWN", value = 0u32, dont_delete)]
    type_unknown: (),
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_MATRIX", value = 1u32, dont_delete)]
    type_matrix: (),
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_SATURATE", value = 2u32, dont_delete)]
    type_saturate: (),
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_HUEROTATE", value = 3u32, dont_delete)]
    type_huerotate: (),
    #[webapi(constant = "SVG_FECOLORMATRIX_TYPE_LUMINANCETOALPHA", value = 4u32, dont_delete)]
    type_luminance_to_alpha: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFECompositeElement, enumerable)]
struct SvgFeCompositeElementConstructorDeclaration {
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_UNKNOWN", value = 0u32, dont_delete)]
    operator_unknown: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_OVER", value = 1u32, dont_delete)]
    operator_over: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_IN", value = 2u32, dont_delete)]
    operator_in: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_OUT", value = 3u32, dont_delete)]
    operator_out: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_ATOP", value = 4u32, dont_delete)]
    operator_atop: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_XOR", value = 5u32, dont_delete)]
    operator_xor: (),
    #[webapi(constant = "SVG_FECOMPOSITE_OPERATOR_ARITHMETIC", value = 6u32, dont_delete)]
    operator_arithmetic: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGFEConvolveMatrixElement, enumerable)]
struct SvgFeConvolveMatrixElementConstructorDeclaration {
    #[webapi(constant = "SVG_EDGEMODE_UNKNOWN", value = 0u32, dont_delete)]
    edge_mode_unknown: (),
    #[webapi(constant = "SVG_EDGEMODE_DUPLICATE", value = 1u32, dont_delete)]
    edge_mode_duplicate: (),
    #[webapi(constant = "SVG_EDGEMODE_WRAP", value = 2u32, dont_delete)]
    edge_mode_wrap: (),
    #[webapi(constant = "SVG_EDGEMODE_NONE", value = 3u32, dont_delete)]
    edge_mode_none: (),
}

/// 按浏览器源码顺序安装本批 SVG 滤镜元素的构造器常量和 prototype 成员。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `template`：目标 SVG 滤镜接口模板。
/// - `name`：接口名，用于选择对应声明。
/// # 返回
/// 无；成员直接写入构造器模板或 prototype 模板。
/// # 错误
/// 非法 receiver 由 bulk callback 抛出 `TypeError`；模板安装错误沿用声明层处理。
/// # 调用注意事项
/// 本批接口当前仅提供 shape 和空调用，不实现滤镜计算逻辑。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "SVGFEBlendElement" => {
            SvgFeBlendElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeBlendElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEColorMatrixElement" => {
            SvgFeColorMatrixElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeColorMatrixElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFECompositeElement" => {
            SvgFeCompositeElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeCompositeElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEConvolveMatrixElement" => {
            SvgFeConvolveMatrixElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeConvolveMatrixElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEGaussianBlurElement" => {
            SvgFeGaussianBlurElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeGaussianBlurElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEOffsetElement" => {
            SvgFeOffsetElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeOffsetElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEPointLightElement" => {
            SvgFePointLightElementConstructorDeclaration::initialize_template(scope, template);
            SvgFePointLightElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEFloodElement" => {
            SvgFeFloodElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeFloodElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEImageElement" => {
            SvgFeImageElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeImageElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SVGFEComponentTransferElement" => {
            SvgFeComponentTransferElementConstructorDeclaration::initialize_template(scope, template);
            SvgFeComponentTransferElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}
