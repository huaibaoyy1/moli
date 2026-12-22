use super::builders::*;
use super::*;
use crate::util::serialize_v8_array;
use crate::web_api_interfaces;

const SVG_RECT_ANIMATED_LENGTH_ATTRIBUTES: &[&str] = &["x", "y", "width", "height", "rx", "ry"];
const SVG_CIRCLE_ANIMATED_LENGTH_ATTRIBUTES: &[&str] = &["cx", "cy", "r"];
const SVG_ELLIPSE_ANIMATED_LENGTH_ATTRIBUTES: &[&str] = &["cx", "cy", "rx", "ry"];
const SVG_LINE_ANIMATED_LENGTH_ATTRIBUTES: &[&str] = &["x1", "y1", "x2", "y2"];
const SVG_BOX_ANIMATED_LENGTH_ATTRIBUTES: &[&str] = &["x", "y", "width", "height"];
const SVG_LENGTH_ACCESSOR_NAMES: &[&str] = &[
    "unitType",
    "value",
    "valueInSpecifiedUnits",
    "valueAsString",
];
const SVG_ANIMATED_ACCESSOR_NAMES: &[&str] = &["baseVal", "animVal"];
const SVG_TRANSFORM_ACCESSOR_NAMES: &[&str] = &["type", "matrix", "angle"];
const SVG_MATRIX_ACCESSOR_NAMES: &[&str] = &["a", "b", "c", "d", "e", "f"];

const SVG_TEXT_POSITIONING_LIST_ATTRIBUTES: &[(&str, &str, SvgListKind)] = &[
    ("x", SVG_TEXT_POSITIONING_X_SLOT, SvgListKind::Length),
    ("y", SVG_TEXT_POSITIONING_Y_SLOT, SvgListKind::Length),
    ("dx", SVG_TEXT_POSITIONING_DX_SLOT, SvgListKind::Length),
    ("dy", SVG_TEXT_POSITIONING_DY_SLOT, SvgListKind::Length),
    (
        "rotate",
        SVG_TEXT_POSITIONING_ROTATE_SLOT,
        SvgListKind::Number,
    ),
];

fn require_svg_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    interface: &str,
    member: &str,
) -> bool {
    if web_api_interfaces::descriptor(interface)
        .is_some_and(|interface| interface.is_instance(scope, receiver))
    {
        return true;
    }
    webidl::throw_type_error(
        scope,
        &format!("{interface}.{member} called on incompatible receiver."),
    );
    false
}

pub(crate) fn svg_element_owner_svg_element_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        crate::native_bridge::node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        webidl::throw_type_error(
            scope,
            "SVGElement.ownerSVGElement called on incompatible receiver.",
        );
        return;
    };
    let owner_handle = {
        let runtime = unsafe { &*runtime_ptr };
        let Some(node) = runtime.dom_host().node(handle) else {
            rv.set_null();
            return;
        };
        if node.namespace() != Some(crate::native_bridge::document::SVG_NS) {
            webidl::throw_type_error(
                scope,
                "SVGElement.ownerSVGElement called on incompatible receiver.",
            );
            return;
        }

        // Only an outermost <svg> has the fragment-boundary exception.
        // Other SVG elements still resolve their nearest ancestor <svg>.
        if node.local_name() == Some("svg")
            && node
                .parent_node_id()
                .and_then(|parent| runtime.dom_host().node(parent))
                .is_none_or(|parent| {
                    parent.namespace() != Some(crate::native_bridge::document::SVG_NS)
                        || parent.local_name() == Some("foreignObject")
                })
        {
            rv.set_null();
            return;
        }
        let mut current = node.parent_node_id();
        let mut owner = None;
        while let Some(candidate) = current {
            let Some(ancestor) = runtime.dom_host().node(candidate) else {
                break;
            };
            if ancestor.namespace() == Some(crate::native_bridge::document::SVG_NS)
                && ancestor.local_name() == Some("svg")
            {
                owner = Some(candidate);
                break;
            }
            current = ancestor
                .parent_node_id()
                .or_else(|| runtime.dom_host().shadow_root_host(candidate));
        }
        owner
    };

    let Some(owner) = owner_handle.and_then(|owner| {
        crate::native_bridge::document::detached_native_object_for_handle(scope, runtime_ptr, owner)
    }) else {
        rv.set_null();
        return;
    };
    rv.set(owner.into());
}

pub(super) fn svg_rect_animated_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_element_animated_length_getter(
        scope,
        &args,
        rv,
        SVG_RECT_ANIMATED_LENGTH_ATTRIBUTES,
        "SVGRectElement animated length attributes",
    );
}

