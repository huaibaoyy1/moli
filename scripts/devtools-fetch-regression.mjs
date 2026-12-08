import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {createServer} from 'node:http';
import {writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {Cdp} from './quick-page.mjs';

const binary = resolve(process.argv[2] ?? 'target/quick-dev/moli.exe');
const output = process.argv[3] ?? 'doc/evidence/DEVTOOLS_FETCH_20261016_REGRESSION.json';
const cases = process.argv.slice(4);
const rows = [];
const requests = [];
const scriptSource = 'globalThis.executed=(globalThis.executed??0)+1';
const binarySource = Buffer.concat([Buffer.from(scriptSource + ';//原始正文'), Buffer.from([0xff])]);
const fixture = createServer((req, res) => {
  requests.push(req.url);
  if (req.url === '/redirect') { res.writeHead(302, {location: '/page'}); res.end(); return; }
  if (req.url === '/redirect-script.js') { res.writeHead(302, {location: '/final.js'}); res.end(); return; }
  if (req.url === '/replacement') { res.setHeader('content-type', 'text/html'); res.end('<!doctype html><title>replacement</title>new document'); return; }
  const script = ['/script.js', '/final.js', '/binary-script.js'].includes(req.url);
  res.setHeader('content-type', script ? 'text/javascript' : 'text/html');
  res.end(script ? (req.url === '/binary-script.js' ? binarySource : scriptSource) : `<!doctype html><title>response fixture</title><script${req.url === '/defer' ? ' defer' : req.url === '/async' ? ' async' : req.url === '/module' ? ' type="module"' : ''} src="/${req.url === '/script-redirect' ? 'redirect-script' : req.url === '/binary' ? 'binary-script' : 'script'}.js"></script><body>ready</body>`);
});
await new Promise(done => fixture.listen(0, '127.0.0.1', done));
const url = `http://127.0.0.1:${fixture.address().port}`;

/** 验证响应拦截不会占住协议actor；参数为场景名，返回含错误的证据；异常保留日志，始终关闭本例拥有的Moli进程。 */
async function run(name) {
  const reservation = createServer();
  await new Promise(done => reservation.listen(0, '127.0.0.1', done));
  const port = reservation.address().port;
  await new Promise(done => reservation.close(done));
  const child = spawn(binary, ['serve', '--port', String(port)], {windowsHide: true, env: {...process.env, MOLI_CDP_RUNTIME_TRACE: '1', MOLI_CMD_PROBE: '1'}});
  const row = {name, pauses: [], responses: [], actions: [], errors: [], log: ''};
  const firstRequest = requests.length;
  for (const stream of [child.stdout, child.stderr]) stream.on('data', chunk => { row.log = (row.log + chunk).slice(-120000); });
  let cdp;
  let timeout;
  try {
    const deadline = Date.now() + 10000;
    while (true) {
      try { const response = await fetch(`http://127.0.0.1:${port}/json/version`, {signal: AbortSignal.timeout(200)}); assert.equal(response.status, 200); break; }
      catch (error) { if (Date.now() >= deadline || child.exitCode !== null) throw error; await new Promise(done => setTimeout(done, 30)); }
    }
    cdp = await Cdp.connect(`ws://127.0.0.1:${port}/devtools/page/moli-default`, 4000);
    const completed = new Promise((done, fail) => {
      timeout = setTimeout(() => fail(new Error('响应拦截后的DOMContentLoaded超时')), 4500);
      cdp.once(['async-script', 'module-script'].includes(name) ? 'Page.loadEventFired' : 'Page.domContentEventFired', done);
    });
    completed.catch(() => {});
    let signalPause;
    const paused = new Promise(done => { signalPause = done; });
    const lifecycle = ['close-paused', 'replace-paused'].includes(name);
    const actions = [];
    cdp.on('Network.responseReceived', params => row.responses.push({url: params.response.url, status: params.response.status}));
    cdp.on('Fetch.requestPaused', (params, sessionId) => {
      row.pauses.push({url: params.request.url, type: params.resourceType, status: params.responseStatusCode});
      signalPause(params);
      if (lifecycle) return;
      const method = name === 'continue-request' || params.responseStatusCode === undefined ? 'Fetch.continueRequest' : ['fulfill-script', 'fulfill-original', 'body-stream'].includes(name) ? 'Fetch.fulfillRequest' : name === 'abort-script' ? 'Fetch.failRequest' : 'Fetch.continueResponse';
      const extra = name === 'fulfill-script' ? {responseCode: 200, responseHeaders: [{name: 'content-type', value: 'text/javascript'}], body: Buffer.from('globalThis.executed=7').toString('base64')} : ['fulfill-original', 'body-stream', 'response-override'].includes(name) ? {responseCode: 200, responseHeaders: [{name: 'content-type', value: 'text/javascript'}], ...(name === 'body-stream' ? {body: Buffer.from(scriptSource).toString('base64')} : {})} : name === 'abort-script' ? {errorReason: 'Aborted'} : {};
      // 在导航等待期间交付控制，确认响应暂停保留原能力且错误重试不会重发脚本。
      const action = (async () => {
        if (['body-script', 'binary-script'].includes(name) && params.responseStatusCode !== undefined) { const body = await cdp.send('Fetch.getResponseBody', {requestId: params.requestId}, sessionId); row.body = body.base64Encoded ? Buffer.from(body.body, 'base64').toString() : body.body; row.bodyBase64 = body.base64Encoded ? body.body : Buffer.from(body.body).toString('base64'); }
        if (name === 'response-override') await assert.rejects(cdp.send('Fetch.continueResponse', {requestId: params.requestId, responseCode: 201}, sessionId), /both should be provided/i);
        if (name === 'body-stream') {
          const {stream} = await cdp.send('Fetch.takeResponseBodyAsStream', {requestId: params.requestId}, sessionId);
          const body = await cdp.send('IO.read', {handle: stream});
          assert.equal(body.base64Encoded ? Buffer.from(body.data, 'base64').toString() : body.data, scriptSource);
          await assert.rejects(cdp.send('Fetch.continueResponse', {requestId: params.requestId}, sessionId), /body|stream/i);
          await cdp.send('IO.close', {handle: stream});
        }
        await cdp.send(method, {requestId: params.requestId, ...extra}, sessionId);
        row.actions.push(method);
      })().catch(error => row.errors.push(error.message));
      actions.push(action);
    });
    for (const method of ['Page.enable', 'Network.enable', 'Runtime.enable', 'Debugger.enable', 'DOM.enable', 'CSS.enable']) await cdp.send(method);
    const scriptOnly = !['continue-response', 'continue-request', 'defer-script'].includes(name);
    const patterns = [{urlPattern: name === 'no-match' ? '*/unmatched.js' : name === 'binary-script' ? '*/binary-script.js' : name === 'script-redirect' ? '*/final.js' : scriptOnly ? '*/script.js' : '*', requestStage: 'Response'}];
    if (name === 'request-response') patterns.unshift({urlPattern: '*/script.js', requestStage: 'Request'});
    await cdp.send('Fetch.enable', {patterns});
    const navigation = cdp.send('Page.navigate', {url: url + (name === 'redirect-miss' ? '/redirect' : name === 'binary-script' ? '/binary' : name === 'script-redirect' ? '/script-redirect' : name === 'defer-script' ? '/defer' : name === 'async-script' ? '/async' : name === 'module-script' ? '/module' : '/page')});
    navigation.catch(() => {});
    // 同时验证发现接口，避免只有主命令超时却遗漏共享actor失去响应。
    await new Promise(done => setTimeout(done, 100));
    const discovery = fetch(`http://127.0.0.1:${port}/json/list`, {signal: AbortSignal.timeout(1500)}).then(response => { row.discoveryStatus = response.status; });
    if (lifecycle) {
      await Promise.all([discovery, Promise.race([paused, completed.then(() => { throw new Error('脚本未暂停就完成了文档'); })])]);
      if (name === 'close-paused') await cdp.send('Target.closeTarget', {targetId: 'moli-default'});
      else await cdp.send('Page.navigate', {url: url + '/replacement'});
      await navigation.catch(error => { assert.equal(/超时/.test(error.message), false, '旧导航必须结束'); row.oldNavigationError = error.message; });
      const response = await fetch(`http://127.0.0.1:${port}/json/list`, {signal: AbortSignal.timeout(1500)});
      assert.equal(response.status, 200);
      if (name === 'replace-paused') {
        await new Promise(done => setTimeout(done, 250));
        row.page = (await cdp.send('Runtime.evaluate', {expression: '({title:document.title,executed:globalThis.executed??0})', returnByValue: true})).result.value;
        assert.deepEqual(row.page, {title: 'replacement', executed: 0});
      }
      delete row.log;
      return row;
    }
    await Promise.all([navigation, completed, discovery]);
    await Promise.all(actions);
    assert.deepEqual(row.errors, []);
    row.page = (await cdp.send('Runtime.evaluate', {expression: '({url:location.href,title:document.title,executed:globalThis.executed??0})', returnByValue: true})).result.value;
    assert.equal(row.page.title, 'response fixture');
    assert.equal(row.page.executed, name === 'fulfill-script' ? 7 : name === 'abort-script' ? 0 : 1);
    assert.equal(row.pauses.some(pause => pause.type === 'Script'), name !== 'no-match', '经典脚本响应暂停不能被直接放行');
    assert.equal(row.pauses.some(pause => pause.type === 'Document'), !scriptOnly);
    if (name === 'request-response') assert.deepEqual(row.pauses.map(pause => pause.status ?? 'request'), ['request', 200]);
    if (name === 'body-script') assert.equal(row.body, scriptSource);
    if (name === 'binary-script') assert.equal(row.bodyBase64, binarySource.toString('base64'), '读取响应必须保留非UTF8原始字节');
    assert.equal(requests.slice(firstRequest).filter(path => path === (name === 'script-redirect' ? '/final.js' : name === 'binary-script' ? '/binary-script.js' : '/script.js')).length, 1, '响应继续或回填不能重发原脚本请求');
    assert.equal(row.discoveryStatus, 200);
    assert.equal(row.responses.length > 0, true);
  } catch (error) { row.error = error.stack; }
  finally { clearTimeout(timeout); cdp?.socket.close(); child.kill(); await new Promise(done => child.exitCode !== null ? done() : child.once('exit', done)); row.serverRequests = requests.slice(firstRequest); }
  if (!row.error) delete row.log;
  return row;
}

try { for (const name of cases.length ? cases : ['pattern-miss', 'continue-response', 'continue-request', 'fulfill-script', 'fulfill-original', 'abort-script', 'redirect-miss', 'body-script', 'binary-script', 'body-stream', 'response-override', 'request-response', 'script-redirect', 'no-match', 'defer-script', 'async-script', 'module-script', 'close-paused', 'replace-paused']) { const row = await run(name); rows.push(row); console.log(JSON.stringify({...row, log: undefined})); } }
finally { fixture.closeAllConnections(); await new Promise(done => fixture.close(done)); }
await writeFile(output, JSON.stringify({time: new Date().toISOString(), binary, oracle: '仅Moli后端合同回归，不代表完整DevTools界面验收', rows}, null, 2));
assert.equal(rows.filter(row => row.error).length, 0, '响应拦截导航回归失败，详见证据');
