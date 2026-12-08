import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { Cdp } from './quick-page.mjs';

const [mode, path, ...flags] = process.argv.slice(2);
assert(['dll', 'exe'].includes(mode), '用法：node scripts/auto-clock-regression.mjs dll|exe [产物路径] [--baseline]');
const artifact = resolve(path && !path.startsWith('--') ? path : mode === 'dll' ? 'target/quick-dev/huaibao.dll' : 'target/quick-dev/moli.exe');
const baseline = [path, ...flags].includes('--baseline');
const watchdog = setTimeout(() => { console.error('自动时钟探针真实超时'); process.exit(124); }, 45000);

/** 生成同一逻辑起点的合成负载。mode 为调度分布，n 为回调数，返回内联 JS；按当前测试脚本提供合法值。 */
function timerProbe(mode, n) {
  return `const mode=${JSON.stringify(mode)},n=${n};
    globalThis.probe=new Promise(done=>setTimeout(()=>setTimeout(()=>{
      const start=performance.now();let count=0,previous=-1,order=true,micro=0,time=true;
      function complete(index) {
        if(index!==previous+1||micro!==count)order=false;
        const expected=mode==='same'?1000:mode==='spread'?1000+index:1+index;
        if(Math.abs(performance.now()-start-expected)>.2)time=false;
        previous=index;count++;
        queueMicrotask(()=>{micro++;if(count===n)done({count,micro,order,time,virtualMs:Math.round(performance.now()-start)});});
        if(mode==='chain'&&count<n)setTimeout(()=>complete(count),1);
      }
      if(mode==='chain')setTimeout(()=>complete(0),1);
      else for(let i=0;i<n;i++)setTimeout(()=>complete(i),mode==='same'?1000:1000+i);
    },50),0));`;
}

const workerProbe = `globalThis.probe=new Promise((done,fail)=>{
  const source='onmessage=()=>{const start=performance.now();setTimeout(()=>postMessage(performance.now()-start),125);postMessage("armed");}';
  const blob=URL.createObjectURL(new Blob([source],{type:'application/javascript'}));
  const worker=new Worker(blob);let workerMs;worker.onerror=fail;
  worker.onmessage=event=>{
    if(event.data==='armed'){setTimeout(()=>{worker.terminate();URL.revokeObjectURL(blob);done({workerMs});},750);return;}
    workerMs=event.data;
  };
  worker.postMessage(null);
});`;
const networkProbe = `globalThis.probe=new Promise(done=>{
  const order=[];
  function finish(name){order.push(name);if(order.length===2)done(order);}
  fetch('/slow').then(response=>response.text()).then(text=>finish(text));
  setTimeout(()=>finish('timer'),1000);
});`;

/** 提供环回测试资源。请求和响应属于本地 fixture，返回无值；慢资源用宿主真实时间交付。 */
function fixture(req, res) {
  const { pathname, searchParams } = new URL(req.url, 'http://fixture');
  res.setHeader('Cache-Control', 'no-store');
  if (pathname === '/slow') {
    res.setHeader('Content-Type', 'text/plain');
    setTimeout(() => res.end('fetch'), 170);
    return;
  }
  res.setHeader('Content-Type', 'text/html');
  res.end(pathname === '/blank' ? '<title>blank</title>' : `<script>${pathname === '/worker' ? workerProbe : pathname === '/network' ? networkProbe : timerProbe(pathname.slice(1), Number(searchParams.get('n')))}</script>`);
}

const server = createServer(fixture);
await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); });
const url = `http://127.0.0.1:${server.address().port}`;
let browser, cdp, child, exited;
const rows = [];

/** 创建启用自动推进的新 Page；返回统一测试接口，失败时关闭已创建的 Context；仅连接本次启动的 Moli。 */
async function newPage() {
  if (browser) return browser.newPage({ autoAdvanceClock: true });
  const { browserContextId } = await cdp.send('Target.createBrowserContext');
  const close = () => cdp.send('Target.disposeBrowserContext', { browserContextId });
  try {
    await cdp.send('Emulation.setHuaibaoPageOptions', { browserContextId, autoAdvanceClock: true });
    const { targetId } = await cdp.send('Target.createTarget', { browserContextId, url: 'about:blank' });
    const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
    return { close, goto: url => cdp.send('Page.navigate', { url }, sessionId), evaluate: async expression => {
      const { exceptionDetails, result } = await cdp.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }, sessionId);
      assert.equal(exceptionDetails, undefined, JSON.stringify(exceptionDetails));
      return result.value;
    } };
  } catch (error) { await close(); throw error; }
}

