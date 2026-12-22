use super::callbacks::*;
use super::*;
use crate::util::callback_data_index_value;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAngle, enumerable)]
struct SvgAngleConstantsDeclaration {
    #[webapi(constant = "SVG_ANGLETYPE_UNKNOWN", value = SVG_ANGLE_TYPE_UNKNOWN, dont_delete)]
    angle_type_unknown: (),
    #[webapi(constant = "SVG_ANGLETYPE_UNSPECIFIED", value = SVG_ANGLE_TYPE_UNSPECIFIED, dont_delete)]
    angle_type_unspecified: (),
    #[webapi(constant = "SVG_ANGLETYPE_DEG", value = SVG_ANGLE_TYPE_DEG, dont_delete)]
    angle_type_deg: (),
    #[webapi(constant = "SVG_ANGLETYPE_RAD", value = SVG_ANGLE_TYPE_RAD, dont_delete)]
    angle_type_rad: (),
    #[webapi(constant = "SVG_ANGLETYPE_GRAD", value = SVG_ANGLE_TYPE_GRAD, dont_delete)]
    angle_type_grad: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAngle, enumerable)]
struct SvgAnglePrototypeAccessorsDeclaration {
    #[webapi(accessor_property, receiver = web_api_interfaces::SVGAngle::is_instance, getter = super::angle::angle_getter, data = crate::util::v8str(scope, "unitType"))]
    unit_type: (),
    #[webapi(accessor_property, receiver = web_api_interfaces::SVGAngle::is_instance, getter = super::angle::angle_getter, setter = super::angle::angle_setter, data = crate::util::v8str(scope, "value"))]
    value: (),
    #[webapi(accessor_property = "valueInSpecifiedUnits", receiver = web_api_interfaces::SVGAngle::is_instance, getter = super::angle::angle_getter, setter = super::angle::angle_setter, data = crate::util::v8str(scope, "valueInSpecifiedUnits"))]
    value_in_specified_units: (),
    #[webapi(accessor_property = "valueAsString", receiver = web_api_interfaces::SVGAngle::is_instance, getter = super::angle::angle_getter, setter = super::angle::angle_setter, data = crate::util::v8str(scope, "valueAsString"))]
    value_as_string: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAngle, enumerable)]
struct SvgAnglePrototypeConstantsDeclaration {
    #[webapi(constant = "SVG_ANGLETYPE_UNKNOWN", value = SVG_ANGLE_TYPE_UNKNOWN, dont_delete)]
    proto_angle_type_unknown: (),
    #[webapi(constant = "SVG_ANGLETYPE_UNSPECIFIED", value = SVG_ANGLE_TYPE_UNSPECIFIED, dont_delete)]
    proto_angle_type_unspecified: (),
    #[webapi(constant = "SVG_ANGLETYPE_DEG", value = SVG_ANGLE_TYPE_DEG, dont_delete)]
    proto_angle_type_deg: (),
    #[webapi(constant = "SVG_ANGLETYPE_RAD", value = SVG_ANGLE_TYPE_RAD, dont_delete)]
    proto_angle_type_rad: (),
    #[webapi(constant = "SVG_ANGLETYPE_GRAD", value = SVG_ANGLE_TYPE_GRAD, dont_delete)]
    proto_angle_type_grad: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAngle, enumerable)]
struct SvgAnglePrototypeMethodsDeclaration {
    #[webapi(method = "convertToSpecifiedUnits", length = 1, receiver = web_api_interfaces::SVGAngle::is_instance, callback = super::angle::angle_convert)]
    convert_to_specified_units: (),
    #[webapi(method = "newValueSpecifiedUnits", length = 2, receiver = web_api_interfaces::SVGAngle::is_instance, callback = super::angle::angle_new_value)]
    new_value_specified_units: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedAngle, enumerable)]
struct SvgAnimatedAngleTemplateDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimatedAngle"))]
    base_val: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimatedAngle"))]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedBoolean, enumerable)]
struct SvgAnimatedBooleanTemplateDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAnimatedBoolean"))]
    base_val: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimatedBoolean"))]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedInteger, enumerable)]
struct SvgAnimatedIntegerTemplateDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGAnimatedInteger"))]
    base_val: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimatedInteger"))]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedPreserveAspectRatio, enumerable)]
struct SvgAnimatedPreserveAspectRatioTemplateDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimatedPreserveAspectRatio"))]
    base_val: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimatedPreserveAspectRatio"))]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedRect, enumerable)]
struct SvgAnimatedRectTemplateDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimatedRect"))]
    base_val: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGAnimatedRect"))]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedString, enumerable)]
struct SvgAnimatedStringTemplateDeclaration {
    #[webapi(accessor_property, getter = svg_animated_string_base_getter, setter = svg_animated_string_base_setter)]
    base_val: (),
    #[webapi(accessor_property, getter = svg_animated_string_anim_getter)]
    anim_val: (),
}

const SVG_ANIMATED_STRING_BASE_SLOT: &str = "__moliSvgAnimatedStringBase";

fn svg_animated_string_receiver<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>, member: &str) -> bool {
    if web_api_interfaces::SVGAnimatedString::is_instance(scope, receiver) { return true; }
    crate::util::throw_type_error(scope, &format!("SVGAnimatedString.{member} called on incompatible receiver."));
    false
}

