use super::*;
use crate::webidl;

pub(super) fn is_crypto_integer_typed_array(value: v8::Local<'_, v8::Value>) -> bool {
    value.is_int8_array()
        || value.is_uint8_array()
        || value.is_uint8_clamped_array()
        || value.is_int16_array()
        || value.is_uint16_array()
        || value.is_int32_array()
        || value.is_uint32_array()
        || value.is_big_int64_array()
        || value.is_big_uint64_array()
}

const SYMBOL_NAME: WebCryptoRejection = WebCryptoRejection::Type.argument("Cannot convert a Symbol value to a string");

pub(super) fn crypto_algorithm_name<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<String, WebCryptoRejection> {
    // Chromium's WebCrypto lookup is ASCII-case-insensitive but length-exact:
    // names with leading/trailing whitespace do not match registered
    // algorithms. Preserve the caller-provided characters and only fold case.
    if value.is_symbol() {
        return Err(SYMBOL_NAME);
    }
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
        let name = object.get(scope, v8str(scope, "name").into()).ok_or(WebCryptoRejection::Thrown)?;
        if name.is_undefined() {
            return Err(WebCryptoRejection::MissingName);
        }
        if name.is_symbol() {
            return Err(SYMBOL_NAME);
        }
        return js_value_to_rust_string_lossy(scope, name).map(|value| value.to_ascii_lowercase()).ok_or(WebCryptoRejection::Thrown);
    }
    js_value_to_rust_string_lossy(scope, value).map(|value| value.to_ascii_lowercase()).ok_or(WebCryptoRejection::Thrown)
}

/// 读取算法参数所用的对象：字符串算法名没有任何参数，得到空对象，不把字符串自己的 `length` 当成参数。
pub(super) fn algorithm_parameters<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Object>> {
    v8::Local::<v8::Object>::try_from(value).ok().or_else(|| Some(moli_v8_util::new_null_prototype_object(scope)))
}

fn js_value_to_rust_string_lossy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<String> {
    if let Ok(string) = v8::Local::<v8::String>::try_from(value) {
        return Some(string.to_rust_string_lossy(scope));
    }
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
}

