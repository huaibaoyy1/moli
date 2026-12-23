use std::{fs, path::Path};

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Huaibao 选择的指纹分支；`shape` 和 `perimeterx` 是当前资料中优先可用的分支。
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HuaibaoFingerprintCap {
    Shape,
    Perimeterx,
    Kasada,
    Datadome,
}

impl HuaibaoFingerprintCap {
    /// 返回配置中的分支键；无参数，返回静态字符串，无错误；与 Huaibao 的字段拼写一致。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::Perimeterx => "perimeterx",
            Self::Kasada => "kasada",
            Self::Datadome => "datadome",
        }
    }
}

/// 一份已解析的 Huaibao 指纹配置；原始分区保持 JSON 形状，后续 Realm 注入按分区读取，避免在解析阶段丢弃未知字段。
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HuaibaoFingerprintProfile {
    name: String,
    cap: HuaibaoFingerprintCap,
    sections: Map<String, Value>,
}

impl HuaibaoFingerprintProfile {
    /// 仅读取语言偏好；无参数，返回可选Accept-Language字符串，无错误，不读取UA或Client Hints。
    pub fn navigator_accept_language(&self) -> Option<String> {
        let nav = self.section("navigator")?;
        let languages = nav.get("languages").and_then(Value::as_array).map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(",")
        });
        languages.or_else(|| {
            nav.get("language")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
    }

    /// 仅读取Navigator平台偏好；无参数，返回可选字符串，无错误，不据此构造UA或Client Hints。
    pub fn navigator_platform(&self) -> Option<String> { self.section("navigator")?.get("platform")?.as_str().map(str::to_owned) }
    /// 页面的 `navigator.doNotTrack` 是否配置为 `"1"`；无参数，缺省、`null` 或其他值返回 false，无错误。
    pub fn navigator_do_not_track(&self) -> bool { self.section("navigator").and_then(|nav| nav.get("doNotTrack")).and_then(Value::as_str) == Some("1") }
    /// 从 JSON 文本创建 profile；参数为 profile 名称、cap 分支和 JSON 文本，返回已校验配置；文本不是对象或名称为空时返回错误。
    pub fn from_json(
        name: impl Into<String>,
        cap: HuaibaoFingerprintCap,
        json: &str,
    ) -> Result<Self> {
        Self::from_value(name.into(), cap, serde_json::from_str(json).context("failed to parse Huaibao fingerprint JSON")?)
    }

    /// 参数name/cap为配置身份与分支，value为已解析JSON；返回规范化profile或名称/对象错误。保留原始字段，但UA/UAData/堆上限不再由profile决定。
    pub fn from_value(name: String, cap: HuaibaoFingerprintCap, value: Value) -> Result<Self> {
        if name.trim().is_empty() {
            return Err(anyhow!("Huaibao fingerprint name must not be empty"));
        }
        let Value::Object(sections) = value else { return Err(anyhow!("Huaibao fingerprint root must be a JSON object")); };
        let sections = sections
            .into_iter()
            .map(|(section, value)| (section, select_cap_values(value, cap)))
            .collect();
        let profile = Self {
            name,
            cap,
            sections,
        };
        Ok(profile)
    }

    /// 从文件加载 profile；参数为名称、cap 和 JSON 路径，返回已解析配置；文件读取或 JSON 校验失败时返回错误。
    pub fn from_path(
        name: impl Into<String>,
        cap: HuaibaoFingerprintCap,
        path: impl AsRef<Path>,
    ) -> Result<Self> {
        let path = path.as_ref();
        let json = fs::read_to_string(path)
            .with_context(|| format!("failed to read Huaibao fingerprint `{}`", path.display()))?;
        Self::from_json(name, cap, &json)
    }

    /// 返回 profile 名称；调用方可用它生成诊断或缓存 key，不应将其写入页面对象。
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 返回当前 cap 分支；该值决定后续 Canvas/WebGL/Audio 等分区的读取路径。
    pub fn cap(&self) -> HuaibaoFingerprintCap {
        self.cap
    }

    /// 按 Huaibao 顶层分区读取原始值；未知分区返回 None，调用方必须自行校验具体字段形状。
    pub fn section(&self, name: &str) -> Option<&Value> {
        self.sections.get(name)
    }

    /// 查找当前 cap 下的数据表；参数为分区与表名，返回借用的配置值，缺失返回 None；绝不回退其它 cap。
    pub fn cap_value(&self, section: &str, field: &str) -> Option<&Value> {
        self.section(section)?.get(field)
    }

    /// 返回所有顶层分区的只读映射；调用方不得修改或把该映射直接暴露给页面 JavaScript。
    pub fn sections(&self) -> &Map<String, Value> {
        &self.sections
    }
}