fn svg_animated_string_base_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !svg_animated_string_receiver(scope, args.this(), "baseVal getter") { return; }
    if let Some(text) = super::reflected::text_value(scope, args.this()) { if let Some(text) = v8::String::new(scope, &text) { rv.set(text.into()); } return; }
    rv.set(crate::util::get_private_value(scope, args.this(), SVG_ANIMATED_STRING_BASE_SLOT).unwrap_or_else(|| crate::util::v8str(scope, "").into()));
}

fn svg_animated_string_anim_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !svg_animated_string_receiver(scope, args.this(), "animVal getter") { return; }
    if let Some(text) = super::reflected::text_value(scope, args.this()) { if let Some(text) = v8::String::new(scope, &text) { rv.set(text.into()); } return; }
    rv.set(crate::util::get_private_value(scope, args.this(), SVG_ANIMATED_STRING_BASE_SLOT).unwrap_or_else(|| crate::util::v8str(scope, "").into()));
}

fn svg_animated_string_base_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !svg_animated_string_receiver(scope, args.this(), "baseVal setter") { return; }
    let value = args.get(0).to_string(scope).map(|s| s.to_rust_string_lossy(scope)).unwrap_or_default();
    if super::reflected::set_text_value(scope, args.this(), &value) { return; }
    let string = v8::String::new(scope, &value).unwrap_or_else(|| crate::util::v8str(scope, ""));
    crate::util::set_private_value(scope, args.this(), SVG_ANIMATED_STRING_BASE_SLOT, string.into());
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGLength, enumerable, receiver)]
struct SvgLengthTemplateMethodsDeclaration {
    #[webapi(constant = "SVG_LENGTHTYPE_UNKNOWN", value = SVG_LENGTH_TYPE_UNKNOWN)]
    length_type_unknown: (),

    #[webapi(constant = "SVG_LENGTHTYPE_NUMBER", value = SVG_LENGTH_TYPE_NUMBER)]
    length_type_number: (),

    #[webapi(
        constant = "SVG_LENGTHTYPE_PERCENTAGE",
        value = SVG_LENGTH_TYPE_PERCENTAGE
    )]
    length_type_percentage: (),

    #[webapi(constant = "SVG_LENGTHTYPE_EMS", value = SVG_LENGTH_TYPE_EMS)]
    length_type_ems: (),

    #[webapi(constant = "SVG_LENGTHTYPE_EXS", value = SVG_LENGTH_TYPE_EXS)]
    length_type_exs: (),

    #[webapi(constant = "SVG_LENGTHTYPE_PX", value = SVG_LENGTH_TYPE_PX)]
    length_type_px: (),

    #[webapi(constant = "SVG_LENGTHTYPE_CM", value = SVG_LENGTH_TYPE_CM)]
    length_type_cm: (),

    #[webapi(constant = "SVG_LENGTHTYPE_MM", value = SVG_LENGTH_TYPE_MM)]
    length_type_mm: (),

    #[webapi(constant = "SVG_LENGTHTYPE_IN", value = SVG_LENGTH_TYPE_IN)]
    length_type_in: (),

    #[webapi(constant = "SVG_LENGTHTYPE_PT", value = SVG_LENGTH_TYPE_PT)]
    length_type_pt: (),

    #[webapi(constant = "SVG_LENGTHTYPE_PC", value = SVG_LENGTH_TYPE_PC)]
    length_type_pc: (),

    #[webapi(
        method = "convertToSpecifiedUnits",
        length = 1,
        callback = svg_length_convert_to_specified_units_callback
    )]
    convert_to_specified_units: (),

    #[webapi(
        method = "newValueSpecifiedUnits",
        length = 2,
        callback = svg_length_new_value_specified_units_callback
    )]
    new_value_specified_units: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGLengthList, enumerable, receiver)]
struct SvgLengthListTemplateMethodsDeclaration {
    #[webapi(
        method = "appendItem",
        length = 1,
        callback = svg_length_list_append_item_callback
    )]
    append_item: (),

    #[webapi(method = "clear", length = 0, callback = svg_length_list_clear_callback)]
    clear: (),

    #[webapi(method = "getItem", length = 1, callback = svg_length_list_get_item_callback)]
    get_item: (),

    #[webapi(
        method = "initialize",
        length = 1,
        callback = svg_length_list_initialize_callback
    )]
    initialize: (),

    #[webapi(
        method = "insertItemBefore",
        length = 2,
        callback = svg_length_list_insert_item_before_callback
    )]
    insert_item_before: (),

    #[webapi(
        method = "removeItem",
        length = 1,
        callback = svg_length_list_remove_item_callback
    )]
    remove_item: (),

    #[webapi(
        method = "replaceItem",
        length = 2,
        callback = svg_length_list_replace_item_callback
    )]
    replace_item: (),

    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGLengthList"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGNumberList, enumerable, receiver)]
