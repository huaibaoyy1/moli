use super::*;
/// 关闭样式计算时只读取自身内联和静态初值；参数为owner/元素/属性，返回字符串，无继承/选择器/动画/几何刷新。
pub(super) fn property(runtime:&JsContextHost,handle:DomHandle,name:&str)->String {
    if let Some(value)=raw_inline_style_property_value(runtime,handle,name).filter(|value|!value.is_empty()) {
        if !matches!(value.as_str(),"initial"|"inherit"|"unset"|"revert"|"revert-layer") { return value; }
    }
    if name=="display" {
        let tag=runtime.dom_host().node(handle).and_then(Node::as_element).map(|element|element.local_name());
        if matches!(tag,Some("head"|"script"|"style"|"title"|"meta"|"link"|"template")){return "none".into();}
        return computed_style_default_value(runtime,handle,name);
    }
    StyloComputedStyleSnapshot::initial_property(name)
}
