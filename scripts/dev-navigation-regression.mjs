import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {createServer} from 'node:http';
import {writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {Cdp} from './quick-page.mjs';

const binary = resolve(process.argv[2] ?? 'target/quick-dev/moli.exe');
const output = process.argv[3] ?? 'doc/evidence/DEV_NAVIGATION_20261016_REGRESSION.json';
const live = process.argv[4] === '--live';
const proxy = process.argv[5] ?? 'http://127.0.0.1:7897';
const cases = live ? ['starbucks', 'ti'] : ['resource-first', 'dom-first', 'network-first', 'runtime-first', 'parallel', 'tab', 'browser', 'disconnect', 'replace', 'close', 'second-frontend', 'attach-held'];
const rows = [];
let heldResponse;
let heldStarted;
const fixture = createServer((req, res) => { res.setHeader('content-type', 'text/html'); const body = '<!doctype html><title>navigation fixture</title><body><script>globalThis.ran=true</script>ready</body>'; if (req.url === '/held') { heldResponse = res; res.write(body); heldStarted?.(); } else if (req.url === '/slow') setTimeout(() => res.end(body), 250); else res.end(body); });
await new Promise(done => fixture.listen(0, '127.0.0.1', done));
const url = `http://127.0.0.1:${fixture.address().port}/`;

/** 验证新进程首个调试连接的初始化顺序；参数为场景名，返回证据行；超时/断言失败写入错误，始终关闭本脚本创建的被测进程。 */
async function run(name) {
  const server = createServer();
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  const port = server.address().port;
  await new Promise(done => server.close(done));
  const child = spawn(binary, ['serve', '--port', String(port), ...(live ? ['--http-proxy', proxy] : [])], {cwd: resolve(binary, '..'), windowsHide: true, env: {...process.env, MOLI_CDP_RUNTIME_TRACE: '1'}});
  const row = {name, commands: [], events: {}, log: '', error: null};
  let cdp;
  child.stdout.on('data', chunk => { row.log = (row.log + chunk).slice(-100000); });
  child.stderr.on('data', chunk => { row.log = (row.log + chunk).slice(-100000); });
  try {
    const deadline = Date.now() + 10000;
    while (true) {
      try { await fetch(`http://127.0.0.1:${port}/json/version`, {signal: AbortSignal.timeout(200)}); break; }
      catch (error) { if (Date.now() >= deadline || child.exitCode !== null) throw error; await new Promise(done => setTimeout(done, 30)); }
    }
    const target = name === 'browser' ? 'browser/moli-browser' : `page/moli-default${name === 'tab' ? '-tab' : ''}`;
    const timeout = live ? 15000 : 4000;
    cdp = await Cdp.connect(`ws://127.0.0.1:${port}/devtools/${target}`, timeout);
    let sessionId;
    cdp.on('Target.attachedToTarget', params => { sessionId = params.sessionId; });
    for (const method of ['Network.requestWillBeSent', 'Network.responseReceived', 'Page.frameNavigated', 'Page.loadEventFired']) cdp.on(method, () => { row.events[method] = (row.events[method] ?? 0) + 1; });
    const send = async (method, params = {}) => { const index = row.commands.push(method) - 1; const result = await cdp.send(method, params, sessionId); row.commands[index] += ':ok'; return result; };
    if (name === 'browser' || name === 'tab') await send('Target.setAutoAttach', {autoAttach: true, waitForDebuggerOnStart: true, flatten: true});
    const first = {'resource-first': 'Page.getResourceTree', 'dom-first': 'DOM.getDocument', 'network-first': 'Network.enable', 'runtime-first': 'Runtime.enable'}[name];
    if (first) await send(first);
    const init = [['Page.enable'], ['Runtime.enable'], ['Network.enable'], ['Debugger.enable'], ['DOM.enable'], ['CSS.enable'], ['Page.getResourceTree'], ['DOM.getDocument', {depth: 1}], ['Runtime.runIfWaitingForDebugger']];
    if (name === 'parallel') await Promise.all(init.map(([method, params]) => send(method, params)));
    else for (const [method, params] of init) await send(method, params);
    let observer;
    if (name === 'second-frontend') {
      observer = await Cdp.connect(`ws://127.0.0.1:${port}/devtools/page/moli-default`, 4000);
      await observer.send('Runtime.enable');
    }
    const delayed = ['disconnect', 'replace', 'close', 'second-frontend'].includes(name);
    const targetUrl = live ? (name === 'starbucks' ? 'https://www.starbucks.com/gift' : 'https://www.ti.com/') : name === 'attach-held' ? url + 'held' : ['disconnect', 'second-frontend'].includes(name) ? url + 'slow' : url;
    const heldReady = name === 'attach-held' ? new Promise(done => { heldStarted = done; }) : undefined;
    await send('Page.navigate', {url: delayed ? url + 'slow' : targetUrl});
    if (name === 'disconnect' || live) {
      cdp.socket.close();
      cdp = await Cdp.connect(`ws://127.0.0.1:${port}/devtools/page/moli-default`, timeout);
      await send('Runtime.enable');
      await send('Page.enable');
      await send('Network.enable');
      cdp.on('Network.responseReceived', params => { row.events['afterReconnectResponses'] = (row.events['afterReconnectResponses'] ?? 0) + 1; });
    }
    if (name === 'second-frontend') { cdp.socket.close(); cdp = observer; }
    if (name === 'attach-held') {
      let timer;
      try { await Promise.race([heldReady, new Promise((done, fail) => { timer = setTimeout(() => fail(new Error('测试服务器未收到流式文档请求')), 2000); })]); }
      finally { clearTimeout(timer); }
      observer = await Cdp.connect(`ws://127.0.0.1:${port}/devtools/page/moli-default`, 4000);
      const enabling = observer.send('Runtime.enable');
      enabling.catch(() => {});
      try { const response = await fetch(`http://127.0.0.1:${port}/json/list`, {signal: AbortSignal.timeout(1000)}); assert.equal(response.status, 200); row.discoveryWhileStreaming = true; }
      finally { heldResponse?.end(); }
      await enabling;
      cdp.socket.close(); cdp = observer;
    }
    if (name === 'replace') await send('Page.navigate', {url});
    if (name === 'close') {
      await send('Target.closeTarget', {targetId: 'moli-default'});
      cdp.socket.close();
      cdp = await Cdp.connect(`ws://127.0.0.1:${port}/devtools/browser/moli-browser`, 4000);
      const {targetId} = await cdp.send('Target.createTarget', {url: 'about:blank'});
      sessionId = (await cdp.send('Target.attachToTarget', {targetId, flatten: true})).sessionId;
      await send('Page.navigate', {url});
    }
    if (live) {
      let timer;
      const loaded = new Promise((done, fail) => { timer = setTimeout(() => fail(new Error('重连后 DOMContentLoaded 超时')), timeout); cdp.once('Page.domContentEventFired', done); });
      loaded.catch(() => {});
      try {
        const state = await send('Runtime.evaluate', {expression: 'document.readyState', returnByValue: true});
        if (state.result.value === 'loading') await loaded;
      } finally { clearTimeout(timer); }
    }
    const expression = live ? '({url:location.href,title:document.title,ready:document.readyState,scripts:document.scripts.length,bodyChildren:document.body?.childElementCount??0})' : '({url:location.href,title:document.title,ran:globalThis.ran===true})';
    const result = await send('Runtime.evaluate', {expression, returnByValue: true});
    row.page = result.result.value;
    assert.equal(row.page.url, targetUrl);
    if (!live) { assert.equal(row.page.title, 'navigation fixture'); assert.equal(row.page.ran, true); }
    else {
      const document = await send('DOM.getDocument', {depth: 1});
      row.document = {url: document.root.documentURL, children: document.root.childNodeCount};
      assert.equal(row.document.url, targetUrl);
      assert.ok(row.document.children > 0, '真实站点主文档不能为空');
      assert.ok(row.page.scripts > 0 && row.page.bodyChildren > 0, '必须加载真实脚本和body内容，不能只检查doctype与空html');
    }
    if (name === 'replace' || name === 'close') {
      // 等旧慢响应的250ms回程窗口结束，再检查目标，避免只验新页面提交的瞬间。
      await new Promise(done => setTimeout(done, 350));
      row.afterOldResponse = (await send('Runtime.evaluate', {expression, returnByValue: true})).result.value;
      assert.deepEqual(row.afterOldResponse, row.page, '旧导航响应不能覆盖替换或重建后的目标');
    }
    const response = await fetch(`http://127.0.0.1:${port}/json/list`, {signal: AbortSignal.timeout(1000)});
    assert.equal(response.status, 200);
    if (!live && !['disconnect', 'close', 'second-frontend'].includes(name)) assert.ok(row.events['Network.responseReceived']);
  } catch (error) { row.error = error.stack; }
  finally { heldResponse?.end(); heldResponse = undefined; heldStarted = undefined; cdp?.socket.close(); child.kill(); await new Promise(done => child.exitCode !== null ? done() : child.once('exit', done)); }
  if (!row.error) delete row.log;
  return row;
}

try { for (const name of cases) { const row = await run(name); rows.push(row); console.log(JSON.stringify({...row, log: undefined})); } }
finally { fixture.closeAllConnections(); await new Promise(done => fixture.close(done)); }
await writeFile(output, JSON.stringify({time: new Date().toISOString(), binary, live, url: live ? undefined : url, rows}, null, 2));
assert.equal(rows.filter(row => row.error).length, 0, 'dev 初始化/导航回归失败，见输出证据');
