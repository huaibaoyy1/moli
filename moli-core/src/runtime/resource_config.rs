use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use moli_page_types::SubresourceResourceType;
use serde::Deserialize;
use serde_json::Value;

use super::{PageResourceOptions, PageResourceOverride};

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct ResourceConfig {
    allow_urls: Vec<String>,
    block_urls: Vec<String>,
    block_types: Vec<String>,
    local: Vec<LocalConfig>,
    local_dir: Option<PathBuf>,
    cache_dir: Option<PathBuf>,
    reuse_urls: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LocalConfig {
    url: String,
    body: Option<Value>,
    file: Option<PathBuf>,
    content_type: Option<String>,
}

impl PageResourceOptions {
    /// 将共享资源 JSON 转成 release 与协议入口使用的同一配置。
    /// 参数 value 为资源对象、base_dir 为相对文件目录；返回完整选项；字段、类型、文件错误均失败；含文件时应在 blocking 线程调用。
    pub fn from_json(value: &Value, base_dir: impl AsRef<Path>) -> Result<Self> {
        Self::from_json_in(value, base_dir, moli_file_api::assets::current())
    }

    /// 参数value/base_dir为配置与路径基准、assets为固定代际；返回共享原始正文的独立Page策略，配置/文件错误向上传递；须在blocking线程调用。
    pub fn from_json_in(value: &Value, base_dir: impl AsRef<Path>, assets: std::sync::Arc<moli_file_api::assets::AssetStore>) -> Result<Self> {
        let config: ResourceConfig = ResourceConfig::deserialize(value).context("invalid resource options")?;
        let base_dir = base_dir.as_ref();
        let mut options = Self { asset_store: Some(assets.clone()), allowed_url_patterns: config.allow_urls, blocked_url_patterns: config.block_urls, local_resource_dir: config.local_dir.map(|path| resolve_path(base_dir, path)), resource_cache_dir: config.cache_dir.map(|path| resolve_path(base_dir, path)), reused_url_patterns: config.reuse_urls, ..Default::default() };
        for label in config.block_types {
            options.blocked_resource_types.push(resource_type(&label)?);
        }
        for local in config.local {
            ensure!(!local.url.is_empty(), "local resource URL pattern must not be empty");
            let mut resource = match (local.body, local.file) {
                (Some(body), None) => PageResourceOverride::new(local.url, "application/octet-stream", body_bytes(body)?),
                (None, Some(file)) => PageResourceOverride::from_file_in(&assets, local.url, resolve_path(base_dir, file))?,
                _ => bail!("local resource requires exactly one of body or file"),
            };
            if let Some(content_type) = local.content_type {
                ensure!(!content_type.is_empty() && !content_type.bytes().any(|byte| byte < 32 || byte == 127), "invalid local resource contentType");
                resource.content_type = content_type;
            }
            options.local_resource_overrides.push(resource);
        }
        Ok(options)
    }
}

/// 参数 base_dir 为配置目录、path 为输入路径；返回解析路径；不执行 I/O，绝对路径保持原意。
fn resolve_path(base_dir: &Path, path: PathBuf) -> PathBuf {
    if path.is_absolute() { path } else { base_dir.join(path) }
}

/// 参数 label 为公开资源类型；返回 Core 类型；未知值报错，类型族语义由请求策略统一决定。
fn resource_type(label: &str) -> Result<SubresourceResourceType> {
    Ok(match label {
        "Script" => SubresourceResourceType::Script,
        "Stylesheet" => SubresourceResourceType::Stylesheet,
        "Image" => SubresourceResourceType::Image,
        "Font" => SubresourceResourceType::Font,
        "Audio" => SubresourceResourceType::Audio,
        "Video" => SubresourceResourceType::Video,
        "Media" => SubresourceResourceType::Media,
        "TextTrack" => SubresourceResourceType::TextTrack,
        "Fetch" => SubresourceResourceType::Fetch,
        "EventSource" => SubresourceResourceType::EventSource,
        "XHR" => SubresourceResourceType::Xhr,
        "Ping" => SubresourceResourceType::Ping,
        "CSPViolationReport" => SubresourceResourceType::CspReport,
        "Dictionary" => SubresourceResourceType::Dictionary,
        "Manifest" => SubresourceResourceType::Manifest,
        "WebSocket" => SubresourceResourceType::WebSocket,
        _ => bail!("unsupported resource type: {label}"),
    })
}

/// 参数 body 为 JSON 文本或字节数组；返回原始字节；其他类型及非 u8 数组报错，二进制文件应通过 file 读取。
fn body_bytes(body: Value) -> Result<Vec<u8>> {
    match body {
        Value::String(text) => Ok(text.into_bytes()),
        Value::Array(values) => values.into_iter().map(|value| value.as_u64().and_then(|value| u8::try_from(value).ok()).context("local body array must contain bytes")).collect(),
        _ => bail!("local body must be text or a byte array"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// 无参数；断言共享 JSON 的类型与字节保持原意，非法规则必须失败。
    #[test]
    fn resource_json_preserves_rules_and_rejects_invalid_inputs() {
        let options = PageResourceOptions::from_json(&json!({"allowUrls":["https://a/*"],"blockUrls":["*bad*"],"blockTypes":["Font","Media"],"local":[{"url":"*local*","body":[0,255],"contentType":"image/png"}],"localDir":"local-cache","cacheDir":"cache","reuseUrls":["*cached*"]}), ".").unwrap();
        assert_eq!(options.blocked_resource_types, [SubresourceResourceType::Font, SubresourceResourceType::Media]);
        assert_eq!(options.local_resource_overrides[0].body.as_ref(), [0,255]);
        assert_eq!(options.local_resource_dir, Some(PathBuf::from(".").join("local-cache")));
        assert_eq!(options.resource_cache_dir, Some(PathBuf::from(".").join("cache")));
        assert_eq!(options.reused_url_patterns, ["*cached*"]);
        for value in [json!({"blockTypes":["Typo"]}), json!({"local":[{"url":"*","body":[256]}]}), json!({"local":[{"url":"*","body":"x","file":"x"}]}), json!({"local":[{"url":"*","file":"missing-resource-config-fixture"}]})] {
            assert!(PageResourceOptions::from_json(&value, ".").is_err(), "{value}");
        }
    }
}
