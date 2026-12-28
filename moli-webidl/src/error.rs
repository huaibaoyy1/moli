use std::fmt;

/// WebIDL 转换错误的位置：接口（或字典）名，加实参序号或成员名。
///
/// 实参的 `prefix` 形如 `IDBFactory.open`（方法）或 `Blob`（构造函数）；其他写法不会出现在文本里，
/// 由异常传播回调按真实接口补全。
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Context {
    prefix: &'static str,
    member: &'static str,
    index: usize,
}

impl Context {
    /// 实参位置；`index` 从 1 开始。
    pub const fn argument(prefix: &'static str, index: usize) -> Self {
        Self { prefix, member: "", index }
    }

    /// 字典成员或对象属性位置。
    pub const fn member(prefix: &'static str, member: &'static str) -> Self {
        Self { prefix, member, index: 0 }
    }

    /// 序列元素的位置：元素的类型错误不写实参序号，字典成员位置不变。
    pub(crate) const fn element(self) -> Self {
        if self.index == 0 { self } else { Self { prefix: self.prefix, member: Self::ELEMENT, index: 0 } }
    }

    /// 序列元素的成员标记；含方括号，不会与真实成员名相同。
    const ELEMENT: &'static str = "[element]";

    fn is_element(&self) -> bool { self.member == Self::ELEMENT }

    /// 实参错误的备用前缀；`prefix` 不是合法的接口或成员写法时返回空文本。
    fn callable_prefix(&self) -> String {
        let is_name = |name: &str| !name.is_empty() && name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
        match self.prefix.split_once('.') {
            Some((interface, member)) if is_name(interface) && is_name(member) => format!("Failed to execute '{member}' on '{interface}': "),
            None if is_name(self.prefix) && self.prefix.starts_with(|ch: char| ch.is_ascii_uppercase()) => format!("Failed to construct '{}': ", self.prefix),
            _ => String::new(),
        }
    }

    /// 成员错误的前缀：字典成员是“读取失败”，接口属性是“设置失败”，其他位置没有前缀。
    pub(crate) fn member_prefix(&self) -> String {
        if self.is_dictionary_member() { format!("Failed to read the '{}' property from '{}': ", self.member, self.prefix) }
        else if self.is_setter() { format!("Failed to set the '{}' property on '{}': ", self.member, self.prefix) }
        else { String::new() }
    }

    /// 是否为字典成员；字典按 IDL 命名习惯以这些后缀结尾。
    pub(crate) fn is_dictionary_member(&self) -> bool {
        const DICTIONARY_SUFFIXES: [&str; 22] = ["Init", "Config", "Options", "Descriptor", "Descriptors", "Params", "Parameters", "Configuration", "Definition", "Action", "Bag", "Settings", "Timing", "Keyframe", "Formats", "Strategy", "Transformer", "UnderlyingSource", "UnderlyingSink", "StorageAccessTypes", "Types", "WebKey"];
        self.index == 0 && !self.is_element() && DICTIONARY_SUFFIXES.iter().any(|suffix| self.prefix.ends_with(suffix))
    }

    /// 是否为接口属性的写入；回调返回值、序列元素等借用成员写法的位置不算。
    fn is_setter(&self) -> bool {
        const OTHER: [&str; 8] = ["BlobPart", "NodeFilter", "XPathNSResolver", "SubtleCrypto", "ExtendableMessageEvent", "ModelContext", "ModelContextTool", "RegisteredTool"];
        let is_name = |name: &str| !name.is_empty() && name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
        self.index == 0 && !self.is_dictionary_member() && is_name(self.member) && is_name(self.prefix)
            && self.prefix.starts_with(|ch: char| ch.is_ascii_uppercase()) && !OTHER.contains(&self.prefix)
    }
}

