use super::*;

/// 由 `observable.js` 在 Chrome 156 里运行得到。
const EXPECTED: &str = include_str!("observable_chrome156.txt");
const PROBE: &str = include_str!("observable.js");

/// `Observable` 的订阅、清理次序、各操作符、来源转换与报错必须与 Chrome 一致。
#[test]
fn observable_operators_match_chrome() {
    let mut vm = new_parsed_test_vm("https://observable.test/", "<!doctype html><body></body>");
    vm.eval(&format!("(async () => {{\n{PROBE}\nglobalThis.observed = R.join('\\n');\n}})().catch(error => {{ globalThis.observed = String(error); }}); ''")).expect("用例应能启动");
    let actual = vm.eval("globalThis.observed || '尚未完成'").expect("应能读取结果");
    let failures = EXPECTED.trim_end().lines().zip(actual.lines()).filter(|(expected, actual)| expected != actual).map(|(expected, actual)| format!("Chrome {expected}\nMoli   {actual}")).collect::<Vec<_>>();
    assert!(failures.is_empty(), "{} 处与 Chrome 不同：\n{}", failures.len(), failures.join("\n"));
    assert_eq!(actual.lines().count(), EXPECTED.trim_end().lines().count());
}
