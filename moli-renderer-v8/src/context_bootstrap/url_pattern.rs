//! `URLPattern` 的原生实现：解析模式、规范化输入，用隔离的 V8 正则匹配。
//!
//! 行为与报错取自 Chrome 156。正则在不含页面对象的 Context 里执行，网页改写 `RegExp.prototype.exec` 不影响匹配，
//! 匹配也不改动网页的 `RegExp.$1`。

mod canonical;
mod syntax;

use super::*;
use crate::util::{get_private_value, set_private_value, v8_string, v8str};
use crate::{web_api_interfaces, webidl};
use moli_v8_util::{NativeRegExp, throw_type_error};
use moli_webapi_declare::WebApiFunctionTemplate;
use syntax::{NameChars, Options, PartKind};

const COMPONENTS_SLOT: &str = "__moliUrlPatternComponents";
const HAS_REGEXP_SLOT: &str = "__moliUrlPatternHasRegExpGroups";

/// 各部分在标准里的顺序，也是编译与报错的先后。
const COMPONENTS: [&str; 8] = ["protocol", "username", "password", "hostname", "port", "pathname", "search", "hash"];
const PROTOCOL: usize = 0;
const USERNAME: usize = 1;
const PASSWORD: usize = 2;
const HOSTNAME: usize = 3;
const PORT: usize = 4;
const PATHNAME: usize = 5;
const SEARCH: usize = 6;
const HASH: usize = 7;

const PLAIN: Options = Options { delimiter: "", prefix: "" };
const HOST: Options = Options { delimiter: ".", prefix: "" };
const PATH: Options = Options { delimiter: "/", prefix: "/" };

/// 每个部分存成数组：规范化后的模式文字、正则、各捕获组的名字。
const TEXT_INDEX: u32 = 0;
const REGEXP_INDEX: u32 = 1;
const NAMES_INDEX: u32 = 2;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::URLPattern, enumerable)]
struct UrlPatternDeclaration {
    #[webapi(accessor_property, getter = component_getter, data = v8str(scope, "protocol"))]
    protocol: (),
    #[webapi(accessor_property, getter = component_getter, data = v8str(scope, "username"))]
    username: (),
    #[webapi(accessor_property, getter = component_getter, data = v8str(scope, "password"))]
    password: (),
    #[webapi(accessor_property, getter = component_getter, data = v8str(scope, "hostname"))]
    hostname: (),
    #[webapi(accessor_property, getter = component_getter, data = v8str(scope, "port"))]
    port: (),
    #[webapi(accessor_property, getter = component_getter, data = v8str(scope, "pathname"))]
    pathname: (),
    #[webapi(accessor_property, getter = component_getter, data = v8str(scope, "search"))]
    search: (),
    #[webapi(accessor_property, getter = component_getter, data = v8str(scope, "hash"))]
    hash: (),
    #[webapi(accessor_property = "hasRegExpGroups", getter = has_regexp_groups_getter)]
    has_reg_exp_groups: (),
    #[webapi(method, length = 0, callback = exec_callback)]
    exec: (),
    #[webapi(method, length = 0, callback = test_callback)]
    test: (),
}

pub(in crate::context_bootstrap) fn initialize_prototype<'s>(scope: &mut v8::PinScope<'s, '_, ()>, prototype: v8::Local<'s, v8::ObjectTemplate>) {
    UrlPatternDeclaration::initialize_prototype_template(scope, prototype);
}

/// 成员按字典序读取。
#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "URLPatternInit")]
struct UrlPatternInit {
    #[webidl(name = "baseURL", converter = "usv_string")]
    base_url: Option<String>,
    #[webidl(converter = "usv_string")]
    hash: Option<String>,
    #[webidl(converter = "usv_string")]
    hostname: Option<String>,
    #[webidl(converter = "usv_string")]
    password: Option<String>,
    #[webidl(converter = "usv_string")]
    pathname: Option<String>,
    #[webidl(converter = "usv_string")]
    port: Option<String>,
    #[webidl(converter = "usv_string")]
    protocol: Option<String>,
    #[webidl(converter = "usv_string")]
    search: Option<String>,
    #[webidl(converter = "usv_string")]
    username: Option<String>,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "URLPatternOptions")]
