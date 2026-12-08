/// 按接口名安装完整、有序的 HTML Form/Button 原型声明。
///
/// 参数：`scope` 为当前 V8 安装作用域，`prototype` 为目标原型模板，`interface_name` 为 Web API 接口名。
/// 返回值：无；对应接口的声明成员按源码顺序写入模板。
/// 错误：模板声明数据无法转换时由 Web API 声明安装器触发 panic。
/// 注意事项：只处理 HTMLFormElement 和 HTMLButtonElement，其他接口由通用安装器负责。
pub(super) fn install_ordered_form_prototype_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    interface_name: &str,
) {
    match interface_name {
        "HTMLButtonElement" => {
            super::form_controls::install_html_button_element_prototype_bindings(scope, prototype)
        }
        "HTMLFormElement" => {
            super::form_methods::install_html_form_element_prototype_bindings(scope, prototype)
        }
        _ => {}
    }
}