pub(super) fn svg_circle_animated_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_element_animated_length_getter(
        scope,
        &args,
        rv,
        SVG_CIRCLE_ANIMATED_LENGTH_ATTRIBUTES,
        "SVGCircleElement animated length attributes",
    );
}

pub(super) fn svg_ellipse_animated_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_element_animated_length_getter(
        scope,
        &args,
        rv,
        SVG_ELLIPSE_ANIMATED_LENGTH_ATTRIBUTES,
        "SVGEllipseElement animated length attributes",
    );
}

pub(super) fn svg_line_animated_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_element_animated_length_getter(
        scope,
        &args,
        rv,
        SVG_LINE_ANIMATED_LENGTH_ATTRIBUTES,
        "SVGLineElement animated length attributes",
    );
}

pub(crate) fn svg_box_animated_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_element_animated_length_getter(
        scope,
        &args,
        rv,
        SVG_BOX_ANIMATED_LENGTH_ATTRIBUTES,
        "SVG graphics box animated length attributes",
    );
}

fn svg_element_animated_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    attributes: &'static [&'static str],
    label: &'static str,
) {
    let Some(name) = callback_data_item(scope, args, attributes, label) else {
        rv.set_undefined();
        return;
    };
    let slot = svg_animated_length_attribute_slot(name);
    let owner = args.this();
    if let Some(value) = get_private_value(scope, owner, slot) {
        if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
            sync_svg_animated_length_from_owner_attribute(scope, object, owner, name);
        }
        rv.set(value);
        return;
    }
    let value = build_svg_animated_length_for_attribute(scope, owner, name);
    set_private_value(scope, owner, slot, value.into());
    rv.set(value.into());
}

pub(super) fn svg_graphics_transform_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_transform_attribute_getter(scope, args, rv, SVG_GRAPHICS_TRANSFORM_SLOT, "transform");
}

pub(super) fn svg_pattern_transform_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_transform_attribute_getter(
        scope,
        args,
        rv,
        SVG_PATTERN_TRANSFORM_SLOT,
        "patternTransform",
    );
}

pub(super) fn svg_gradient_transform_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_transform_attribute_getter(
        scope,
        args,
        rv,
        SVG_GRADIENT_TRANSFORM_SLOT,
        "gradientTransform",
    );
}

pub(super) fn svg_transform_attribute_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    slot: &str,
    attribute: &str,
) {
    let owner = args.this();
    if let Some(value) = get_private_value(scope, owner, slot) {
        if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
            sync_svg_animated_transform_list_from_owner_attribute(scope, object, owner, attribute);
        }
        rv.set(value);
        return;
    }
    let value = build_svg_animated_transform_list_for_attribute(scope, owner, attribute);
    set_private_value(scope, owner, slot, value.into());
    rv.set(value.into());
}

pub(super) fn svg_geometry_path_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let owner = args.this();
    if let Some(value) = get_private_value(scope, owner, SVG_GEOMETRY_PATH_LENGTH_SLOT) {
        if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
            sync_svg_animated_number_from_owner_attribute(scope, object, owner, "pathLength");
        }
        rv.set(value);
        return;
    }
    let value = build_svg_animated_number_for_attribute(scope, owner, "pathLength");
    set_private_value(scope, owner, SVG_GEOMETRY_PATH_LENGTH_SLOT, value.into());
    rv.set(value.into());
}

pub(super) fn svg_text_content_text_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let holder = args.this();
    if let Some(value) = get_private_value(scope, holder, SVG_TEXT_CONTENT_TEXT_LENGTH_SLOT) {
        rv.set(value);
        return;
    }
    let value = build_svg_animated_length(scope, 0.0);
    set_private_value(
        scope,
        holder,
        SVG_TEXT_CONTENT_TEXT_LENGTH_SLOT,
        value.into(),
    );
    rv.set(value.into());
}

pub(super) fn svg_text_content_length_adjust_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(value) = super::reflected::element_value(scope, args.this(), "SVGTextContentElement::lengthAdjust") { rv.set(value); }
}

pub(super) fn svg_text_positioning_list_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((name, slot, kind)) = callback_data_item(
        scope,
        &args,
        SVG_TEXT_POSITIONING_LIST_ATTRIBUTES,
        "SVGTextPositioningElement list attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    let receiver = args.this();
    if let Some(value) = get_private_value(scope, receiver, slot) {
        if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
            sync_svg_animated_value_list_from_owner_attribute(scope, object, receiver, name, kind);
        }
        rv.set(value);
        return;
    }
    let value = build_svg_animated_value_list_for_attribute(scope, receiver, name, kind);
    set_private_value(scope, receiver, slot, value);
    rv.set(value);
}

