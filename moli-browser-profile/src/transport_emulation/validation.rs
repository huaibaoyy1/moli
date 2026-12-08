//! 批准的TLS名称与H2范围；不能把后端可能静默忽略的未知token当成成功配置。
use std::collections::HashSet;
use anyhow::{Result, ensure};
use super::EmulationConfig;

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
    pub fn validate(&self) -> Result<()> {
        ensure!(self.schema_version == 1, "unsupported emulation schemaVersion");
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
