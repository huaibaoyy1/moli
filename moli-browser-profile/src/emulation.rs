//! 当前wreq后端真实支持的Chrome套件；名称独立于UA，不从浏览器版本字符串推断。
use serde::{Deserialize, Deserializer, Serialize};

macro_rules! chrome_profiles {
    ($($variant:ident => ($version:literal, $name:literal)),+ $(,)?) => {
        /// 封闭的内置Chrome套件；仅通过规范字符串反序列化，不接受数字、别名或外部tag对象。
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
        pub enum ChromeEmulation { $(#[serde(rename = $name)] $variant),+ }
        impl Default for ChromeEmulation {
            /// 无参数，返回154默认套件，无错误；不跟随UA字段自动变化。
            fn default() -> Self { Self::Chrome154 }
        }
        impl ChromeEmulation {
            /// 消费套件值并返回版本号，无错误；版本号仅描述内置传输配置，不保证完整浏览器行为。
            pub const fn version(self) -> u16 { match self { $(Self::$variant => $version),+ } }
            /// 消费套件值并返回规范静态名称，无错误；序列化/文档使用同一声明，避免别名绕过验证。
            pub const fn as_str(self) -> &'static str { match self { $(Self::$variant => $name),+ } }
        }
        impl<'de> Deserialize<'de> for ChromeEmulation {
            /// 参数为serde输入，返回严格字符串套件或类型/未知值错误；先读String以拒绝enum默认可能接受的tag对象。
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = String::deserialize(deserializer)?;
                match value.as_str() { $($name => Ok(Self::$variant)),+, _ => Err(serde::de::Error::unknown_variant(&value, &[$($name),+])) }
            }
        }
        #[cfg(test)]
        mod tests {
            use super::*;
            /// 验证完整46套件往返和规范版本，无参数，断言失败panic；不初始化TLS后端。
            #[test]
            fn all_profiles_round_trip() {
                let profiles = [$(ChromeEmulation::$variant),+];
                assert_eq!(profiles.len(), 46);
                let mut names = std::collections::HashSet::new();
                for profile in profiles { assert!(names.insert(profile.as_str())); assert_eq!(profile.version(), profile.as_str().strip_prefix("chrome_").unwrap().parse::<u16>().unwrap()); assert_eq!(serde_json::from_str::<ChromeEmulation>(&serde_json::to_string(&profile).unwrap()).unwrap(), profile); }
                assert_eq!(ChromeEmulation::default(), ChromeEmulation::Chrome154);
            }
            /// 验证非法值均拒绝，无参数，断言失败panic；包含非字符串及外部tag形状。
            #[test]
            fn unsupported_or_noncanonical_input_is_rejected() {
                for value in ["100", "null", "true", "[]", "{\"chrome_100\":null}", "\"Chrome100\"", "\"chrome_0100\"", "\"chrome_103\"", "\"chrome_155\"", "\" chrome_145\""] { assert!(serde_json::from_str::<ChromeEmulation>(value).is_err(), "{value}"); }
            }
        }
    };
}
chrome_profiles!(
    Chrome100 => (100, "chrome_100"),
    Chrome101 => (101, "chrome_101"),
    Chrome104 => (104, "chrome_104"),
    Chrome105 => (105, "chrome_105"),
    Chrome106 => (106, "chrome_106"),
    Chrome107 => (107, "chrome_107"),
    Chrome108 => (108, "chrome_108"),
    Chrome109 => (109, "chrome_109"),
    Chrome110 => (110, "chrome_110"),
    Chrome114 => (114, "chrome_114"),
    Chrome116 => (116, "chrome_116"),
    Chrome117 => (117, "chrome_117"),
    Chrome118 => (118, "chrome_118"),
    Chrome119 => (119, "chrome_119"),
    Chrome120 => (120, "chrome_120"),
    Chrome123 => (123, "chrome_123"),
    Chrome124 => (124, "chrome_124"),
    Chrome126 => (126, "chrome_126"),
    Chrome127 => (127, "chrome_127"),
    Chrome128 => (128, "chrome_128"),
    Chrome129 => (129, "chrome_129"),
    Chrome130 => (130, "chrome_130"),
    Chrome131 => (131, "chrome_131"),
    Chrome132 => (132, "chrome_132"),
    Chrome133 => (133, "chrome_133"),
    Chrome134 => (134, "chrome_134"),
    Chrome135 => (135, "chrome_135"),
    Chrome136 => (136, "chrome_136"),
    Chrome137 => (137, "chrome_137"),
    Chrome138 => (138, "chrome_138"),
    Chrome139 => (139, "chrome_139"),
    Chrome140 => (140, "chrome_140"),
    Chrome141 => (141, "chrome_141"),
    Chrome142 => (142, "chrome_142"),
    Chrome143 => (143, "chrome_143"),
    Chrome144 => (144, "chrome_144"),
    Chrome145 => (145, "chrome_145"),
    Chrome146 => (146, "chrome_146"),
    Chrome147 => (147, "chrome_147"),
    Chrome148 => (148, "chrome_148"),
    Chrome149 => (149, "chrome_149"),
    Chrome150 => (150, "chrome_150"),
    Chrome151 => (151, "chrome_151"),
    Chrome152 => (152, "chrome_152"),
    Chrome153 => (153, "chrome_153"),
    Chrome154 => (154, "chrome_154"),
);
