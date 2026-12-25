//! 外部指纹配置：在内置 Chrome 预设上只覆盖写出的 TLS/HTTP2 字段，新版 Chrome 出来后不必重新编译。
//!
//! 格式与 Moli 的 `emulation: {file}` 相同，同一份 JSON 两边通用。
use std::collections::HashSet;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Deserializer};

/// 参数为已出现的字段，返回Some或类型错误；只有省略才取None，避免null被悄悄当继承。
fn non_null<'de, D: Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> { T::deserialize(deserializer).map(Some) }

/// 版本1套件文件；基础套件必填，覆盖不能修改证书信任、代理或用户请求头。
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EmulationConfig {
    pub schema_version: u32,
    pub base: String,
    #[serde(default, deserialize_with = "non_null")]
    pub tls: Option<TlsOverrides>,
    #[serde(default, deserialize_with = "non_null")]
    pub http2: Option<Http2Overrides>,
}

/// 受限TLS覆盖；字符串是批准名称的冒号列表，不接受BoringSSL通配表达式或任意扩展代码。
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TlsOverrides {
    #[serde(default, deserialize_with = "non_null")]
    pub cipher_list: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub curves_list: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub sigalgs_list: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub alpn_protocols: Option<Vec<String>>,
    #[serde(default, deserialize_with = "non_null")]
    pub min_tls_version: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub max_tls_version: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub grease_enabled: Option<bool>,
    #[serde(default, deserialize_with = "non_null")]
    pub grease_sigalgs_enabled: Option<bool>,
    #[serde(default, deserialize_with = "non_null")]
    pub permute_extensions: Option<bool>,
    #[serde(default, deserialize_with = "non_null")]
    pub extension_permutation: Option<Vec<u16>>,
    #[serde(default, deserialize_with = "non_null")]
    pub enable_ech_grease: Option<bool>,
    #[serde(default, deserialize_with = "non_null")]
    pub alps_use_new_codepoint: Option<bool>,
    #[serde(default, deserialize_with = "non_null")]
    pub preserve_tls13_cipher_list: Option<bool>,
    #[serde(default, deserialize_with = "non_null")]
    pub trust_anchors: Option<Vec<u8>>,
}

/// HTTP/2覆盖；数值须经过范围校验，顺序列表必须包含完整的已支持字段集合。
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Http2Overrides {
    #[serde(default, deserialize_with = "non_null")]
    pub header_table_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null")]
    pub initial_window_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null")]
    pub initial_connection_window_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null")]
    pub max_concurrent_streams: Option<u32>,
    #[serde(default, deserialize_with = "non_null")]
    pub max_frame_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null")]
    pub max_header_list_size: Option<u32>,
    #[serde(default, deserialize_with = "non_null")]
    pub enable_push: Option<bool>,
    #[serde(default, deserialize_with = "non_null")]
    pub settings_order: Option<Vec<u16>>,
    #[serde(default, deserialize_with = "non_null")]
    pub pseudo_header_order: Option<Vec<String>>,
}

/// 参数为已校验版本文字，返回原生TLS版本或能力错误；不向旧TLS或默认值回退。
fn tls_version(value: &str) -> Result<wreq::tls::TlsVersion> { match value { "1.2" => Ok(wreq::tls::TlsVersion::TLS_1_2), "1.3" => Ok(wreq::tls::TlsVersion::TLS_1_3), _ => bail!("unsupported TLS version `{value}`") } }

