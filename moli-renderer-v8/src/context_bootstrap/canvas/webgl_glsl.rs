//! 着色器源码的轻量检查与声明提取，供 WebGL 的编译状态、日志和活动变量查询使用。
//!
//! shortcut: 只识别一定出错的源码（空、版本不符、括号不配对、没有语句、缺 main、片段着色器缺浮点精度），
//! 类型错误和未声明标识符仍按编译成功处理；页面依赖这类报错时再换成完整的 GLSL 前端。
use serde::{Deserialize, Serialize};

/// 一个活动变量；`size` 为数组长度，非数组为 1。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Variable {
    pub(super) name: String,
    pub(super) kind: u32,
    pub(super) size: u32,
}

/// 从源码提取的接口：活动 attribute、活动 uniform 与 uniform 块名。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Interface {
    pub(super) attributes: Vec<Variable>,
    pub(super) uniforms: Vec<Variable>,
    pub(super) blocks: Vec<String>,
}

#[derive(Clone, Debug)]
struct Token<'a> {
    text: &'a str,
    line: usize,
}

/// 编译检查；`vertex` 区分着色器阶段，`webgl2` 决定是否接受 `#version 300 es`。
/// 返回接口信息，失败时返回与 ANGLE 相同格式的日志。
pub(super) fn compile(source: &str, vertex: bool, webgl2: bool) -> Result<Interface, String> {
    let clean = strip_comments(source);
    let version = clean.trim_start().strip_prefix("#version").map(|rest| rest.split_whitespace().next().unwrap_or_default().to_owned());
    if !webgl2 && version.as_deref() == Some("300") {
        return Err("ERROR: 0:1: '' : unsupported shader version 300\nERROR: 0:?: '' : syntax error\n".to_owned());
    }
    let tokens = tokenize(&clean);
    let Some(first) = tokens.first() else {
        return Err("ERROR: 1:1: '' : syntax error\n".to_owned());
    };
    if !tokens.iter().any(|token| matches!(token.text, ";" | "{")) {
        return Err(format!("ERROR: 0:{}: '{}' : syntax error\n", first.line, first.text));
    }
    let mut open = Vec::new();
    for token in &tokens {
        match token.text {
            "{" | "(" | "[" => open.push(token.text),
            "}" | ")" | "]" => {
                let expected = match token.text { "}" => "{", ")" => "(", _ => "[" };
                if open.pop() != Some(expected) {
                    return Err(format!("ERROR: 0:{}: '{}' : syntax error\n", token.line, token.text));
                }
            }
            _ => {}
        }
    }
    if !open.is_empty() {
        return Err(format!("ERROR: 0:{}: '' : syntax error\n", tokens.last().map_or(1, |token| token.line)));
    }
    let has_main = tokens.windows(2).any(|pair| pair[0].text == "main" && pair[1].text == "(");
    if !has_main && !clean.contains("#define") {
        return Err("ERROR: -1:-1: '' : Missing main()\n".to_owned());
    }
    if !vertex && !clean.contains("precision") && let Some(line) = unqualified_float(&tokens) {
        return Err(format!("ERROR: 0:{line}: '' : No precision specified for (float)\n"));
    }
    Ok(interface(&clean, &tokens, vertex, version.as_deref() == Some("300")))
}

/// 去掉注释并保留换行，使后续行号与源码一致。
fn strip_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '/' && chars.peek() == Some(&'/') {
            for next in chars.by_ref() {
                if next == '\n' { out.push('\n'); break; }
            }
        } else if ch == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut previous = ' ';
            for next in chars.by_ref() {
                if next == '\n' { out.push('\n'); }
                if previous == '*' && next == '/' { break; }
                previous = next;
            }
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

/// 拆分标识符、数字与单字符符号；预处理行不产生记号。
fn tokenize(source: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut continued = false;
    for (index, line) in source.split('\n').enumerate() {
        let directive = continued || line.trim_start().starts_with('#');
        continued = directive && line.trim_end().ends_with('\\');
        if directive { continue; }
        let word = |ch: char| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.';
        let mut rest = line;
        while let Some(ch) = rest.chars().next() {
            let end = if word(ch) { rest.find(|ch| !word(ch)).unwrap_or(rest.len()) } else { ch.len_utf8() };
            if !ch.is_whitespace() { tokens.push(Token { text: &rest[..end], line: index + 1 }); }
            rest = &rest[end..];
        }
    }
    tokens
}

fn is_float_type(name: &str) -> bool {
    name == "float" || (name.starts_with("vec") && name.len() == 4) || (name.starts_with("mat") && name.len() >= 4)
}

