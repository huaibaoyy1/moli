//! URLPattern 的模式语法：分词、解析成片段、生成正则与规范化后的模式文字。
//!
//! 算法按 URL Pattern 标准；报错文字与下标（UTF-8 字节）取自 Chrome 156。

use std::collections::HashMap;

/// 模式里出现的非 ASCII 字符能否作组名：`(首字符, 后续字符)`；由调用方用 V8 的 Unicode 数据查好。
#[derive(Default)]
pub(super) struct NameChars(pub(super) HashMap<char, (bool, bool)>);

impl NameChars {
    fn allows(&self, character: char, first: bool) -> bool {
        match character {
            '$' | '_' => true,
            _ if character.is_ascii() => character.is_ascii_alphabetic() || (!first && character.is_ascii_digit()),
            _ => self.0.get(&character).is_some_and(|(start, part)| if first { *start } else { *part }),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenKind { Open, Close, Regexp, Name, Char, EscapedChar, OtherModifier, Asterisk, End, InvalidChar }

impl TokenKind {
    fn label(self) -> &'static str {
        match self {
            Self::Open => "'{'",
            Self::Close => "'}'",
            Self::Regexp => "regex group",
            Self::Name => "named group",
            Self::Char => "character",
            Self::EscapedChar => "escaped character",
            Self::OtherModifier => "modifier",
            Self::Asterisk => "asterisk",
            Self::End => "end of pattern",
            Self::InvalidChar => "invalid character",
        }
    }
}

#[derive(Clone)]
struct Token<'a> {
    kind: TokenKind,
    index: usize,
    value: &'a str,
}

fn char_at(input: &str, index: usize) -> Option<char> { input[index..].chars().next() }

/// `lenient` 用于拆分构造字符串：出错的位置记为 `InvalidChar`，不报错。
fn tokenize<'a>(input: &'a str, lenient: bool, names: &NameChars) -> Result<Vec<Token<'a>>, String> {
    let mut tokens = Vec::new();
    let mut index = 0;
    while let Some(character) = char_at(input, index) {
        let after = index + character.len_utf8();
        let token = match character {
            '*' => Ok((TokenKind::Asterisk, after, index..after)),
            '+' | '?' => Ok((TokenKind::OtherModifier, after, index..after)),
            '{' => Ok((TokenKind::Open, after, index..after)),
            '}' => Ok((TokenKind::Close, after, index..after)),
            '\\' => match char_at(input, after) {
                Some(escaped) => Ok((TokenKind::EscapedChar, after + escaped.len_utf8(), after..after + escaped.len_utf8())),
                None => Err(format!("Trailing escape character at index {index}.")),
            },
            ':' => {
                let mut end = after;
                while let Some(next) = char_at(input, end).filter(|next| names.allows(*next, end == after)) { end += next.len_utf8(); }
                if end == after { Err(format!("Missing parameter name at index {index}.")) } else { Ok((TokenKind::Name, end, after..end)) }
            }
            '(' => scan_regexp(input, after).map(|end| (TokenKind::Regexp, end, after..end - 1)),
            _ => Ok((TokenKind::Char, after, index..after)),
        };
        let (kind, next, value) = match token {
            Ok(token) => token,
            Err(_) if lenient => (TokenKind::InvalidChar, after, index..after),
            Err(error) => return Err(error),
        };
        tokens.push(Token { kind, index, value: &input[value] });
        index = next;
    }
    tokens.push(Token { kind: TokenKind::End, index, value: "" });
    Ok(tokens)
}

/// `start` 是 `(` 之后的位置；返回配对的 `)` 之后的位置。
fn scan_regexp(input: &str, start: usize) -> Result<usize, String> {
    let ascii = |character: char, index: usize| if character.is_ascii() { Ok(()) } else { Err(format!("Invalid non-ASCII character 0x{:02x} at index {index}.", character as u32)) };
    let mut depth = 1;
    let mut index = start;
    while let Some(character) = char_at(input, index) {
        ascii(character, index)?;
        // Chrome 这条文字没有句号。
        if index == start && character == '?' { return Err(format!("Regex cannot start with '?' at index {index}")); }
        match character {
            '\\' => {
                let Some(escaped) = char_at(input, index + 1) else { return Err(format!("Trailing escape character at index {index}.")) };
                ascii(escaped, index + 1)?;
                index += 1;
            }
            ')' => {
                depth -= 1;
                if depth == 0 { break; }
            }
            '(' => {
                depth += 1;
                match char_at(input, index + 1) {
                    Some('?') => {}
                    Some(_) => return Err(format!("Unnamed capturing groups are not allowed at index {}.", index + 1)),
                    None => return Err(format!("Unbalanced regex at index {index}.")),
                }
            }
            _ => {}
        }
        index += 1;
    }
    if depth != 0 { return Err(format!("Unbalanced regex at index {}.", start - 1)); }
    if index == start { return Err(format!("Missing regex at index {}.", start - 1)); }
    Ok(index + 1)
}

