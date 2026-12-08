use super::*;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSStyleDeclaration)]
struct CssStyleDeclarationPrototypeDeclaration {
    #[webapi(
        accessor_property = "cssText",
        enumerable,
        getter = crate::detached_css_style::style_css_text_getter_callback,
        setter = crate::detached_css_style::style_css_text_setter_callback
    )]
    css_text: (),

    #[webapi(accessor_property, enumerable, getter = crate::detached_css_style::style_length_getter_callback)]
    length: (),

    #[webapi(accessor_property = "parentRule", enumerable, getter = crate::detached_css_style::style_parent_rule_getter_callback)]
    parent_rule: (),

    #[webapi(accessor_property = "cssFloat", enumerable, getter = crate::detached_css_style::style_named_property_getter_callback, setter = crate::detached_css_style::style_named_property_setter_callback, data = v8str(scope, "float"))]
    css_float: (),

    #[webapi(
        intrinsic_data_property = v8::Intrinsic::ArrayProtoValues,
        symbol = "iterator"
    )]
    iterator: (),
}

/// 按CSSStyleDeclaration原owner顺序安装基础属性；参数为当前作用域、模板和接口名，无返回值或新增异常，统一声明访问器以保留不可构造语义。
pub(in crate::context_bootstrap) fn install_css_style_declaration_template_accessors<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    if interface_name != "CSSStyleDeclaration" {
        return;
    }
    CssStyleDeclarationPrototypeDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
}
