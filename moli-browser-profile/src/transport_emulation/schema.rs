//! 外部套件的封闭字段表；未知字段、重复字段和显式null拒绝，省略表示继承基础套件。
use serde::{Deserialize, Deserializer, Serialize};
use crate::ChromeEmulation;

/// 参数为已出现的字段，返回Some或类型错误；只有省略才取None，避免null被悄悄当继承。
fn non_null<'de, D: Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> { T::deserialize(deserializer).map(Some) }

/// 版本1套件文件；基础套件必填，覆盖不能修改证书信任、代理或用户请求头。
#[derive(Clone, Debug, Eq, PartialEq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EmulationConfig {
    pub schema_version: u32,
    pub base: ChromeEmulation,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOverrides>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub http2: Option<Http2Overrides>,
}

/// 受限TLS覆盖；字符串是批准名称的冒号列表，不接受BoringSSL通配表达式或任意扩展代码。
#[derive(Clone, Debug, Default, Eq, PartialEq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TlsOverrides {
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub cipher_list: Option<String>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub curves_list: Option<String>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub sigalgs_list: Option<String>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub alpn_protocols: Option<Vec<String>>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub min_tls_version: Option<String>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub max_tls_version: Option<String>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub grease_enabled: Option<bool>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub grease_sigalgs_enabled: Option<bool>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub permute_extensions: Option<bool>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub extension_permutation: Option<Vec<u16>>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub enable_ech_grease: Option<bool>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub alps_use_new_codepoint: Option<bool>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub preserve_tls13_cipher_list: Option<bool>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub trust_anchors: Option<Vec<u8>>,
}

/// HTTP/2覆盖；数值须经过范围校验，顺序列表必须包含完整的已支持字段集合。
#[derive(Clone, Debug, Default, Eq, PartialEq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Http2Overrides {
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub header_table_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub initial_window_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub initial_connection_window_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub max_concurrent_streams: Option<u32>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub max_frame_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub max_header_list_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub enable_push: Option<bool>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub settings_order: Option<Vec<u16>>,
    #[serde(default, deserialize_with = "non_null", skip_serializing_if = "Option::is_none")]
    pub pseudo_header_order: Option<Vec<String>>,
}