/// 某一部分使用的分隔符与默认前缀；空串表示没有。
#[derive(Clone, Copy)]
pub(super) struct Options {
    pub(super) delimiter: &'static str,
    pub(super) prefix: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PartKind { Fixed, Regexp, SegmentWildcard, FullWildcard }

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Modifier { None, Optional, ZeroOrMore, OneOrMore }

impl Modifier {
    fn text(self) -> &'static str {
        match self { Self::None => "", Self::Optional => "?", Self::ZeroOrMore => "*", Self::OneOrMore => "+" }
    }
}

pub(super) struct Part {
    pub(super) kind: PartKind,
    /// 固定文字，或自定义正则的源码。
    pub(super) value: String,
    modifier: Modifier,
    name: String,
    prefix: String,
    suffix: String,
}

struct Parser<'a, 'e> {
    tokens: Vec<Token<'a>>,
    index: usize,
    parts: Vec<Part>,
    pending: String,
    next_number: usize,
    options: Options,
    segment_wildcard: String,
    encode: &'e dyn Fn(&str) -> Result<String, String>,
}

/// 把模式解析成片段；固定文字经 `encode` 规范化。
pub(super) fn parse(input: &str, options: Options, names: &NameChars, encode: &dyn Fn(&str) -> Result<String, String>) -> Result<Vec<Part>, String> {
    let mut parser = Parser { tokens: tokenize(input, false, names)?, index: 0, parts: Vec::new(), pending: String::new(), next_number: 0, options, segment_wildcard: segment_wildcard(options), encode };
    while parser.index < parser.tokens.len() {
        let character = parser.take(TokenKind::Char);
        let name = parser.take(TokenKind::Name);
        let matcher = parser.take_matcher(name.is_some());
        if name.is_some() || matcher.is_some() {
            let mut prefix = character.map(|token| token.value).unwrap_or_default();
            if !prefix.is_empty() && prefix != options.prefix {
                parser.pending.push_str(prefix);
                prefix = "";
            }
            parser.flush()?;
            let modifier = parser.take_modifier();
            parser.add(prefix, name, matcher, "", modifier)?;
            continue;
        }
        if let Some(fixed) = character.or_else(|| parser.take(TokenKind::EscapedChar)) {
            parser.pending.push_str(fixed.value);
            continue;
        }
        if parser.take(TokenKind::Open).is_some() {
            let prefix = parser.take_text();
            let name = parser.take(TokenKind::Name);
            let matcher = parser.take_matcher(name.is_some());
            let suffix = parser.take_text();
            parser.require(TokenKind::Close)?;
            let modifier = parser.take_modifier();
            parser.add(&prefix, name, matcher, &suffix, modifier)?;
            continue;
        }
        parser.flush()?;
        parser.require(TokenKind::End)?;
    }
    Ok(parser.parts)
}

