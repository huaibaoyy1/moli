//! 将封闭的公开套件映射到当前依赖的真实Profile；穷举匹配使增删版本必须同时更新传输。
use anyhow::{Context, Result, bail};
use moli_browser_profile::{ChromeEmulation, TransportEmulation};
use wreq::IntoEmulation;

/// 参数为已验证套件，返回wreq原生Profile，无错误；不根据UA推断，不回退或静默忽略不支持版本。
pub(super) fn profile(emulation: ChromeEmulation) -> wreq_util::Profile {
    match emulation {
        ChromeEmulation::Chrome100 => wreq_util::Profile::Chrome100,
        ChromeEmulation::Chrome101 => wreq_util::Profile::Chrome101,
        ChromeEmulation::Chrome104 => wreq_util::Profile::Chrome104,
        ChromeEmulation::Chrome105 => wreq_util::Profile::Chrome105,
        ChromeEmulation::Chrome106 => wreq_util::Profile::Chrome106,
        ChromeEmulation::Chrome107 => wreq_util::Profile::Chrome107,
        ChromeEmulation::Chrome108 => wreq_util::Profile::Chrome108,
        ChromeEmulation::Chrome109 => wreq_util::Profile::Chrome109,
        ChromeEmulation::Chrome110 => wreq_util::Profile::Chrome110,
        ChromeEmulation::Chrome114 => wreq_util::Profile::Chrome114,
        ChromeEmulation::Chrome116 => wreq_util::Profile::Chrome116,
        ChromeEmulation::Chrome117 => wreq_util::Profile::Chrome117,
        ChromeEmulation::Chrome118 => wreq_util::Profile::Chrome118,
        ChromeEmulation::Chrome119 => wreq_util::Profile::Chrome119,
        ChromeEmulation::Chrome120 => wreq_util::Profile::Chrome120,
        ChromeEmulation::Chrome123 => wreq_util::Profile::Chrome123,
        ChromeEmulation::Chrome124 => wreq_util::Profile::Chrome124,
        ChromeEmulation::Chrome126 => wreq_util::Profile::Chrome126,
        ChromeEmulation::Chrome127 => wreq_util::Profile::Chrome127,
        ChromeEmulation::Chrome128 => wreq_util::Profile::Chrome128,
        ChromeEmulation::Chrome129 => wreq_util::Profile::Chrome129,
        ChromeEmulation::Chrome130 => wreq_util::Profile::Chrome130,
        ChromeEmulation::Chrome131 => wreq_util::Profile::Chrome131,
        ChromeEmulation::Chrome132 => wreq_util::Profile::Chrome132,
        ChromeEmulation::Chrome133 => wreq_util::Profile::Chrome133,
        ChromeEmulation::Chrome134 => wreq_util::Profile::Chrome134,
        ChromeEmulation::Chrome135 => wreq_util::Profile::Chrome135,
        ChromeEmulation::Chrome136 => wreq_util::Profile::Chrome136,
        ChromeEmulation::Chrome137 => wreq_util::Profile::Chrome137,
        ChromeEmulation::Chrome138 => wreq_util::Profile::Chrome138,
        ChromeEmulation::Chrome139 => wreq_util::Profile::Chrome139,
        ChromeEmulation::Chrome140 => wreq_util::Profile::Chrome140,
        ChromeEmulation::Chrome141 => wreq_util::Profile::Chrome141,
        ChromeEmulation::Chrome142 => wreq_util::Profile::Chrome142,
        ChromeEmulation::Chrome143 => wreq_util::Profile::Chrome143,
        ChromeEmulation::Chrome144 => wreq_util::Profile::Chrome144,
        ChromeEmulation::Chrome145 => wreq_util::Profile::Chrome145,
        ChromeEmulation::Chrome146 => wreq_util::Profile::Chrome146,
        ChromeEmulation::Chrome147 => wreq_util::Profile::Chrome147,
        ChromeEmulation::Chrome148 => wreq_util::Profile::Chrome148,
        ChromeEmulation::Chrome149 => wreq_util::Profile::Chrome149,
        ChromeEmulation::Chrome150 => wreq_util::Profile::Chrome150,
        ChromeEmulation::Chrome151 => wreq_util::Profile::Chrome151,
        ChromeEmulation::Chrome152 => wreq_util::Profile::Chrome152,
        ChromeEmulation::Chrome153 => wreq_util::Profile::Chrome153,
        ChromeEmulation::Chrome154 => wreq_util::Profile::Chrome154,
    }
}

/// 参数为已校验版本文字，返回原生TLS版本或能力错误；不向旧TLS或默认值回退。
fn tls_version(value: &str) -> Result<wreq::tls::TlsVersion> { match value { "1.2" => Ok(wreq::tls::TlsVersion::TLS_1_2), "1.3" => Ok(wreq::tls::TlsVersion::TLS_1_3), _ => bail!("unsupported TLS version `{value}`") } }

