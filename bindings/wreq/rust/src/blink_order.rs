//! 还原 Blink `HTTPHeaderMap` 的遍历顺序。
//!
//! 页面请求的头先存进这张散列表再按桶位发出，因此线上顺序由头名的散列值决定，与书写先后基本无关。
//! 算法取自 Chromium 154.0.8037.92 的 `case_folding_hash.h`、`string_hasher.h`、`hash_table.h` 与 `rapidhash.h`。

const SEED: u64 = 0xbdd8_9aa9_8270_4029;
const SECRET: [u64; 3] = [0x2d35_8dcc_aa6c_78a5, 0x8bb8_4b93_962e_acc9, 0x4b33_a62e_d433_d4a3];

fn mul(a: u64, b: u64) -> (u64, u64) {
    let product = u128::from(a) * u128::from(b);
    (product as u64, (product >> 64) as u64)
}

fn mix(a: u64, b: u64) -> u64 {
    let (low, high) = mul(a, b);
    low ^ high
}

/// Blink 对头名的散列：转小写后按 UTF-16 计算 rapidhash，只留低 24 位。
fn hash(name: &str) -> usize {
    let bytes: Vec<u8> = name.bytes().flat_map(|byte| [byte.to_ascii_lowercase(), 0]).collect();
    let read = |at: usize, size: usize| bytes[at..at + size].iter().rev().fold(0u64, |value, byte| value << 8 | u64::from(*byte));
    let len = bytes.len();
    let mut seed = SEED ^ mix(SEED ^ SECRET[0], SECRET[1]) ^ len as u64;
    let (mut a, mut b) = match len {
        0 => (0, 0),
        // 单字符时 Blink 的读取器只返回该字符，与标准 rapidhash 不同。
        1..=3 => (read(0, 2), 0),
        4..=16 => {
            let delta = (len & 24) >> (len >> 3);
            (read(0, 4) << 32 | read(len - 4, 4), read(delta, 4) << 32 | read(len - 4 - delta, 4))
        }
        _ => {
            let (mut at, mut left) = (0, len);
            if left > 48 {
                let (mut second, mut third) = (seed, seed);
                while left >= 48 {
                    seed = mix(read(at, 8) ^ SECRET[0], read(at + 8, 8) ^ seed);
                    second = mix(read(at + 16, 8) ^ SECRET[1], read(at + 24, 8) ^ second);
                    third = mix(read(at + 32, 8) ^ SECRET[2], read(at + 40, 8) ^ third);
                    at += 48;
                    left -= 48;
                }
                seed ^= second ^ third;
            }
            if left > 16 {
                seed = mix(read(at, 8) ^ SECRET[2], read(at + 8, 8) ^ seed ^ SECRET[1]);
                if left > 32 {
                    seed = mix(read(at + 16, 8) ^ SECRET[2], read(at + 24, 8) ^ seed);
                }
            }
            (read(len - 16, 8), read(len - 8, 8))
        }
    };
    a ^= SECRET[1];
    b ^= seed;
    (a, b) = mul(a, b);
    match mix(a ^ SECRET[0] ^ len as u64, b ^ SECRET[1]) as usize & 0xff_ffff {
        0 => 0x80_0000,
        hash => hash,
    }
}

/// 把头名放进第一个空桶；已存在时返回 `false`。
fn put<'a>(table: &mut [Option<&'a str>], name: &'a str) -> bool {
    let mask = table.len() - 1;
    let mut index = hash(name) & mask;
    let mut probe = 0;
    while let Some(existing) = table[index] {
        if existing.eq_ignore_ascii_case(name) {
            return false;
        }
        probe += 1;
        index = (index + probe) & mask;
    }
    table[index] = Some(name);
    true
}

/// 依次插入头名后，按 Blink 的遍历顺序返回；重名只留第一个。
pub(crate) fn order<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut table = vec![None; 8];
    let mut count = 0;
    for name in names {
        count += usize::from(put(&mut table, name));
        // 装到一半就翻倍，并按旧桶序重新插入；冲突时的先后因此会变。
        if count * 2 >= table.len() {
            let mut larger = vec![None; table.len() * 2];
            for name in table.into_iter().flatten() {
                put(&mut larger, name);
            }
            table = larger;
        }
    }
    table.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::order;

    /// 高熵提示头全开时的排列，取自真 Chrome 154 抓包。
    #[test]
    fn reproduces_the_captured_client_hint_order() {
        let inserted = "sec-ch-ua sec-ch-ua-mobile sec-ch-ua-arch sec-ch-ua-platform sec-ch-ua-platform-version sec-ch-ua-model sec-ch-ua-full-version sec-ch-ua-full-version-list sec-ch-ua-bitness sec-ch-ua-wow64 sec-ch-ua-form-factors user-agent";
        let captured = "sec-ch-ua-full-version-list sec-ch-ua-platform sec-ch-ua sec-ch-ua-bitness sec-ch-ua-model sec-ch-ua-mobile sec-ch-ua-form-factors sec-ch-ua-wow64 sec-ch-ua-arch sec-ch-ua-full-version user-agent sec-ch-ua-platform-version";
        assert_eq!(order(inserted.split(' ')).join(" "), captured);
    }

    /// 单字符、超过 48 字节的头名与大小写不敏感去重。
    #[test]
    fn handles_short_long_and_repeated_names() {
        let long = "x-very-long-custom-header-name-for-testing-more-than-forty-eight-bytes";
        let names = order(["a", "X-Token", long, "x-token", "A"]);
        assert_eq!(names.len(), 3);
        assert!(names.contains(&"X-Token") && names.contains(&long) && names.contains(&"a"));
        assert!(order([]).is_empty());
    }
}