/// Classifies WebIDL conversion failures before they are rendered as TypeError.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum WebIdlErrorKind {
    CannotConvert(&'static str),
    /// 值不是所需字典；参数为字典名。
    NotDictionary(&'static str),
    /// 枚举值非法；`value` 为页面传入的原文。
    InvalidEnum { kind: &'static str, value: String },
    InvalidByteString,
    MissingRequired,
    MissingArguments { required: usize, present: usize },
    CustomMessage(std::borrow::Cow<'static, str>),
    PendingException,
}

/// Error returned by argument, dictionary, and scalar conversion helpers.
///
/// Most renderer callbacks pass this to `throw_error`, which turns conversion
/// failures into JavaScript `TypeError`s. `PendingException` is special: it
/// means V8 already has the original JavaScript exception rethrown, so
/// `throw_error` must not replace it with a generic TypeError.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct WebIdlError {
    context: Context,
    kind: WebIdlErrorKind,
}

impl WebIdlError {
    /// 以给定的位置和错误种类建立错误，供手写转换器复用标准文案。
    pub fn new(context: Context, kind: WebIdlErrorKind) -> Self {
        Self { context, kind }
    }

    pub fn missing_required(context: Context) -> Self {
        Self::new(context, WebIdlErrorKind::MissingRequired)
    }

    pub fn cannot_convert(context: Context, target_type: &'static str) -> Self {
        Self::new(context, WebIdlErrorKind::CannotConvert(target_type))
    }

    pub fn custom_message(message: &'static str) -> Self {
        Self::new(
            Context::argument("", 1),
            WebIdlErrorKind::CustomMessage(message.into()),
        )
    }

    /// 用运行期拼出的正文构造错误；正文不带 “Failed to …” 前缀时由传播回调补全。
    pub fn custom(message: String) -> Self {
        Self::new(Context::argument("", 1), WebIdlErrorKind::CustomMessage(message.into()))
    }

    pub fn custom_message_text(&self) -> Option<&str> {
        match &self.kind {
            WebIdlErrorKind::CustomMessage(message) => Some(message),
            _ => None,
        }
    }

    pub fn pending_exception(context: Context) -> Self {
        Self::new(context, WebIdlErrorKind::PendingException)
    }

    /// 嵌套字典内部的错误补上外层成员位置；外层不是字典成员或异常已抛出时原样返回。
    pub fn within(self, outer: Context) -> Self {
        if self.is_pending_exception() || !outer.is_dictionary_member() { return self; }
        Self::custom(outer.member_prefix() + &self.detail())
    }

    pub fn is_pending_exception(&self) -> bool {
        matches!(self.kind, WebIdlErrorKind::PendingException)
    }
}

impl fmt::Debug for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Context").field("prefix", &self.prefix).field("member", &self.member).field("index", &self.index).finish()
    }
}

impl WebIdlError {
    /// 实参个数不足；`required` 为必填个数，`present` 为实际传入个数。
    pub fn missing_arguments(context: Context, required: usize, present: usize) -> Self {
        Self::new(context, WebIdlErrorKind::MissingArguments { required, present })
    }

    /// 不含“Failed to execute/construct”外层前缀的正文，与 Chrome 逐字一致；外层由异常传播回调按真实接口补全。
    pub fn detail(&self) -> String {
        let text = self.reason();
        if self.context.is_dictionary_member() && !matches!(self.kind, WebIdlErrorKind::CustomMessage(_)) { self.context.member_prefix() + &text } else { text }
    }

    /// 错误原因本身，不带任何位置信息。
    fn reason(&self) -> String {
        let not_of_type = |kind: &str| match self.context.index {
            0 => format!("Failed to convert value to '{kind}'."),
            index => format!("parameter {index} is not of type '{kind}'."),
        };
        let missing = |required: usize, present: usize| format!("{required} argument{} required, but only {present} present.", if required == 1 { "" } else { "s" });
        match &self.kind {
            // SVG 接口的数值在 IDL 中是 float，只有 `SVGMatrix` 的分量是 double。
            WebIdlErrorKind::CannotConvert("double") if self.context.prefix.starts_with("SVG") && self.context.prefix != "SVGMatrix" => "The provided float value is non-finite.".to_owned(),
            WebIdlErrorKind::CannotConvert(kind @ ("double" | "float")) => format!("The provided {kind} value is non-finite."),
            WebIdlErrorKind::CannotConvert("sequence" | "Array") => "The provided value cannot be converted to a sequence.".to_owned(),
            WebIdlErrorKind::CannotConvert("@@iterator") => "The object must have a callable @@iterator property.".to_owned(),
            WebIdlErrorKind::CannotConvert("record") => "Only objects can be converted to record<K,V> types".to_owned(),
            WebIdlErrorKind::CannotConvert("callback function" | "function") if self.context.index == 0 => "The given value is not a function.".to_owned(),
            WebIdlErrorKind::CannotConvert("callback function" | "function") => not_of_type("Function"),
            WebIdlErrorKind::CannotConvert("callback interface") => not_of_type("Object"),
            WebIdlErrorKind::CannotConvert("object") => not_of_type("object"),
            WebIdlErrorKind::CannotConvert("BufferSource") if self.context.prefix == "TextDecoder.decode" => not_of_type("ArrayBuffer"),
            WebIdlErrorKind::CannotConvert("BufferSource") => "The provided value is not of type '(ArrayBuffer or ArrayBufferView)'.".to_owned(),
            // 字符串转换只会被 Symbol 拒绝；ByteString 的字符范围错误另有种类。
            WebIdlErrorKind::CannotConvert("[Symbol] number") => "Cannot convert a Symbol value to a number".to_owned(),
            WebIdlErrorKind::CannotConvert("[BigInt] number") => "Cannot convert a BigInt value to a number".to_owned(),
            WebIdlErrorKind::CannotConvert(kind) if kind.ends_with("String") => "Cannot convert a Symbol value to a string".to_owned(),
            WebIdlErrorKind::CannotConvert(kind) if kind.starts_with("[EnforceRange NaN] ") => format!("Value is not of type '{}'.", &kind["[EnforceRange NaN] ".len()..]),
            WebIdlErrorKind::CannotConvert(kind) if kind.starts_with("[EnforceRange Infinite] ") => format!("Value is infinite and not of type '{}'.", &kind["[EnforceRange Infinite] ".len()..]),
            WebIdlErrorKind::CannotConvert(kind) => match kind.strip_prefix("[EnforceRange] ") {
                Some(kind) => format!("Value is outside the '{kind}' value range."),
                None if kind.starts_with(|ch: char| ch.is_ascii_uppercase()) => not_of_type(kind),
                None => format!("The provided value cannot be converted to {kind}."),
            },
            WebIdlErrorKind::NotDictionary(kind) => format!("The provided value is not of type '{kind}'."),
            WebIdlErrorKind::InvalidEnum { kind, value } => format!("The provided value '{value}' is not a valid enum value of type {kind}."),
            WebIdlErrorKind::InvalidByteString => "String contains non ISO-8859-1 code point.".to_owned(),
            WebIdlErrorKind::MissingRequired if self.context.index == 0 => "Required member is undefined.".to_owned(),
            WebIdlErrorKind::MissingRequired => missing(self.context.index, self.context.index - 1),
            WebIdlErrorKind::MissingArguments { required, present } => missing(*required, *present),
            WebIdlErrorKind::CustomMessage(message) => message.to_string(),
            WebIdlErrorKind::PendingException => String::new(),
        }
    }
}