struct UrlPatternOptions {
    #[webidl(name = "ignoreCase", default = false)]
    ignore_case: bool,
}

/// `(USVString or URLPatternInit)`。
enum Input {
    Text(String),
    Init(UrlPatternInit),
}

type Pieces = syntax::Pieces;

fn read_text<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<String> {
    match webidl::convert::<webidl::UsvString>(scope, value, webidl::Context::argument("URLPattern", 1)) {
        Ok(text) => Some(text.0),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

/// 读取字典；`null`、`undefined` 当作空字典。出错时异常已抛出并返回 `None`。
fn read_dictionary<'s, T: Default + webidl::WebIdlDictionary<'s>>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<T> {
    match webidl::parse_dictionary::<T>(scope, value, webidl::Context::argument("URLPattern", 1)) {
        Ok(dictionary) => Some(dictionary.unwrap_or_default()),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
}

fn read_input<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<Input> {
    if value.is_null_or_undefined() || value.is_object() { read_dictionary(scope, value).map(Input::Init) } else { read_text(scope, value).map(Input::Text) }
}

fn reject_base(scope: &mut v8::PinScope<'_, '_>, base: &str) {
    throw_type_error(scope, &format!("Invalid second argument baseURL '{base}' provided with a URLPatternInit input. Use the URLPatternInit.baseURL property instead."));
}

/// 查出 `text` 里的非 ASCII 字符能否作组名；用 V8 的 Unicode 数据，与 JavaScript 标识符一致。
fn name_chars(scope: &mut v8::PinScope<'_, '_>, text: &str) -> NameChars {
    let mut names = NameChars::default();
    if text.is_ascii() { return names; }
    let mut allowed = |source: &str, character: char| {
        let (Some(source), Some(subject)) = (v8_string(scope, source), v8_string(scope, character.encode_utf8(&mut [0; 4]))) else { return false };
        NativeRegExp::new(scope, source, v8::RegExpCreationFlags::UNICODE).and_then(|regexp| regexp.is_match(scope, subject)).unwrap_or(false)
    };
    for character in text.chars().filter(|character| !character.is_ascii()) {
        if names.0.contains_key(&character) { continue; }
        let kinds = (allowed(r"^\p{ID_Start}$", character), allowed(r"^[\p{ID_Continue}\u200c\u200d]$", character));
        names.0.insert(character, kinds);
    }
    names
}

struct Compiled<'s> {
    text: String,
    regexp: NativeRegExp<'s>,
    names: Vec<String>,
    custom: bool,
}

/// 编译一个部分；失败时返回完整的报错正文。
fn compile<'s>(scope: &mut v8::PinScope<'s, '_>, component: usize, pattern: &str, options: Options, ignore_case: bool, encode: &dyn Fn(&str) -> Result<String, String>) -> Result<Compiled<'s>, String> {
    let fail = |detail: String| format!("Invalid {} pattern '{pattern}'. {detail}", COMPONENTS[component]);
    let names = name_chars(scope, pattern);
    let parts = syntax::parse(pattern, options, &names, encode).map_err(fail)?;
    let (source, names) = syntax::regexp_source(&parts, options);
    let mut flags = v8::RegExpCreationFlags::UNICODE_SETS;
    if ignore_case { flags |= v8::RegExpCreationFlags::IGNORE_CASE; }
    let mut build = |source: &str| v8_string(scope, source).and_then(|source| NativeRegExp::new(scope, source, flags));
    let Some(regexp) = build(&source) else {
        // 整体编译失败时找出是哪个自定义分组写错了。
        let group = parts.iter().find(|part| part.kind == PartKind::Regexp && build(&part.value).is_none());
        return Err(fail(group.map_or_else(|| "An unexpected error has occurred.".to_owned(), |part| format!("Custom regular expression group '{}' is invalid.", part.value))));
    };
    Ok(Compiled { text: syntax::pattern_text(&parts, options), regexp, names, custom: parts.iter().any(|part| part.kind == PartKind::Regexp) })
}

/// 协议模式能否匹配某个特殊协议；能匹配时路径按 `/` 分段。
fn matches_special(scope: &mut v8::PinScope<'_, '_>, regexp: &NativeRegExp<'_>) -> bool {
    ["ftp", "file", "http", "https", "ws", "wss"].into_iter().any(|scheme| {
        let scheme = v8str(scope, scheme);
        regexp.is_match(scope, scheme) == Some(true)
    })
}

fn strip_colon(protocol: &str) -> &str { protocol.strip_suffix(':').unwrap_or(protocol) }

fn is_absolute_pathname(pathname: &str, pattern: bool) -> bool {
    pathname.starts_with('/') || (pattern && (pathname.starts_with("\\/") || pathname.starts_with("{/")))
}

/// 按 `baseURL` 补齐缺少的部分；`pattern` 为真时处理的是模式，否则是待匹配的地址。
///
/// 只负责继承与去掉 `:`、`?`、`#`，各部分的规范化由调用方做。
fn resolve_init(init: UrlPatternInit, pattern: bool) -> Result<Pieces, String> {
    let base = match &init.base_url {
        Some(text) => Some(url::Url::parse(text).map_err(|_| format!("Invalid baseURL '{text}'."))?),
        None => None,
    };
    let mut pieces: Pieces = [init.protocol, init.username, init.password, init.hostname, init.port, init.pathname, init.search, init.hash];
    if let Some(base) = &base {
        let inherit = |text: &str| Some(if pattern { syntax::escape_pattern(text) } else { text.to_owned() });
        let given = std::array::from_fn::<bool, 8, _>(|index| pieces[index].is_some());
        // 前面的部分写了，后面的就不再继承；用户名和密码不看路径之后的部分，模式不继承它们。
        let none = |components: &[usize]| components.iter().all(|component| !given[*component]);
        if none(&[PROTOCOL]) { pieces[PROTOCOL] = inherit(base.scheme()); }
        if !pattern && none(&[PROTOCOL, HOSTNAME, PORT, USERNAME]) { pieces[USERNAME] = inherit(base.username()); }
        if !pattern && none(&[PROTOCOL, HOSTNAME, PORT, USERNAME, PASSWORD]) { pieces[PASSWORD] = inherit(base.password().unwrap_or_default()); }
        if none(&[PROTOCOL, HOSTNAME]) { pieces[HOSTNAME] = inherit(base.host_str().unwrap_or_default()); }
        if none(&[PROTOCOL, HOSTNAME, PORT]) { pieces[PORT] = inherit(&base.port().map(|port| port.to_string()).unwrap_or_default()); }
        if none(&[PROTOCOL, HOSTNAME, PORT, PATHNAME]) { pieces[PATHNAME] = inherit(base.path()); }
        if none(&[PROTOCOL, HOSTNAME, PORT, PATHNAME, SEARCH]) { pieces[SEARCH] = inherit(base.query().unwrap_or_default()); }
        if none(&[PROTOCOL, HOSTNAME, PORT, PATHNAME, SEARCH, HASH]) { pieces[HASH] = inherit(base.fragment().unwrap_or_default()); }
        if given[PATHNAME] && !base.cannot_be_a_base()
            && let Some(pathname) = pieces[PATHNAME].as_mut().filter(|pathname| !is_absolute_pathname(pathname, pattern))
            && let Some((directory, _)) = base.path().rsplit_once('/')
        {
            let directory = format!("{directory}/");
            *pathname = format!("{}{pathname}", if pattern { syntax::escape_pattern(&directory) } else { directory });
        }
    }
    for (component, mark) in [(SEARCH, '?'), (HASH, '#')] {
        if let Some(text) = &mut pieces[component] && text.starts_with(mark) { text.remove(0); }
    }
    if let Some(protocol) = &mut pieces[PROTOCOL] { *protocol = strip_colon(protocol).to_owned(); }
    Ok(pieces)
}

/// 主机模式是不是 IPv6 字面量；此时固定文字只检查字符。
fn is_ipv6_pattern(pattern: &str) -> bool { pattern.starts_with('[') || pattern.starts_with("{[") || pattern.starts_with("\\[") }

/// 编译全部部分；失败时返回报错正文。
fn compile_all<'s>(scope: &mut v8::PinScope<'s, '_>, input: Input, base: Option<String>, ignore_case: bool) -> Result<Vec<Compiled<'s>>, String> {
    let init = match input {
        Input::Init(init) => init,
        Input::Text(text) => {
            let names = name_chars(scope, &text);
            let [protocol, username, password, hostname, port, pathname, search, hash] = syntax::split(&text, &names, &mut |protocol| {
                let compiled = compile(scope, PROTOCOL, protocol, PLAIN, false, &canonical::protocol)?;
                Ok(matches_special(scope, &compiled.regexp))
            })?;
            if base.is_none() && protocol.is_none() { return Err(format!("Relative constructor string '{text}' must have a base URL passed as the second argument.")); }
            UrlPatternInit { base_url: base, hash, hostname, password, pathname, port, protocol, search, username }
        }
    };
    let pieces = resolve_init(init, true)?;
    let mut patterns = pieces.map(|piece| piece.unwrap_or_else(|| "*".to_owned()));
    if canonical::special_default_port(&patterns[PROTOCOL]).is_some_and(|port| !port.is_empty() && port == patterns[PORT]) { patterns[PORT].clear(); }
    let mut compiled: Vec<Compiled<'s>> = Vec::with_capacity(COMPONENTS.len());
    for (component, pattern) in patterns.iter().enumerate() {
        let next = match component {
            PROTOCOL => compile(scope, component, pattern, PLAIN, false, &canonical::protocol),
            USERNAME => compile(scope, component, pattern, PLAIN, false, &canonical::username),
            PASSWORD => compile(scope, component, pattern, PLAIN, false, &canonical::password),
            HOSTNAME if is_ipv6_pattern(pattern) => compile(scope, component, pattern, HOST, false, &canonical::ipv6_hostname),
            HOSTNAME => compile(scope, component, pattern, HOST, false, &canonical::hostname),
            PORT => compile(scope, component, pattern, PLAIN, false, &|port| canonical::port(port, "")),
            PATHNAME if matches_special(scope, &compiled[PROTOCOL].regexp) => compile(scope, component, pattern, PATH, ignore_case, &canonical::pathname),
            PATHNAME => compile(scope, component, pattern, PLAIN, ignore_case, &canonical::opaque_pathname),
            SEARCH => compile(scope, component, pattern, PLAIN, ignore_case, &canonical::search),
            _ => compile(scope, component, pattern, PLAIN, ignore_case, &canonical::hash),
        }?;
        compiled.push(next);
    }
    Ok(compiled)
}

/// `new URLPattern(input, baseURL, options)` 与 `new URLPattern(input, options)`。
pub(in crate::context_bootstrap) fn url_pattern_constructor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let second = args.get(1);
    // 两个重载只看第二个参数：给了三个参数，或第二个是原始值时，它是 baseURL。
    let has_base = args.length() > 2 || !(second.is_null_or_undefined() || second.is_object());
    let Some(input) = read_input(scope, args.get(0)) else { return };
    let base = if has_base {
        let Some(base) = read_text(scope, second) else { return };
        Some(base)
    } else { None };
    let options = args.get(if has_base { 2 } else { 1 });
    let Some(options) = read_dictionary::<UrlPatternOptions>(scope, options) else { return };
    if let (Input::Init(_), Some(base)) = (&input, &base) { return reject_base(scope, base); }
    let compiled = match compile_all(scope, input, base, options.ignore_case) {
        Ok(compiled) => compiled,
        Err(message) => return throw_type_error(scope, &message),
    };
    let custom = v8::Boolean::new(scope, compiled.iter().any(|component| component.custom));
    let mut components: Vec<v8::Local<v8::Value>> = Vec::with_capacity(compiled.len());
    for component in compiled {
        let Some(text) = v8_string(scope, &component.text) else { return };
        let mut entry: Vec<v8::Local<v8::Value>> = vec![text.into(), component.regexp.regexp().into()];
        for name in &component.names {
            let Some(name) = v8_string(scope, name) else { return };
            entry.push(name.into());
        }
        components.push(v8::Array::new_with_elements(scope, &entry).into());
    }
    let components = v8::Array::new_with_elements(scope, &components);
    set_private_value(scope, args.this(), COMPONENTS_SLOT, components.into());
    set_private_value(scope, args.this(), HAS_REGEXP_SLOT, custom.into());
    rv.set(args.this().into());
}

fn stored_component<'s>(scope: &mut v8::PinScope<'s, '_>, pattern: v8::Local<'s, v8::Object>, component: usize) -> Option<v8::Local<'s, v8::Array>> {
    let components = get_private_value(scope, pattern, COMPONENTS_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())?;
    components.get_index(scope, component as u32).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
}

