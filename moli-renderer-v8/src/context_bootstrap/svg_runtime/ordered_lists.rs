use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGPointList, enumerable)]
struct SvgPointListPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    length: (),
    #[webapi(accessor_property = "numberOfItems", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    number_of_items: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    append_item: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    clear: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    get_item: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    initialize: (),
    #[webapi(method = "insertItemBefore", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    insert_item_before: (),
    #[webapi(method = "removeItem", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    remove_item: (),
    #[webapi(method = "replaceItem", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    replace_item: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGPointList"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGStringList, enumerable)]
struct SvgStringListPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    length: (),
    #[webapi(accessor_property = "numberOfItems", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    number_of_items: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    append_item: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    clear: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    get_item: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    initialize: (),
    #[webapi(method = "insertItemBefore", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    insert_item_before: (),
    #[webapi(method = "removeItem", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    remove_item: (),
    #[webapi(method = "replaceItem", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    replace_item: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SVGStringList"))]
    iterator: (),
}

/// 按源码声明顺序安装 SVGPointList 和 SVGStringList 的空实现。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `template`：目标接口的 FunctionTemplate。
/// - `name`：SVGPointList 或 SVGStringList。
/// # 返回
/// 无。
/// # 错误
/// 模板安装错误沿用 WebApiFunctionTemplate 的既有处理。
/// # 调用注意事项
/// 构造器和实例状态仍由现有路径负责。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "SVGPointList" => SvgPointListPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "SVGStringList" => SvgStringListPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        _ => {}
    }
}
