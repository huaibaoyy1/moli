import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import vm from 'node:vm';
import { Cdp, applyPageOptions } from './quick-page.mjs';

const evidence = { at: new Date().toISOString(), role: 'Moli SUT', oracle: '本轮为显式扩展合同验证，标准Worker历史oracle见WORKER_CODEX_ORACLE_PRIVATE_20261019.json', checks: [], samples: {} };
const output = resolve(process.argv[3] ?? 'doc/evidence/WORKER_GLOBAL_COUNT_20261019.json');

/** 断言并登记证据；actual/expected/label为两端值与标签，无返回值，不相等抛错；仅保存真实运行结果。 */
function eq(actual, expected, label) { assert.deepEqual(actual, expected, label); evidence.checks.push(label); }

/** 在Worker内采集真实五层成员与填充属性；无参数，返回可序列化快照；原生反射失败透传，不改全局或标准函数。 */
function snapshot() {
    const layers = [], names = [];
    for (let depth = 0, object = globalThis; depth < 5 && object !== null; depth++, object = Object.getPrototypeOf(object)) { const keys = Object.getOwnPropertyNames(object); layers.push(keys.length); names.push(...keys); }
    const padding = Object.getOwnPropertyNames(globalThis).filter(key => /^vvv\d+$/.test(key));
    return { total: layers.reduce((a, b) => a + b, 0), layers, names: names.filter(key => !/^vvv\d+$/.test(key)), padding: padding.length, jsFunctions: padding.every(key => typeof globalThis[key] === 'function' && !Function.prototype.toString.call(globalThis[key]).includes('[native code]')), descriptors: padding.every(key => { const d = Object.getOwnPropertyDescriptor(globalThis, key); return d.writable && d.enumerable && d.configurable; }), host: [typeof huaibao, 'huaibao' in globalThis] };
}
const probe = `postMessage((${snapshot.toString()})())`;
const nested = "const worker=new Worker('/probe.js');worker.onmessage=e=>{postMessage(e.data);worker.terminate()};worker.onerror=e=>{throw Error(e.message)}";
const routes = {
    '/probe.js': probe, '/nested.js': nested,
    '/dep.js': `globalThis.dependencySnapshot=(${snapshot.toString()})();`,
    '/module.js': "import './dep.js';postMessage(globalThis.dependencySnapshot)",
    '/shared.js': `onconnect=e=>e.ports[0].postMessage((${snapshot.toString()})())`,
};
const server = createServer((req, res) => { res.setHeader('Content-Type', req.url.endsWith('.js') ? 'application/javascript' : 'text/html'); res.end(routes[req.url] ?? '<!doctype html><body>worker-count</body>'); });

/** 创建受限等待的真实Dedicated Worker；page/kind/code为宿主页、来源和可选脚本，返回首条消息；启动错误/超时拒绝，始终终止Worker。 */
async function worker(page, kind = 'blob', code = probe) {
    return page.evaluate(`(async()=>{let url,frame;const kind=${JSON.stringify(kind)};if(kind==='iframe'){frame=document.createElement('iframe');document.body.append(frame)}const C=frame?frame.contentWindow.Worker:Worker;const w=new C(kind==='data'?'data:application/javascript,'+encodeURIComponent(${JSON.stringify(code)}):kind==='blob'?(url=URL.createObjectURL(new Blob([${JSON.stringify(code)}],{type:'application/javascript'}))):kind==='nested'?'/nested.js':kind==='module'?'/module.js':'/probe.js',kind==='module'?{type:'module'}:undefined);try{return await new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(Error('Worker timeout')),5000);w.onmessage=e=>{clearTimeout(timer);resolve(e.data)};w.onerror=e=>{clearTimeout(timer);reject(Error(e.message||'Worker initialization failed'))}})}finally{w.terminate();if(url)URL.revokeObjectURL(url);if(frame)frame.remove()}})()`);
}

/** 执行固定JS本体自检；无参数，返回空，计数/碰撞/错误不符抛错；独立VM只验证算法，不代替Moli运行。 */
async function selfCheck() {
    const source = await readFile('moli-renderer-v8/src/worker/global_count.js', 'utf8');
    const context = vm.createContext({});
    const count = () => vm.runInContext('(()=>{let n=0,o=globalThis;for(let i=0;i<5&&o!==null;i++,o=Object.getPrototypeOf(o))n+=Object.getOwnPropertyNames(o).length;return n})()', context);
    vm.runInContext('globalThis.vvv0=123', context);
    const before = count();
    vm.runInContext(`(${source})(${before + 3})`, context);
    eq(count(), before + 3, 'JS exact padding'); eq(vm.runInContext('vvv0', context), 123, 'existing key retained');
    assert.throws(() => vm.runInContext(`(${source})(${before})`, context), /below native count/); evidence.checks.push('JS refuses destructive shrinking');
}

