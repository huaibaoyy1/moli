//! 已解析传输套件快照；与文件来源分离，防止请求路径执行I/O或复制大配置。
mod schema;
mod source;
mod validation;

use std::{hash::{Hash, Hasher}, sync::Arc};
use anyhow::Result;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use crate::ChromeEmulation;
pub use schema::{EmulationConfig, Http2Overrides, TlsOverrides};
pub use source::{EmulationFile, EmulationSource};

/// 不可变套件及预计算散列；相同数据可共享Client，散列碰撞仍比较完整数据，不能混用TLS身份。
#[derive(Clone, Debug)]
pub struct TransportEmulation { data: Arc<EmulationConfig>, hash: u64 }

impl TransportEmulation {
    /// 参数为已解析配置，返回校验/规范化快照或字段错误；只执行一次，不创建网络连接或放宽证书校验。
    pub fn new(mut data: EmulationConfig) -> Result<Self> {
        data.validate()?;
        if data.tls.as_ref() == Some(&TlsOverrides::default()) { data.tls = None; }
        if data.http2.as_ref() == Some(&Http2Overrides::default()) { data.http2 = None; }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        data.hash(&mut hasher);
        Ok(Self { data: Arc::new(data), hash: hasher.finish() })
    }
    /// 无参数，返回固定基础套件，无错误；UA版本不会参与选择。
    pub fn base(&self) -> ChromeEmulation { self.data.base }
    /// 无参数，借用已校验数据，无错误；不得在传输层重新读取文件或改变该快照。
    pub fn config(&self) -> &EmulationConfig { &self.data }
}
impl Default for TransportEmulation {
    /// 无参数，返回既有154默认套件，无错误；不自动跟随上游最大版本。
    fn default() -> Self { ChromeEmulation::default().into() }
}
impl From<ChromeEmulation> for TransportEmulation {
    /// 参数为封闭内置套件，返回无覆盖快照，无预期错误；构造器只使用规范常量。
    fn from(base: ChromeEmulation) -> Self { Self::new(EmulationConfig { schema_version: 1, base, tls: None, http2: None }).expect("built-in emulation is valid") }
}
impl PartialEq for TransportEmulation {
    /// 参数为另一快照，返回内容是否相同，无错误；热路径同Arc直接命中，散列碰撞必须继续比较内容。
    fn eq(&self, other: &Self) -> bool { self.hash == other.hash && (Arc::ptr_eq(&self.data, &other.data) || self.data == other.data) }
}
impl Eq for TransportEmulation {}
impl Hash for TransportEmulation {
    /// 参数为容器散列器，无返回值或错误；只写预计算值，避免每次请求遍历字符串与trust IDs。
    fn hash<H: Hasher>(&self, state: &mut H) { state.write_u64(self.hash); }
}
impl Serialize for TransportEmulation {
    /// 参数为序列化器，返回内部快照或编码错误；无覆盖保持内置字符串，不暴露文件来源。
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.data.tls.is_none() && self.data.http2.is_none() { self.data.base.serialize(serializer) } else { self.data.serialize(serializer) }
    }
}
impl<'de> Deserialize<'de> for TransportEmulation {
    /// 参数为内部身份输入，返回校验快照或类型/字段错误；此处不接受文件源或执行I/O。
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Value { Builtin(ChromeEmulation), Config(EmulationConfig) }
        match Value::deserialize(deserializer)? { Value::Builtin(base) => Ok(base.into()), Value::Config(data) => Self::new(data).map_err(serde::de::Error::custom) }
    }
}