struct SvgNumberListTemplateMethodsDeclaration {
    #[webapi(
        method = "appendItem",
        length = 1,
        callback = svg_number_list_append_item_callback
    )]
    append_item: (),

    #[webapi(method = "clear", length = 0, callback = svg_number_list_clear_callback)]
    clear: (),

    #[webapi(method = "getItem", length = 1, callback = svg_number_list_get_item_callback)]
    get_item: (),

    #[webapi(
        method = "initialize",
        length = 1,
        callback = svg_number_list_initialize_callback
    )]
    initialize: (),

    #[webapi(
        method = "insertItemBefore",
        length = 2,
        callback = svg_number_list_insert_item_before_callback
    )]
    insert_item_before: (),

    #[webapi(
        method = "removeItem",
        length = 1,
        callback = svg_number_list_remove_item_callback
    )]
    remove_item: (),

    #[webapi(
        method = "replaceItem",
        length = 2,
        callback = svg_number_list_replace_item_callback
    )]
    replace_item: (),

    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGNumberList"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGTransformList, enumerable, receiver)]
struct SvgTransformListTemplateMethodsDeclaration {
    #[webapi(method = "appendItem", length = 1, callback = svg_transform_list_append_item_callback)]
    append_item: (),

    #[webapi(method = "clear", length = 0, callback = svg_transform_list_clear_callback)]
    clear: (),

    #[webapi(method = "consolidate", length = 0, callback = svg_transform_list_consolidate_callback)]
    consolidate: (),

    #[webapi(method = "createSVGTransformFromMatrix", length = 1, callback = svg_transform_list_create_transform_from_matrix_callback)]
    create_svg_transform_from_matrix: (),

    #[webapi(
        method = "getItem",
        length = 1,
        callback = svg_transform_list_get_item_callback
    )]
    get_item: (),

    #[webapi(method = "initialize", length = 1, callback = svg_transform_list_initialize_callback)]
    initialize: (),

    #[webapi(
        method = "insertItemBefore", length = 2, callback = svg_transform_list_insert_item_before_callback
    )]
    insert_item_before: (),

    #[webapi(
        method = "removeItem", length = 1, callback = svg_transform_list_remove_item_callback
    )]
    remove_item: (),

    #[webapi(
        method = "replaceItem", length = 2, callback = svg_transform_list_replace_item_callback
    )]
    replace_item: (),

    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGTransformList"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGTransform, enumerable, receiver)]
struct SvgTransformTemplateMethodsDeclaration {
    #[webapi(
        constant = "SVG_TRANSFORM_UNKNOWN",
        value = SVG_TRANSFORM_TYPE_UNKNOWN
    )]
    transform_unknown: (),

    #[webapi(constant = "SVG_TRANSFORM_MATRIX", value = SVG_TRANSFORM_TYPE_MATRIX)]
    transform_matrix: (),

    #[webapi(
        constant = "SVG_TRANSFORM_TRANSLATE",
        value = SVG_TRANSFORM_TYPE_TRANSLATE
    )]
    transform_translate: (),

    #[webapi(constant = "SVG_TRANSFORM_SCALE", value = SVG_TRANSFORM_TYPE_SCALE)]
    transform_scale: (),

    #[webapi(constant = "SVG_TRANSFORM_ROTATE", value = SVG_TRANSFORM_TYPE_ROTATE)]
    transform_rotate: (),

    #[webapi(constant = "SVG_TRANSFORM_SKEWX", value = SVG_TRANSFORM_TYPE_SKEWX)]
    transform_skew_x: (),

    #[webapi(constant = "SVG_TRANSFORM_SKEWY", value = SVG_TRANSFORM_TYPE_SKEWY)]
    transform_skew_y: (),

    #[webapi(method = "setMatrix", length = 1, callback = svg_transform_set_matrix_callback)]
    set_matrix: (),

    #[webapi(method = "setRotate", length = 3, callback = svg_transform_set_rotate_callback)]
    set_rotate: (),

    #[webapi(method = "setScale", length = 2, callback = svg_transform_set_scale_callback)]
    set_scale: (),

    #[webapi(method = "setSkewX", length = 1, callback = svg_transform_set_skew_x_callback)]
    set_skew_x: (),

    #[webapi(method = "setSkewY", length = 1, callback = svg_transform_set_skew_y_callback)]
    set_skew_y: (),

    #[webapi(
        method = "setTranslate",
        length = 2,
        callback = svg_transform_set_translate_callback
    )]
    set_translate: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGMatrix, enumerable, receiver)]
struct SvgMatrixTemplateMethodsDeclaration {

    #[webapi(method = "flipX", length = 0, callback = svg_matrix_flip_x_callback)]
    flip_x: (),

    #[webapi(method = "flipY", length = 0, callback = svg_matrix_flip_y_callback)]
    flip_y: (),

    #[webapi(method = "inverse", length = 0, callback = svg_matrix_inverse_callback)]
    inverse: (),
    #[webapi(method = "multiply", length = 1, callback = svg_matrix_multiply_callback)]
    multiply: (),

    #[webapi(method = "rotate", length = 1, callback = svg_matrix_rotate_callback)]
    rotate: (),

    #[webapi(
        method = "rotateFromVector",
        length = 2,
        callback = svg_matrix_rotate_from_vector_callback
    )]
    rotate_from_vector: (),

    #[webapi(method = "scale", length = 1, callback = svg_matrix_scale_callback)]
    scale: (),

    #[webapi(
        method = "scaleNonUniform",
        length = 2,
        callback = svg_matrix_scale_non_uniform_callback
    )]
    scale_non_uniform: (),

    #[webapi(method = "skewX", length = 1, callback = svg_matrix_skew_x_callback)]
    skew_x: (),

    #[webapi(method = "skewY", length = 1, callback = svg_matrix_skew_y_callback)]
    skew_y: (),

    #[webapi(method = "translate", length = 2, callback = svg_matrix_translate_callback)]
    translate: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGGraphicsElement, enumerable)]