pub(super) fn svg_animated_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_ANIMATED_ACCESSOR_NAMES,
        "SVGAnimatedLength attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    if !require_svg_receiver(
        scope,
        args.this(),
        "SVGAnimatedLength",
        &format!("{name} getter"),
    ) {
        return;
    }
    let slot = match name {
        "baseVal" => SVG_ANIMATED_LENGTH_BASE_VAL_SLOT,
        "animVal" => SVG_ANIMATED_LENGTH_ANIM_VAL_SLOT,
        _ => {
            rv.set_undefined();
            return;
        }
    };
    rv.set(
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

pub(super) fn svg_animated_length_list_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_ANIMATED_ACCESSOR_NAMES,
        "SVGAnimatedLengthList attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    if !require_svg_receiver(
        scope,
        args.this(),
        "SVGAnimatedLengthList",
        &format!("{name} getter"),
    ) {
        return;
    }
    let slot = match name {
        "baseVal" => SVG_ANIMATED_LENGTH_LIST_BASE_VAL_SLOT,
        "animVal" => SVG_ANIMATED_LENGTH_LIST_ANIM_VAL_SLOT,
        _ => {
            rv.set_undefined();
            return;
        }
    };
    rv.set(
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

/// 绝对单位换算到用户单位（CSS 像素）的系数；百分比、em、ex 依赖上下文，返回 None。
pub(super) fn svg_length_unit_factor(unit: u32) -> Option<f64> {
    match unit {
        SVG_LENGTH_TYPE_PERCENTAGE | SVG_LENGTH_TYPE_EMS | SVG_LENGTH_TYPE_EXS => None,
        SVG_LENGTH_TYPE_CM => Some(96.0 / 2.54),
        SVG_LENGTH_TYPE_MM => Some(96.0 / 25.4),
        SVG_LENGTH_TYPE_IN => Some(96.0),
        SVG_LENGTH_TYPE_PT => Some(96.0 / 72.0),
        SVG_LENGTH_TYPE_PC => Some(16.0),
        _ => Some(1.0),
    }
}

/// 读取用户单位下的长度，按 Blink 取 f32 精度；游离长度的相对单位无法解析，抛 `NotSupportedError` 并返回 None。
///
/// shortcut: 挂在元素上的相对单位暂按原数值返回，接入元素字体与视口后再换算。
pub(super) fn svg_length_user_value<'s>(scope: &mut v8::PinScope<'s, '_>, length: v8::Local<'s, v8::Object>) -> Option<f64> {
    let unit = svg_length_number_slot(scope, length, SVG_LENGTH_UNIT_TYPE_SLOT).unwrap_or(1.0) as u32;
    let value = svg_length_number_slot(scope, length, SVG_LENGTH_VALUE_SLOT).unwrap_or(0.0);
    let factor = svg_length_unit_factor(unit);
    if factor.is_none() && get_private_value(scope, length, SVG_LENGTH_OWNER_ELEMENT_SLOT).is_none_or(|owner| !owner.is_object()) {
        throw_dom_exception(scope, "NotSupportedError", 9, "Could not resolve relative length.");
        return None;
    }
    Some(f64::from((value * factor.unwrap_or(1.0)) as f32))
}

pub(super) fn svg_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_LENGTH_ACCESSOR_NAMES,
        "SVGLength attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    if !require_svg_receiver(scope, args.this(), "SVGLength", &format!("{name} getter")) {
        return;
    }
    match name {
        "unitType" => {
            let value = svg_length_number_slot(scope, args.this(), SVG_LENGTH_UNIT_TYPE_SLOT)
                .unwrap_or(SVG_LENGTH_TYPE_NUMBER as f64);
            rv.set(v8::Integer::new_from_unsigned(scope, value as u32).into());
        }
        "value" => {
            let Some(value) = svg_length_user_value(scope, args.this()) else { return };
            rv.set(v8::Number::new(scope, value).into());
        }
        "valueInSpecifiedUnits" => {
            let value = svg_length_number_slot(scope, args.this(), SVG_LENGTH_VALUE_SLOT).unwrap_or(0.0);
            rv.set(v8::Number::new(scope, f64::from(value as f32)).into());
        }
        "valueAsString" => {
            rv.set(
                get_private_value(scope, args.this(), SVG_LENGTH_VALUE_AS_STRING_SLOT)
                    .unwrap_or_else(|| v8str(scope, "0").into()),
            );
        }
        _ => rv.set_undefined(),
    }
}