/// 在加载阶段选择一个 cap 分支；参数为顶层 JSON 值和目标 cap，返回规范化值，不做 I/O；调用方应只传入已解析 JSON。
fn select_cap_values(value: Value, cap: HuaibaoFingerprintCap) -> Value {
    let Value::Object(fields) = value else {
        return value;
    };
    Value::Object(
        fields
            .into_iter()
            .filter_map(|(field, value)| {
                let variants = value.as_object().filter(|variants| {
                    ["shape", "perimeterx", "kasada", "datadome"]
                        .iter()
                        .any(|key| variants.contains_key(*key))
                });
                let selected = match variants {
                    Some(variants) => variants.get(cap.as_str())?.clone(),
                    None => value,
                };
                Some((field, selected))
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 无参数；返回空，断言报告错误；只证明原始cap选择仍保留，不把旧memory字段安装到运行时。
    #[test]
    fn raw_sections_keep_cap_selection_without_owning_heap_limit() {
        let profile = HuaibaoFingerprintProfile::from_json("memory", HuaibaoFingerprintCap::Shape, r#"{"performance":{"memory":{"shape":{"jsHeapSizeLimit":4395630592},"perimeterx":{"jsHeapSizeLimit":2000000000}}}}"#).unwrap();
        assert_eq!(profile.section("performance").unwrap()["memory"]["jsHeapSizeLimit"], 4395630592u64);
    }

    /// 无参数；返回空，断言报告错误；旧身份/堆字段只作原始数据，不能校验或决定独立Page配置。
    #[test]
    fn unused_identity_and_memory_fields_do_not_validate_page_inputs() {
        let profile = HuaibaoFingerprintProfile::from_value("raw".into(), HuaibaoFingerprintCap::Shape, serde_json::json!({"navigator":{"userAgent":"ignored\r\nUA","userAgentData":42,"languages":["zh-CN","zh"],"platform":"Win32"},"performance":{"memory":42}})).unwrap();
        assert_eq!(profile.navigator_accept_language().as_deref(), Some("zh-CN,zh"));
        assert_eq!(profile.navigator_platform().as_deref(), Some("Win32"));
    }

    #[test]
    fn parses_profile_without_dropping_sections() {
        let profile = HuaibaoFingerprintProfile::from_json(
            "_main153",
            HuaibaoFingerprintCap::Shape,
            r#"{"navigator":{"userAgent":"UA"},"screen":{"width":1280},"_tags":["shape"]}"#,
        )
        .expect("profile JSON should parse");
        assert_eq!(profile.name(), "_main153");
        assert_eq!(profile.cap(), HuaibaoFingerprintCap::Shape);
        assert_eq!(
            profile
                .section("navigator")
                .and_then(|value| value["userAgent"].as_str()),
            Some("UA")
        );
        assert_eq!(
            profile
                .section("_tags")
                .and_then(Value::as_array)
                .map(Vec::len),
            Some(1)
        );
    }

    #[test]
    fn rejects_empty_name_and_non_object_root() {
        assert!(
            HuaibaoFingerprintProfile::from_json("", HuaibaoFingerprintCap::Shape, "{}").is_err()
        );
        assert!(
            HuaibaoFingerprintProfile::from_json("x", HuaibaoFingerprintCap::Shape, "[]").is_err()
        );
    }

    #[test]
    fn selects_nested_cap_values_without_cross_cap_fallback() {
        let profile = HuaibaoFingerprintProfile::from_json(
            "x",
            HuaibaoFingerprintCap::Shape,
            r#"{"canvas":{"dataurl":{"shape":{"5":"shape"},"perimeterx":{"5":"px"}}}}"#,
        )
        .expect("profile JSON should parse");
        assert_eq!(
            profile
                .section("canvas")
                .and_then(|value| value["dataurl"]["5"].as_str()),
            Some("shape")
        );
        assert_eq!(
            profile
                .cap_value("canvas", "dataurl")
                .and_then(|value| value["5"].as_str()),
            Some("shape")
        );
    }

    #[test]
    fn missing_cap_omits_field_instead_of_leaking_other_variants() {
        let profile = HuaibaoFingerprintProfile::from_json(
            "x",
            HuaibaoFingerprintCap::Perimeterx,
            r#"{"canvas":{"dataurl":{"shape":{"image/png":"shape-only"}}}}"#,
        )
        .unwrap();
        assert!(profile.cap_value("canvas", "dataurl").is_none());
    }
}
