use super::*;
use crate::util::serialize_v8_iter_array;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiObject;

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::SVGAnimatedNumber,
)]
struct SvgAnimatedNumberObjectDeclaration {
    #[webapi(slot = SVG_ANIMATED_NUMBER_BASE_VAL_SLOT)]
    base_val: f64,
    #[webapi(slot = SVG_ANIMATED_NUMBER_ANIM_VAL_SLOT)]
    anim_val: f64,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SVGNumber)]
struct SvgNumberObjectDeclaration {
    #[webapi(slot = SVG_NUMBER_VALUE_SLOT)]
    value: f64,
}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::SVGAnimatedEnumeration,
)]
struct SvgAnimatedEnumerationObjectDeclaration {
    #[webapi(slot = SVG_ANIMATED_ENUMERATION_BASE_VAL_SLOT)]
    base_val: u32,
    #[webapi(slot = SVG_ANIMATED_ENUMERATION_ANIM_VAL_SLOT)]
    anim_val: u32,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SVGMatrix)]
struct SvgMatrixObjectDeclaration {
    #[webapi(slot = SVG_MATRIX_A_SLOT)]
    a: f64,
    #[webapi(slot = SVG_MATRIX_B_SLOT)]
    b: f64,
    #[webapi(slot = SVG_MATRIX_C_SLOT)]
    c: f64,
    #[webapi(slot = SVG_MATRIX_D_SLOT)]
    d: f64,
    #[webapi(slot = SVG_MATRIX_E_SLOT)]
    e: f64,
    #[webapi(slot = SVG_MATRIX_F_SLOT)]
    f: f64,
}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::SVGAnimatedLength,
    fallback_to_string_tag = "SVGAnimatedLength"
)]
struct SvgAnimatedLengthObjectDeclaration<'scope> {
    #[webapi(slot = SVG_ANIMATED_LENGTH_BASE_VAL_SLOT)]
    base_val: v8::Local<'scope, v8::Object>,
    #[webapi(slot = SVG_ANIMATED_LENGTH_ANIM_VAL_SLOT)]
    anim_val: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SVGLength, fallback_to_string_tag = "SVGLength")]
struct SvgLengthObjectDeclaration {
    #[webapi(slot = SVG_LENGTH_UNIT_TYPE_SLOT)]
    unit_type: u32,
    #[webapi(slot = SVG_LENGTH_VALUE_SLOT)]
    value: f64,
    #[webapi(slot = SVG_LENGTH_VALUE_AS_STRING_SLOT)]
    value_as_string: String,
}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::SVGAnimatedLengthList,
)]
struct SvgAnimatedLengthListObjectDeclaration<'scope> {
    #[webapi(slot = SVG_ANIMATED_LENGTH_LIST_BASE_VAL_SLOT)]
    base_val: v8::Local<'scope, v8::Object>,
    #[webapi(slot = SVG_ANIMATED_LENGTH_LIST_ANIM_VAL_SLOT)]
    anim_val: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::SVGAnimatedNumberList,
)]
struct SvgAnimatedNumberListObjectDeclaration<'scope> {
    #[webapi(slot = SVG_ANIMATED_NUMBER_LIST_BASE_VAL_SLOT)]
    base_val: v8::Local<'scope, v8::Object>,
    #[webapi(slot = SVG_ANIMATED_NUMBER_LIST_ANIM_VAL_SLOT)]
    anim_val: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::SVGAnimatedTransformList,
)]
struct SvgAnimatedTransformListObjectDeclaration<'scope> {
    #[webapi(slot = SVG_ANIMATED_TRANSFORM_LIST_BASE_VAL_SLOT)]
    base_val: v8::Local<'scope, v8::Object>,
    #[webapi(slot = SVG_ANIMATED_TRANSFORM_LIST_ANIM_VAL_SLOT)]
    anim_val: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SVGLengthList)]
