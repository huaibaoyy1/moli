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

/// 引擎内部不得经过网页可改写的成员：回调抛异常、取消请求、注册自定义元素都不触发网页的访问器。
#[test]
fn engine_internals_do_not_touch_page_members() {
    let mut vm = new_storage_test_vm("https://engine-internals.test/");
    let result = vm
        .eval(
            r#"(() => {
                const hits = [];
                const watch = (target, name, original) => Object.defineProperty(target, name, { configurable: true, get() { hits.push(name); return original; } });
                for (const name of ['page', 'sSession']) watch(globalThis, name);
                class Plain extends HTMLElement {}
                const add = EventTarget.prototype.addEventListener, text = Function.prototype.toString;
                EventTarget.prototype.addEventListener = function (...list) { hits.push('addEventListener'); return add.apply(this, list); };
                Function.prototype.toString = function () { hits.push('toString'); return text.call(this); };
                customElements.define('x-plain', Plain);
                for (const callback of [() => {}, { method() {} }.method, async function () {}, function* () {}]) {
                    try { customElements.define('x-bad', callback); hits.push('未报错'); } catch (error) { if (!(error instanceof TypeError)) hits.push(error.name); }
                }
                const node = document.createElement('div');
                watch(node, 'id', 'x'); watch(node, 'className', 'y');
                add.call(node, 'x', () => { throw new Error('回调异常'); });
                node.dispatchEvent(new Event('x'));
                const controller = new AbortController();
                fetch('/', { signal: controller.signal }).catch(() => {});
                controller.abort();
                Function.prototype.toString = text; EventTarget.prototype.addEventListener = add;
                return hits.join();
            })()"#,
        )
        .expect("内部调用检查应可执行");
    assert_eq!(result, "");
}
