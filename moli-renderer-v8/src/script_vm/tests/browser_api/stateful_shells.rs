use super::*;

/// 由 `stateful_shells.js` 在 Chrome 156 里运行得到。
const EXPECTED: &str = include_str!("stateful_shells_chrome156.txt");
const PROBE: &str = include_str!("stateful_shells.js");

/// WebCodecs、`AudioData`、`MediaKeys`、XSLT 参数与崩溃上报的状态和报错必须与 Chrome 一致。
#[test]
fn stateful_interfaces_match_chrome() {
    let mut vm = new_parsed_test_vm("https://stateful-shells.test/", "<!doctype html><body></body>");
    vm.eval(&format!("(async () => {{\n{PROBE}\nglobalThis.shells = R.map(line => String(line).replace(/\\n/g, '\\\\n')).join('\\n');\n}})().catch(error => {{ globalThis.shells = String(error); }}); ''")).expect("用例应能启动");
    let actual = vm.eval("globalThis.shells || '尚未完成'").expect("应能读取结果");
    let failures = EXPECTED.trim_end().lines().zip(actual.lines()).filter(|(expected, actual)| expected != actual).map(|(expected, actual)| format!("Chrome {expected}\nMoli   {actual}")).collect::<Vec<_>>();
    assert!(failures.is_empty(), "{} 处与 Chrome 不同：\n{}", failures.len(), failures.join("\n"));
    assert_eq!(actual.lines().count(), EXPECTED.trim_end().lines().count());
}
