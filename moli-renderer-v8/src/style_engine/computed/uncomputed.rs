use super::*;
impl StyloComputedStyleSnapshot {
    /// 读取静态CSS初值；property为已校验名称，返回序列化值或空串，无元素/继承/选择器/字体文件访问。
    pub(crate) fn initial_property(property:&str)->String {
        thread_local! { static INITIAL:ServoArc<ComputedValues>=ComputedValues::initial_values_with_font_override(style::properties::style_structs::Font::initial_values()); }
        if property.starts_with("--") { return String::new(); }
        let Ok(id)=PropertyId::parse_enabled_for_all_content(property) else { return String::new(); };
        INITIAL.with(|value|serialize_raw_computed_property(value,id).unwrap_or_default())
    }
}