impl<'a> Parser<'a, '_> {
    fn take(&mut self, kind: TokenKind) -> Option<Token<'a>> {
        let token = self.tokens.get(self.index).filter(|token| token.kind == kind)?.clone();
        self.index += 1;
        Some(token)
    }

    /// 正则或通配符；组名后面的 `*` 是修饰符，不算通配符。
    fn take_matcher(&mut self, named: bool) -> Option<Token<'a>> {
        self.take(TokenKind::Regexp).or_else(|| if named { None } else { self.take(TokenKind::Asterisk) })
    }

    fn take_modifier(&mut self) -> Modifier {
        match self.take(TokenKind::OtherModifier).or_else(|| self.take(TokenKind::Asterisk)).map(|token| token.value) {
            Some("?") => Modifier::Optional,
            Some("*") => Modifier::ZeroOrMore,
            Some("+") => Modifier::OneOrMore,
            _ => Modifier::None,
        }
    }

    fn take_text(&mut self) -> String {
        let mut text = String::new();
        while let Some(token) = self.take(TokenKind::Char).or_else(|| self.take(TokenKind::EscapedChar)) { text.push_str(token.value); }
        text
    }

    fn require(&mut self, kind: TokenKind) -> Result<(), String> {
        if self.take(kind).is_some() { return Ok(()); }
        let Some(token) = self.tokens.get(self.index) else { return Err("An unexpected error has occurred.".to_owned()) };
        Err(format!("Unexpected {} '{}' at index {}, expected {}.", token.kind.label(), token.value, token.index, kind.label()))
    }

    fn flush(&mut self) -> Result<(), String> {
        let pending = std::mem::take(&mut self.pending);
        if !pending.is_empty() { self.push_fixed(&pending, Modifier::None)?; }
        Ok(())
    }

    fn push_fixed(&mut self, value: &str, modifier: Modifier) -> Result<(), String> {
        let value = (self.encode)(value)?;
        self.parts.push(Part { kind: PartKind::Fixed, value, modifier, name: String::new(), prefix: String::new(), suffix: String::new() });
        Ok(())
    }

    fn add(&mut self, prefix: &str, name: Option<Token<'a>>, matcher: Option<Token<'a>>, suffix: &str, modifier: Modifier) -> Result<(), String> {
        if name.is_none() && matcher.is_none() {
            if modifier == Modifier::None {
                self.pending.push_str(prefix);
                return Ok(());
            }
            self.flush()?;
            return if prefix.is_empty() { Ok(()) } else { self.push_fixed(prefix, modifier) };
        }
        self.flush()?;
        let source = match &matcher {
            None => self.segment_wildcard.as_str(),
            Some(token) if token.kind == TokenKind::Asterisk => ".*",
            Some(token) => token.value,
        };
        let (kind, value) = if source == self.segment_wildcard { (PartKind::SegmentWildcard, String::new()) } else if source == ".*" { (PartKind::FullWildcard, String::new()) } else { (PartKind::Regexp, source.to_owned()) };
        let name = match name {
            Some(token) => token.value.to_owned(),
            None => {
                self.next_number += 1;
                (self.next_number - 1).to_string()
            }
        };
        if self.parts.iter().any(|part| part.name == name) {
            let index = self.tokens.get(self.index).map_or(0, |token| token.index);
            return Err(format!("Duplicate group name '{name}' at index {index}."));
        }
        let (prefix, suffix) = ((self.encode)(prefix)?, (self.encode)(suffix)?);
        self.parts.push(Part { kind, value, modifier, name, prefix, suffix });
        Ok(())
    }
}

fn escape(input: &str, special: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for character in input.chars() {
        if special.contains(character) { output.push('\\'); }
        output.push(character);
    }
    output
}

