pub(crate) fn validate_attribute_name(name: &str) -> bool {
    !name.is_empty() && !name.chars().any(invalid_attribute_name_char)
}

pub(crate) fn validate_element_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if first.is_ascii_alphabetic() {
        return chars.all(|ch| !invalid_element_alpha_continuation_char(ch));
    }
    if first == ':' || first == '_' || !first.is_ascii() {
        return chars.all(valid_element_name_continuation);
    }
    false
}

#[cfg(test)]
pub(crate) fn validate_qualified_name(
    qualified_name: &str,
) -> std::result::Result<(Option<String>, String), (&'static str, i32, &'static str)> {
    let invalid_character = (
        "InvalidCharacterError",
        5,
        "String contains an invalid character",
    );

    if qualified_name.is_empty() || qualified_name.chars().any(invalid_attribute_name_char) {
        return Err(invalid_character);
    }

    let (prefix, local_name) = match qualified_name.split_once(':') {
        Some(("", _)) | Some((_, "")) => return Err(invalid_character),
        Some((prefix, local_name)) => (Some(prefix.to_owned()), local_name.to_owned()),
        None => {
            if !validate_attribute_name(qualified_name) {
                return Err(invalid_character);
            }
            return Ok((None, qualified_name.to_owned()));
        }
    };

    if !validate_namespace_prefix(prefix.as_deref().unwrap_or_default())
        || !validate_attribute_name(&local_name)
    {
        return Err(invalid_character);
    }

    Ok((prefix, local_name))
}

pub(crate) fn validate_qualified_element_name_and_namespace(
    namespace: Option<&str>,
    qualified_name: &str,
) -> std::result::Result<(Option<String>, String), DomNameError> {
    validate_qualified_name_and_namespace_compat_with(
        namespace,
        qualified_name,
        QualifiedNameKind::Element,
    )
}

fn validate_namespace_prefix(prefix: &str) -> bool {
    !prefix.is_empty() && !prefix.chars().any(|ch| invalid_name_char(ch) || ch == '/')
}

fn invalid_attribute_name_char(ch: char) -> bool {
    invalid_name_char(ch) || matches!(ch, '/' | '=')
}

fn invalid_name_char(ch: char) -> bool {
    ch == '\0' || ch.is_ascii_whitespace() || ch == '>'
}

fn invalid_element_alpha_continuation_char(ch: char) -> bool {
    invalid_name_char(ch) || ch == '/'
}

fn valid_element_name_continuation(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '-' | '.' | ':' | '_') || !ch.is_ascii()
}

const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_NAMESPACE: &str = "http://www.w3.org/2000/xmlns/";

pub(crate) fn validate_qualified_name_and_namespace(
    namespace: Option<&str>,
    qualified_name: &str,
) -> std::result::Result<(Option<String>, String), DomNameError> {
    validate_qualified_name_and_namespace_compat_with(
        namespace,
        qualified_name,
        QualifiedNameKind::Attribute,
    )
}

