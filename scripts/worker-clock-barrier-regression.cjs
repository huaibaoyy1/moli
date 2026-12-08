/** 检查普通 Worker 与 Page 消息依赖；参数为可选 Core 路径，输出本地实测，断言失败退出非零；关闭全部自建页面和服务。 */
const assert = require('node:assert/strict');
const { createServer } = require('node:http');
const { readFile } = require('node:fs/promises');
const { resolve } = require('node:path');
const { performance } = require('node:perf_hooks');
const { createBrowser } = require('../bindings/node');

/** 执行本地消息依赖和截止时间回归；无参数，返回空 Promise，失败抛原异常；不访问外部页面。 */
async function main() {
  const pending = new Map();
  const releases = new Set();
  const server = createServer((req, res) => {
    const url = new URL(req.url, 'http://fixture.invalid');
    const id = url.searchParams.get('id');
    if (url.pathname === '/wait') { if (releases.has(id)) res.end('ready'); else pending.set(id, res); return; }
    if (url.pathname === '/release') { releases.add(id); pending.get(id)?.end('ready'); pending.delete(id); res.end('released'); return; }
    res.setHeader('content-type', 'text/html; charset=utf-8');
    res.end('<!doctype html><title>Worker clock dependency</title>');
  });
  await new Promise((done, fail) => server.listen(0, '127.0.0.1', done).once('error', fail));
  const base = `http://127.0.0.1:${server.address().port}`;
  const libraryPath = resolve(process.argv[2] ?? 'target/quick-dev/huaibao.dll');
  const rounds = Number(process.argv[3] ?? 1);
  assert(Number.isInteger(rounds) && rounds >= 1 && rounds <= 200);
  const nativeSource = await readFile(resolve(__dirname, '../Huaibao/examples/worker-backends/file-checksum-worker.js'), 'utf8');
  let browser;
  const results = [];
  try {
    browser = await createBrowser({ libraryPath });
    for (let round = 0; round < rounds; round++) for (const mode of ['manual', 'native-enabled', 'automatic', 'timeout']) {
      const id = `${round}-${mode}`;
      const page = await browser.newPage({ autoAdvanceClock: mode === 'automatic', ...(mode === 'native-enabled' ? { workerBackends: { fileChecksum: 'native' } } : {}) });
      try {
        await page.goto(base);
        const waitUrl = `${base}/wait?id=${id}`;
        const workerSource = `postMessage('ready');onmessage=()=>{postMessage('need-response');const xhr=new XMLHttpRequest();xhr.open('GET',${JSON.stringify(waitUrl)},false);xhr.send();postMessage('done');};`;
        const release = `fetch(${JSON.stringify(`${base}/release?id=${id}`)});`;
        const reply = mode === 'native-enabled' ? `const native=new Worker(URL.createObjectURL(new Blob([${JSON.stringify(nativeSource)}],{type:'application/javascript'})));native.onmessage=e=>{globalThis.nativeResult=e.data;${release}};` : release;
        await page.evaluate(`globalThis.events=[];globalThis.done=new Promise(resolve=>globalThis.finish=resolve);globalThis.ready=new Promise(resolve=>{
          globalThis.worker=new Worker(URL.createObjectURL(new Blob([${JSON.stringify(workerSource)}],{type:'application/javascript'})));
          worker.onmessage=e=>{events.push(e.data);if(e.data==='ready')resolve(true);if(e.data==='done')finish(true);${mode === 'timeout' ? '' : `if(e.data==='need-response'){${reply}}`}};
        });void 0;`);
        await page.evaluate('ready');
        const start = performance.now();
        if (mode === 'timeout') {
          await assert.rejects(page.evaluate(`(async()=>{worker.postMessage('go');return huaibao.clock.advance(10,{timeoutMs:200,maxTasks:1000});})()`), /Worker clock synchronization timed out/);
          pending.get(id)?.end('cleanup');
          pending.delete(id);
          await page.evaluate('worker.terminate();void 0;');
          await page.huaibao.clock.resume();
          results.push({ mode, round, elapsedMs: +(performance.now() - start).toFixed(2), rejected: true });
        } else if (mode === 'automatic') {
          await page.evaluate(`new Promise(resolve=>{worker.addEventListener('message',e=>{if(e.data==='done')resolve(true);});setTimeout(()=>{},10);worker.postMessage('go');})`);
          results.push({ mode, round, elapsedMs: +(performance.now() - start).toFixed(2) });
        } else {
          const result = await page.evaluate(`(async()=>{worker.postMessage('go');return huaibao.clock.advance(10,{timeoutMs:1500,maxTasks:1000});})()`);
          assert.equal(result.advancedMs, 10);
          assert.equal(result.frozen, true);
          assert(releases.has(id));
          await page.evaluate('done');
          assert.deepEqual(await page.evaluate('events'), ['ready', 'need-response', 'done']);
          if (mode === 'native-enabled') assert.equal(await page.evaluate('nativeResult'), 'prefix1003');
          results.push({ mode, round, elapsedMs: +(performance.now() - start).toFixed(2), result });
        }
      } finally {
        pending.get(id)?.end('cleanup');
        pending.delete(id);
        await page.close();
      }
    }
    const timerPage = await browser.newPage();
    try {
      await timerPage.huaibao.clock.freeze();
      await timerPage.evaluate('globalThis.count=0;globalThis.interval=setInterval(()=>count++,10);void 0;');
      await assert.rejects(timerPage.huaibao.clock.advance(100, { maxTasks: 2 }), /maxTasks/);
      const before = await timerPage.evaluate('count');
      assert(before > 0 && before <= 2);
      await timerPage.huaibao.clock.advance(100, { maxTasks: 100 });
      assert((await timerPage.evaluate('count')) > before);
      await timerPage.evaluate('clearInterval(interval);void 0;');
      results.push({ mode: 'timer-budget', preserved: true });
    } finally { await timerPage.close(); }
    console.log(JSON.stringify({ passed: true, libraryPath, results }));
  } finally {
    for (const res of pending.values()) res.end('cleanup');
    await browser?.close();
    await new Promise(done => server.close(done));
  }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