fn component_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let name = args.data().to_rust_string_lossy(scope);
    let Some(component) = COMPONENTS.iter().position(|component| *component == name) else { return };
    if let Some(text) = stored_component(scope, args.this(), component).and_then(|entry| entry.get_index(scope, TEXT_INDEX)) { rv.set(text); }
}

fn has_regexp_groups_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(value) = get_private_value(scope, args.this(), HAS_REGEXP_SLOT) { rv.set(value); }
}

/// 待匹配的地址各部分；地址或字典不合法时返回 `None`，即不匹配。
fn input_components(input: Input, base: Option<&str>) -> Option<[String; 8]> {
    let text = match input {
        Input::Text(text) => text,
        Input::Init(init) => {
            let [protocol, username, password, hostname, port, pathname, search, hash] = resolve_init(init, false).ok()?.map(Option::unwrap_or_default);
            let protocol = canonical::protocol(&protocol).ok()?;
            let special = protocol.is_empty() || canonical::special_default_port(&protocol).is_some();
            return Some([
                canonical::username(&username).ok()?,
                canonical::password(&password).ok()?,
                canonical::hostname(&hostname).ok()?,
                canonical::port(&port, &protocol).ok()?,
                if special { canonical::pathname(&pathname) } else { canonical::opaque_pathname(&pathname) }.ok()?,
                canonical::search(&search).ok()?,
                canonical::hash(&hash).ok()?,
            ])
            .map(|[username, password, hostname, port, pathname, search, hash]| [protocol, username, password, hostname, port, pathname, search, hash]);
        }
    };
    let url = match base {
        Some(base) => url::Url::parse(base).ok()?.join(&text).ok()?,
        None => url::Url::parse(&text).ok()?,
    };
    let port = url.port().map(|port| port.to_string()).unwrap_or_default();
    Some([url.scheme(), url.username(), url.password().unwrap_or_default(), url.host_str().unwrap_or_default(), &port, url.path(), url.query().unwrap_or_default(), url.fragment().unwrap_or_default()].map(str::to_owned))
}

