use super::*;

/// 每行一例：`函数体<TAB>JSON 字符串`，后者是真实 Chrome 156 执行得到的 `ok 返回值` 或 `名字: 正文`，不要按 Moli 的输出改。
const CASES: &str = include_str!("url_pattern_chrome156.txt");

const HELPERS: &str = r#"
globalThis.KEYS = ['protocol', 'username', 'password', 'hostname', 'port', 'pathname', 'search', 'hash'];
globalThis.P = (...a) => { const p = new URLPattern(...a); return KEYS.map(k => '<' + p[k] + '>').join('') + p.hasRegExpGroups; };
globalThis.Q = (...a) => { const p = new URLPattern(...a); return KEYS.map(k => p[k]).join(' ') + ' ' + p.hasRegExpGroups; };
globalThis.X = (p, ...a) => JSON.stringify(p.exec(...a));
globalThis.s = v => v === undefined ? 'U' : typeof v === 'object' && v ? '{' + Object.keys(v).map(k => k + ':' + s(v[k])).join() + '}' : String(v);
"#;

#[test]
fn url_pattern_parsing_matching_and_errors_match_chrome() {
    let mut vm = new_parsed_test_vm("https://url-pattern.test/", "<!doctype html><body></body>");
    vm.exec(HELPERS, None).expect("辅助函数应可定义");
    let mut failures = Vec::new();
    for case in CASES.lines().filter(|line| !line.is_empty()) {
        let (body, expected) = case.split_once('\t').expect("用例应为“函数体<TAB>期望”");
        let expected = serde_json::from_str::<String>(expected).expect("期望值应是 JSON 字符串");
        let source = serde_json::to_string(body).expect("函数体应可序列化");
        let actual = vm
            .eval(&format!("(() => {{ try {{ return 'ok ' + new Function({source})(); }} catch (error) {{ return error.name + ': ' + error.message; }} }})()"))
            .unwrap_or_else(|error| format!("执行失败：{error}"));
        if actual != expected {
            failures.push(format!("{body}\n  Chrome {expected}\n  Moli   {actual}"));
        }
    }
    assert!(failures.is_empty(), "{} 条 URLPattern 结果与 Chrome 不同：\n{}", failures.len(), failures.join("\n"));
}
