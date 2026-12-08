use super::attributes::{url_readonly_attribute_getter_callback, url_writable_attribute_getter_callback, url_writable_attribute_setter_callback};
use super::callbacks::{
    url_can_parse_callback, url_constructor_callback, url_create_object_url_callback,
    url_parse_callback, url_revoke_object_url_callback, url_to_json_callback,
    url_to_string_callback,
};
use crate::{util::callback_data_index_value, web_api_interfaces};
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::URL,
    constructor_callback = url_constructor_callback,
    constructor_length = 1,
    enumerable
)]
struct UrlTemplateDeclaration {
    #[webapi(static_method, length = 1, callback = url_can_parse_callback)]
    can_parse: (),

    #[webapi(static_method, length = 1, callback = url_parse_callback)]
    parse: (),

    #[webapi(
        static_method = "createObjectURL",
        length = 1,
        callback = url_create_object_url_callback
    )]
    create_object_url: (),

    #[webapi(
        static_method = "revokeObjectURL",
        length = 1,
        callback = url_revoke_object_url_callback
    )]
    revoke_object_url: (),

    #[webapi(accessor_property, getter = url_readonly_attribute_getter_callback, data = callback_data_index_value(scope, 0))]
    origin: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 1))]
    protocol: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 2))]
    username: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 3))]
    password: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 4))]
    host: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 5))]
    hostname: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 6))]
    port: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 7))]
    pathname: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 8))]
    search: (),

    #[webapi(accessor_property, getter = url_readonly_attribute_getter_callback, data = callback_data_index_value(scope, 1))]
    search_params: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 9))]
    hash: (),

    #[webapi(accessor_property, getter = url_writable_attribute_getter_callback, setter = url_writable_attribute_setter_callback, data = callback_data_index_value(scope, 0))]
    href: (),

    #[webapi(method = "toJSON", length = 0, callback = url_to_json_callback)]
    to_json: (),

    #[webapi(method, length = 0, callback = url_to_string_callback)]
    to_string: (),
}

/// 按源码顺序创建 URL 模板，避免每个 Realm 再补装访问器；scope 为目标 Realm，返回构造器模板，无额外错误出口。
pub(in crate::context_bootstrap) fn build_url_constructor_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
) -> v8::Local<'s, v8::FunctionTemplate> {
    UrlTemplateDeclaration::build(scope)
}