fn escape_regexp(input: &str) -> String { escape(input, r".+*?^${}()[]|/\") }

/// 把普通文字转成只匹配它自己的模式。
pub(super) fn escape_pattern(input: &str) -> String { escape(input, r"+*?:{}()\") }

fn segment_wildcard(options: Options) -> String { format!("[^{}]+?", escape_regexp(options.delimiter)) }

/// 生成匹配整段输入的正则源码，以及各捕获组依次对应的名字。
pub(super) fn regexp_source(parts: &[Part], options: Options) -> (String, Vec<String>) {
    let mut source = String::from("^");
    let mut names = Vec::new();
    for part in parts {
        let modifier = part.modifier.text();
        if part.kind == PartKind::Fixed {
            let value = escape_regexp(&part.value);
            source += &if part.modifier == Modifier::None { value } else { format!("(?:{value}){modifier}") };
            continue;
        }
        names.push(part.name.clone());
        let value = match part.kind {
            PartKind::SegmentWildcard => segment_wildcard(options),
            PartKind::FullWildcard => ".*".to_owned(),
            _ => part.value.clone(),
        };
        let once = matches!(part.modifier, Modifier::None | Modifier::Optional);
        let (prefix, suffix) = (escape_regexp(&part.prefix), escape_regexp(&part.suffix));
        source += &if prefix.is_empty() && suffix.is_empty() {
            if once { format!("({value}){modifier}") } else { format!("((?:{value}){modifier})") }
        } else if once {
            format!("(?:{prefix}({value}){suffix}){modifier}")
        } else {
            let optional = if part.modifier == Modifier::ZeroOrMore { "?" } else { "" };
            format!("(?:{prefix}((?:{value})(?:{suffix}{prefix}(?:{value}))*){suffix}){optional}")
        };
    }
    source.push('$');
    (source, names)
}

/// 生成规范化后的模式文字，即各属性读到的值。
pub(super) fn pattern_text(parts: &[Part], options: Options) -> String {
    // 这里的文字都已规范化为 ASCII，不需要 Unicode 数据。
    let names = NameChars::default();
    let continues_name = |text: &str| text.chars().next().is_some_and(|character| names.allows(character, false));
    let numbered = |part: &Part| part.name.starts_with(|character: char| character.is_ascii_digit());
    let mut output = String::new();
    for (index, part) in parts.iter().enumerate() {
        let previous = index.checked_sub(1).map(|index| &parts[index]);
        let modifier = part.modifier.text();
        if part.kind == PartKind::Fixed {
            let value = escape_pattern(&part.value);
            output += &if part.modifier == Modifier::None { value } else { format!("{{{value}}}{modifier}") };
            continue;
        }
        let named = !numbered(part);
        let mut grouped = !part.suffix.is_empty() || (!part.prefix.is_empty() && part.prefix != options.prefix);
        if !grouped && named && part.kind == PartKind::SegmentWildcard && part.modifier == Modifier::None
            && let Some(next) = parts.get(index + 1).filter(|next| next.prefix.is_empty() && next.suffix.is_empty())
        {
            grouped = if next.kind == PartKind::Fixed { continues_name(&next.value) } else { numbered(next) };
        }
        if !grouped && part.prefix.is_empty() && !options.prefix.is_empty() {
            grouped = previous.is_some_and(|previous| previous.kind == PartKind::Fixed && previous.value.ends_with(options.prefix));
        }
        if grouped { output.push('{'); }
        output += &escape_pattern(&part.prefix);
        if named {
            output.push(':');
            output += &part.name;
        }
        match part.kind {
            PartKind::Regexp => output += &format!("({})", part.value),
            PartKind::SegmentWildcard if !named => output += &format!("({})", segment_wildcard(options)),
            PartKind::FullWildcard => {
                let bare = !named && (grouped || !part.prefix.is_empty() || previous.is_none_or(|previous| previous.kind == PartKind::Fixed || previous.modifier != Modifier::None));
                output += if bare { "*" } else { "(.*)" };
            }
            _ => {}
        }
        if part.kind == PartKind::SegmentWildcard && named && continues_name(&part.suffix) { output.push('\\'); }
        output += &escape_pattern(&part.suffix);
        if grouped { output.push('}'); }
        output += modifier;
    }
    output
}

/// 构造字符串拆出的各部分；下标与 [`super::COMPONENTS`] 一致。
pub(super) type Pieces = [Option<String>; 8];

const PROTOCOL: usize = 0;
const USERNAME: usize = 1;
const PASSWORD: usize = 2;
const HOSTNAME: usize = 3;
const PORT: usize = 4;
const PATHNAME: usize = 5;
const SEARCH: usize = 6;
const HASH: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq)]
enum State { Init, Authority, Done, Piece(usize) }

struct Splitter<'a> {
    input: &'a str,
    tokens: Vec<Token<'a>>,
    pieces: Pieces,
    start: usize,
    index: usize,
    /// 本轮结束后前进的记号数；切换状态后为 0。
    step: usize,
    special: bool,
    state: State,
}

/// 把 `https://*.example.com/:id` 这样的构造字符串拆成各部分；`is_special` 判断协议模式能否匹配特殊协议。
pub(super) fn split(input: &str, names: &NameChars, is_special: &mut dyn FnMut(&str) -> Result<bool, String>) -> Result<Pieces, String> {
    let mut splitter = Splitter { input, tokens: tokenize(input, true, names)?, pieces: Pieces::default(), start: 0, index: 0, step: 1, special: false, state: State::Init };
    let mut depth = 0usize;
    let mut brackets = 0i32;
    while splitter.index < splitter.tokens.len() {
        splitter.step = 1;
        match splitter.tokens[splitter.index].kind {
            TokenKind::End => {
                match splitter.state {
                    State::Init => {
                        splitter.rewind();
                        if splitter.is('#') { splitter.enter(State::Piece(HASH), 1); } else if splitter.is_search() { splitter.enter(State::Piece(SEARCH), 1); } else { splitter.enter(State::Piece(PATHNAME), 0); }
                    }
                    State::Authority => splitter.rewind_into(HOSTNAME),
                    _ => {
                        splitter.enter(State::Done, 0);
                        break;
                    }
                }
                splitter.index += splitter.step;
                continue;
            }
            TokenKind::Open => {
                depth += 1;
                splitter.index += 1;
                continue;
            }
            TokenKind::Close if depth > 0 => depth -= 1,
            _ if depth > 0 => {
                splitter.index += 1;
                continue;
            }
            _ => {}
        }
        match splitter.state {
            State::Init => if splitter.is(':') { splitter.rewind_into(PROTOCOL); },
            State::Piece(PROTOCOL) => if splitter.is(':') {
                splitter.special = is_special(splitter.piece())?;
                if splitter.is_at(splitter.index + 1, '/') && splitter.is_at(splitter.index + 2, '/') { splitter.enter(State::Authority, 3); } else if splitter.special { splitter.enter(State::Authority, 1); } else { splitter.enter(State::Piece(PATHNAME), 1); }
            },
            State::Authority => if splitter.is('@') { splitter.rewind_into(USERNAME); } else if splitter.is('/') || splitter.is_search() || splitter.is('#') { splitter.rewind_into(HOSTNAME); },
            State::Piece(USERNAME) => if splitter.is(':') { splitter.enter(State::Piece(PASSWORD), 1); } else if splitter.is('@') { splitter.enter(State::Piece(HOSTNAME), 1); },
            State::Piece(PASSWORD) => if splitter.is('@') { splitter.enter(State::Piece(HOSTNAME), 1); },
            State::Piece(HOSTNAME) => if splitter.is('[') { brackets += 1; } else if splitter.is(']') { brackets -= 1; } else if splitter.is(':') && brackets == 0 { splitter.enter(State::Piece(PORT), 1); } else { splitter.enter_tail(); },
            State::Piece(PORT) => splitter.enter_tail(),
            State::Piece(PATHNAME) => if splitter.is_search() { splitter.enter(State::Piece(SEARCH), 1); } else if splitter.is('#') { splitter.enter(State::Piece(HASH), 1); },
            State::Piece(SEARCH) => if splitter.is('#') { splitter.enter(State::Piece(HASH), 1); },
            State::Piece(_) | State::Done => {}
        }
        splitter.index += splitter.step;
    }
    // 写了主机却没写端口时，端口就是空，不是任意。
    if splitter.pieces[HOSTNAME].is_some() && splitter.pieces[PORT].is_none() { splitter.pieces[PORT] = Some(String::new()); }
    Ok(splitter.pieces)
}

impl<'a> Splitter<'a> {
    /// 第 `index` 个记号是不是没有模式含义的字符 `character`。
    fn is_at(&self, index: usize, character: char) -> bool {
        self.tokens.get(index).is_some_and(|token| matches!(token.kind, TokenKind::Char | TokenKind::EscapedChar | TokenKind::InvalidChar) && token.value.chars().eq([character]))
    }

    fn is(&self, character: char) -> bool { self.is_at(self.index, character) }

    /// `?` 紧跟组名、正则、分组或通配符时是修饰符，否则是查询串的开头。
    fn is_search(&self) -> bool {
        if self.is('?') { return true; }
        if self.tokens[self.index].value != "?" { return false; }
        self.index.checked_sub(1).is_none_or(|previous| !matches!(self.tokens[previous].kind, TokenKind::Name | TokenKind::Regexp | TokenKind::Close | TokenKind::Asterisk))
    }

    fn piece(&self) -> &'a str { &self.input[self.tokens[self.start].index..self.tokens[self.index].index] }

    fn rewind(&mut self) {
        self.index = self.start;
        self.step = 0;
    }

    fn rewind_into(&mut self, piece: usize) {
        self.rewind();
        self.state = State::Piece(piece);
    }

    fn enter_tail(&mut self) {
        if self.is('/') { self.enter(State::Piece(PATHNAME), 0); } else if self.is_search() { self.enter(State::Piece(SEARCH), 1); } else if self.is('#') { self.enter(State::Piece(HASH), 1); }
    }

    /// 结束当前部分并进入 `state`，跳过 `skip` 个记号；中间略过的部分按标准补成空或 `/`。
    fn enter(&mut self, state: State, skip: usize) {
        if let State::Piece(piece) = self.state { self.pieces[piece] = Some(self.piece().to_owned()); }
        if let State::Piece(next) = state && self.state != State::Init {
            let current = match self.state { State::Piece(piece) => piece, _ => PROTOCOL };
            if current < HOSTNAME && next > HOSTNAME && self.pieces[HOSTNAME].is_none() { self.pieces[HOSTNAME] = Some(String::new()); }
            if current < PATHNAME && next > PATHNAME && self.pieces[PATHNAME].is_none() { self.pieces[PATHNAME] = Some(if self.special { "/" } else { "" }.to_owned()); }
            if current < SEARCH && next == HASH && self.pieces[SEARCH].is_none() { self.pieces[SEARCH] = Some(String::new()); }
        }
        self.state = state;
        self.index += skip;
        self.start = self.index;
        self.step = 0;
    }
}