struct SvgLengthListObjectDeclaration<'scope> {
    #[webapi(slot = SVG_LENGTH_LIST_ITEMS_SLOT)]
    items: Vec<v8::Local<'scope, v8::Value>>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SVGNumberList)]
struct SvgNumberListObjectDeclaration<'scope> {
    #[webapi(slot = SVG_NUMBER_LIST_ITEMS_SLOT)]
    items: Vec<v8::Local<'scope, v8::Value>>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SVGTransformList)]
struct SvgTransformListObjectDeclaration<'scope> {
    #[webapi(slot = SVG_TRANSFORM_LIST_ITEMS_SLOT)]
    items: Vec<v8::Local<'scope, v8::Value>>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SVGTransform)]
struct SvgTransformObjectDeclaration<'scope> {
    #[webapi(slot = SVG_TRANSFORM_TYPE_SLOT)]
    transform_type: u32,
    #[webapi(slot = SVG_TRANSFORM_ANGLE_SLOT)]
    angle: f64,
    #[webapi(slot = SVG_TRANSFORM_MATRIX_SLOT)]
    matrix: v8::Local<'scope, v8::Object>,
}

pub(super) fn build_svg_animated_length_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    let base_val = build_svg_length_list(scope);
    let anim_val = build_svg_length_list(scope);
    SvgAnimatedLengthListObjectDeclaration::new(base_val, anim_val)
        .bind(scope)
        .expect("SVGAnimatedLengthList declaration should bind")
}

pub(super) fn build_svg_animated_number_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    let base_val = build_svg_number_list(scope);
    let anim_val = build_svg_number_list(scope);
    SvgAnimatedNumberListObjectDeclaration::new(base_val, anim_val)
        .bind(scope)
        .expect("SVGAnimatedNumberList declaration should bind")
}

pub(super) fn build_svg_animated_value_list_for_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
    kind: SvgListKind,
) -> v8::Local<'s, v8::Value> {
    let object = match kind {
        SvgListKind::Length => build_svg_animated_length_list(scope),
        SvgListKind::Number => build_svg_animated_number_list(scope),
    };
    sync_svg_animated_value_list_from_owner_attribute(scope, object, owner, attribute, kind);
    if let Some(base_val) = svg_animated_value_list_member(scope, object, "baseVal", kind) {
        set_svg_value_list_owner_attribute(scope, base_val, owner, attribute);
    }
    object.into()
}

pub(super) fn build_svg_animated_transform_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    let base_val = build_svg_transform_list(scope);
    let anim_val = build_svg_transform_list(scope);
    SvgAnimatedTransformListObjectDeclaration::new(base_val, anim_val)
        .bind(scope)
        .expect("SVGAnimatedTransformList declaration should bind")
}

pub(super) fn build_svg_animated_transform_list_for_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) -> v8::Local<'s, v8::Object> {
    let object = build_svg_animated_transform_list(scope);
    sync_svg_animated_transform_list_from_owner_attribute(scope, object, owner, attribute);
    if let Some(base_val) = svg_animated_transform_list_member(scope, object, "baseVal") {
        set_svg_transform_list_owner_attribute(scope, base_val, owner, attribute);
    }
    object
}

pub(super) fn build_svg_animated_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: f64,
) -> v8::Local<'s, v8::Object> {
    SvgAnimatedNumberObjectDeclaration::new(value, value)
        .bind(scope)
        .expect("SVGAnimatedNumber declaration should bind")
}

pub(super) fn build_svg_animated_number_for_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) -> v8::Local<'s, v8::Object> {
    let object = build_svg_animated_number(scope, 0.0);
    set_svg_animated_number_owner_attribute(scope, object, owner, attribute);
    sync_svg_animated_number_from_owner_attribute(scope, object, owner, attribute);
    object
}

pub(super) fn build_svg_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: f64,
) -> v8::Local<'s, v8::Object> {
    SvgNumberObjectDeclaration::new(value)
        .bind(scope)
        .expect("SVGNumber declaration should bind")
}