struct SvgGraphicsElementTemplateMethodsDeclaration {
    #[webapi(method = "getBBox", length = 0, callback = svg_graphics_get_bbox_callback)]
    get_bbox: (),

    #[webapi(method = "getCTM", length = 0, callback = svg_graphics_get_ctm_callback)]
    get_ctm: (),

    #[webapi(
        method = "getScreenCTM",
        length = 0,
        callback = svg_graphics_get_screen_ctm_callback
    )]
    get_screen_ctm: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGGeometryElement, enumerable)]
struct SvgGeometryElementTemplateMethodsDeclaration {

    #[webapi(
        method = "getPointAtLength",
        length = 1,
        callback = svg_geometry_get_point_at_length_callback
    )]
    get_point_at_length: (),

    #[webapi(
        method = "getTotalLength",
        length = 0,
        callback = svg_geometry_get_total_length_callback
    )]
    get_total_length: (),
    #[webapi(
        method = "isPointInFill",
        length = 0,
        callback = svg_geometry_is_point_in_fill_callback
    )]
    is_point_in_fill: (),

    #[webapi(
        method = "isPointInStroke",
        length = 0,
        callback = svg_geometry_is_point_in_stroke_callback
    )]
    is_point_in_stroke: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGTextContentElement, enumerable)]
struct SvgTextContentElementTemplateMethodsDeclaration {
    #[webapi(constant = "LENGTHADJUST_UNKNOWN", value = SVG_LENGTH_ADJUST_UNKNOWN)]
    length_adjust_unknown: (),

    #[webapi(constant = "LENGTHADJUST_SPACING", value = SVG_LENGTH_ADJUST_SPACING)]
    length_adjust_spacing: (),

    #[webapi(
        constant = "LENGTHADJUST_SPACINGANDGLYPHS",
        value = SVG_LENGTH_ADJUST_SPACING_AND_GLYPHS
    )]
    length_adjust_spacing_and_glyphs: (),

    #[webapi(
        method = "getCharNumAtPosition",
        length = 1,
        callback = svg_text_content_get_char_num_at_position_callback
    )]
    get_char_num_at_position: (),

    #[webapi(
        method = "getComputedTextLength",
        length = 0,
        callback = svg_text_content_get_computed_text_length_callback
    )]
    get_computed_text_length: (),

    #[webapi(
        method = "getEndPositionOfChar",
        length = 1,
        callback = svg_text_content_get_end_position_of_char_callback
    )]
    get_end_position_of_char: (),

    #[webapi(
        method = "getExtentOfChar",
        length = 1,
        callback = svg_text_content_get_extent_of_char_callback
    )]
    get_extent_of_char: (),

    #[webapi(
        method = "getNumberOfChars",
        length = 0,
        callback = svg_text_content_get_number_of_chars_callback
    )]
    get_number_of_chars: (),

    #[webapi(
        method = "getRotationOfChar",
        length = 1,
        callback = svg_text_content_get_rotation_of_char_callback
    )]
    get_rotation_of_char: (),

    #[webapi(
        method = "getStartPositionOfChar",
        length = 1,
        callback = svg_text_content_get_start_position_of_char_callback
    )]
    get_start_position_of_char: (),

    #[webapi(
        method = "getSubStringLength",
        length = 2,
        callback = svg_text_content_get_substring_length_callback
    )]
    get_sub_string_length: (),

    #[webapi(
        method = "selectSubString",
        length = 2,
        callback = svg_text_content_select_substring_callback
    )]
    select_sub_string: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGUnitTypes, enumerable)]
struct SvgUnitTypesTemplateConstantsDeclaration {
    #[webapi(constant = "SVG_UNIT_TYPE_UNKNOWN", value = SVG_UNIT_TYPE_UNKNOWN)]
    unknown: (),

    #[webapi(
        constant = "SVG_UNIT_TYPE_USERSPACEONUSE",
        value = SVG_UNIT_TYPE_USER_SPACE_ON_USE
    )]
    user_space_on_use: (),

    #[webapi(
        constant = "SVG_UNIT_TYPE_OBJECTBOUNDINGBOX",
        value = SVG_UNIT_TYPE_OBJECT_BOUNDING_BOX
    )]
    object_bounding_box: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGGradientElement, enumerable)]
struct SvgGradientElementTemplateConstantsDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGGradientElement"))]
    gradient_units: (),
    #[webapi(accessor_property, getter = svg_gradient_transform_getter)]
    gradient_transform: (),
    #[webapi(accessor_property = "spreadMethod", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGGradientElement"))]
    spread_method: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGGradientElement"))]
    href: (),
    #[webapi(
        constant = "SVG_SPREADMETHOD_UNKNOWN",
        value = SVG_SPREAD_METHOD_UNKNOWN
    )]
    spread_method_unknown: (),

    #[webapi(
        constant = "SVG_SPREADMETHOD_PAD",
        value = SVG_SPREAD_METHOD_PAD
    )]
    spread_method_pad: (),

    #[webapi(
        constant = "SVG_SPREADMETHOD_REFLECT",
        value = SVG_SPREAD_METHOD_REFLECT
    )]
    spread_method_reflect: (),

    #[webapi(
        constant = "SVG_SPREADMETHOD_REPEAT",
        value = SVG_SPREAD_METHOD_REPEAT
    )]
    spread_method_repeat: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGSVGElement, enumerable)]
