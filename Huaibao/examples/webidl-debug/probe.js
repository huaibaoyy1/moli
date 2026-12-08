/** 执行本地 WebIDL 接管与撤销，返回断言结果。任何断言或注册失败都会抛错。 */
async function runWebIdlDebug() {
    if (typeof globalThis.huaibao?.webidl?.webidlinstall !== 'function') {
        throw new Error('当前 Window 未提供 huaibao.webidl，请检查 DLL 或 EXE 版本');
    }
    const result = {};
    const tokens = [];
    /** 注册当前 Realm 的目标与回调，返回撤销 token；无效目标沿用原生 TypeError。 */
    const install = (target, callback) => {
        const token = huaibao.webidl.webidlinstall(target, callback);
        tokens.push(token);
        return token;
    };
    const sheet = new CSSStyleSheet();
    sheet.replaceSync('@counter-style demo { system: cyclic; symbols: "x"; }');
    const rule = sheet.cssRules[0];
    const { get, set } = Object.getOwnPropertyDescriptor(CSSCounterStyleRule.prototype, 'suffix');
    const getBefore = get.call(rule);
    const begin = SVGAnimationElement.prototype.beginElement;
    const animation = document.createElementNS('http://www.w3.org/2000/svg', 'animate');
    const blob = new Blob(['original']);
    const values = new WeakMap();
    const intentional = new Error('example callback error');
    let throws = false;
    let getCalls = 0;

    try {
        install(get, function () {
            getCalls++;
            if (throws) throw intentional;
            return values.get(this) ?? 'demo';
        });
        install(set, function (value) { values.set(this, value); return 'ignored'; });
        install(begin, (...args) => args.length);
        install(Blob.prototype.text, () => 'mock');

        result.getter = rule.suffix === 'demo';
        result.setter = set.call(rule, 'custom') === undefined && rule.suffix === 'custom';
        result.method = begin.call(animation, 1, 2) === 2;
        const pending = blob.text();
        result.promise = pending instanceof Promise && await pending === 'mock';
        result.originalFunction = Object.getOwnPropertyDescriptor(CSSCounterStyleRule.prototype, 'suffix').get === get && !Object.hasOwn(get, 'prototype');
        const parent = document.createElement('div');
        const child = document.createElement('span');
        let forwarded = 0;
        const appendToken = install(Node.prototype.appendChild, function (node) {
            forwarded++;
            return huaibao.webidl.webidlcalloriginal(appendToken, this, node);
        });
        result.forwarding = parent.appendChild(child) === child && parent.firstChild === child && forwarded === 1;
        const callsBefore = getCalls;
        try { get.call({}); }
        catch (error) { result.illegalReceiver = error instanceof TypeError && error.message === 'Illegal invocation' && callsBefore === getCalls; }
        throws = true;
        try { get.call(rule); }
        catch (error) { result.callbackError = error === intentional; }
    } finally {
        for (const token of tokens.reverse()) huaibao.webidl.webidlrestore(token);
    }
    result.restore = get.call(rule) === getBefore && begin.call(animation) === undefined && await blob.text() === 'original';
    result.passed = ['getter', 'setter', 'method', 'promise', 'originalFunction', 'forwarding', 'illegalReceiver', 'callbackError', 'restore'].every(key => result[key] === true);
    return result;
}

runWebIdlDebug().catch(error => ({ passed: false, error: String(error) })).then(result => {
    globalThis.webidlDebugResult = result;
    document.getElementById('result').textContent = JSON.stringify(result, null, 2);
    document.title = result.passed ? 'WebIDL debug: PASS' : 'WebIDL debug: FAIL';
});
