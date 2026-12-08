#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Document, receiver)]
pub(super) struct DocumentCustomElementRegistryPrototypeDeclaration {
    #[webapi(
        accessor_property = "customElementRegistry",
        enumerable,
        getter = crate::native_bridge::element::element_custom_element_registry_getter_function
    )]
    custom_element_registry: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Element)]
pub(super) struct ElementStylePrototypeDeclaration {
    #[webapi(
        accessor_property,
        enumerable,
        getter = crate::native_bridge::element::node_style_getter_function,
        setter = crate::native_bridge::element::node_style_setter_function
    )]
    style: (),
}