impl fmt::Display for WebIdlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prefix = if matches!(self.kind, WebIdlErrorKind::CustomMessage(_) | WebIdlErrorKind::PendingException) { String::new() }
            else if self.context.index > 0 || self.context.is_element() { self.context.callable_prefix() }
            else if self.context.is_setter() { self.context.member_prefix() }
            else { String::new() };
        write!(f, "{prefix}{}", self.detail())
    }
}

impl std::error::Error for WebIdlError {}

#[cfg(test)]
mod tests {
    use super::{Context, WebIdlError, WebIdlErrorKind};

    #[test]
    fn webidl_error_formats_prefix_and_context() {
        let error = WebIdlError::new(
            Context::member("RequestInit", "method"),
            WebIdlErrorKind::CannotConvert("DOMString"),
        );
        assert_eq!(
            error.to_string(),
            "Failed to read the 'method' property from 'RequestInit': Cannot convert a Symbol value to a string"
        );
    }

    #[test]
    fn webidl_error_formats_invalid_enum_context() {
        let error = WebIdlError::new(
            Context::member("WorkerOptions", "type"),
            WebIdlErrorKind::InvalidEnum { kind: "WorkerType", value: "bad".to_owned() },
        );
        assert_eq!(
            error.to_string(),
            "Failed to read the 'type' property from 'WorkerOptions': The provided value 'bad' is not a valid enum value of type WorkerType."
        );
    }

    #[test]
    fn webidl_error_reports_nested_dictionary_members() {
        let inner = WebIdlError::missing_required(Context::member("VideoConfiguration", "bitrate"));
        assert_eq!(inner.clone().within(Context::member("MediaConfiguration", "video")).detail(), "Failed to read the 'video' property from 'MediaConfiguration': Failed to read the 'bitrate' property from 'VideoConfiguration': Required member is undefined.");
        assert_eq!(inner.clone().within(Context::argument("MediaCapabilities.decodingInfo", 1)), inner);
    }

    #[test]
    fn webidl_error_formats_arguments_like_chrome() {
        let error = |context, kind| WebIdlError::new(context, kind).to_string();
        let open = Context::argument("IDBFactory.open", 2);
        assert_eq!(error(open, WebIdlErrorKind::CannotConvert("[EnforceRange] unsigned long long")), "Failed to execute 'open' on 'IDBFactory': Value is outside the 'unsigned long long' value range.");
        assert_eq!(error(open, WebIdlErrorKind::CannotConvert("[EnforceRange NaN] unsigned long long")), "Failed to execute 'open' on 'IDBFactory': Value is not of type 'unsigned long long'.");
        assert_eq!(error(open, WebIdlErrorKind::CannotConvert("[EnforceRange Infinite] unsigned long long")), "Failed to execute 'open' on 'IDBFactory': Value is infinite and not of type 'unsigned long long'.");
        assert_eq!(error(Context::argument("AbortSignal.any", 1).element(), WebIdlErrorKind::CannotConvert("AbortSignal")), "Failed to execute 'any' on 'AbortSignal': Failed to convert value to 'AbortSignal'.");
        assert_eq!(WebIdlError::missing_arguments(open, 1, 0).to_string(), "Failed to execute 'open' on 'IDBFactory': 1 argument required, but only 0 present.");
        assert_eq!(error(Context::argument("ResizeObserver", 1), WebIdlErrorKind::CannotConvert("callback function")), "Failed to construct 'ResizeObserver': parameter 1 is not of type 'Function'.");
        assert_eq!(error(Context::argument("SVG matrix", 1), WebIdlErrorKind::CannotConvert("float")), "The provided float value is non-finite.");
        assert_eq!(error(Context::member("HTMLMeterElement", "value"), WebIdlErrorKind::CannotConvert("double")), "Failed to set the 'value' property on 'HTMLMeterElement': The provided double value is non-finite.");
        assert_eq!(WebIdlError::new(Context::member("HTMLMeterElement", "value"), WebIdlErrorKind::CannotConvert("double")).detail(), "The provided double value is non-finite.");
    }
}
