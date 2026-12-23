//! 无法解析的地址在报错文字里的显示写法。

use url::Url;

/// 按 Chrome 的写法显示无法解析的地址 `input`；`base` 只用来补 `//` 开头地址的协议。
///
/// 主机与用户信息里的非法字符转义，缺少路径时补 `/`；没有 `://` 的地址原样返回。
/// 含非 ASCII 字符的主机按 UTF-8 转义，Chrome 会先做 punycode，两者只在这种少见输入上不同。
pub fn invalid_url_display(input: &str, base: &Url) -> String {
    let input = input.trim_matches(|c: char| c <= ' ');
    let (scheme, rest) = match input.strip_prefix("//") {
        Some(rest) => (base.scheme().to_owned(), rest),
        None => match input.split_once("://") {
            Some((scheme, rest)) => (scheme.to_ascii_lowercase(), rest),
            None => return input.to_owned(),
        },
    };
    let rest = rest.trim_start_matches(['/', '\\']);
    if rest.is_empty() {
        return format!("{scheme}:");
    }
    let (authority, tail) = rest.split_at(rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len()));
    let (userinfo, host) = match authority.rsplit_once('@') {
        Some((user, host)) => (format!("{}@", user.replace('@', "%40")), host),
        None => (String::new(), authority),
    };
    let host = if host.starts_with('[') {
        host.to_owned()
    } else {
        let (name, port) = host.split_at(host.rfind(':').unwrap_or(host.len()));
        format!("{}{port}", escape_host(name))
    };
    let slash = if tail.starts_with('/') { "" } else { "/" };
    format!("{scheme}://{userinfo}{host}{slash}{tail}")
}

/// 先解开已有的百分号编码再统一转义，字母转小写。
fn escape_host(host: &str) -> String {
    let bytes = host.as_bytes();
    let hex = |byte: Option<&u8>| byte.and_then(|byte| (*byte as char).to_digit(16));
    let mut output = String::with_capacity(host.len());
    let mut index = 0;
    while index < bytes.len() {
        let mut byte = bytes[index];
        index += 1;
        if byte == b'%' && let (Some(high), Some(low)) = (hex(bytes.get(index)), hex(bytes.get(index + 1))) {
            byte = (high * 16 + low) as u8;
            index += 2;
        }
        if byte.is_ascii_alphanumeric() || b"!$&'()+,-.;=_~".contains(&byte) {
            output.push(byte.to_ascii_lowercase() as char);
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_urls_match_chrome_display() {
        let base = Url::parse("http://localhost/").unwrap();
        for (input, expected) in [
            ("http://a%b/", "http://a%25b/"),
            ("http://a<b", "http://a%3Cb/"),
            ("http://a^b/", "http://a%5Eb/"),
            ("http://a%00b/", "http://a%00b/"),
            ("http://a b%/", "http://a%20b%25/"),
            ("http://[/", "http://[/"),
            ("//[/", "http://[/"),
            ("http://[::1/", "http://[::1/"),
            ("http://a:99999/", "http://a:99999/"),
            ("http://", "http:"),
            ("https://x@y@z<b/", "https://x%40y@z%3Cb/"),
            ("http://u:p@a<b:8/p?q#h", "http://u:p@a%3Cb:8/p?q#h"),
        ] {
            assert_eq!(invalid_url_display(input, &base), expected, "{input}");
        }
    }

    #[test]
    fn host_spaces_and_stars_are_escaped_like_chrome() {
        for (input, expected) in [
            ("http://a b/", "http://a%20b/"),
            ("http://a%20b/", "http://a%20b/"),
            ("http://a\u{3000}b/", "http://a%20b/"),
            ("http://1 2/", "http://1%202/"),
            ("http://a*b/", "http://a%2Ab/"),
            ("http://\u{fc} b.com/", "http://xn--%20b-zra.com/"),
            ("http://\u{fc}*b.com/", "http://xn--%2Ab-zra.com/"),
            ("http://XN--a b/", "http://xn--a%20b/"),
            ("http://xn--zzzzzz99999/", "http://xn--zzzzzz99999/"),
            ("http://xn--/", "http://xn--/"),
            ("file://a b/x", "file://a%20b/x"),
        ] {
            let url = Url::parse(input).unwrap();
            assert_eq!(url.as_str(), expected, "{input}");
            // 序列化结果必须能再次解析，否则按地址重建请求时会失败。
            assert_eq!(Url::parse(url.as_str()).unwrap(), url, "{input}");
        }
        for input in ["http://xn--%3Cb-zra/", "http://\u{fc}.xn--a%20b/", "http://a%b/", "http://a<b/", "http://a%00b/", "http://a\u{7f}b/"] {
            assert!(Url::parse(input).is_err(), "{input}");
        }
    }
}
