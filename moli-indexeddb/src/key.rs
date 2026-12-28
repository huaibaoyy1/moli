use std::cmp::Ordering as CmpOrdering;

use serde::{Deserialize, Serialize};

/// IndexedDB 主键。浮点值以 IEEE 754 位模式保存：JSON 写不下无穷大，位模式也不丢精度。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Key {
    String(String),
    /// 绝对值不超过 2^53 的整数。
    Integer(i64),
    Array(Vec<Key>),
    /// 其余数字（小数、无穷大、更大的整数、负零）的位模式。
    Number(u64),
    /// 日期的毫秒时间值的位模式。
    Date(u64),
    Binary(Vec<u8>),
}

/// 整数键的最大绝对值；在此范围内 `i64` 与 `f64` 可以精确互转。
const MAX_INTEGER_KEY: f64 = 9_007_199_254_740_992.0;

impl Key {
    /// 由数字建立主键；`NaN` 不是合法主键，返回 `None`。
    pub fn from_number(number: f64) -> Option<Self> {
        if number.is_nan() {
            return None;
        }
        let integral = number.fract() == 0.0
            && number.abs() <= MAX_INTEGER_KEY
            && !(number == 0.0 && number.is_sign_negative());
        Some(if integral {
            Self::Integer(number as i64)
        } else {
            Self::Number(number.to_bits())
        })
    }

    /// 由日期的毫秒时间值建立主键；无效日期返回 `None`。
    pub fn from_date(time: f64) -> Option<Self> {
        (!time.is_nan()).then(|| Self::Date(time.to_bits()))
    }

    /// 数字主键的值；其他类型返回 `None`。
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Integer(value) => Some(*value as f64),
            Self::Number(bits) => Some(f64::from_bits(*bits)),
            _ => None,
        }
    }

    /// 类型间的次序：数字 < 日期 < 字符串 < 二进制 < 数组。
    fn rank(&self) -> u8 {
        match self {
            Self::Integer(_) | Self::Number(_) => 0,
            Self::Date(_) => 1,
            Self::String(_) => 2,
            Self::Binary(_) => 3,
            Self::Array(_) => 4,
        }
    }
}

/// 主键不含 `NaN`，比较总有结果；`-0` 与 `0` 相等。
fn compare_numbers(left: f64, right: f64) -> CmpOrdering {
    left.partial_cmp(&right).unwrap_or(CmpOrdering::Equal)
}

impl Ord for Key {
    fn cmp(&self, other: &Self) -> CmpOrdering {
        match (self, other) {
            (Self::Integer(left), Self::Integer(right)) => left.cmp(right),
            (Self::String(left), Self::String(right)) => left.cmp(right),
            (Self::Array(left), Self::Array(right)) => left.cmp(right),
            (Self::Binary(left), Self::Binary(right)) => left.cmp(right),
            (Self::Date(left), Self::Date(right)) => {
                compare_numbers(f64::from_bits(*left), f64::from_bits(*right))
            }
            _ => match (self.as_number(), other.as_number()) {
                (Some(left), Some(right)) => compare_numbers(left, right),
                _ => self.rank().cmp(&other.rank()),
            },
        }
    }
}

// 相等必须与排序一致，`-0` 和 `0` 才会落到同一条记录。
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == CmpOrdering::Equal
    }
}

impl Eq for Key {}

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<CmpOrdering> {
        Some(self.cmp(other))
    }
}

impl From<&str> for Key {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for Key {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i64> for Key {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum KeyPath {
    String(String),
    Sequence(Vec<String>),
}

impl KeyPath {
    pub fn is_sequence(&self) -> bool {
        matches!(self, Self::Sequence(_))
    }

    pub fn is_empty_string(&self) -> bool {
        matches!(self, Self::String(value) if value.is_empty())
    }

    /// 是否为合法键路径：空串，或以点分隔的标识符；数组形式不能为空且每项都要合法。
    pub fn is_valid(&self) -> bool {
        match self {
            Self::String(value) => is_valid_key_path_string(value),
            Self::Sequence(values) => {
                !values.is_empty() && values.iter().all(|value| is_valid_key_path_string(value))
            }
        }
    }
}

fn is_valid_key_path_string(value: &str) -> bool {
    value.is_empty()
        || value.split('.').all(|segment| {
            let mut chars = segment.chars();
            chars.next().is_some_and(|first| first == '$' || first == '_' || first.is_alphabetic())
                && chars.all(|char| {
                    matches!(char, '$' | '_' | '\u{200c}' | '\u{200d}') || char.is_alphanumeric()
                })
        })
}

impl From<String> for KeyPath {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for KeyPath {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_order_by_type_then_value() {
        let number = |value| Key::from_number(value).unwrap();
        let ordered = [
            number(f64::NEG_INFINITY),
            number(-0.25),
            number(0.0),
            number(1.5),
            number(2.0),
            number(2f64.powi(60)),
            number(f64::INFINITY),
            Key::from_date(-1.0).unwrap(),
            Key::from_date(5.0).unwrap(),
            Key::from(""),
            Key::from("a"),
            Key::Binary(vec![]),
            Key::Binary(vec![0]),
            Key::Binary(vec![1]),
            Key::Array(vec![]),
            Key::Array(vec![number(1.5)]),
        ];
        for (index, left) in ordered.iter().enumerate() {
            for (other, right) in ordered.iter().enumerate() {
                assert_eq!(left.cmp(right), index.cmp(&other), "{left:?} {right:?}");
            }
        }
        assert_eq!(number(-0.0), number(0.0));
        assert!(number(-0.0).as_number().unwrap().is_sign_negative());
        assert!(Key::from_number(f64::NAN).is_none() && Key::from_date(f64::NAN).is_none());
    }

    #[test]
    fn keys_survive_json_persistence() {
        let key = Key::Array(vec![
            Key::from_number(f64::INFINITY).unwrap(),
            Key::from_date(0.5).unwrap(),
            Key::Binary(vec![1, 2]),
            Key::Integer(3),
        ]);
        let json = serde_json::to_string(&key).unwrap();
        assert_eq!(serde_json::from_str::<Key>(&json).unwrap(), key);
    }

    #[test]
    fn key_path_validity_matches_identifier_rules() {
        for path in ["", "a", "a.b", "$_", "中"] {
            assert!(KeyPath::from(path).is_valid(), "{path}");
        }
        for path in ["a..b", ".a", "a.", "1a", "a b", "a[0]"] {
            assert!(!KeyPath::from(path).is_valid(), "{path}");
        }
        assert!(!KeyPath::Sequence(vec![]).is_valid());
        assert!(KeyPath::Sequence(vec!["a".into(), "".into()]).is_valid());
    }
}