impl EmulationConfig {
    /// 校验后把写出的字段覆盖到 `native`（即 `base` 预设）上，其余字段不动；不涉及请求头与证书校验。
    pub(crate) fn apply(&self, native: &mut wreq::Emulation) -> Result<()> {
        self.validate()?;
        if let Some(fields) = &self.tls {
            let tls = native.tls_options.as_mut().context("base emulation does not provide TLS options")?;
            if let Some(value) = &fields.cipher_list {
                // BoringSSL同时校验旧协议列表；min=1.3保证占位套件永不编码或协商，避免仅TLS1.3配置被误报空列表。
                let tls13_only = fields.min_tls_version.as_deref() == Some("1.3") && fields.preserve_tls13_cipher_list == Some(true) && value.split(':').all(|cipher| matches!(cipher, "TLS_AES_128_GCM_SHA256" | "TLS_AES_256_GCM_SHA384" | "TLS_CHACHA20_POLY1305_SHA256"));
                tls.cipher_list = Some(if tls13_only { format!("{value}:ECDHE-RSA-AES128-GCM-SHA256").into() } else { value.clone().into() });
            }
            if let Some(value) = &fields.curves_list { tls.curves_list = Some(value.clone().into()); }
            if let Some(value) = &fields.sigalgs_list { tls.sigalgs_list = Some(value.clone().into()); }
            if let Some(values) = &fields.alpn_protocols {
                let values = values.iter().map(|value| match value.as_str() { "h2" => Ok(wreq::tls::AlpnProtocol::HTTP2), "http/1.1" => Ok(wreq::tls::AlpnProtocol::HTTP1), _ => bail!("unsupported ALPN protocol `{value}`") }).collect::<Result<Vec<_>>>()?;
                tls.alpn_protocols = Some(values.into());
            }
            if let Some(value) = &fields.min_tls_version { tls.min_tls_version = Some(tls_version(value)?); }
            if let Some(value) = &fields.max_tls_version { tls.max_tls_version = Some(tls_version(value)?); }
            if let Some(value) = fields.grease_enabled { tls.grease_enabled = Some(value); }
            if let Some(value) = fields.grease_sigalgs_enabled { tls.grease_sigalgs_enabled = Some(value); }
            if let Some(value) = fields.permute_extensions { tls.permute_extensions = Some(value); }
            if let Some(values) = &fields.extension_permutation {
                let ids = values.iter().copied().map(wreq::tls::ExtensionType::from).collect::<Vec<_>>();
                tls.extension_permutation = Some(ids.into());
            }
            if let Some(value) = fields.enable_ech_grease { tls.enable_ech_grease = value; }
            if let Some(value) = fields.alps_use_new_codepoint { tls.alps_use_new_codepoint = value; }
            if let Some(value) = fields.preserve_tls13_cipher_list { tls.preserve_tls13_cipher_list = Some(value); }
            if let Some(value) = &fields.trust_anchors { tls.trust_anchors = Some(value.clone().into()); }
        }
        // 直接修改base字段，避免一次maxstreams覆盖把其余TLS/H2指纹恢复成库默认值。
        if let Some(fields) = &self.http2 {
            let http2 = native.http2_options.as_mut().context("base emulation does not provide HTTP/2 options")?;
            if let Some(value) = fields.header_table_size { http2.header_table_size = Some(value); }
            if let Some(value) = fields.initial_window_size { http2.initial_window_size = value; http2.adaptive_window = false; }
            if let Some(value) = fields.initial_connection_window_size { http2.initial_conn_window_size = value; http2.adaptive_window = false; }
            if let Some(value) = fields.max_concurrent_streams { http2.max_concurrent_streams = Some(value); }
            if let Some(value) = fields.max_frame_size { http2.max_frame_size = Some(value); }
            if let Some(value) = fields.max_header_list_size { http2.max_header_list_size = Some(value); }
            if let Some(value) = fields.enable_push { http2.enable_push = Some(value); }
            if let Some(values) = &fields.settings_order {
                use wreq::http2::SettingId;
                let ids = values.iter().map(|value| Ok(match *value { 1 => SettingId::HeaderTableSize, 2 => SettingId::EnablePush, 3 => SettingId::MaxConcurrentStreams, 4 => SettingId::InitialWindowSize, 5 => SettingId::MaxFrameSize, 6 => SettingId::MaxHeaderListSize, 8 => SettingId::EnableConnectProtocol, 9 => SettingId::NoRfc7540Priorities, _ => bail!("unsupported HTTP/2 setting id `{value}`") })).collect::<Result<Vec<_>>>()?;
                http2.settings_order = Some(wreq::http2::SettingsOrder::builder().extend(ids).build());
            }
            if let Some(values) = &fields.pseudo_header_order {
                use wreq::http2::PseudoId;
                let ids = values.iter().map(|value| Ok(match value.as_str() { "method" => PseudoId::Method, "authority" => PseudoId::Authority, "scheme" => PseudoId::Scheme, "path" => PseudoId::Path, _ => bail!("unsupported HTTP/2 pseudo header `{value}`") })).collect::<Result<Vec<_>>>()?;
                http2.headers_pseudo_order = Some(wreq::http2::PseudoOrder::builder().extend(ids).build());
            }
        }
        Ok(())
    }
}

