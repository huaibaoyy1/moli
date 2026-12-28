/**
 * 在真 Chrome 或 Moli 里跑同一批对照测试，结果写成 JSON，再用 diff.cjs 比较。用法见 doc/references/CHROME_DIFF_HANDBOOK.md。
 *
 *   node scripts/chrome-diff/run.cjs chrome <chrome可执行文件> <输出.json> --case trusted-types
 *   node scripts/chrome-diff/run.cjs moli <SDK目录> <输出.json> --case trusted-types [--hook <hook.js>]
 *
 * 可选 --chrome-arg '--disable-popup-blocking' 给 Chrome 加启动参数；
 * 可选 --env none,enforce,... 只跑指定环境。只监听 127.0.0.1；Chrome 用 Xvfb 有界面、临时 profile，不挂 CDP，结束后关闭并删除。
 */
const http = require('node:http'), fs = require('node:fs'), path = require('node:path'), {launch, withTimeout} = require('./launch.cjs');
const [engine, target, outFile, ...rest] = process.argv.slice(2), opt = {};
for (let i = 0; i < rest.length; i += 2) opt[rest[i].replace(/^--/, '')] = rest[i + 1];
if (!['chrome', 'moli'].includes(engine) || !outFile || !opt.case) { console.error('用法见文件头'); process.exit(2); }
const SINK = "require-trusted-types-for 'script'";
/** 每个环境是一次独立的顶层导航；worker 开头的把测试放进 Dedicated Worker，shared、service 放进对应的 Worker，iframe 放进同源子框架。 */
const ENVS = {
  none: {}, enforce: {csp: SINK}, names: {csp: `trusted-types a dup default n1 'allow-duplicates'; ${SINK}`}, names2: {csp: 'trusted-types a dup'}, report: {reportOnly: SINK},
  isolated: {isolated: true}, iframe: {}, noeval: {csp: "script-src 'self' 'unsafe-inline'"}, worker: {}, workerNoeval: {csp: "script-src 'self' 'unsafe-inline'"}, workerEnforce: {csp: SINK}, shared: {}, service: {},
};
const envs = (opt.env ? opt.env.split(',') : opt.case === 'scan' ? ['none'] : Object.keys(ENVS).filter(e => !['shared', 'service'].includes(e)));
const bad = envs.filter(e => !ENVS[e]); if (bad.length) { console.error('未知环境', bad.join()); process.exit(2); }
const here = f => fs.readFileSync(path.join(__dirname, f), 'utf8'), results = {}, waiters = {};
const done = env => new Promise(r => { if (results[env]) r(); else waiters[env] = r; });
// --shard k/n：只跑第 k 片（从 0 起），用例多时分几个进程并行。
const [part, parts] = (opt.shard || '0/1').split('/').map(Number), shard = parts > 1 ? `;\nself.TESTS=self.TESTS.filter((_,i)=>i%${parts}===${part});` : '';
const TYPES = {'.js': 'text/javascript'};
const report = (env, next) => `r=>fetch('/__result',{method:'POST',body:JSON.stringify({env:'${env}',result:r})}).then(()=>{${engine === 'chrome' && next ? `setTimeout(()=>{location.href='/${next}'},50)` : ''}})`;
const server = http.createServer((req, res) => {
  const url = new URL(req.url, 'http://x'), name = url.pathname.slice(1);
  const send = (type, body) => { res.setHeader('content-type', type + '; charset=utf-8'); res.end(body); };
  if (name === '__result') { let b = ''; req.setEncoding('utf8').on('data', c => b += c).on('end', () => { const j = JSON.parse(b); results[j.env] = j.result; res.end('ok'); waiters[j.env]?.(); }); return; }
  if (name === 'empty.js') return send(TYPES['.js'], '');
  if (name === '__tests.js') {
    const env = url.searchParams.get('env'), body = `self.MODE='${env}';\n${here('lib.js')};\n${here(`cases/${opt.case}.js`)}${shard}`;
    // 回复都带上 ports[0]：SharedWorker 是连接端口，ServiceWorker 是页面传来的端口。
    if (env === 'shared') return send(TYPES['.js'], body + ';\nconst ready=runAll(TESTS);onconnect=e=>ready.then(r=>e.ports[0].postMessage(r))');
    if (env === 'service') return send(TYPES['.js'], body + ';\nlet ready;onmessage=e=>e.waitUntil((ready??=runAll(TESTS)).then(r=>e.ports[0].postMessage(r)))');
    if (!env.startsWith('worker')) return send(TYPES['.js'], body);
    if (ENVS[env].csp) res.setHeader('content-security-policy', ENVS[env].csp);
    return send(TYPES['.js'], body + ';\nrunAll(TESTS).then(r=>postMessage(r))');
  }
  if (!ENVS[name]) { res.statusCode = 404; return res.end(); }
  const env = ENVS[name], next = envs[envs.indexOf(name) + 1], inChild = url.searchParams.has('child');
  if (env.csp && name !== 'workerEnforce') res.setHeader('content-security-policy', env.csp);
  if (env.reportOnly) res.setHeader('content-security-policy-report-only', env.reportOnly);
  if (env.isolated) { res.setHeader('cross-origin-opener-policy', 'same-origin'); res.setHeader('cross-origin-embedder-policy', 'require-corp'); }
  const body = name.startsWith('worker') ? `<script>const w=new Worker('/__tests.js?env=${name}');w.onmessage=e=>(${report(name, next)})(e.data);w.onerror=e=>(${report(name, next)})({'Worker 失败':e.message})</script>`
    : name === 'shared' ? `<script>const w=new SharedWorker('/__tests.js?env=shared');w.port.onmessage=e=>(${report(name, next)})(e.data);w.onerror=e=>(${report(name, next)})({'Worker 失败':String(e.message)})</script>`
    : name === 'service' ? `<script>navigator.serviceWorker.register('/__tests.js?env=service').then(async g=>{const w=g.installing??g.waiting??g.active,c=new MessageChannel();c.port1.onmessage=e=>(${report(name, next)})(e.data);if(w.state!=='activated')await new Promise(r=>w.addEventListener('statechange',()=>w.state==='activated'&&r()));w.postMessage(1,[c.port2])}).catch(e=>(${report(name, next)})({'Worker 失败':String(e)}))</script>`
    : name === 'iframe' && !inChild ? `<script>self.finish=${report(name, next)}</script><iframe src="/iframe?child"></iframe>`
    : `<script src="/__tests.js?env=${name}"></script><script>runAll(TESTS).then(${inChild ? 'r=>parent.finish(r)' : report(name, next)})</script>`;
  send('text/html', `<!doctype html><body>${body}`);
});
(async () => {
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const base = `http://127.0.0.1:${server.address().port}/`; let side, failed = false;
  try {
    side = await launch(engine, target, opt.hook, opt['chrome-arg'] ? opt['chrome-arg'].split(' ') : []);
    // Chrome 由页面自己跳到下一个环境；Moli 逐个打开。
    for (const e of envs) { if (engine === 'moli' || e === envs[0]) await side.open(base + e); await withTimeout(done(e), 60000, e); }
  } catch (e) { failed = true; console.error('失败：' + e.message); }
  fs.writeFileSync(outFile, JSON.stringify({engine, version: side?.version, case: opt.case, hook: opt.hook, collectedAt: new Date().toISOString(), results}, null, 1));
  console.log(`${side?.version} -> ${outFile} ${Object.entries(results).map(([k, v]) => `${k}:${Object.keys(v).length}`).join(' ')}`);
  await side?.close(); process.exit(failed ? 1 : 0);
})();