pub(super) fn svg_length_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_LENGTH_ACCESSOR_NAMES,
        "SVGLength attributes",
    ) else {
        return;
    };
    if !require_svg_receiver(scope, args.this(), "SVGLength", &format!("{name} setter")) {
        return;
    }
    match name {
        "value" | "valueInSpecifiedUnits" => {
            let value = match webidl::convert::<webidl::Float>(
                scope,
                args.get(0),
                webidl::Context::member("SVGLength", "value"),
            ) {
                Ok(value) => f64::from(value.0),
                Err(error) => {
                    webidl::throw_error(scope, &error);
                    return;
                }
            };
            // 两个数值属性都保持当前单位；`value` 是用户单位，需要先换算。
            let unit = svg_length_number_slot(scope, args.this(), SVG_LENGTH_UNIT_TYPE_SLOT).unwrap_or(1.0) as u32;
            let value = if name == "value" { f64::from((value / svg_length_unit_factor(unit).unwrap_or(1.0)) as f32) } else { value };
            set_svg_length_numeric_value(scope, args.this(), value, unit);
            reflect_svg_length_to_owner_attribute(scope, args.this());
            reflect_svg_value_list_item_to_owner_list(scope, args.this(), SvgListKind::Length);
        }
        "valueAsString" => {
            let string_value = match webidl::convert::<webidl::DomString>(
                scope,
                args.get(0),
                webidl::Context::member("SVGLength", "valueAsString"),
            ) {
                Ok(value) => value.0,
                Err(error) => {
                    webidl::throw_error(scope, &error);
                    return;
                }
            };
            let Some(parsed) = parse_svg_length_value(&string_value) else {
                throw_dom_exception(scope, "SyntaxError", 12, format!("The value provided ('{string_value}') is invalid."));
                return;
            };
            set_svg_length_parsed_value(scope, args.this(), parsed);
            reflect_svg_length_to_owner_attribute(scope, args.this());
            reflect_svg_value_list_item_to_owner_list(scope, args.this(), SvgListKind::Length);
        }
        _ => {}
    }
}

pub(super) fn svg_number_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_svg_receiver(scope, args.this(), "SVGNumber", "value getter") {
        return;
    }
    let value = svg_number_slot(scope, args.this(), SVG_NUMBER_VALUE_SLOT).unwrap_or(0.0);
    rv.set(v8::Number::new(scope, f64::from(value as f32)).into());
}

pub(super) fn svg_number_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_svg_receiver(scope, args.this(), "SVGNumber", "value setter") {
        return;
    }
    let value = match webidl::convert::<webidl::Double>(
        scope,
        args.get(0),
        webidl::Context::member("SVGNumber", "value"),
    ) {
        Ok(value) => value.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    set_private_value(
        scope,
        args.this(),
        SVG_NUMBER_VALUE_SLOT,
        v8::Number::new(scope, value).into(),
    );
    reflect_svg_value_list_item_to_owner_list(scope, args.this(), SvgListKind::Number);
}

pub(super) fn svg_animated_number_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_ANIMATED_ACCESSOR_NAMES,
        "SVGAnimatedNumber attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    if !require_svg_receiver(
        scope,
        args.this(),
        "SVGAnimatedNumber",
        &format!("{name} getter"),
    ) {
        return;
    }
    if let Some(value) = super::filter_elements::sync_filter_std_deviation_number(scope, args.this()) {
        rv.set(v8::Number::new(scope, value).into());
        return;
    }
    let slot = match name {
        "baseVal" => SVG_ANIMATED_NUMBER_BASE_VAL_SLOT,
        "animVal" => SVG_ANIMATED_NUMBER_ANIM_VAL_SLOT,
        _ => {
            rv.set_undefined();
            return;
        }
    };
    let value = super::reflected::number_value(scope, args.this()).or_else(|| svg_number_slot(scope, args.this(), slot)).unwrap_or(0.0);
    // WebIDL 类型为 float：和 Chrome 一样只保留单精度。
    rv.set(v8::Number::new(scope, f64::from(value as f32)).into());
}