/** 测量导航到结果读回；path 为本地路径，返回耗时和负载结果，失败时回收 Page。 */
async function measure(path) {
  const page = await newPage();
  try {
    const start = performance.now();
    await page.goto(url + path);
    const result = await page.evaluate('globalThis.probe');
    return { wallMs: Math.round((performance.now() - start) * 10) / 10, result };
  } finally { await page.close(); }
}

try {
  if (mode === 'dll') {
    const { createBrowser } = createRequire(import.meta.url)('../bindings/node/index.js');
    browser = await createBrowser({ libraryPath: artifact });
  } else {
    const port = createServer();
    await new Promise(done => port.listen(0, '127.0.0.1', done));
    const address = `http://127.0.0.1:${port.address().port}`;
    await new Promise(done => port.close(done));
    child = spawn(artifact, ['serve', '--host', '127.0.0.1', '--port', new URL(address).port, '--http-no-proxy', '*', '--log-level', 'warn'], { windowsHide: true, stdio: 'ignore' });
    exited = once(child, 'exit');
    let version;
    for (let attempt = 0; attempt < 80 && !version; attempt++) {
      version = await fetch(`${address}/json/version`, { signal: AbortSignal.timeout(200) }).then(result => result.json()).catch(() => null);
      if (!version) await delay(40);
    }
    assert.equal(new URL(version?.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
    cdp = await Cdp.connect(version.webSocketDebuggerUrl, 8000);
  }

  for (const kind of ['same', 'spread', 'chain']) {
    await measure(`/${kind}?n=50`);
    for (const n of mode === 'dll' ? [500, 2000, 8000] : [2000, 8000]) {
      const wallMs = [];
      for (let repeat = 0; repeat < (mode === 'dll' ? 3 : 1); repeat++) {
        const sample = await measure(`/${kind}?n=${n}`);
        assert.deepEqual(sample.result, { count: n, micro: n, order: true, time: true, virtualMs: kind === 'same' ? 1000 : kind === 'spread' ? 999 + n : n });
        wallMs.push(sample.wallMs);
      }
      rows.push({ kind, n, wallMs });
    }
  }

  if (!baseline) {
    const n = 10010;
    for (const kind of ['same', 'spread']) {
      const sample = await measure(`/${kind}?n=${n}`);
      assert.deepEqual(sample.result, { count: n, micro: n, order: true, time: true, virtualMs: kind === 'same' ? 1000 : 999 + n });
      rows.push({ kind, n, ...sample });
    }
    const worker = await measure('/worker');
    assert.ok(Math.abs(worker.result.workerMs - 125) < 20, JSON.stringify(worker));
    const network = await measure('/network');
    assert.ok(network.wallMs >= 170, JSON.stringify(network));
    assert.deepEqual(network.result, ['fetch', 'timer']);
    const page = await newPage();
    try {
      await page.goto(url + '/blank');
      await page.evaluate('huaibao.clock.freeze(); globalThis.timer = false; setTimeout(() => { timer = true }, 50); true');
      await delay(70);
      assert.equal(await page.evaluate('timer'), false);
      const explicit = await page.evaluate('huaibao.clock.advance(60, {maxTasks:16, timeoutMs:1000})');
      assert.equal(explicit.advancedMs, 60);
      assert.equal(explicit.frozen, true);
      assert.equal(await page.evaluate('timer'), true);
      assert.equal(await page.evaluate('huaibao.clock.resume().frozen'), false);
      rows.push({ worker, network, explicitAndFreeze: true });
    } finally { await page.close(); }
  }
  console.log(JSON.stringify({ mode, baseline, artifact, rows }));
} finally {
  cdp?.socket.close();
  if (child && child.exitCode === null) { child.kill(); await exited; }
  if (browser) await browser.close();
  await new Promise(done => server.close(done));
  clearTimeout(watchdog);
}
