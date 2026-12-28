//! 连接使用的自签名证书；格式与 Chrome 156 生成的 DTLS 证书一致。

/// 按 DER 规则写出一个标签与内容。
fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut output = vec![tag];
    match content.len() {
        length @ 0..=127 => output.push(length as u8),
        length @ 128..=255 => output.extend([0x81, length as u8]),
        length => output.extend([0x82, (length >> 8) as u8, length as u8]),
    }
    output.extend_from_slice(content);
    output
}

/// `YYMMDDHHMMSSZ` 形式的 UTC 时间。
fn utc_time(epoch_seconds: i64) -> Vec<u8> {
    let (days, seconds) = (epoch_seconds.div_euclid(86_400), epoch_seconds.rem_euclid(86_400));
    // 以 3 月为一年之首的公历换算，避免处理闰日。
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    der(0x17, format!("{:02}{month:02}{day:02}{:02}{:02}{:02}Z", year.rem_euclid(100), seconds / 3600, seconds / 60 % 60, seconds % 60).as_bytes())
}

/// 生成证书，返回 DER 内容与 SHA-256 指纹（`AA:BB:…`）；随机源不可用时返回 `None`。
///
/// 有效期与 Chrome 相同：从一天前开始，到 30 天后结束。
pub(super) fn self_signed(now_millis: f64) -> Option<(Vec<u8>, String)> {
    const DAY: i64 = 86_400;
    let key = moli_crypto::EcdsaP256SigningKey::generate().ok()?;
    let mut serial = [0; 8];
    moli_crypto::fill_secure_random(&mut serial).ok()?;
    // 序列号必须是正数，且首字节不为 0。
    serial[0] = serial[0] & 0x7f | 0x40;
    let now = (now_millis / 1000.0) as i64;
    let algorithm = der(0x30, &der(0x06, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02]));
    let common_name = [der(0x06, &[0x55, 0x04, 0x03]), der(0x0c, b"WebRTC")].concat();
    let name = der(0x30, &der(0x31, &der(0x30, &common_name)));
    let key_type = [der(0x06, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01]), der(0x06, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07])].concat();
    let bits = |content: &[u8]| der(0x03, &[&[0], content].concat());
    let public_key = der(0x30, &[der(0x30, &key_type), bits(key.public_key())].concat());
    let validity = der(0x30, &[utc_time(now - DAY), utc_time(now + 30 * DAY)].concat());
    let body = der(0x30, &[der(0xa0, &der(0x02, &[2])), der(0x02, &serial), algorithm.clone(), name.clone(), validity, name, public_key].concat());
    let signature = key.sign(&body).ok()?;
    let certificate = der(0x30, &[body, algorithm, bits(&signature)].concat());
    let fingerprint = moli_crypto::sha256_digest(&certificate).iter().map(|byte| format!("{byte:02X}")).collect::<Vec<_>>().join(":");
    Some((certificate, fingerprint))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 固定字段的字节取自 Chrome 156 的证书；日期覆盖闰日与跨年。
    #[test]
    fn certificate_has_chrome_layout() {
        assert_eq!(&utc_time(1_709_208_000)[2..], b"240229120000Z");
        assert_eq!(&utc_time(1_798_761_599)[2..], b"261231235959Z");
        let (certificate, fingerprint) = self_signed(1_798_442_784_818.0).unwrap();
        assert!((275..=290).contains(&certificate.len()));
        let prefix = [0xa0, 0x03, 0x02, 0x01, 0x02, 0x02, 0x08];
        assert!(certificate.windows(prefix.len()).any(|bytes| bytes == prefix));
        assert!(certificate.windows(26).any(|bytes| bytes == b"261227072624Z\x17\x0d270127072624Z"[..26].as_ref()));
        assert_eq!(fingerprint.len(), 95);
    }
}