pub(super) fn svg_animated_number_list_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_ANIMATED_ACCESSOR_NAMES,
        "SVGAnimatedNumberList attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    if !require_svg_receiver(
        scope,
        args.this(),
        "SVGAnimatedNumberList",
        &format!("{name} getter"),
    ) {
        return;
    }
    let slot = match name {
        "baseVal" => SVG_ANIMATED_NUMBER_LIST_BASE_VAL_SLOT,
        "animVal" => SVG_ANIMATED_NUMBER_LIST_ANIM_VAL_SLOT,
        _ => {
            rv.set_undefined();
            return;
        }
    };
    rv.set(
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

pub(super) fn svg_animated_enumeration_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_ANIMATED_ACCESSOR_NAMES,
        "SVGAnimatedEnumeration attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    if !require_svg_receiver(
        scope,
        args.this(),
        "SVGAnimatedEnumeration",
        &format!("{name} getter"),
    ) {
        return;
    }
    let slot = match name {
        "baseVal" => SVG_ANIMATED_ENUMERATION_BASE_VAL_SLOT,
        "animVal" => SVG_ANIMATED_ENUMERATION_ANIM_VAL_SLOT,
        _ => {
            rv.set_undefined();
            return;
        }
    };
    let value = super::reflected::number_value(scope, args.this())
        .or_else(|| svg_length_number_slot(scope, args.this(), slot))
        .unwrap_or(SVG_LENGTH_ADJUST_SPACING as f64);
    rv.set(v8::Integer::new_from_unsigned(scope, value as u32).into());
}

pub(super) fn svg_animated_enumeration_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_ANIMATED_ACCESSOR_NAMES,
        "SVGAnimatedEnumeration attributes",
    ) else {
        return;
    };
    if !require_svg_receiver(
        scope,
        args.this(),
        "SVGAnimatedEnumeration",
        &format!("{name} setter"),
    ) || name != "baseVal"
    {
        return;
    }
    let value = match webidl::convert::<webidl::UnsignedShort>(
        scope,
        args.get(0),
        webidl::Context::member("SVGAnimatedEnumeration", "baseVal"),
    ) {
        Ok(value) => value.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    if super::reflected::set_enumeration(scope, args.this(), u32::from(value)) { return; }
    let value = v8::Integer::new_from_unsigned(scope, value.into());
    set_private_value(
        scope,
        args.this(),
        SVG_ANIMATED_ENUMERATION_BASE_VAL_SLOT,
        value.into(),
    );
    set_private_value(
        scope,
        args.this(),
        SVG_ANIMATED_ENUMERATION_ANIM_VAL_SLOT,
        value.into(),
    );
}

pub(super) fn svg_animated_number_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_ANIMATED_ACCESSOR_NAMES,
        "SVGAnimatedNumber attributes",
    ) else {
        return;
    };
    if !require_svg_receiver(
        scope,
        args.this(),
        "SVGAnimatedNumber",
        &format!("{name} setter"),
    ) || name != "baseVal"
    {
        return;
    }
    let value = match webidl::convert::<webidl::UnrestrictedDouble>(
        scope,
        args.get(0),
        webidl::Context::member("SVGAnimatedNumber", "baseVal"),
    ) {
        Ok(value) => value.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    if !(value as f32).is_finite() {
        webidl::throw_type_error(scope, "The provided float value is non-finite.");
        return;
    }
    if super::filter_elements::reflect_filter_std_deviation_number(scope, args.this(), value) {
        return;
    }
    if super::reflected::set_number_value(scope, args.this(), value) { return; }
    set_private_value(
        scope,
        args.this(),
        SVG_ANIMATED_NUMBER_BASE_VAL_SLOT,
        v8::Number::new(scope, value).into(),
    );
    set_private_value(
        scope,
        args.this(),
        SVG_ANIMATED_NUMBER_ANIM_VAL_SLOT,
        v8::Number::new(scope, value).into(),
    );
    reflect_svg_animated_number_to_owner_attribute(scope, args.this());
}

pub(super) fn svg_animated_transform_list_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        SVG_ANIMATED_ACCESSOR_NAMES,
        "SVGAnimatedTransformList attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    if !require_svg_receiver(
        scope,
        args.this(),
        "SVGAnimatedTransformList",
        &format!("{name} getter"),
    ) {
        return;
    }
    let slot = match name {
        "baseVal" => SVG_ANIMATED_TRANSFORM_LIST_BASE_VAL_SLOT,
        "animVal" => SVG_ANIMATED_TRANSFORM_LIST_ANIM_VAL_SLOT,
        _ => {
            rv.set_undefined();
            return;
        }
    };
    rv.set(
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

pub(super) fn svg_length_list_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_length_getter(scope, args, rv, SvgListKind::Length, "SVGLengthList");
}

pub(super) fn svg_number_list_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_value_list_length_getter(scope, args, rv, SvgListKind::Number, "SVGNumberList");
}

pub(super) fn svg_value_list_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    kind: SvgListKind,
    interface: &'static str,
) {
    if !require_svg_receiver(scope, args.this(), interface, "length getter") {
        return;
    }
    let length = svg_value_list_items(scope, args.this(), kind).length();
    rv.set(v8::Integer::new_from_unsigned(scope, length).into());
}

