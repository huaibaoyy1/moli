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

/// 未处理的异常不读网页可观察的 `stack`、`name`、`message`，也不调用 `Error.prepareStackTrace`；`console` 的参数按 Chrome 156 的规则转文字。
#[test]
fn exceptions_are_silent_and_console_converts_arguments_like_chrome() {
    let mut vm = new_storage_page_task_executor_test_vm("https://console-text.test/");
    vm.eval(
        r#"
        globalThis.hits = [];
        const trap = (name, target = new Error(name)) => {
            for (const key of ['stack', 'name', 'message']) Object.defineProperty(target, key, { configurable: true, get() { hits.push(name + '.' + key); return 'v'; } });
            return target;
        };
        const text = name => Object.assign(new Error(name), { toString() { hits.push(name); return name; } });
        const tagged = name => Object.defineProperty({ toString() { hits.push(name + '.ts'); return name; } }, Symbol.toStringTag, { get() { hits.push(name + '.tag'); return name; } });
        Error.prepareStackTrace = error => { hits.push('prepareStackTrace'); return ''; };
        Promise.reject(trap('拒绝'));
        Promise.reject(new Error('普通'));
        setTimeout(() => { throw trap('定时'); });
        const target = new EventTarget();
        target.addEventListener('x', () => { throw trap('监听'); });
        target.dispatchEvent(new Event('x'));
        "#,
    )
    .expect("异常脚本应可执行");
    assert_eq!(vm.eval_after_selected_page_tasks("hits.join()").expect("结果应可读取"), "");
    let result = vm
        .eval(
            r#"(() => {
                delete Error.prepareStackTrace;
                const out = [];
                const run = callback => { hits = []; try { callback(); } catch (error) { hits.push('!' + error.message); } out.push(hits.join()); };
                run(() => console.log(text('a'), tagged('b'), { x: text('c') }, new Proxy(text('d'), {})));
                run(() => console.log([text('a'), [tagged('b')]]));
                run(() => console.log('%s|%d|%o', text('a'), tagged('b'), text('c'), text('d')));
                run(() => console.log({ toString: null, get [Symbol.toStringTag]() { throw 1; } }, text('b')));
                run(() => { const loop = [text('a')]; loop.push(loop); console.dir(loop); });
                run(() => { console.count(text('a')); console.time(text('b')); console.timeLog(text('b'), text('c')); });
                run(() => console.count({ toString() { throw new Error('内'); } }));
                run(() => { console.assert(true, text('a')); console.assert(false, text('b')); });
                run(() => { const regexp = /a/; Object.defineProperty(regexp, 'source', { get() { hits.push('source'); return 'z'; } }); console.log(regexp); });
                return out.join('|');
            })()"#,
        )
        .expect("console 脚本应可执行");
    assert_eq!(result, "a,b.tag|a,b.tag|a,b.ts,c,d|b|a|a,b,b,c|!内|b|source");
}

/// 未捕获的 `DOMException` 报给网页时名字在前、文字在后；期望值来自 Chrome 156。
#[test]
fn uncaught_dom_exceptions_are_reported_like_chrome() {
    let mut vm = new_storage_page_task_executor_test_vm("https://dom-exception-text.test/");
    vm.eval(
        r#"
        globalThis.messages = [];
        addEventListener('error', event => messages.push(event.message));
        setTimeout(() => document.querySelector('##'));
        setTimeout(() => { throw new DOMException('', 'DataError'); });
        "#,
    )
    .expect("异常脚本应可执行");
    assert_eq!(
        vm.eval_after_selected_page_tasks("messages.join('|')").expect("结果应可读取"),
        "Uncaught SyntaxError: Failed to execute 'querySelector' on 'Document': '##' is not a valid selector.|Uncaught DataError",
    );
}

/// 解析文档、读画布尺寸、流排队与按需安装接口都不经过网页改写过的成员。
#[test]
fn parsing_canvas_and_streams_do_not_read_page_members() {
    let mut vm = new_storage_test_vm("https://engine-reads.test/");
    let result = vm
        .eval(
            r#"(() => {
                const hits = [];
                const wrap = (target, name) => {
                    const descriptor = Object.getOwnPropertyDescriptor(target, name), key = descriptor.get ? 'get' : 'value', original = descriptor[key];
                    descriptor[key] = function (...list) { hits.push(name); return original.apply(this, list); };
                    Object.defineProperty(target, name, descriptor);
                };
                wrap(Element.prototype, 'getAttributeNames'); wrap(Element.prototype, 'prefix'); wrap(Document.prototype, 'contentType');
                wrap(HTMLCanvasElement.prototype, 'width'); wrap(HTMLCanvasElement.prototype, 'height');
                const parsed = new DOMParser().parseFromString('<p>x</p><a b="1">y</a>', 'text/html').body.innerHTML;
                const xml = new XMLSerializer().serializeToString(new DOMParser().parseFromString('<r xmlns:q="u"><q:a q:b="1"/></r>', 'text/xml'));
                const canvas = document.createElement('canvas'), context = canvas.getContext('2d');
                context.fillRect(0, 0, 1, 1); context.getImageData(0, 0, 1, 1); canvas.toDataURL();
                const read = (target, name) => Object.defineProperty(target, name, { __proto__: null, configurable: true, get() { hits.push('读 ' + name); }, set(value) { Object.defineProperty(this, name, { __proto__: null, value, writable: true, enumerable: true, configurable: true }); } });
                read(Array.prototype, '0');
                const writer = new WritableStream({ write() {} }).getWriter();
                writer.write(1); writer.close();
                delete Array.prototype[0];
                for (const name of ['value', 'status', 'headers']) read(Object.prototype, name);
                Response.error(); Response.redirect('/');
                PerformanceNavigationTiming.prototype; HTMLIFrameElement.prototype; TouchEvent.prototype;
                for (const name of ['value', 'status', 'headers']) delete Object.prototype[name];
                return [hits.join(), parsed, xml].join('|');
            })()"#,
        )
        .expect("内部读取检查应可执行");
    assert_eq!(result, r#"|<p>x</p><a b="1">y</a>|<r xmlns:q="u"><q:a q:b="1"/></r>"#);
}