struct SvgSvgElementConstructorDeclaration {
    #[webapi(constant = "SVG_ZOOMANDPAN_UNKNOWN", value = 0u32, dont_delete)]
    zoom_and_pan_unknown: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_DISABLE", value = 1u32, dont_delete)]
    zoom_and_pan_disable: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_MAGNIFY", value = 2u32, dont_delete)]
    zoom_and_pan_magnify: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGSVGElement, enumerable, receiver)]
struct SvgSvgElementTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    height: (),
    #[webapi(accessor_property = "currentScale", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    current_scale: (),
    #[webapi(accessor_property = "currentTranslate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    current_translate: (),
    #[webapi(accessor_property = "viewBox", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    view_box: (),
    #[webapi(accessor_property = "preserveAspectRatio", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    preserve_aspect_ratio: (),
    #[webapi(accessor_property = "zoomAndPan", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    zoom_and_pan: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_UNKNOWN", value = 0u32, dont_delete)]
    proto_zoom_and_pan_unknown: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_DISABLE", value = 1u32, dont_delete)]
    proto_zoom_and_pan_disable: (),
    #[webapi(constant = "SVG_ZOOMANDPAN_MAGNIFY", value = 2u32, dont_delete)]
    proto_zoom_and_pan_magnify: (),
    #[webapi(method = "animationsPaused", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    animations_paused: (),
    #[webapi(method = "checkEnclosure", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    check_enclosure: (),
    #[webapi(method = "checkIntersection", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    check_intersection: (),
    #[webapi(method = "createSVGAngle", length = 0, callback = super::angle::create_svg_angle)]
    create_svg_angle: (),
    #[webapi(method = "createSVGLength", length = 0, callback = svg_svg_element_create_length_callback)]
    create_svg_length: (),
    #[webapi(method = "createSVGMatrix", length = 0, callback = svg_svg_element_create_matrix_callback)]
    create_svg_matrix: (),
    #[webapi(method = "createSVGNumber", length = 0, callback = svg_svg_element_create_number_callback)]
    create_svg_number: (),
    #[webapi(method = "createSVGPoint", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    create_svg_point: (),
    #[webapi(
        method = "createSVGRect",
        length = 0,
        callback = super::rect::create_svg_rect
    )]
    create_svg_rect: (),
    #[webapi(method = "createSVGTransform", length = 0, callback = svg_svg_element_create_transform_callback)]
    create_svg_transform: (),
    #[webapi(method = "createSVGTransformFromMatrix", length = 1, callback = svg_svg_element_create_transform_from_matrix_callback)]
    create_svg_transform_from_matrix: (),
    #[webapi(method = "deselectAll", length = 0, callback = svg_svg_element_deselect_all_callback)]
    deselect_all: (),
    #[webapi(method = "forceRedraw", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    force_redraw: (),
    #[webapi(method = "getCurrentTime", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    get_current_time: (),
    #[webapi(method = "getElementById", length = 1, callback = crate::native_bridge::document::node_get_element_by_id_callback)]
    get_element_by_id: (),
    #[webapi(method = "getEnclosureList", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    get_enclosure_list: (),
    #[webapi(method = "getIntersectionList", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    get_intersection_list: (),
    #[webapi(method = "pauseAnimations", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    pause_animations: (),
    #[webapi(method = "setCurrentTime", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    set_current_time: (),
    #[webapi(method = "suspendRedraw", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    suspend_redraw: (),
    #[webapi(method = "unpauseAnimations", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    unpause_animations: (),
    #[webapi(method = "unsuspendRedraw", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    unsuspend_redraw: (),
    #[webapi(method = "unsuspendRedrawAll", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGSVGElement"))]
    unsuspend_redraw_all: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGLength, enumerable, receiver)]
struct SvgLengthTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "unitType",
        getter = svg_length_getter,
        data = callback_data_index_value(scope, 0)
    )]
    unit_type: (),

    #[webapi(
        accessor_property = "value",
        getter = svg_length_getter,
        setter = svg_length_setter,
        data = callback_data_index_value(scope, 1)
    )]
    value: (),

    #[webapi(
        accessor_property = "valueInSpecifiedUnits",
        getter = svg_length_getter,
        setter = svg_length_setter,
        data = callback_data_index_value(scope, 2)
    )]
    value_in_specified_units: (),

    #[webapi(
        accessor_property = "valueAsString",
        getter = svg_length_getter,
        setter = svg_length_setter,
        data = callback_data_index_value(scope, 3)
    )]
    value_as_string: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedLength, enumerable, receiver)]
struct SvgAnimatedLengthTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "baseVal",
        getter = svg_animated_length_getter,
        data = callback_data_index_value(scope, 0)
    )]
    base_val: (),

    #[webapi(
        accessor_property = "animVal",
        getter = svg_animated_length_getter,
        data = callback_data_index_value(scope, 1)
    )]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGNumber, enumerable, receiver)]