/// 拒绝原因的正文；前缀 “Failed to execute …” 只属于参数阶段的错误，由传播回调补上。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RejectionDetail {
    /// 运算阶段的错误，原样作为正文。
    Plain(&'static str),
    /// 参数阶段的错误，正文前补接口与方法名。
    Argument(&'static str),
    /// 参数字典的成员错误，依次为字典名、成员名与原因。
    Member(&'static str, &'static str, &'static str),
    /// 第几个参数不是 `CryptoKey`。
    KeyArgument(i32),
    /// 算法不支持该方法，依次为算法与方法名。
    Unsupported(&'static str, &'static str),
    /// `hash` 成员指定了不能做摘要的算法，依次为字典名与算法名。
    HashUnsupported(&'static str, &'static str),
    /// 密钥材料或运算后端给出的原因。
    Backend(moli_webcrypto::WebCryptoError),
    /// 协商密钥请求的长度过大，依次为算法与最大位数。
    DeriveLength(&'static str, usize),
    /// 读取参数时页面代码已抛出异常，不得覆盖。
    Thrown,
}

/// WebCrypto 的一次拒绝：异常名加正文。没有写明原因的内部失败正文为空，与 Chrome 一致。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct WebCryptoRejection {
    name: &'static str,
    detail: RejectionDetail,
}

#[allow(non_upper_case_globals)]
impl WebCryptoRejection {
    pub(crate) const Type: Self = Self::plain("TypeError");
    pub(crate) const NotSupported: Self = Self::plain("NotSupportedError");
    pub(crate) const InvalidAccess: Self = Self::plain("InvalidAccessError");
    pub(crate) const Syntax: Self = Self::plain("SyntaxError");
    pub(crate) const Data: Self = Self::plain("DataError");
    pub(crate) const Operation: Self = Self::plain("OperationError");
    /// 页面代码已抛出异常。
    pub(crate) const Thrown: Self = Self { name: "TypeError", detail: RejectionDetail::Thrown };
    /// 算法参数没有可用的 `name`。
    pub(crate) const MissingName: Self = Self::Type.argument("Algorithm: name: Missing or not a string");
    /// 算法名未登记。
    pub(crate) const UnknownName: Self = Self::NotSupported.argument("Algorithm: Unrecognized name");
    pub(crate) const Aes192: Self = Self::Operation.text("192-bit AES keys are not supported");
    pub(crate) const InvalidUsages: Self = Self::Syntax.text("Cannot create a key using the specified key usages.");
    pub(crate) const EmptyUsages: Self = Self::Syntax.text("Usages cannot be empty when creating a key.");
    pub(crate) const ExtractableKdf: Self = Self::Syntax.text("KDF keys must set extractable=false");
    pub(crate) const ImportFormat: Self = Self::NotSupported.text("Unsupported import key format for algorithm");
    pub(crate) const BytesForJwk: Self = Self::Type.argument("Key data must be an object for JWK import");
    pub(crate) const JwkForBytes: Self = Self::Type.argument("Key data must be a BufferSource for non-JWK formats");
    pub(crate) const BufferArgument: Self = Self::Type.argument("The provided value is not of type '(ArrayBuffer or ArrayBufferView)'.");

    /// 缓冲区是共享的或可变长的；`message` 来自 `webidl::fixed_buffer_error`。
    pub(crate) fn fixed_buffer(message: &str) -> Self {
        Self::Type.argument(match message {
            "The provided ArrayBufferView value must not be shared." => "The provided ArrayBufferView value must not be shared.",
            "The provided ArrayBufferView value must not be resizable." => "The provided ArrayBufferView value must not be resizable.",
            "The provided ArrayBuffer value must not be resizable." => "The provided ArrayBuffer value must not be resizable.",
            _ => "Failed to convert value to 'ArrayBuffer'.",
        })
    }

    const fn plain(name: &'static str) -> Self {
        Self { name, detail: RejectionDetail::Plain("") }
    }

    pub(crate) const fn text(self, text: &'static str) -> Self {
        Self { name: self.name, detail: RejectionDetail::Plain(text) }
    }

    pub(crate) const fn argument(self, text: &'static str) -> Self {
        Self { name: self.name, detail: RejectionDetail::Argument(text) }
    }

    pub(crate) const fn member(self, owner: &'static str, member: &'static str, reason: &'static str) -> Self {
        Self { name: self.name, detail: RejectionDetail::Member(owner, member, reason) }
    }

    /// `index` 为从 0 开始的参数下标。
    pub(crate) const fn key_argument(index: i32) -> Self {
        Self { name: "TypeError", detail: RejectionDetail::KeyArgument(index + 1) }
    }

    pub(crate) const fn unsupported(algorithm: &'static str, method: &'static str) -> Self {
        Self { name: "NotSupportedError", detail: RejectionDetail::Unsupported(algorithm, method) }
    }

    pub(crate) const fn hash_unsupported(owner: &'static str, algorithm: &'static str) -> Self {
        Self { name: "NotSupportedError", detail: RejectionDetail::HashUnsupported(owner, algorithm) }
    }

    pub(crate) const fn derive_length(algorithm: &'static str, max_bits: usize) -> Self {
        Self { name: "OperationError", detail: RejectionDetail::DeriveLength(algorithm, max_bits) }
    }

    fn message(self) -> String {
        match self.detail {
            RejectionDetail::Plain(text) | RejectionDetail::Argument(text) => text.to_owned(),
            RejectionDetail::Member(owner, member, reason) => format!("{owner}: {member}: {reason}"),
            RejectionDetail::KeyArgument(index) => format!("parameter {index} is not of type 'CryptoKey'."),
            RejectionDetail::Unsupported(algorithm, method) => format!("{algorithm}: Unsupported operation: {method}"),
            RejectionDetail::HashUnsupported(owner, algorithm) => format!("{owner}: hash: {algorithm}: Unsupported operation: digest"),
            RejectionDetail::Backend(error) => error.message(),
            RejectionDetail::DeriveLength(algorithm, max_bits) => {
                format!("Length specified for {algorithm} key derivation is too large. Maximum allowed is {max_bits} bits")
            }
            RejectionDetail::Thrown => String::new(),
        }
    }

    /// 是否属于运算阶段，即参数本身已通过检查。
    pub(crate) fn is_operation_error(self) -> bool {
        self.detail != RejectionDetail::Thrown && !self.is_argument_error()
    }

    /// 是否属于参数阶段；这类错误改为抛出，由传播回调补前缀并转成拒绝。
    const fn is_argument_error(self) -> bool {
        matches!(
            self.detail,
            RejectionDetail::Argument(_) | RejectionDetail::Member(..) | RejectionDetail::KeyArgument(_) | RejectionDetail::Unsupported(..) | RejectionDetail::HashUnsupported(..)
        )
    }

    fn exception<'s>(self, scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Value> {
        let message = self.message();
        if self.name == "TypeError" {
            let message = v8_string(scope, &message).unwrap_or_else(|| v8::String::empty(scope));
            return moli_v8_util::type_error(scope, message);
        }
        crate::context_bootstrap::new_dom_exception_value(scope, &message, self.name)
    }

    /// 以 `resolver` 拒绝；参数阶段的错误改为抛出，页面已抛出的异常保持不动。
    pub(crate) fn settle<'s>(self, scope: &mut v8::PinScope<'s, '_>, resolver: v8::Local<'s, v8::PromiseResolver>) {
        if self.detail == RejectionDetail::Thrown {
            return;
        }
        let exception = self.exception(scope);
        if self.is_argument_error() {
            moli_v8_util::throw_with_pending_context(scope, exception, &self.message());
        } else {
            let _ = resolver.reject(scope, exception);
        }
    }
}

