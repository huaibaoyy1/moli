//! URLPattern 各部分的规范化：模式里的固定文字与待匹配的输入用同一套规则。
//!
//! 出错时返回 Chrome 156 的报错正文。

use url::Url;

const DUMMY: &str = "https://dummy.invalid/";

fn dummy() -> Url { Url::parse(DUMMY).expect("dummy URL is valid") }

fn without_line_breaks(value: &str) -> String { value.replace(['\t', '\n', '\r'], "") }

fn invalid(component: &str, value: &str) -> String { format!("Invalid {component} '{value}'.") }

/// 特殊协议的默认端口；不是特殊协议返回 `None`，`file` 没有端口。
pub(super) fn special_default_port(protocol: &str) -> Option<&'static str> {
    Some(match protocol {
        "http" | "ws" => "80",
        "https" | "wss" => "443",
        "ftp" => "21",
        "file" => "",
        _ => return None,
    })
}

pub(super) fn protocol(value: &str) -> Result<String, String> {
    let text = without_line_breaks(value.trim_start_matches(|character: char| character <= ' '));
    let valid = text.starts_with(|character: char| character.is_ascii_alphabetic()) && text.chars().all(|character| character.is_ascii_alphanumeric() || "+-.".contains(character));
    if value.is_empty() || valid { Ok(text.to_ascii_lowercase()) } else { Err(invalid("protocol", value)) }
}

pub(super) fn username(value: &str) -> Result<String, String> {
    let mut url = dummy();
    url.set_username(value).map_err(|()| invalid("username", value))?;
    Ok(url.username().to_owned())
}

pub(super) fn password(value: &str) -> Result<String, String> {
    let mut url = dummy();
    url.set_password(Some(value)).map_err(|()| invalid("password", value))?;
    Ok(url.password().unwrap_or_default().to_owned())
}

pub(super) fn hostname(value: &str) -> Result<String, String> {
    let text = without_line_breaks(value);
    let text = text.split(['/', '\\', '?', '#']).next().unwrap_or_default();
    if text.is_empty() { return Ok(String::new()); }
    // 本地 url 库按 `new URL()` 的行为放行空格，这里 Chrome 判为非法。
    if text.contains(' ') { return Err(invalid("hostname", value)); }
    url::Host::parse(text).map(|host| host.to_string()).map_err(|_| invalid("hostname", value))
}

/// 以 `[` 开头的主机模式：片段本身不是完整地址，只检查字符。
pub(super) fn ipv6_hostname(value: &str) -> Result<String, String> {
    match value.chars().find(|character| !character.is_ascii_hexdigit() && !"[]:".contains(*character)) {
        Some(character) => Err(format!("Invalid IPv6 hostname character '{character}' in '{value}'.")),
        None => Ok(value.to_ascii_lowercase()),
    }
}

/// `protocol` 非空且端口是它的默认端口时返回空串。
pub(super) fn port(value: &str, protocol: &str) -> Result<String, String> {
    let text = without_line_breaks(value);
    let digits = text.split(|character: char| !character.is_ascii_digit()).next().unwrap_or_default();
    if text.is_empty() { return Ok(text); }
    let number = digits.parse::<u16>().map_err(|_| invalid("port", value))?.to_string();
    Ok(if special_default_port(protocol) == Some(number.as_str()) { String::new() } else { number })
}

pub(super) fn pathname(value: &str) -> Result<String, String> {
    if value.is_empty() { return Ok(String::new()); }
    // 片段不一定以 `/` 开头，先垫上 `/-` 再去掉；`..` 把垫的部分吃掉时算非法。
    let pad = if value.starts_with('/') { "" } else { "/-" };
    let mut url = dummy();
    url.set_path(&format!("{pad}{value}"));
    url.path().strip_prefix(pad).map(str::to_owned).ok_or_else(|| invalid("pathname", value))
}

/// 非特殊协议的路径：不处理 `.`、`..`，只编码控制字符与非 ASCII 字符。
pub(super) fn opaque_pathname(value: &str) -> Result<String, String> {
    Ok(percent_encoding::utf8_percent_encode(&without_line_breaks(value), percent_encoding::CONTROLS).to_string())
}

pub(super) fn search(value: &str) -> Result<String, String> {
    let mut url = dummy();
    url.set_query(Some(value));
    Ok(url.query().unwrap_or_default().to_owned())
}

pub(super) fn hash(value: &str) -> Result<String, String> {
    let mut url = dummy();
    url.set_fragment(Some(value));
    Ok(url.fragment().unwrap_or_default().to_owned())
}
