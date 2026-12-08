const assert = require('node:assert/strict');
const { createServer } = require('node:http');
const { resolve } = require('node:path');
const { setTimeout: delay } = require('node:timers/promises');
const { createBrowser } = require('../bindings/node/index.js');

const [artifact, mode, sizeText, roundsText, workload = 'loaded'] = process.argv.slice(2);
const size = Number(sizeText), rounds = Number(roundsText), mib = 1024 * 1024;
assert(artifact && ['reset', 'rebuild'].includes(mode) && ['loaded', 'blank'].includes(workload));
assert(Number.isSafeInteger(size) && size > 0 && size <= 50 && Number.isSafeInteger(rounds) && rounds > 0);
const libraryPath = resolve(artifact);
const options = { fingerprint: { file: resolve('Huaibao/examples/page-fingerprint/profile.json'), name: 'pool-bench', cap: 'shape' } };
const mark = (label, fields = {}) => console.log(JSON.stringify({ label, at: Date.now(), ...fields }));
const retain = 'const retain=size=>{const a=new Uint8Array(size*1024*1024);for(let i=0;i<a.length;i+=4096)a[i]=i/4096%255+1;return a;};';

/** 交付本地池负载的文档及 Worker；请求路径未知时返回 404，不访问外部服务。 */
function fixture(req, res) {
  if (req.url === '/worker.js') {
    res.writeHead(200, { 'content-type': 'application/javascript', 'cache-control': 'no-store' });
    res.end(retain + 'self.mem=retain(8);setInterval(()=>{},60000);postMessage(self.mem.byteLength);');
    return;
  }
  if (req.url !== '/') { res.writeHead(404).end(); return; }
  res.writeHead(200, { 'content-type': 'text/html', 'cache-control': 'no-store', 'set-cookie': 'pool_session=active; Path=/; HttpOnly' });
  res.end('<!doctype html><p>pool fixture</p><script>' + retain + `
    globalThis.previous=[localStorage.getItem('key'),sessionStorage.getItem('key')];
    globalThis.retained=retain(16);localStorage.setItem('key','local');sessionStorage.setItem('key','session');
    globalThis.workerReady=new Promise((done,fail)=>{globalThis.w=new Worker('/worker.js');w.onmessage=e=>done(e.data);w.onerror=()=>fail(Error('worker'));});
  </script>`);
}

/** 记录同一槽的更换阶段；返回毫秒，操作失败抛出；同槽调用须串行。 */
async function recycle(slot) {
  const start = performance.now();
  if (mode === 'reset') {
    await slot.page.reset();
    return { recycleMs: performance.now() - start };
  }
  await slot.page.close();
  slot.page = null;
  const closed = performance.now();
  slot.page = await slot.browser.newPage(options);
  const created = performance.now();
  return { recycleMs: created - start, closeMs: closed - start, createMs: created - closed };
}

/** 运行一次池负载，记录真实并发及回收；失败时等待各槽停止再清理。 */
async function run() {
  const server = createServer(fixture);
  await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); });
  const url = `http://127.0.0.1:${server.address().port}/`;
  const slots = Array.from({ length: size }, () => ({}));
  let active = 0, maxActive = 0;
  try {
    const startup = performance.now();
    await Promise.all(slots.map(async slot => { slot.browser = await createBrowser({ libraryPath }); }));
    mark('browser-pool', { ms: performance.now() - startup });
    await delay(80);
    const initial = performance.now();
    await Promise.all(slots.map(async slot => { slot.page = await slot.browser.newPage(options); }));
    mark('initial-pages', { ms: performance.now() - initial });

    const load = async slot => {
      if (workload === 'blank') return;
      await slot.page.goto(url);
      assert.deepEqual(await slot.page.evaluate('workerReady.then(bytes=>[...previous,retained.byteLength,bytes])'), [null, null, 16 * mib, 8 * mib]);
    };
    await Promise.all(slots.map(load));
    mark('simultaneously-loaded');
    await delay(150);
    if (workload === 'loaded') assert((await slots[0].page.huaibao.cookies()).some(row => row.name === 'pool_session'));
    await Promise.all(slots.map(recycle));
    assert.deepEqual(await slots[0].page.huaibao.cookies(), []);
    assert.equal(await slots[0].page.evaluate('typeof retained'), 'undefined');

    mark('measure-start');
    const start = performance.now(), cpu = process.cpuUsage();
    const completed = await Promise.allSettled(slots.map(async slot => {
      const rows = [];
      for (let i = 0; i < rounds; i++) {
        const began = performance.now();
        maxActive = Math.max(maxActive, ++active);
        try {
          await load(slot);
          const loaded = performance.now();
          rows.push({ ...await recycle(slot), loadMs: loaded - began, cycleMs: performance.now() - began });
        } finally { active--; }
      }
      return rows;
    }));
    const wallMs = performance.now() - start, used = process.cpuUsage(cpu);
    const rows = completed.flatMap(result => { if (result.status === 'rejected') throw result.reason; return result.value; });
    mark('measure-end', { wallMs, cpuMs: (used.user + used.system) / 1000, maxActive, rows });

    await Promise.all(slots.map(async slot => {
      assert.deepEqual(await slot.page.huaibao.cookies(), []);
      assert.equal(await slot.page.evaluate('typeof retained'), 'undefined');
    }));
    await Promise.all(slots.map(async slot => { await slot.page.close(); slot.page = null; }));
    await delay(220);
    mark('after-pages');
    await delay(150);
  } finally {
    await Promise.allSettled(slots.map(slot => slot.page?.close()));
    await Promise.allSettled(slots.map(slot => slot.browser?.close()));
    mark('after-browsers');
    await delay(70);
    server.closeAllConnections();
    await new Promise(done => server.close(done));
  }
}

run().catch(error => { console.error(error); process.exitCode = 1; });
