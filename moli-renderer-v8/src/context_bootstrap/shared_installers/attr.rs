use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Attr, receiver)]
struct AttrPrototypeDeclaration {
    #[webapi(enumerable, accessor_property = "namespaceURI", getter = crate::native_bridge::document::attr_attribute_getter, data = crate::util::v8str(scope, "namespaceURI"))]
    r#namespace_u_r_i: (),
    #[webapi(enumerable, accessor_property = "prefix", getter = crate::native_bridge::document::attr_attribute_getter, data = crate::util::v8str(scope, "prefix"))]
    r#prefix: (),
    #[webapi(enumerable, accessor_property = "localName", getter = crate::native_bridge::document::attr_attribute_getter, data = crate::util::v8str(scope, "localName"))]
    r#local_name: (),
    #[webapi(enumerable, accessor_property = "name", getter = crate::native_bridge::document::attr_attribute_getter, data = crate::util::v8str(scope, "name"))]
    r#name: (),
    #[webapi(enumerable, accessor_property = "value", getter = crate::native_bridge::document::attr_attribute_getter, setter = crate::native_bridge::document::attr_attribute_setter, data = crate::util::v8str(scope, "value"))]
    r#value: (),
    #[webapi(enumerable, accessor_property = "ownerElement", getter = crate::native_bridge::document::attr_attribute_getter, data = crate::util::v8str(scope, "ownerElement"))]
    r#owner_element: (),
    #[webapi(enumerable, accessor_property = "specified", getter = crate::native_bridge::document::attr_attribute_getter, data = crate::util::v8str(scope, "specified"))]
    r#specified: (),
}

pub(in crate::context_bootstrap) fn install_attr_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    if interface_name != "Attr" {
        return;
    }
    AttrPrototypeDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
}
