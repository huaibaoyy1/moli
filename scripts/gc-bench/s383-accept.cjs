/**
 * S383 时钟精度验收：timeOrigin 收敛、performance.now 浮点尾差量级、派生出口一致性、虚拟时钟不回退。
 * 用法：node scripts/gc-bench/s383-accept.cjs <SDK目录>
 * 依据 Chrome 154 源码：timeOrigin 收敛到 0.1ms，timing/csi/loadTimes 取自整毫秒；只访问 127.0.0.1。任一项失败退出码为 1。
 */
const {resolve} = require('node:path');
const http = require('node:http');
const sdk = require(resolve(process.argv[2]));
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGD4DwABBAEAX+XDSwAAAABJRU5ErkJggg==', 'base64');
const server = http.createServer((req, res) => {
  if (req.url === '/a.css') { res.setHeader('content-type', 'text/css'); return res.end('body{color:red}'); }
  if (req.url === '/a.png') { res.setHeader('content-type', 'image/png'); return res.end(PNG); }
  res.setHeader('content-type', 'text/html');
  res.end('<!doctype html><link rel=stylesheet href=/a.css><img src=/a.png><body>x');
});
const collect = `(async () => {
  const sample = () => { const v = []; const end = Date.now() + 60; let l = performance.now(); while (Date.now() < end) { const n = performance.now(); if (n !== l) v.push(n); l = n; } return v; };
  const r = {to: performance.timeOrigin, again: performance.timeOrigin, json: performance.toJSON().timeOrigin, ns: performance.timing.navigationStart, csi: chrome.csi(), lt: chrome.loadTimes(), now: sample(), ts: new Event('x').timeStamp, mark: performance.mark('m').startTime};
  r.csi = {...r.csi}; r.lt = {...r.lt};
  r.resources = performance.getEntriesByType('resource').map(e => [e.name, e.startTime]);
  r.dateDiff = Date.now() - (performance.timeOrigin + performance.now());
  const w = new Worker(URL.createObjectURL(new Blob(['const v=[];for(let i=0;i<2e5;i++){const n=performance.now();if(n!==v.at(-1))v.push(n)}postMessage({to:performance.timeOrigin,now:v,diff:Date.now()-(performance.timeOrigin+performance.now())})'])));
  r.worker = await new Promise(f => w.onmessage = e => f(e.data));
  const f = document.createElement('iframe'); f.srcdoc = 'x'; document.body.append(f); await new Promise(x => f.onload = x);
  r.iframe = {to: f.contentWindow.performance.timeOrigin, now: f.contentWindow.performance.now()};
  return JSON.stringify(r);
})()`;
let failed = 0;
const check = (name, ok, info = '') => { if (!ok) failed++; console.log(`${ok ? '通过' : '失败'} ${name}${info !== '' ? ' — ' + info : ''}`); };
const tail = x => Math.abs(x - Math.round(x * 10) / 10);
// epoch 量级的 double 间隔约 2.4e-4，用“与最近 0.1 的 double 完全相等”判断是否已收敛。
const coarse = x => x === Math.round(x * 10) / 10;
(async () => {
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const url = `http://127.0.0.1:${server.address().port}/`;
  const browser = await sdk.createBrowser();
  try {
    const runs = await Promise.all(Array.from({length: 6}, async () => { const page = await browser.newPage(); await page.goto(url); return JSON.parse(await page.evaluate(collect)); }));
    const all = f => runs.every(f);
    check('Window timeOrigin 收敛到 0.1ms', all(r => coarse(r.to)), runs.slice(0, 3).map(r => r.to).join(' '));
    check('iframe timeOrigin 收敛到 0.1ms', all(r => coarse(r.iframe.to)), runs[0].iframe.to);
    check('Worker timeOrigin 收敛到 0.1ms', all(r => coarse(r.worker.to)), runs[0].worker.to);
    check('重复读取与 toJSON 一致', all(r => r.to === r.again && r.to === r.json));
    check('navigationStart 等于 timeOrigin 取整', all(r => r.ns === Math.floor(r.to)), runs[0].ns);
    check('csi 为整毫秒且与 navigationStart 一致', all(r => r.csi.startE === r.ns && Number.isInteger(r.csi.onloadT)), `${runs[0].csi.startE} ${runs[0].csi.onloadT}`);
    check('loadTimes 为整毫秒换算的秒', all(r => r.lt.requestTime === r.ns / 1000 && [r.lt.finishDocumentLoadTime, r.lt.finishLoadTime].every(v => v === Math.round(v * 1000) / 1000)), runs[0].lt.requestTime);
    const tails = runs.map(r => Math.max(...r.now.map(tail))), workerTails = runs.map(r => Math.max(...r.worker.now.map(tail)));
    check('now 尾差为开机时长量级(1e-10..1e-6)', [...tails, ...workerTails].every(t => t > 1e-10 && t < 1e-6), `Window ${Math.max(...tails)} Worker ${Math.max(...workerTails)} 样例 ${runs[0].now.slice(2, 5).join(' ')}`);
    check('now 单调且步长不小于 0.1ms', all(r => r.now.every((v, i, a) => !i || v - a[i - 1] > 0.0999)));
    check('timeStamp/mark 与 now 同量级', all(r => [r.ts, r.mark].every(v => v > 0 && tail(v) < 1e-6)), `${runs[0].ts} ${runs[0].mark}`);
    check('资源 startTime 已收敛且非负', all(r => r.resources.length > 0 && r.resources.every(([, t]) => t >= 0 && tail(t) < 1e-6)), JSON.stringify(runs[0].resources.map(([n, t]) => [n.split('/').pop(), t])));
    check('Date.now 与 timeOrigin+now 相差不超过 2ms', all(r => Math.abs(r.dateDiff) <= 2 && Math.abs(r.worker.diff) <= 2), runs[0].dateDiff);
    const page = await browser.newPage(); await page.goto(url);
    const jump = JSON.parse(await page.evaluate(`(async () => { huaibao.clock.freeze(); const a = performance.now(), d = Date.now(), o = performance.timeOrigin; const still = performance.now() === a; await huaibao.clock.advance(10000); const r = [performance.now() - a, Date.now() - d, performance.timeOrigin === o, still]; huaibao.clock.resume(); return JSON.stringify(r); })()`));
    check('虚拟时钟冻结与推进 10 秒', Math.abs(jump[0] - 10000) < 0.2 && Math.abs(jump[1] - 10000) <= 1 && jump[2] && jump[3], JSON.stringify(jump));
    const cost = JSON.parse(await page.evaluate(`(() => { const t = Date.now(); for (let i = 0; i < 1e6; i++) performance.now(); return JSON.stringify(Date.now() - t); })()`));
    console.log(`性能 performance.now ×1e6 = ${cost} ms`);
  } finally { await browser.close(); server.close(); server.closeAllConnections(); }
  console.log(failed ? `失败 ${failed} 项` : '全部通过'); process.exitCode = failed ? 1 : 0;
})().catch(error => { console.error('FATAL', error); process.exit(1); });