pub(super) fn build_svg_animated_enumeration<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: u32,
) -> v8::Local<'s, v8::Object> {
    SvgAnimatedEnumerationObjectDeclaration::new(value, value)
        .bind(scope)
        .expect("SVGAnimatedEnumeration declaration should bind")
}

pub(super) fn build_svg_length_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    SvgLengthListObjectDeclaration::new(Vec::new())
        .bind(scope)
        .expect("SVGLengthList declaration should bind")
}

pub(super) fn build_svg_number_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    SvgNumberListObjectDeclaration::new(Vec::new())
        .bind(scope)
        .expect("SVGNumberList declaration should bind")
}

pub(super) fn build_svg_transform_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    SvgTransformListObjectDeclaration::new(Vec::new())
        .bind(scope)
        .expect("SVGTransformList declaration should bind")
}

pub(super) fn build_svg_transform<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transform: SvgTransform,
) -> v8::Local<'s, v8::Object> {
    let matrix = build_svg_matrix(scope, transform.matrix);
    SvgTransformObjectDeclaration::new(
        svg_transform_type_for_kind(transform.kind),
        transform.angle,
        matrix,
    )
    .bind(scope)
    .expect("SVGTransform declaration should bind")
}

pub(super) fn build_svg_matrix<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    components: SvgMatrixComponents,
) -> v8::Local<'s, v8::Object> {
    SvgMatrixObjectDeclaration::new(
        components.a,
        components.b,
        components.c,
        components.d,
        components.e,
        components.f,
    )
    .bind(scope)
    .expect("SVGMatrix declaration should bind")
}

pub(super) fn build_svg_animated_length<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: f64,
) -> v8::Local<'s, v8::Object> {
    let base_val = build_svg_length(scope, value);
    let anim_val = build_svg_length(scope, value);
    SvgAnimatedLengthObjectDeclaration::new(base_val, anim_val)
        .bind(scope)
        .expect("SVGAnimatedLength declaration should bind")
}

pub(super) fn build_svg_animated_length_for_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
    attribute: &str,
) -> v8::Local<'s, v8::Object> {
    let parsed = svg_owner_attribute_value(scope, owner, attribute)
        .as_deref()
        .and_then(parse_svg_length_value)
        .unwrap_or_default();
    let base_val = build_svg_length_from_parsed(scope, parsed);
    set_svg_length_owner_attribute(scope, base_val, owner, attribute);
    let anim_val = build_svg_length_from_parsed(scope, parsed);
    SvgAnimatedLengthObjectDeclaration::new(base_val, anim_val)
        .bind(scope)
        .expect("SVGAnimatedLength declaration should bind")
}

pub(super) fn build_svg_length<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: f64,
) -> v8::Local<'s, v8::Object> {
    build_svg_length_from_parsed(
        scope,
        SvgParsedLength {
            value,
            unit_type: SVG_LENGTH_TYPE_NUMBER,
            raw: None,
        },
    )
}

pub(super) fn build_svg_length_from_parsed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    parsed: SvgParsedLength,
) -> v8::Local<'s, v8::Object> {
    let value_as_string = parsed
        .raw
        .map(str::to_owned)
        .or_else(|| Some(serialize_svg_length_value(parsed.value, parsed.unit_type)))
        .unwrap_or_else(|| "0".to_owned());
    SvgLengthObjectDeclaration::new(parsed.unit_type, parsed.value, value_as_string)
        .bind(scope)
        .expect("SVGLength declaration should bind")
}

pub(super) fn build_dom_point_like<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    x: f64,
    y: f64,
) -> v8::Local<'s, v8::Object> {
    build_dom_point_object(scope, x, y, 0.0, 1.0)
}

pub(super) fn build_dom_rect_like<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> v8::Local<'s, v8::Object> {
    build_dom_rect_object(scope, x, y, width, height)
}

pub(super) fn build_zero_dom_rect_like<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    build_dom_rect_like(scope, 0.0, 0.0, 0.0, 0.0)
}

