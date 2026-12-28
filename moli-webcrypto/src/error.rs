/// 密钥材料与运算错误的原因；渲染层据此生成页面看到的正文。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Detail {
    /// 固定正文；后端失败没有说明时为空，与 Chrome 一致。
    Text(&'static str),
    /// 缺少必需的 JWK 成员。
    JwkMissing(&'static str),
    /// JWK 成员不是合法的 base64url，或带了补位符。
    JwkEncoding(&'static str),
    /// JWK 成员解码后的长度不符，依次为成员名、实际与应有字节数。
    JwkLength(&'static str, usize, usize),
    /// JWK 大整数成员为空。
    JwkEmpty(&'static str),
    /// JWK 大整数成员带前导零。
    JwkLeadingZero(&'static str),
}

/// WebCrypto 后端错误：异常种类加原因。比较只看种类，原因仅用于生成正文。
#[derive(Clone, Copy, Debug)]
pub struct WebCryptoError {
    name: &'static str,
    detail: Detail,
}

impl PartialEq for WebCryptoError {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for WebCryptoError {}

#[allow(non_upper_case_globals)]
impl WebCryptoError {
    pub const Data: Self = Self::new("DataError", Detail::Text(""));
    pub const Operation: Self = Self::new("OperationError", Detail::Text(""));
    pub const Syntax: Self = Self::new("SyntaxError", Detail::Text(""));

    const fn new(name: &'static str, detail: Detail) -> Self {
        Self { name, detail }
    }

    /// 同种类的错误，换成固定正文。
    pub const fn text(self, text: &'static str) -> Self {
        Self::new(self.name, Detail::Text(text))
    }

    pub(crate) const fn jwk_missing(member: &'static str) -> Self {
        Self::new("DataError", Detail::JwkMissing(member))
    }

    pub(crate) const fn jwk_encoding(member: &'static str) -> Self {
        Self::new("DataError", Detail::JwkEncoding(member))
    }

    pub(crate) const fn jwk_length(member: &'static str, actual: usize, expected: usize) -> Self {
        Self::new("DataError", Detail::JwkLength(member, actual, expected))
    }

    pub(crate) const fn jwk_empty(member: &'static str) -> Self {
        Self::new("DataError", Detail::JwkEmpty(member))
    }

    pub(crate) const fn jwk_leading_zero(member: &'static str) -> Self {
        Self::new("DataError", Detail::JwkLeadingZero(member))
    }

    /// 页面看到的异常名。
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// 页面看到的错误正文。
    pub fn message(self) -> String {
        match self.detail {
            Detail::Text(text) => text.to_owned(),
            Detail::JwkMissing(member) => format!("The required JWK member \"{member}\" was missing"),
            Detail::JwkEncoding(member) => {
                format!("The JWK member \"{member}\" could not be base64url decoded or contained padding")
            }
            Detail::JwkLength(member, actual, expected) => {
                format!("The JWK's \"{member}\" member defines an octet string of length {actual} bytes but should be {expected}")
            }
            Detail::JwkEmpty(member) => format!("The JWK \"{member}\" member was empty."),
            Detail::JwkLeadingZero(member) => format!("The JWK \"{member}\" member contained a leading zero."),
        }
    }
}