pub(super) fn set_rejected_webcrypto_promise(
    scope: &mut v8::PinScope<'_, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    rejection: WebCryptoRejection,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    rv.set(resolver.get_promise(scope).into());
    rejection.settle(scope, resolver);
}

impl From<moli_webcrypto::WebCryptoError> for WebCryptoRejection {
    fn from(error: moli_webcrypto::WebCryptoError) -> Self {
        Self { name: error.name(), detail: RejectionDetail::Backend(error) }
    }
}

/// 参数转换失败：页面代码抛出的异常保持不动，其余为普通类型错误。
impl From<webidl::WebIdlError> for WebCryptoRejection {
    fn from(error: webidl::WebIdlError) -> Self {
        if error.is_pending_exception() { Self::Thrown } else { Self::Type }
    }
}

pub(super) struct PendingCryptoPromise<'s> {
    resolver: v8::Local<'s, v8::PromiseResolver>,
}

impl<'s> PendingCryptoPromise<'s> {
    pub(super) fn new(
        scope: &mut v8::PinScope<'s, '_>,
        rv: &mut v8::ReturnValue<'_, v8::Value>,
    ) -> Option<Self> {
        let resolver = v8::PromiseResolver::new(scope)?;
        let promise = resolver.get_promise(scope);
        rv.set(promise.into());
        Some(Self { resolver })
    }

    pub(super) fn resolve(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        value: v8::Local<'s, v8::Value>,
    ) {
        let _ = self.resolver.resolve(scope, value);
    }

    pub(super) fn resolver(&self) -> v8::Local<'s, v8::PromiseResolver> {
        self.resolver
    }

    pub(super) fn reject_webcrypto(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        rejection: WebCryptoRejection,
    ) {
        rejection.settle(scope, self.resolver);
    }
}