/// 找出第一个没有精度限定的顶层浮点声明，返回行号。
fn unqualified_float(tokens: &[Token<'_>]) -> Option<usize> {
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate() {
        match token.text {
            "{" | "(" => depth += 1,
            "}" | ")" => depth = depth.saturating_sub(1),
            text if depth == 0 && is_float_type(text) && !(index > 0 && matches!(tokens[index - 1].text, "highp" | "mediump" | "lowp")) => return Some(token.line),
            _ => {}
        }
    }
    None
}

/// GLSL 类型名对应的 GL 枚举；自定义类型返回 None。
fn gl_type(name: &str) -> Option<u32> {
    Some(match name {
        "float" => 5126, "vec2" => 35664, "vec3" => 35665, "vec4" => 35666,
        "int" => 5124, "ivec2" => 35667, "ivec3" => 35668, "ivec4" => 35669,
        "bool" => 35670, "bvec2" => 35671, "bvec3" => 35672, "bvec4" => 35673,
        "uint" => 5125, "uvec2" => 36294, "uvec3" => 36295, "uvec4" => 36296,
        "mat2" | "mat2x2" => 35674, "mat3" | "mat3x3" => 35675, "mat4" | "mat4x4" => 35676,
        "mat2x3" => 35685, "mat2x4" => 35686, "mat3x2" => 35687, "mat3x4" => 35688, "mat4x2" => 35689, "mat4x3" => 35690,
        "sampler2D" => 35678, "sampler3D" => 35679, "samplerCube" => 35680, "sampler2DShadow" => 35682,
        "sampler2DArray" => 36289, "sampler2DArrayShadow" => 36292, "samplerCubeShadow" => 36293,
        "isampler2D" => 36298, "isampler3D" => 36299, "isamplerCube" => 36300, "isampler2DArray" => 36303,
        "usampler2D" => 36306, "usampler3D" => 36307, "usamplerCube" => 36308, "usampler2DArray" => 36311,
        _ => return None,
    })
}

type Field<'a> = (&'a str, &'a str, u32);

/// 解析 `类型 名字[长度], 名字` 形式的声明；限定词与 `layout(...)` 会跳过。
fn declarators<'a>(statement: &[&'a str], constant: &dyn Fn(&str) -> Option<u32>) -> Vec<Field<'a>> {
    let mut words = statement;
    if words.first() == Some(&"layout") && let Some(end) = words.iter().position(|word| *word == ")") { words = &words[end + 1..]; }
    while let Some((first, rest)) = words.split_first() {
        if !matches!(*first, "uniform" | "attribute" | "in" | "out" | "varying" | "flat" | "smooth" | "centroid" | "highp" | "mediump" | "lowp" | "const" | "invariant") { break; }
        words = rest;
    }
    let Some((kind, mut rest)) = words.split_first() else { return Vec::new(); };
    let length = |words: &[&str]| (words.first() == Some(&"[")).then(|| words.get(1).and_then(|word| word.parse().ok().or_else(|| constant(word))).unwrap_or(1));
    let outer = length(rest);
    if outer.is_some() { rest = &rest[3.min(rest.len())..]; }
    rest.split(|word| *word == ",").filter_map(|part| {
        let (name, tail) = part.split_first()?;
        Some((*kind, *name, length(tail).or(outer).unwrap_or(0)))
    }).collect()
}

