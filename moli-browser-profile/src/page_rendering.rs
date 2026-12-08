use serde::{Deserialize,Serialize};
/// Page独立计算开关；省略成员为true，非法类型/未知字段由serde拒绝；创建后冻结，子文档继承。
#[derive(Clone,Copy,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(default,rename_all="camelCase",deny_unknown_fields)]
pub struct PageRenderingOptions { pub layout: bool, pub styles: bool, pub fonts: bool }
impl Default for PageRenderingOptions { fn default()->Self { Self { layout:true, styles:true, fonts:true } } }
#[cfg(test)]
mod tests {
    use super::*;
    /// 无参数；验证省略、部分覆盖及严格布尔合同，失败panic，无外部副作用。
    #[test] fn rendering_options(){let value:PageRenderingOptions=serde_json::from_str(r#"{"styles":false}"#).unwrap();assert!(value.layout&&value.fonts&&!value.styles);for bad in ["null",r#"{"fonts":null}"#,r#"{"extra":true}"#]{assert!(serde_json::from_str::<PageRenderingOptions>(bad).is_err());}}
}