/// 匹配结果：各部分的输入文字，以及依次对应捕获组的值。
type Match = Vec<(String, Vec<Option<String>>)>;

/// 读取参数并匹配。外层 `None` 表示已抛出异常，内层 `None` 表示不匹配。
fn run_match<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, inputs: &mut Vec<v8::Local<'s, v8::Value>>) -> Option<Option<Match>> {
    let input = read_input(scope, args.get(0))?;
    let base = if args.length() > 1 && !args.get(1).is_undefined() { Some(read_text(scope, args.get(1))?) } else { None };
    if let (Input::Init(_), Some(base)) = (&input, &base) {
        reject_base(scope, base);
        return None;
    }
    inputs.push(input_value(scope, &input)?);
    if let Some(base) = &base { inputs.push(v8_string(scope, base)?.into()); }
    let Some(components) = input_components(input, base.as_deref()) else { return Some(None) };
    let mut matched = Vec::with_capacity(components.len());
    for (index, text) in components.into_iter().enumerate() {
        let entry = stored_component(scope, args.this(), index)?;
        let regexp = entry.get_index(scope, REGEXP_INDEX).and_then(|value| v8::Local::<v8::RegExp>::try_from(value).ok())?;
        let regexp = NativeRegExp::from_regexp(scope, regexp);
        let subject = v8_string(scope, &text)?;
        let Some(groups) = regexp.captures(scope, subject, entry.length() - NAMES_INDEX) else { return Some(None) };
        matched.push((text, groups));
    }
    Some(Some(matched))
}