const CIPHERS: &[&str] = &["TLS_AES_128_GCM_SHA256", "TLS_AES_256_GCM_SHA384", "TLS_CHACHA20_POLY1305_SHA256", "TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256", "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256", "TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384", "TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384", "TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256", "TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256", "TLS_ECDHE_RSA_WITH_AES_128_CBC_SHA", "TLS_ECDHE_RSA_WITH_AES_256_CBC_SHA", "TLS_RSA_WITH_AES_128_GCM_SHA256", "TLS_RSA_WITH_AES_256_GCM_SHA384", "TLS_RSA_WITH_AES_128_CBC_SHA", "TLS_RSA_WITH_AES_256_CBC_SHA"];
const CURVES: &[&str] = &["X25519MLKEM768", "X25519Kyber768Draft00", "X25519", "P-256", "P-384", "P-521"];
const SIGALGS: &[&str] = &["mldsa44", "mldsa65", "mldsa87", "ecdsa_secp256r1_sha256", "rsa_pss_rsae_sha256", "rsa_pkcs1_sha256", "ecdsa_secp384r1_sha384", "rsa_pss_rsae_sha384", "rsa_pkcs1_sha384", "rsa_pss_rsae_sha512", "rsa_pkcs1_sha512"];
const EXTENSION_ORDER_IDS: &[u16] = &[0, 5, 10, 11, 13, 14, 16, 18, 19, 20, 23, 27, 34, 35, 42, 43, 44, 45, 47, 50, 51, 57, 13172, 17513, 17613, 30032, 4832, 0x8a3b, 0xca34, 0xfe0d, 0xff01, 0xffa5];

/// 参数为可选冒号列表、批准值及字段名，返回校验结果；拒空/过长/重复/未知token，防止后端只应用列表中的一部分。
fn list(value: Option<&str>, allowed: &[&str], field: &str) -> Result<()> {
    let Some(value) = value else { return Ok(()); };
    ensure!(!value.is_empty() && value.len() <= 8192, "{field}: invalid list length");
    let mut seen = HashSet::new();
    for item in value.split(':') { ensure!(allowed.contains(&item) && seen.insert(item), "{field}: unsupported or duplicate value `{item}`"); }
    Ok(())
}

