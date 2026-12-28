use super::*;

/// 每行一例：`表达式<TAB>Chrome 156 抛出的“名字: 正文”`。期望值由真实 Chrome 156 执行得出，不要按 Moli 的输出改。
const CASES: &str = include_str!("error_text_chrome156.txt");

/// 网页能触发的报错文字必须与 Chrome 逐字一致，自造文字会暴露引擎身份。
#[test]
fn page_visible_error_text_matches_chrome() {
    let mut vm = new_parsed_test_vm("https://error-text.test/", "<!doctype html><body></body>");
    let mut failures = Vec::new();
    for case in CASES.lines().filter(|line| !line.is_empty()) {
        let (expression, expected) = case.split_once('\t').expect("用例应为“表达式<TAB>期望”");
        let source = serde_json::to_string(&format!("return ({expression})")).expect("表达式应可序列化");
        let actual = vm
            .eval(&format!("(() => {{ try {{ new Function({source})(); return '未抛错'; }} catch (error) {{ return error.name + ': ' + error.message; }} }})()"))
            .unwrap_or_else(|error| format!("执行失败：{error}"));
        if actual != expected {
            failures.push(format!("{expression}\n  Chrome {expected}\n  Moli   {actual}"));
        }
    }
    assert!(failures.is_empty(), "{} 条报错文字与 Chrome 不同：\n{}", failures.len(), failures.join("\n"));
}

/// 存储按普通键对待任何名字，包括引擎内部用过的名字。
#[test]
fn storage_has_no_reserved_names() {
    let mut vm = new_storage_test_vm("https://storage-names.test/");
    let result = vm
        .eval("localStorage['__lmStorageKind'] = 'a'; localStorage.setItem('__moliStorageOwnerChildHandle', 'b'); [localStorage.length, localStorage['__lmStorageKind'], localStorage.getItem('__lmStorageKind'), Object.keys(localStorage).sort().join(), delete localStorage['__lmStorageKind'], localStorage.length].join('|')")
        .expect("存储读写应可执行");
    assert_eq!(result, "2|a|a|__lmStorageKind,__moliStorageOwnerChildHandle|true|1");
}