/// 名称校验失败的 DOMException：名称、旧式代码与正文（前缀由异常传播回调补全）。
pub(crate) type DomNameError = (&'static str, i32, String);

/// 限定名用于元素还是属性；两者允许的字符与命名空间错误文本不同。
#[derive(Clone, Copy, PartialEq, Eq)]
enum QualifiedNameKind { Element, Attribute }

/// 找出本地名里第一个不合法的字符；名称合法返回 None。
fn first_invalid_local_name_char(name: &str, kind: QualifiedNameKind) -> Option<char> {
    if kind == QualifiedNameKind::Attribute {
        return name.chars().find(|ch| invalid_attribute_name_char(*ch));
    }
    let first = name.chars().next()?;
    let continuation = |ch: &char| if first.is_ascii_alphabetic() { invalid_element_alpha_continuation_char(*ch) } else { !valid_element_name_continuation(*ch) };
    if !(first.is_ascii_alphabetic() || matches!(first, ':' | '_') || !first.is_ascii()) { return Some(first); }
    name.chars().skip(1).find(continuation)
}

/// 按元素或属性规则拆分并校验限定名；失败时返回与 Chrome 相同的原因文本。
fn validate_qualified_name_and_namespace_compat_with(
    namespace: Option<&str>,
    qualified_name: &str,
    kind: QualifiedNameKind,
) -> std::result::Result<(Option<String>, String), DomNameError> {
    let invalid = |reason: &str| ("InvalidCharacterError", 5, format!("The qualified name provided{reason}"));
    if qualified_name.is_empty() { return Err(invalid(" is empty.")); }
    let (prefix, local_name) = match qualified_name.split_once(':') {
        Some(("", _)) => return Err(invalid(&format!(" ('{qualified_name}') has an empty namespace prefix."))),
        Some((_, "")) => return Err(invalid(&format!(" ('{qualified_name}') has an empty local name."))),
        Some((prefix, local_name)) => (Some(prefix), local_name),
        None => (None, qualified_name),
    };
    let bad = prefix.and_then(|prefix| prefix.chars().find(|ch| invalid_name_char(*ch) || *ch == '/')).or_else(|| first_invalid_local_name_char(local_name, kind));
    if let Some(ch) = bad {
        return Err(invalid(&format!(" ('{qualified_name}') contains the invalid character '{ch}'.")));
    }

    let namespace = namespace.unwrap_or_default();
    let is_xmlns = prefix == Some("xmlns") || qualified_name == "xmlns";
    if (prefix.is_some() && namespace.is_empty()) || (prefix == Some("xml") && namespace != XML_NAMESPACE) || is_xmlns != (namespace == XMLNS_NAMESPACE) {
        let message = match kind {
            QualifiedNameKind::Element => format!("The namespace URI provided ('{namespace}') is not valid for the qualified name provided ('{qualified_name}')."),
            QualifiedNameKind::Attribute => format!("'{namespace}' is an invalid namespace for attributes."),
        };
        return Err(("NamespaceError", 14, message));
    }
    Ok((prefix.map(str::to_owned), local_name.to_owned()))
}

/// 校验 `classList` 等记号；失败正文带原始记号。
pub(crate) fn validate_class_list_token(token: &str) -> std::result::Result<(), DomNameError> {
    if token.is_empty() {
        return Err(("SyntaxError", 12, "The token provided must not be empty.".to_owned()));
    }
    if token.chars().any(is_html_space) {
        return Err(("InvalidCharacterError", 5, format!("The token provided ('{token}') contains HTML space characters, which are not valid in tokens.")));
    }
    Ok(())
}

/// 校验 `replace()` 的一对记号；按标准先查空串，再查空白字符。
pub(crate) fn validate_class_list_token_pair(first: &str, second: &str) -> std::result::Result<(), DomNameError> {
    if first.is_empty() || second.is_empty() { return validate_class_list_token(""); }
    validate_class_list_token(first).and_then(|()| validate_class_list_token(second))
}

fn is_html_space(ch: char) -> bool {
    matches!(ch, '\t' | '\n' | '\x0C' | '\r' | ' ')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_dom_attribute_names() {
        assert!(validate_attribute_name("data-id"));
        assert!(validate_attribute_name("xml:lang"));
        assert!(validate_attribute_name("俄语"));
        assert!(validate_attribute_name("_name.1"));
        assert!(validate_attribute_name("@slotchange$lit$"));
        assert!(validate_attribute_name(".ariahidden$lit$"));
        assert!(validate_attribute_name("?inert$lit$"));
        assert!(validate_attribute_name("1name"));
        assert!(validate_attribute_name("invalid^Name"));
        assert!(validate_attribute_name("\\"));
        assert!(validate_attribute_name("'"));
        assert!(validate_attribute_name("\""));
        assert!(validate_attribute_name("~"));
        assert!(validate_attribute_name("\u{1}"));
        assert!(validate_attribute_name("name<"));

        assert!(!validate_attribute_name(""));
        assert!(!validate_attribute_name("has space"));
        assert!(!validate_attribute_name("name>"));
        assert!(!validate_attribute_name("name/name"));
        assert!(!validate_attribute_name("name=name"));
        assert!(!validate_attribute_name("name\0"));
    }

    #[test]
    fn validates_dom_element_names() {
        assert!(validate_element_name("foo"));
        assert!(validate_element_name(":"));
        assert!(validate_element_name(":foo"));
        assert!(validate_element_name("_foo"));
        assert!(validate_element_name("f<oo"));
        assert!(validate_element_name("A\u{1}"));
        assert!(validate_element_name("\u{300}foo"));

        assert!(!validate_element_name(""));
        assert!(!validate_element_name("1foo"));
        assert!(!validate_element_name("-foo"));
        assert!(!validate_element_name(".foo"));
        assert!(!validate_element_name("<foo"));
        assert!(!validate_element_name("foo>"));
        assert!(!validate_element_name("fo o"));
        assert!(!validate_element_name("foo/bar"));
    }

    #[test]
    fn validates_qnames_without_namespace_constraints() {
        assert_eq!(
            validate_qualified_name("svg:circle").unwrap(),
            (Some("svg".to_owned()), "circle".to_owned())
        );
        assert_eq!(
            validate_qualified_name("俄语").unwrap(),
            (None, "俄语".to_owned())
        );
        assert_eq!(
            validate_qualified_name("f:o:o").unwrap(),
            (Some("f".to_owned()), "o:o".to_owned())
        );
        assert_eq!(
            validate_qualified_name("prefix::local").unwrap(),
            (Some("prefix".to_owned()), ":local".to_owned())
        );
        assert_eq!(
            validate_qualified_name("@slotchange$lit$").unwrap(),
            (None, "@slotchange$lit$".to_owned())
        );
        assert_eq!(
            validate_qualified_name("1name").unwrap(),
            (None, "1name".to_owned())
        );
        assert_eq!(
            validate_qualified_name("a:0").unwrap(),
            (Some("a".to_owned()), "0".to_owned())
        );
        assert_eq!(
            validate_qualified_name("f<oo").unwrap(),
            (None, "f<oo".to_owned())
        );
        assert!(validate_qualified_name("").is_err());
        assert!(validate_qualified_name(":foo").is_err());
        assert!(validate_qualified_name("a:").is_err());
        assert!(validate_qualified_name("a b").is_err());
        assert!(validate_qualified_name("foo>").is_err());
        assert!(validate_qualified_name("a=0").is_err());
    }

    #[test]
    fn validates_qualified_attribute_names_with_browser_compat_rules() {
        assert_eq!(
            validate_qualified_name_and_namespace(Some("urn:test"), "svg:circle").unwrap(),
            (Some("svg".to_owned()), "circle".to_owned())
        );
        assert_eq!(
            validate_qualified_name_and_namespace(None, "俄语").unwrap(),
            (None, "俄语".to_owned())
        );
        assert_eq!(
            validate_qualified_name_and_namespace(None, "@slotchange$lit$").unwrap(),
            (None, "@slotchange$lit$".to_owned())
        );
        assert_eq!(
            validate_qualified_name_and_namespace(None, "1bad").unwrap(),
            (None, "1bad".to_owned())
        );
        assert_eq!(
            validate_qualified_name_and_namespace(Some("urn:test"), "a:0").unwrap(),
            (Some("a".to_owned()), "0".to_owned())
        );
        assert_eq!(
            validate_qualified_name_and_namespace(Some("urn:test"), "a:b:c").unwrap(),
            (Some("a".to_owned()), "b:c".to_owned())
        );
        assert_eq!(
            validate_qualified_name_and_namespace(Some("urn:test"), "=:attr").unwrap(),
            (Some("=".to_owned()), "attr".to_owned())
        );

        assert!(validate_qualified_name_and_namespace(None, "").is_err());
        assert!(validate_qualified_name_and_namespace(None, "a:b").is_err());
        assert!(validate_qualified_name_and_namespace(Some("urn:test"), "a:").is_err());
        assert!(validate_qualified_name_and_namespace(Some("urn:test"), "a b").is_err());
        assert!(validate_qualified_name_and_namespace(Some("urn:test"), "a/b").is_err());
        assert!(validate_qualified_name_and_namespace(Some("urn:test"), "a=0").is_err());
    }

    #[test]
    fn validates_qualified_element_names_with_browser_compat_rules() {
        assert_eq!(
            validate_qualified_element_name_and_namespace(Some("urn:test"), "=:div").unwrap(),
            (Some("=".to_owned()), "div".to_owned())
        );
        assert!(validate_qualified_element_name_and_namespace(Some("urn:test"), "a:5").is_err());
    }

    #[test]
    fn keeps_dom_namespace_error_mapping_local() {
        assert_eq!(
            validate_qualified_name_and_namespace(Some("urn:test"), "xml:lang")
                .unwrap_err()
                .0,
            "NamespaceError"
        );
        assert_eq!(
            validate_qualified_name_and_namespace(Some("http://www.w3.org/2000/xmlns/"), "x:lang",)
                .unwrap_err()
                .0,
            "NamespaceError"
        );
    }
}