struct SvgNumberTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "value",
        getter = svg_number_getter,
        setter = svg_number_setter
    )]
    value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedLengthList, enumerable, receiver)]
struct SvgAnimatedLengthListTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "baseVal",
        getter = svg_animated_length_list_getter,
        data = callback_data_index_value(scope, 0)
    )]
    base_val: (),

    #[webapi(
        accessor_property = "animVal",
        getter = svg_animated_length_list_getter,
        data = callback_data_index_value(scope, 1)
    )]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedNumber, enumerable, receiver)]
struct SvgAnimatedNumberTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "baseVal",
        getter = svg_animated_number_getter,
        setter = svg_animated_number_setter,
        data = callback_data_index_value(scope, 0)
    )]
    base_val: (),

    #[webapi(
        accessor_property = "animVal",
        getter = svg_animated_number_getter,
        data = callback_data_index_value(scope, 1)
    )]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedNumberList, enumerable, receiver)]
struct SvgAnimatedNumberListTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "baseVal",
        getter = svg_animated_number_list_getter,
        data = callback_data_index_value(scope, 0)
    )]
    base_val: (),

    #[webapi(
        accessor_property = "animVal",
        getter = svg_animated_number_list_getter,
        data = callback_data_index_value(scope, 1)
    )]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedEnumeration, enumerable, receiver)]
struct SvgAnimatedEnumerationTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "baseVal",
        getter = svg_animated_enumeration_getter,
        setter = svg_animated_enumeration_setter,
        data = callback_data_index_value(scope, 0)
    )]
    base_val: (),

    #[webapi(
        accessor_property = "animVal",
        getter = svg_animated_enumeration_getter,
        data = callback_data_index_value(scope, 1)
    )]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGLengthList, enumerable, receiver)]
struct SvgLengthListTemplateAccessorsDeclaration {
    #[webapi(accessor_property = "length", getter = svg_length_list_length_getter)]
    length: (),

    #[webapi(
        accessor_property = "numberOfItems",
        getter = svg_length_list_length_getter
    )]
    number_of_items: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGNumberList, enumerable, receiver)]
struct SvgNumberListTemplateAccessorsDeclaration {
    #[webapi(accessor_property = "length", getter = svg_number_list_length_getter)]
    length: (),

    #[webapi(
        accessor_property = "numberOfItems",
        getter = svg_number_list_length_getter
    )]
    number_of_items: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGAnimatedTransformList, enumerable, receiver)]
struct SvgAnimatedTransformListTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "baseVal",
        getter = svg_animated_transform_list_getter,
        data = callback_data_index_value(scope, 0)
    )]
    base_val: (),

    #[webapi(
        accessor_property = "animVal",
        getter = svg_animated_transform_list_getter,
        data = callback_data_index_value(scope, 1)
    )]
    anim_val: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGTransformList, enumerable, receiver)]
struct SvgTransformListTemplateAccessorsDeclaration {
    #[webapi(accessor_property = "length", getter = svg_transform_list_length_getter)]
    length: (),

    #[webapi(
        accessor_property = "numberOfItems",
        getter = svg_transform_list_length_getter
    )]
    number_of_items: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGTransform, enumerable, receiver)]
struct SvgTransformTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "type",
        getter = svg_transform_getter,
        data = callback_data_index_value(scope, 0)
    )]
    type_: (),

    #[webapi(
        accessor_property = "matrix",
        getter = svg_transform_getter,
        data = callback_data_index_value(scope, 1)
    )]
    matrix: (),

    #[webapi(
        accessor_property = "angle",
        getter = svg_transform_getter,
        data = callback_data_index_value(scope, 2)
    )]
    angle: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGMatrix, enumerable, receiver)]
struct SvgMatrixTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "a",
        getter = svg_matrix_getter,
        setter = svg_matrix_setter,
        data = callback_data_index_value(scope, 0)
    )]
    a: (),

    #[webapi(
        accessor_property = "b",
        getter = svg_matrix_getter,
        setter = svg_matrix_setter,
        data = callback_data_index_value(scope, 1)
    )]
    b: (),

    #[webapi(
        accessor_property = "c",
        getter = svg_matrix_getter,
        setter = svg_matrix_setter,
        data = callback_data_index_value(scope, 2)
    )]
    c: (),

    #[webapi(
        accessor_property = "d",
        getter = svg_matrix_getter,
        setter = svg_matrix_setter,
        data = callback_data_index_value(scope, 3)
    )]
    d: (),

    #[webapi(
        accessor_property = "e",
        getter = svg_matrix_getter,
        setter = svg_matrix_setter,
        data = callback_data_index_value(scope, 4)
    )]
    e: (),

    #[webapi(
        accessor_property = "f",
        getter = svg_matrix_getter,
        setter = svg_matrix_setter,
        data = callback_data_index_value(scope, 5)
    )]
    f: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGElement, enumerable, receiver)]
struct SvgElementPrototypeAccessorsDeclaration {
    #[webapi(
        accessor_property = "ownerSVGElement",
        getter = svg_element_owner_svg_element_getter
    )]
    owner_svg_element: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGGraphicsElement, enumerable)]