/// 提取活动变量；“活动”按名字在声明之外还出现过判断。
fn interface(source: &str, tokens: &[Token<'_>], vertex: bool, es300: bool) -> Interface {
    let words = tokens.iter().map(|token| token.text).collect::<Vec<_>>();
    let constant = |name: &str| -> Option<u32> {
        source.lines().filter_map(|line| line.trim_start().strip_prefix("#define")).find_map(|rest| {
            let mut parts = rest.split_whitespace();
            (parts.next() == Some(name)).then(|| parts.next()?.parse().ok()).flatten()
        }).or_else(|| words.windows(4).find(|part| part[0] == "int" && part[1] == name && part[2] == "=").and_then(|part| part[3].parse().ok()))
    };
    let used = |name: &str| words.iter().filter(|word| word.split('.').next() == Some(name)).count() + source.lines().filter(|line| line.trim_start().starts_with('#') && line.contains(name)).count() > 1;
    let mut structs: Vec<(&str, Vec<Field<'_>>)> = Vec::new();
    let mut found = Interface::default();
    let mut uniforms: Vec<(u32, Variable)> = Vec::new();
    let mut start = 0;
    let mut index = 0;
    while index < words.len() {
        match words[index] {
            "{" => {
                let head = &words[start..index];
                let mut depth = 1;
                let mut end = index + 1;
                while end < words.len() && depth > 0 {
                    match words[end] { "{" => depth += 1, "}" => depth -= 1, _ => {} }
                    end += 1;
                }
                let body = &words[index + 1..end.saturating_sub(1).max(index + 1)];
                if let Some(position) = head.iter().position(|word| *word == "struct") {
                    let fields = body.split(|word| *word == ";").flat_map(|field| declarators(field, &constant)).collect::<Vec<_>>();
                    if let Some(name) = head.get(position + 1) { structs.push((name, fields)); }
                    index = end;
                    start = end;
                    continue;
                }
                if head.contains(&"uniform") {
                    if let Some(name) = head.last() { found.blocks.push((*name).to_owned()); }
                    // 块后面可能还有实例名，跳到分号。
                    while end < words.len() && words[end] != ";" { end += 1; }
                    end += 1;
                }
                index = end;
                start = end;
                continue;
            }
            ";" => {
                let statement = &words[start..index];
                let is_attribute = vertex && (statement.contains(&"attribute") || (es300 && statement.contains(&"in") && !statement.contains(&"(")) || (es300 && statement.first() == Some(&"layout") && statement.contains(&"in")));
                if is_attribute || statement.contains(&"uniform") {
                    for (kind, name, size) in declarators(statement, &constant) {
                        if !used(name) { continue; }
                        if is_attribute { expand(&mut found.attributes, name, kind, size, &structs); continue; }
                        let mut expanded = Vec::new();
                        expand(&mut expanded, name, kind, size, &structs);
                        let rank = uniform_rank(statement, &words, kind, size, vertex);
                        uniforms.extend(expanded.into_iter().map(|variable| (rank, variable)));
                    }
                }
                start = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    uniforms.sort_by_key(|(rank, _)| *rank);
    found.uniforms = uniforms.into_iter().map(|(_, variable)| variable).collect();
    found
}

/// 判断类型枚举是否为采样器；链接后的列表总是把采样器放在最后。
pub(super) fn is_sampler(kind: u32) -> bool {
    matches!(kind, 35678..=35682 | 36289 | 36292 | 36293 | 36298..=36311)
}

/// uniform 在列表里的次序，规则由真 Chrome 154 实测得到。
///
/// 低于 highp 的变量先按标量、向量、矩阵排列，其数组随后；接着是结构体；highp 变量保持声明顺序；采样器最后。
fn uniform_rank(statement: &[&str], words: &[&str], kind: &str, size: u32, vertex: bool) -> u32 {
    const DECLARED_ORDER: u32 = 100;
    let Some(code) = gl_type(kind) else { return DECLARED_ORDER - 1; };
    if is_sampler(code) { return DECLARED_ORDER + 1; }
    let is_bool = kind == "bool" || kind.starts_with("bvec");
    let base = if is_float_type(kind) { "float" } else { "int" };
    let precision = statement.iter().copied().find(|word| matches!(*word, "highp" | "mediump" | "lowp"))
        .or_else(|| words.windows(3).find(|part| part[0] == "precision" && part[2] == base).map(|part| part[1]))
        .unwrap_or(if vertex { "highp" } else { "mediump" });
    if !is_bool && precision == "highp" { return DECLARED_ORDER; }
    let digit = kind.chars().find(char::is_ascii_digit).and_then(|digit| digit.to_digit(10)).unwrap_or(1);
    digit + if kind.starts_with("mat") { 4 } else { 0 } + if size > 0 { 10 } else { 0 }
}

/// 把一个声明展开成 GL 可见的变量；结构体按成员展开，数组名带 `[0]`。
fn expand(target: &mut Vec<Variable>, name: &str, kind: &str, size: u32, structs: &[(&str, Vec<Field<'_>>)]) {
    if let Some(kind) = gl_type(kind) {
        let name = if size > 0 { format!("{name}[0]") } else { name.to_owned() };
        target.push(Variable { name, kind, size: size.max(1) });
        return;
    }
    let Some((_, fields)) = structs.iter().find(|(candidate, _)| *candidate == kind) else { return; };
    for element in 0..size.max(1) {
        let prefix = if size > 0 { format!("{name}[{element}]") } else { name.to_owned() };
        for (kind, field, size) in fields { expand(target, &format!("{prefix}.{field}"), kind, *size, structs); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VERTEX: &str = "attribute vec2 a;attribute vec4 unusedA;uniform mat4 m;uniform float f[3];uniform bool b;varying vec2 v;void main(){v=a*f[1];if(b)v=v.yx;gl_Position=m*vec4(a,0.,1.);}";
    const FRAGMENT: &str = "precision mediump float;varying vec2 v;uniform sampler2D s;uniform vec3 c;struct L{vec3 d;float i;};uniform L l[2];void main(){gl_FragColor=texture2D(s,v)+vec4(c+l[1].d*l[0].i,1.);}";

    /// 错误日志与真 Chrome 154 采集结果逐字一致。
    #[test]
    fn reports_the_same_logs_as_chrome() {
        for (source, log) in [
            ("bad", "ERROR: 0:1: 'bad' : syntax error\n"),
            ("", "ERROR: 1:1: '' : syntax error\n"),
            ("float a;", "ERROR: -1:-1: '' : Missing main()\n"),
            ("void main(){", "ERROR: 0:1: '' : syntax error\n"),
            ("#version 300 es\nvoid main(){}", "ERROR: 0:1: '' : unsupported shader version 300\nERROR: 0:?: '' : syntax error\n"),
        ] {
            assert_eq!(compile(source, true, false), Err(log.to_owned()), "{source}");
        }
        assert_eq!(compile("varying vec2 v;void main(){}", false, false), Err("ERROR: 0:1: '' : No precision specified for (float)\n".to_owned()));
        assert!(compile("#version 300 es\nvoid main(){}", true, true).is_ok());
        assert!(compile("#version 100\nvoid main(){}", true, false).is_ok());
    }

    /// 只列出真正用到的变量；数组带 `[0]`，结构体数组逐成员展开。
    #[test]
    fn extracts_active_variables() {
        let vertex = compile(VERTEX, true, false).unwrap();
        assert_eq!(vertex.attributes, [Variable { name: "a".into(), kind: 35664, size: 1 }]);
        let names = |list: &[Variable]| list.iter().map(|item| format!("{},{},{}", item.name, item.kind, item.size)).collect::<Vec<_>>();
        assert_eq!(names(&vertex.uniforms), ["b,35670,1", "m,35676,1", "f[0],5126,3"]);
        let fragment = compile(FRAGMENT, false, false).unwrap();
        assert_eq!(names(&fragment.uniforms), ["c,35665,1", "l[0].d,35665,1", "l[0].i,5126,1", "l[1].d,35665,1", "l[1].i,5126,1", "s,35678,1"]);
    }

    /// 列表次序与真 Chrome 154 实测一致：低精度按类型、高精度按声明、采样器最后。
    #[test]
    fn orders_uniforms_like_chrome() {
        for (vertex, declarations, expected) in [
            (true, "uniform float a[2];uniform float b;uniform float c[5];uniform vec4 f;uniform bool g[2];uniform bool h;", "h g[0] a[0] b c[0] f"),
            (false, "uniform float a[2];uniform float b;uniform float c[5];uniform float d;uniform vec4 e[2];uniform vec4 f;uniform bool g[2];uniform bool h;", "b d h f a[0] c[0] g[0] e[0]"),
            (false, "uniform lowp float la;uniform highp float ha;uniform mediump float ma;uniform lowp vec4 lv;uniform highp vec4 hv;uniform highp int hi;", "la ma lv ha hv hi"),
            (false, "struct S{float i;};uniform bool b;uniform highp mat4 m;uniform S t[2];uniform highp float f;", "b t[0].i t[1].i m f"),
        ] {
            let names = declarations.split(';').filter(|line| line.starts_with("uniform")).filter_map(|line| line.split(' ').next_back()).map(|name| name.split('[').next().unwrap_or(name)).collect::<Vec<_>>().join(";");
            let source = format!("precision mediump float;{}{declarations}void main(){{{names}}}", if vertex { "precision highp float;" } else { "" });
            let source = if vertex { source.replacen("precision mediump float;", "", 1) } else { source };
            let found = compile(&source, vertex, false).unwrap();
            assert_eq!(found.uniforms.iter().map(|item| item.name.as_str()).collect::<Vec<_>>().join(" "), expected);
        }
    }

    /// WebGL2 的 `in`、`layout`、uniform 块与 `#define` 数组长度。
    #[test]
    fn handles_es300_syntax() {
        let source = "#version 300 es\n#define N 4\nlayout(location=0) in vec4 p;\nin vec2 t; // 注释\nuniform Block { mat4 vp; } view;\nuniform vec4 k[N];\nout vec2 o;\nvoid main(){ o=t; gl_Position=view.vp*p+k[0]; }";
        let found = compile(source, true, true).unwrap();
        assert_eq!(found.attributes.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["p", "t"]);
        assert_eq!(found.blocks, ["Block"]);
        assert_eq!(found.uniforms, [Variable { name: "k[0]".into(), kind: 35666, size: 4 }]);
    }
}
