use crate::{
    css_style::top_level_comma_separated_component_values,
    detached_css_style::css_style_declaration_exposes_property_name,
    native_bridge,
    util::{get_private_object, get_private_value, set_private_value, throw_type_error, v8_string},
    webidl, window_host,
};
use cssparser::{Parser, ParserInput, Token};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

mod map;
mod mutable_map;
pub(crate) use mutable_map::{attribute_style_map_getter, mutable_style_map};
pub(crate) use map::element_computed_style_map_callback;
pub(in crate::context_bootstrap) mod math;
mod values;

pub(in crate::context_bootstrap) use values::{
    css_keyword_value_constructor_callback, css_unit_value_constructor_callback,
};

pub(in crate::context_bootstrap) fn install_css_typed_om_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    map::install_computed_style_map_template_bindings(scope, template, interface_name);
    values::install_typed_value_template_bindings(scope, template, interface_name);
}

/// `CSSUnitValue` 的数值与单位；其他 CSS 数值类型返回 `None`。
pub(in crate::context_bootstrap) fn css_unit_value<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Object>) -> Option<(f64, String)> {
    Some((values::css_unit_value_number(scope, value)?, values::css_unit_value_unit(scope, value)?))
}