struct SvgGraphicsElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property = "transform", getter = svg_graphics_transform_getter)]
    transform: (),
    #[webapi(accessor_property = "nearestViewportElement", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGGraphicsElement"))]
    nearest_viewport_element: (),
    #[webapi(accessor_property = "farthestViewportElement", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGGraphicsElement"))]
    farthest_viewport_element: (),
    #[webapi(accessor_property = "requiredExtensions", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGGraphicsElement"))]
    required_extensions: (),
    #[webapi(accessor_property = "systemLanguage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGGraphicsElement"))]
    system_language: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGGeometryElement, enumerable)]
struct SvgGeometryElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property = "pathLength", getter = svg_geometry_path_length_getter)]
    path_length: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGTextContentElement, enumerable)]
struct SvgTextContentElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property = "textLength", getter = svg_text_content_text_length_getter)]
    text_length: (),

    #[webapi(accessor_property = "lengthAdjust", getter = svg_text_content_length_adjust_getter)]
    length_adjust: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGTextPositioningElement, enumerable)]
struct SvgTextPositioningElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property = "x", getter = svg_text_positioning_list_getter, data = callback_data_index_value(scope, 0))]
    x: (),

    #[webapi(accessor_property = "y", getter = svg_text_positioning_list_getter, data = callback_data_index_value(scope, 1))]
    y: (),

    #[webapi(accessor_property = "dx", getter = svg_text_positioning_list_getter, data = callback_data_index_value(scope, 2))]
    dx: (),

    #[webapi(accessor_property = "dy", getter = svg_text_positioning_list_getter, data = callback_data_index_value(scope, 3))]
    dy: (),

    #[webapi(accessor_property = "rotate", getter = svg_text_positioning_list_getter, data = callback_data_index_value(scope, 4))]
    rotate: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGPatternElement, enumerable)]
struct SvgPatternElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    pattern_units: (),
    #[webapi(accessor_property = "patternContentUnits", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    pattern_content_units: (),
    #[webapi(accessor_property = "patternTransform", getter = svg_pattern_transform_getter)]
    pattern_transform: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    x: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    y: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    width: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    height: (),
    #[webapi(accessor_property = "viewBox", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    view_box: (),
    #[webapi(accessor_property = "preserveAspectRatio", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    preserve_aspect_ratio: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    href: (),
    #[webapi(accessor_property = "requiredExtensions", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    required_extensions: (),
    #[webapi(accessor_property = "systemLanguage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPatternElement"))]
    system_language: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGRectElement, enumerable)]
struct SvgRectElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property = "x", getter = svg_rect_animated_length_getter, data = callback_data_index_value(scope, 0))]
    x: (),

    #[webapi(accessor_property = "y", getter = svg_rect_animated_length_getter, data = callback_data_index_value(scope, 1))]
    y: (),

    #[webapi(accessor_property = "width", getter = svg_rect_animated_length_getter, data = callback_data_index_value(scope, 2))]
    width: (),

    #[webapi(accessor_property = "height", getter = svg_rect_animated_length_getter, data = callback_data_index_value(scope, 3))]
    height: (),

    #[webapi(accessor_property = "rx", getter = svg_rect_animated_length_getter, data = callback_data_index_value(scope, 4))]
    rx: (),

    #[webapi(accessor_property = "ry", getter = svg_rect_animated_length_getter, data = callback_data_index_value(scope, 5))]
    ry: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGCircleElement, enumerable)]
struct SvgCircleElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property = "cx", getter = svg_circle_animated_length_getter, data = callback_data_index_value(scope, 0))]
    cx: (),

    #[webapi(accessor_property = "cy", getter = svg_circle_animated_length_getter, data = callback_data_index_value(scope, 1))]
    cy: (),

    #[webapi(accessor_property = "r", getter = svg_circle_animated_length_getter, data = callback_data_index_value(scope, 2))]
    r: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGEllipseElement, enumerable)]
struct SvgEllipseElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property = "cx", getter = svg_ellipse_animated_length_getter, data = callback_data_index_value(scope, 0))]
    cx: (),

    #[webapi(accessor_property = "cy", getter = svg_ellipse_animated_length_getter, data = callback_data_index_value(scope, 1))]
    cy: (),

    #[webapi(accessor_property = "rx", getter = svg_ellipse_animated_length_getter, data = callback_data_index_value(scope, 2))]
    rx: (),

    #[webapi(accessor_property = "ry", getter = svg_ellipse_animated_length_getter, data = callback_data_index_value(scope, 3))]
    ry: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGLineElement, enumerable)]
struct SvgLineElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property = "x1", getter = svg_line_animated_length_getter, data = callback_data_index_value(scope, 0))]
    x1: (),

    #[webapi(accessor_property = "y1", getter = svg_line_animated_length_getter, data = callback_data_index_value(scope, 1))]
    y1: (),

    #[webapi(accessor_property = "x2", getter = svg_line_animated_length_getter, data = callback_data_index_value(scope, 2))]
    x2: (),

    #[webapi(accessor_property = "y2", getter = svg_line_animated_length_getter, data = callback_data_index_value(scope, 3))]
    y2: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "SVGGraphicsBoxElement", enumerable)]
