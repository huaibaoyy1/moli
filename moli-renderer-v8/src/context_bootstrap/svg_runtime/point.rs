use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGPoint, enumerable)]
struct SvgPointPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback,
        data = crate::util::v8str(scope, "SVGPoint")
    )]
    x: (),
    #[webapi(
        accessor_property,
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback,
        data = crate::util::v8str(scope, "SVGPoint")
    )]
    y: (),
    #[webapi(
        method,
        length = 1,
        callback = crate::context_bootstrap::bulk_surface::bulk_method_callback,
        data = crate::util::v8str(scope, "SVGPoint")
    )]
    matrix_transform: (),
}

/// 按浏览器源码顺序安装 SVGPoint 的空实现成员。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `template`：SVGPoint 构造器模板。
/// # 返回
/// 无；成员直接写入 prototype。
/// # 错误
/// 非法 receiver 由 bulk callback 抛出 `TypeError`。
/// # 调用注意事项
/// 该接口当前只补齐 WebIDL surface，不实现矩阵运算状态。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    SvgPointPrototypeDeclaration::initialize_prototype_template(scope, template.prototype_template(scope));
}