/** 执行Node与可选CDP创建链回归；无参数，返回空，实际失败向外抛错且保存现场；不连接浏览器oracle或用户本机Chrome。 */
async function run() {
    await selfCheck();
    await new Promise(resolveListen => server.listen(0, '127.0.0.1', resolveListen));
    const url = `http://127.0.0.1:${server.address().port}`;
    const { createBrowser } = createRequire(import.meta.url)(resolve('bindings/node/index.js'));
    const browser = await createBrowser({ libraryPath: resolve('target/quick-dev/huaibao.dll') });
    let cdp;
    const contexts = [];
    try {
        const baselinePage = await browser.newPage(); await baselinePage.goto(url);
        const baseline = await worker(baselinePage); evidence.samples.baseline = baseline;
        eq(baseline.padding, 0, 'default has no padding'); eq(baseline.host, ['undefined', false], 'default no public huaibao');
        const page = await browser.newPage({ workerGlobalCount: 403 }); await page.goto(url);
        const dataBaseline = await worker(baselinePage, 'data'), dataValue = await worker(page, 'data');
        evidence.samples.dataBaseline = dataBaseline; evidence.samples.data = dataValue;
        eq(dataValue.total, 403, 'data Worker startup count'); eq(dataValue.padding, 403 - dataBaseline.total, 'data native security baseline respected'); eq(dataValue.names, dataBaseline.names, 'data original members retained');
        for (const kind of ['blob', 'http', 'module', 'nested', 'iframe']) {
            const value = await worker(page, kind); evidence.samples[kind] = value;
            eq(value.total, 403, kind + ' first statement count'); eq(value.padding, 403 - baseline.total, kind + ' exact added count');
            eq(value.names, baseline.names, kind + ' original members retained'); eq([value.jsFunctions, value.descriptors], [true, true], kind + ' real JS functions and descriptors'); eq(value.host, ['undefined', false], kind + ' no public host');
        }
        evidence.samples.popupLimit = await page.evaluate(`(()=>{const p=open('about:blank');try{return {worker:typeof p.Worker,evaluate:typeof p.eval}}finally{p.close()}})()`);
        const shared = await page.evaluate(`new Promise((resolve,reject)=>{const w=new SharedWorker('/shared.js','count-test');const timer=setTimeout(()=>reject(Error('Shared timeout')),5000);w.port.onmessage=e=>{clearTimeout(timer);w.port.close();resolve(e.data)};w.port.start();w.onerror=e=>{clearTimeout(timer);reject(Error(e.message))}})`);
        evidence.samples.shared = shared; eq(shared.padding, 0, 'SharedWorker independent owner remains unpadded');
        const other = await browser.newPage({ workerGlobalCount: 411 }); await other.goto(url);
        eq((await worker(other)).total, 411, 'second Page target'); eq((await worker(page)).total, 403, 'first Page target isolated');
        await page.goto(url + '/after-navigation'); eq((await worker(page)).total, 403, 'navigation retains Page target');
        const exact = await browser.newPage({ workerGlobalCount: baseline.total }); await exact.goto(url);
        eq((await worker(exact)).padding, 0, 'equal baseline does not add keys');
        const small = await browser.newPage({ workerGlobalCount: 1 }); await small.goto(url);
        for (const kind of ['blob', 'http', 'module']) { await assert.rejects(worker(small, kind), /native count|initialization failed|install worker global/i); evidence.checks.push(kind + ' too-small target rejects before original script'); }
        const seed = await browser.newPage({ workerGlobalCount: 399 }); await seed.goto(url);
        const after = await worker(seed, 'blob', 'globalThis.lopsarr=[];globalThis.lopsarr1=[];globalThis.globalindex=0;globalThis.__wx=0;' + probe);
        eq(after.total, 403, '399 startup plus four user globals becomes 403');
        eq((await worker(page, 'blob', 'globalThis.lopsarr=[];globalThis.lopsarr1=[];globalThis.globalindex=0;globalThis.__wx=0;' + probe)).total, 407, '403 startup plus four user globals becomes 407');
        eq((await worker(baselinePage)).total, baseline.total, 'unconfigured Page remains original');
        for (const value of [0, -1, 1.5, '403', 100001]) { await assert.rejects(browser.newPage({ workerGlobalCount: value })); evidence.checks.push('Node rejects invalid target ' + JSON.stringify(value)); }
        const disabled = await browser.newPage({ workerGlobalCount: null }); await disabled.goto(url);
        eq((await worker(disabled)).padding, 0, 'null disables padding and invalid requests preserve owner');
        if (process.argv[2]) {
            const version = await (await fetch(process.argv[2] + '/json/version')).json();
            assert.equal(new URL(version.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
            cdp = await Cdp.connect(version.webSocketDebuggerUrl, 15000);
            const { browserContextId } = await cdp.send('Target.createBrowserContext', { disposeOnDetach: true }); contexts.push(browserContextId);
            const { targetId } = await cdp.send('Target.createTarget', { browserContextId, url: 'about:blank' });
            const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
            const send = (method, params) => cdp.send(method, params, sessionId);
            await applyPageOptions(send, browserContextId, { workerGlobalCount: 403 }); await send('Page.enable'); await send('Page.navigate', { url });
            const cdpPage = { evaluate: async expression => { const result = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }); assert.ok(!result.exceptionDetails, JSON.stringify(result.exceptionDetails)); return result.result.value; } };
            eq((await worker(cdpPage)).total, 403, 'CDP forwards target');
            await applyPageOptions(send, browserContextId, { workerGlobalCount: 411 }); eq((await worker(cdpPage)).total, 403, 'existing Realm keeps creation target');
            await send('Page.navigate', { url }); eq((await worker(cdpPage)).total, 411, 'future document uses updated target');
            await assert.rejects(applyPageOptions(send, browserContextId, { workerGlobalCount: 0 })); evidence.checks.push('CDP rejects invalid target');
            await send('Page.navigate', { url }); eq((await worker(cdpPage)).total, 411, 'invalid config did not mutate target');
            await applyPageOptions(send, browserContextId, {}); await send('Page.navigate', { url }); eq((await worker(cdpPage)).padding, 0, 'omitted option disables future padding');
        }
        console.log(`PASS ${evidence.checks.length} checks`);
    } finally {
        if (cdp) { for (const id of contexts) await cdp.send('Target.disposeBrowserContext', { browserContextId: id }).catch(() => {}); cdp.socket.close(); }
        await browser.close();
    }
}

run().catch(error => { evidence.error = error.stack; console.error(error.stack); process.exitCode = 1; }).finally(async () => { server.closeAllConnections(); server.close(); await writeFile(output, JSON.stringify(evidence, null, 2)); });