struct SvgGraphicsBoxElementPrototypeAccessorsDeclaration {
    #[webapi(accessor_property = "x", getter = svg_box_animated_length_getter, data = callback_data_index_value(scope, 0))]
    x: (),

    #[webapi(accessor_property = "y", getter = svg_box_animated_length_getter, data = callback_data_index_value(scope, 1))]
    y: (),

    #[webapi(accessor_property = "width", getter = svg_box_animated_length_getter, data = callback_data_index_value(scope, 2))]
    width: (),

    #[webapi(accessor_property = "height", getter = svg_box_animated_length_getter, data = callback_data_index_value(scope, 3))]
    height: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGUseElement, enumerable)]
struct SvgUseElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGUseElement"))]
    href: (),
}

pub(super) fn install_svg_length_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgLengthTemplateMethodsDeclaration::initialize_template(scope, template);
    SvgLengthTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
    SvgLengthTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_angle_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgAngleConstantsDeclaration::initialize_template(scope, template);
    SvgAnglePrototypeAccessorsDeclaration::initialize_prototype_template(scope, prototype);
    SvgAnglePrototypeConstantsDeclaration::initialize_prototype_template(scope, prototype);
    SvgAnglePrototypeMethodsDeclaration::initialize_prototype_template(scope, prototype);
}

pub(super) fn install_svg_animated_angle_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgAnimatedAngleTemplateDeclaration::initialize_prototype_template(scope, prototype);
}

pub(super) fn install_svg_animated_boolean_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgAnimatedBooleanTemplateDeclaration::initialize_prototype_template(scope, prototype);
}

pub(super) fn install_svg_animated_integer_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgAnimatedIntegerTemplateDeclaration::initialize_prototype_template(scope, prototype);
}

pub(super) fn install_svg_animated_preserve_aspect_ratio_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgAnimatedPreserveAspectRatioTemplateDeclaration::initialize_prototype_template(
        scope, prototype,
    );
}

pub(super) fn install_svg_animated_rect_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgAnimatedRectTemplateDeclaration::initialize_prototype_template(scope, prototype);
}

pub(super) fn install_svg_animated_string_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgAnimatedStringTemplateDeclaration::initialize_prototype_template(scope, prototype);
}

pub(super) fn install_svg_animated_length_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgAnimatedLengthTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_number_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgNumberTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_animated_length_list_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgAnimatedLengthListTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_length_list_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    install_svg_value_list_bindings(scope, template, SvgListKind::Length);
}

pub(super) fn install_svg_animated_number_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgAnimatedNumberTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_animated_number_list_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgAnimatedNumberListTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_number_list_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    install_svg_value_list_bindings(scope, template, SvgListKind::Number);
}

pub(super) fn install_svg_animated_enumeration_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgAnimatedEnumerationTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_unit_types_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgUnitTypesTemplateConstantsDeclaration::initialize_template(scope, template);
    SvgUnitTypesTemplateConstantsDeclaration::initialize_prototype_template(scope, prototype);
}

pub(super) fn install_svg_gradient_element_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    SvgGradientElementTemplateConstantsDeclaration::initialize_template(scope, template);
    SvgGradientElementTemplateConstantsDeclaration::initialize_prototype_template(scope, prototype);
}

pub(super) fn install_svg_value_list_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    kind: SvgListKind,
) {
    let proto = template.prototype_template(scope);
    match kind {
        SvgListKind::Length => {
            SvgLengthListTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
            SvgLengthListTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
        }
        SvgListKind::Number => {
            SvgNumberListTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
            SvgNumberListTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
        }
    }
}

pub(super) fn install_svg_animated_transform_list_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgAnimatedTransformListTemplateAccessorsDeclaration::initialize_prototype_template(
        scope, proto,
    );
}

pub(super) fn install_svg_transform_list_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgTransformListTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
    SvgTransformListTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_transform_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgTransformTemplateMethodsDeclaration::initialize_template(scope, template);
    SvgTransformTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
    SvgTransformTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_matrix_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgMatrixTemplateAccessorsDeclaration::initialize_prototype_template(scope, proto);
    SvgMatrixTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_graphics_element_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgGraphicsElementTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_use_element_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgUseElementPrototypeDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_geometry_element_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgGeometryElementTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_text_content_element_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgTextContentElementTemplateMethodsDeclaration::initialize_template(scope, template);
    SvgTextContentElementTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_svg_element_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let proto = template.prototype_template(scope);
    SvgSvgElementConstructorDeclaration::initialize_template(scope, template);
    SvgSvgElementTemplateMethodsDeclaration::initialize_prototype_template(scope, proto);
}

pub(super) fn install_svg_element_accessor_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "SVGElement" => {}
        "SVGGraphicsElement" => {
            SvgGraphicsElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SVGGeometryElement" => {
            SvgGeometryElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SVGTextContentElement" => {
            SvgTextContentElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SVGTextPositioningElement" => {
            SvgTextPositioningElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SVGPatternElement" => {
            SvgPatternElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SVGRectElement" => {
            SvgRectElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SVGCircleElement" => {
            SvgCircleElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SVGEllipseElement" => {
            SvgEllipseElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SVGLineElement" => {
            SvgLineElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SVGUseElement" | "SVGForeignObjectElement" => {
            SvgGraphicsBoxElementPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}