/// 将冻结配置映射到base原生选项；参数含只覆盖单字段的全局H2限制，返回完整Emulation或能力错误；未配置字段保留preset，headers关闭且不改变证书验证。
pub(super) fn build(source: &TransportEmulation, global_max_streams: Option<u32>) -> Result<wreq::Emulation> {
    let mut native = wreq_util::Emulation::builder().profile(profile(source.base())).platform(wreq_util::Platform::Windows).headers(false).build().into_emulation();
    if let Some(fields) = &source.config().tls {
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
    if let Some(fields) = &source.config().http2 {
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
    if let Some(value) = global_max_streams { native.http2_options.as_mut().context("base emulation does not provide HTTP/2 options")?.max_concurrent_streams = Some(value); }
    Ok(native)
}

/// WebSocket 握手所用套件：与网页请求相同，但不发 ALPS 扩展。Chrome 只在可能协商 HTTP/2 的连接上发送它。
pub(super) fn build_websocket(source: &TransportEmulation) -> Result<wreq::Emulation> {
    let mut native = build(source, None)?;
    if let Some(tls) = native.tls_options.as_mut() { tls.alps_protocols = None; }
    Ok(native)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WebSocket 只去掉 ALPS，其余套件不变。
    #[test]
    fn websocket_only_drops_alps() {
        let source = ChromeEmulation::default().into();
        let (page, socket) = (build(&source, None).unwrap().tls_options.unwrap(), build_websocket(&source).unwrap().tls_options.unwrap());
        assert!(page.alps_protocols.is_some() && socket.alps_protocols.is_none());
        assert_eq!(page.cipher_list, socket.cipher_list); assert_eq!(page.curves_list, socket.curves_list); assert_eq!(page.enable_ech_grease, socket.enable_ech_grease);
    }

    /// 验证跨年代与默认映射，无参数，断言失败panic；真实握手由生产Core回归验证。
    #[test]
    fn selects_the_actual_profile() { assert_eq!(profile(ChromeEmulation::Chrome100), wreq_util::Profile::Chrome100); assert_eq!(profile(ChromeEmulation::default()), wreq_util::Profile::Chrome154); assert_eq!(profile(ChromeEmulation::Chrome154), wreq_util::Profile::Chrome154); }

    /// 验证覆盖继承与全局单字段优先级；无参数，断言失败panic；只读原生选项，不执行握手或关闭证书校验。
    #[test]
    fn overrides_preserve_unselected_base_fields() {
        use moli_browser_profile::{EmulationConfig, Http2Overrides, TlsOverrides};
        let base = build(&ChromeEmulation::Chrome145.into(), None).unwrap();
        let selected = TransportEmulation::new(EmulationConfig { schema_version: 1, base: ChromeEmulation::Chrome145, tls: Some(TlsOverrides { grease_enabled: Some(false), trust_anchors: Some(Vec::new()), ..Default::default() }), http2: Some(Http2Overrides { header_table_size: Some(1234), max_concurrent_streams: Some(19), ..Default::default() }) }).unwrap();
        let native = build(&selected, Some(23)).unwrap();
        let tls = native.tls_options.unwrap(); assert_eq!(tls.grease_enabled, Some(false)); assert!(tls.trust_anchors.unwrap().is_empty()); assert_eq!(tls.cipher_list, base.tls_options.unwrap().cipher_list);
        let h2 = native.http2_options.unwrap(); let base_h2 = base.http2_options.unwrap();
        assert_eq!(h2.header_table_size, Some(1234)); assert_eq!(h2.max_concurrent_streams, Some(23)); assert_eq!(h2.initial_conn_window_size, base_h2.initial_conn_window_size); assert_eq!(h2.settings_order, base_h2.settings_order); assert!(native.headers.is_empty());
    }

    /// 验证外部顺序前缀到wreq/BoringSSL原生选项的映射及非法ID拒绝；无网络，断言失败panic。
    #[test]
    fn extension_permutation_maps_to_boringssl_order_prefix() {
        use moli_browser_profile::{ChromeEmulation, EmulationConfig, TlsOverrides, TransportEmulation};
        let order = vec![0, 10, 13, 43, 16, 51, 23];
        let source = TransportEmulation::new(EmulationConfig { schema_version: 1, base: ChromeEmulation::Chrome154, tls: Some(TlsOverrides { extension_permutation: Some(order.clone()), permute_extensions: Some(false), ..Default::default() }), http2: None }).unwrap();
        let actual = build(&source, None).unwrap().tls_options.unwrap().extension_permutation.unwrap();
        assert_eq!(actual.as_ref(), order.iter().copied().map(wreq::tls::ExtensionType::from).collect::<Vec<_>>());
        let invalid = TransportEmulation::new(EmulationConfig { schema_version: 1, base: ChromeEmulation::Chrome154, tls: Some(TlsOverrides { extension_permutation: Some(vec![12345]), ..Default::default() }), http2: None });
        assert!(invalid.is_err());
    }

    /// 验证仅TLS1.3的解析占位不改公开配置、版本范围或原顺序；无参数，断言失败panic；线上无旧套件仍由真实握手验收。
    #[test]
    fn tls13_only_adapts_the_native_parser_without_widening_versions() {
        use moli_browser_profile::{EmulationConfig, TlsOverrides};
        let ciphers = "TLS_AES_256_GCM_SHA384:TLS_AES_128_GCM_SHA256";
        let source = TransportEmulation::new(EmulationConfig { schema_version: 1, base: ChromeEmulation::Chrome145, tls: Some(TlsOverrides { cipher_list: Some(ciphers.to_owned()), preserve_tls13_cipher_list: Some(true), min_tls_version: Some("1.3".to_owned()), max_tls_version: Some("1.3".to_owned()), ..Default::default() }), http2: None }).unwrap();
        let native = build(&source, None).unwrap().tls_options.unwrap();
        assert_eq!(source.config().tls.as_ref().unwrap().cipher_list.as_deref(), Some(ciphers));
        assert_eq!(native.cipher_list.as_deref(), Some(format!("{ciphers}:ECDHE-RSA-AES128-GCM-SHA256").as_str()));
        assert_eq!(native.min_tls_version, Some(wreq::tls::TlsVersion::TLS_1_3)); assert_eq!(native.max_tls_version, Some(wreq::tls::TlsVersion::TLS_1_3)); assert_eq!(native.preserve_tls13_cipher_list, Some(true));
    }
}