impl EmulationConfig {
    /// 无额外参数，成功返回空，格式/能力/范围错误向上传递；校验不执行网络或改变证书信任。
    fn validate(&self) -> Result<()> {
        ensure!(self.schema_version == 1, "unsupported emulation schemaVersion");
        ensure!(self.base.starts_with("chrome_"), "emulation base must be a Chrome profile");
        // 先拒绝未知token与跨字段矛盾，避免后端悄悄只应用部分列表。
        if let Some(tls) = &self.tls {
            list(tls.cipher_list.as_deref(), CIPHERS, "tls.cipherList")?;
            list(tls.curves_list.as_deref(), CURVES, "tls.curvesList")?;
            list(tls.sigalgs_list.as_deref(), SIGALGS, "tls.sigalgsList")?;
            if let Some(order) = &tls.extension_permutation {
                ensure!(!order.is_empty() && order.len() <= EXTENSION_ORDER_IDS.len(), "tls.extensionPermutation has invalid length");
                ensure!(order.iter().all(|id| EXTENSION_ORDER_IDS.contains(id)), "tls.extensionPermutation contains an unsupported ID");
                ensure!(order.iter().collect::<HashSet<_>>().len() == order.len(), "tls.extensionPermutation contains duplicate IDs");
            }
            // TLS1.3默认可能忽略cipher顺序；要求显式保留且给出TLS1.3项，避免配置看似成功却只改到TLS1.2。
            if let Some(ciphers) = &tls.cipher_list && tls.max_tls_version.as_deref().unwrap_or("1.3") == "1.3" {
                ensure!(tls.preserve_tls13_cipher_list == Some(true) && ciphers.split(':').any(|item| CIPHERS[..3].contains(&item)), "tls.cipherList with TLS1.3 requires preserveTls13CipherList=true and a TLS1.3 cipher");
            }
            if let Some(ciphers) = &tls.cipher_list { ensure!(!ciphers.split(':').all(|item| CIPHERS[..3].contains(&item)) || tls.min_tls_version.as_deref() == Some("1.3"), "TLS1.3-only cipherList requires minTlsVersion=1.3"); }
            for version in [&tls.min_tls_version, &tls.max_tls_version].into_iter().flatten() { ensure!(matches!(version.as_str(), "1.2" | "1.3"), "TLS version must be 1.2 or 1.3"); }
            ensure!(tls.min_tls_version.as_deref().unwrap_or("1.2") <= tls.max_tls_version.as_deref().unwrap_or("1.3"), "minTlsVersion exceeds maxTlsVersion");
            if let Some(protocols) = &tls.alpn_protocols { ensure!(!protocols.is_empty() && protocols.len() <= 2 && protocols.iter().all(|value| matches!(value.as_str(), "h2" | "http/1.1")) && protocols.iter().collect::<HashSet<_>>().len() == protocols.len(), "invalid tls.alpnProtocols"); }
            if let Some(ids) = &tls.trust_anchors {
                ensure!(ids.len() <= 16384, "tls.trustAnchors exceeds 16KiB budget");
                let mut offset = 0;
                while offset < ids.len() { let length = usize::from(ids[offset]); offset += 1; ensure!(length > 0 && length <= ids.len() - offset, "invalid tls.trustAnchors encoding"); offset += length; }
            }
        }
        // 限制协议允许范围和可控内存预算，顺序必须完整以免后端追加隐含默认项。
        if let Some(http2) = &self.http2 {
            if let Some(value) = http2.header_table_size { ensure!(value <= 16 * 1024 * 1024, "http2.headerTableSize exceeds 16MiB"); }
            if let Some(value) = http2.max_header_list_size { ensure!(value <= 64 * 1024 * 1024, "http2.maxHeaderListSize exceeds 64MiB"); }
            if let Some(value) = http2.max_concurrent_streams { ensure!(value <= 1_000_000, "http2.maxConcurrentStreams exceeds limit"); }
            if let Some(value) = http2.initial_window_size { ensure!(value <= 0x7fff_ffff, "invalid http2.initialWindowSize"); }
            if let Some(value) = http2.initial_connection_window_size { ensure!((65535..=0x7fff_ffff).contains(&value), "invalid http2.initialConnectionWindowSize"); }
            if let Some(value) = http2.max_frame_size { ensure!((16384..=16777215).contains(&value), "invalid http2.maxFrameSize"); }
            if let Some(order) = &http2.settings_order { ensure!(order.len() == 8 && order.iter().all(|value| [1, 2, 3, 4, 5, 6, 8, 9].contains(value)) && order.iter().collect::<HashSet<_>>().len() == 8, "http2.settingsOrder must contain all eight supported ids once"); }
            if let Some(order) = &http2.pseudo_header_order { ensure!(order.len() == 4 && order.iter().all(|value| ["method", "authority", "scheme", "path"].contains(&value.as_str())) && order.iter().collect::<HashSet<_>>().len() == 4, "invalid http2.pseudoHeaderOrder"); }
        }
        Ok(())
    }
}
