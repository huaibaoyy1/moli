use super::callbacks::{
    url_search_params_append_callback, url_search_params_constructor_callback,
    url_search_params_delete_callback, url_search_params_entries_callback,
    url_search_params_for_each_callback, url_search_params_get_all_callback,
    url_search_params_get_callback, url_search_params_has_callback,
    url_search_params_keys_callback, url_search_params_set_callback,
    url_search_params_size_getter_callback, url_search_params_sort_callback, url_search_params_to_string_callback,
    url_search_params_values_callback,
};
use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::URLSearchParams,
    constructor_callback = url_search_params_constructor_callback,
    constructor_length = 0,
    prototype_to_string_tag = "URLSearchParams",
    enumerable
)]
struct UrlSearchParamsTemplateDeclaration {
    #[webapi(accessor_property, getter = url_search_params_size_getter_callback)]
    size: (),

    #[webapi(method, length = 2, callback = url_search_params_append_callback)]
    append: (),

    #[webapi(method, length = 1, callback = url_search_params_delete_callback)]
    r#delete: (),

    #[webapi(method, length = 1, callback = url_search_params_get_callback)]
    get: (),

    #[webapi(method, length = 1, callback = url_search_params_get_all_callback)]
    get_all: (),

    #[webapi(method, length = 1, callback = url_search_params_has_callback)]
    has: (),

    #[webapi(method, length = 2, callback = url_search_params_set_callback)]
    set: (),

    #[webapi(method, length = 0, callback = url_search_params_sort_callback)]
    sort: (),

    #[webapi(method, length = 0, callback = url_search_params_to_string_callback)]
    to_string: (),

    #[webapi(method, length = 0, callback = url_search_params_entries_callback)]
    entries: (),

    #[webapi(method, length = 1, callback = url_search_params_for_each_callback)]
    for_each: (),

    #[webapi(method, length = 0, callback = url_search_params_keys_callback)]
    keys: (),

    #[webapi(method, length = 0, callback = url_search_params_values_callback)]
    values: (),

    #[webapi(alias = "entries", symbol = "iterator")]
    iterator: (),
}

/// 按源码顺序创建 URLSearchParams 模板；scope 为目标 Realm，返回含 size 的完整模板，无额外错误出口。
pub(in crate::context_bootstrap) fn build_url_search_params_constructor_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
) -> v8::Local<'s, v8::FunctionTemplate> {
    UrlSearchParamsTemplateDeclaration::build(scope)
}
