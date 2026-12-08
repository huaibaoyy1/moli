use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGElement, enumerable, receiver)]
struct SvgElementPrefixDeclaration {
    #[webapi(
        accessor_property = "className",
        getter = crate::native_bridge::element::element_class_name_getter_function,
        setter = crate::native_bridge::element::element_class_name_setter_function
    )]
    class_name: (),
    #[webapi(
        accessor_property = "ownerSVGElement",
        getter = super::callbacks::svg_element_owner_svg_element_getter
    )]
    owner_svg_element: (),
    #[webapi(
        accessor_property = "viewportElement",
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        data = crate::util::v8str(scope, "SVGElement")
    )]
    viewport_element: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGElement, enumerable, receiver)]
struct SvgElementSuffixDeclaration {
    #[webapi(
        accessor_property = "attributeStyleMap",
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        data = crate::util::v8str(scope, "SVGElement")
    )]
    attribute_style_map: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::element::node_blur_callback)]
    blur: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::element::node_focus_callback)]
    focus: (),
}

pub(super) fn install_prefix<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    SvgElementPrefixDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
}

pub(super) fn install_suffix<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    SvgElementSuffixDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
    crate::native_bridge::element::install_svg_element_late_event_handler_template_bindings(
        scope, template,
    );
    crate::native_bridge::element::install_svg_element_trailing_global_attributes(scope, template);
    crate::native_bridge::element::install_svg_element_final_event_handler_template_bindings(
        scope, template,
    );
}