/// `inputs` 里的元素：字符串原样，字典重新生成一个只含已给成员的对象。
fn input_value<'s>(scope: &mut v8::PinScope<'s, '_>, input: &Input) -> Option<v8::Local<'s, v8::Value>> {
    let init = match input {
        Input::Text(text) => return v8_string(scope, text).map(Into::into),
        Input::Init(init) => init,
    };
    let object = v8::Object::new(scope);
    for (name, value) in [("baseURL", &init.base_url), ("hash", &init.hash), ("hostname", &init.hostname), ("password", &init.password), ("pathname", &init.pathname), ("port", &init.port), ("protocol", &init.protocol), ("search", &init.search), ("username", &init.username)] {
        let Some(value) = value else { continue };
        let value = v8_string(scope, value)?;
        object.create_data_property(scope, v8str(scope, name).into(), value.into())?;
    }
    Some(object.into())
}

fn test_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(matched) = run_match(scope, &args, &mut Vec::new()) { rv.set_bool(matched.is_some()); }
}

fn exec_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let mut inputs = Vec::new();
    let Some(matched) = run_match(scope, &args, &mut inputs) else { return };
    let Some(matched) = matched else { return rv.set_null() };
    let inputs = v8::Array::new_with_elements(scope, &inputs);
    let result = v8::Object::new(scope);
    // 结果字典的成员按字典序排列。
    for name in ["hash", "hostname", "inputs", "password", "pathname", "port", "protocol", "search", "username"] {
        let value = match COMPONENTS.iter().position(|component| *component == name) {
            None => inputs.into(),
            Some(component) => match component_result(scope, args.this(), component, &matched[component]) {
                Some(value) => value,
                None => return,
            },
        };
        let _ = result.create_data_property(scope, v8str(scope, name).into(), value);
    }
    rv.set(result.into());
}

fn component_result<'s>(scope: &mut v8::PinScope<'s, '_>, pattern: v8::Local<'s, v8::Object>, component: usize, (input, values): &(String, Vec<Option<String>>)) -> Option<v8::Local<'s, v8::Value>> {
    let entry = stored_component(scope, pattern, component)?;
    let groups = v8::Object::new(scope);
    for (index, value) in values.iter().enumerate() {
        let name = entry.get_index(scope, NAMES_INDEX + index as u32).and_then(|name| v8::Local::<v8::Name>::try_from(name).ok())?;
        let value = match value {
            Some(value) => v8_string(scope, value)?.into(),
            None => v8::undefined(scope).into(),
        };
        groups.create_data_property(scope, name, value)?;
    }
    let result = v8::Object::new(scope);
    result.create_data_property(scope, v8str(scope, "groups").into(), groups.into())?;
    let input = v8_string(scope, input)?;
    result.create_data_property(scope, v8str(scope, "input").into(), input.into())?;
    Some(result.into())
}
