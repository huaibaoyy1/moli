/**
 * 在真 Chrome 或 Moli 里跑同一批对照测试，结果写成 JSON，再用 diff.cjs 比较。用法见 doc/references/CHROME_DIFF_HANDBOOK.md。
 *
 *   node scripts/chrome-diff/run.cjs chrome <chrome可执行文件> <输出.json> --case trusted-types
 *   node scripts/chrome-diff/run.cjs moli <SDK目录> <输出.json> --case trusted-types [--hook <hook.js>]
 *   node scripts/chrome-diff/run.cjs chrome|moli <...> <输出.json> --page <本地html>
 *
 * 可选 --env none,enforce,... 只跑指定环境。只监听 127.0.0.1；Chrome 用 Xvfb 有界面、临时 profile，不挂 CDP，结束后关闭并删除。
 */
const http = require('node:http'), fs = require('node:fs'), path = require('node:path'), {launch, inject, withTimeout} = require('./launch.cjs');
const [engine, target, outFile, ...rest] = process.argv.slice(2), opt = {};
for (let i = 0; i < rest.length; i += 2) opt[rest[i].replace(/^--/, '')] = rest[i + 1];
if (!['chrome', 'moli'].includes(engine) || !outFile || !(opt.case || opt.page)) { console.error('用法见文件头'); process.exit(2); }
const SINK = "require-trusted-types-for 'script'";
/** 每个环境是一次独立的顶层导航；worker 开头的把测试放进 Dedicated Worker，iframe 放进同源子框架。 */
const ENVS = {
  none: {}, enforce: {csp: SINK}, names: {csp: `trusted-types a dup default n1 'allow-duplicates'; ${SINK}`}, names2: {csp: 'trusted-types a dup'}, report: {reportOnly: SINK},
  isolated: {isolated: true}, iframe: {}, worker: {}, workerEnforce: {csp: SINK},
};
const envs = opt.page ? ['page'] : (opt.env ? opt.env.split(',') : opt.case === 'scan' ? ['none'] : Object.keys(ENVS));
const bad = envs.filter(e => e !== 'page' && !ENVS[e]); if (bad.length) { console.error('未知环境', bad.join()); process.exit(2); }
const here = f => fs.readFileSync(path.join(__dirname, f), 'utf8'), results = {}, waiters = {};
const done = env => new Promise(r => { if (results[env]) r(); else waiters[env] = r; });
const TYPES = {'.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png'};
const report = (env, next) => `r=>fetch('/__result',{method:'POST',body:JSON.stringify({env:'${env}',result:r})}).then(()=>{${engine === 'chrome' && next ? `setTimeout(()=>{location.href='/${next}'},50)` : ''}})`;
const server = http.createServer((req, res) => {
  const url = new URL(req.url, 'http://x'), name = url.pathname.slice(1);
  const send = (type, body) => { res.setHeader('content-type', type + '; charset=utf-8'); res.end(body); };
  if (name === '__result') { let b = ''; req.setEncoding('utf8').on('data', c => b += c).on('end', () => { const j = JSON.parse(b); results[j.env] = j.result; res.end('ok'); waiters[j.env]?.(); }); return; }
  if (name === '__record.js') return send(TYPES['.js'], here('record.js'));
  if (name === 'empty.js') return send(TYPES['.js'], '');
  if (name === '__tests.js') {
    const env = url.searchParams.get('env'), body = `self.MODE='${env}';\n${here('lib.js')};\n${here(`cases/${opt.case}.js`)}`;
    if (!env.startsWith('worker')) return send(TYPES['.js'], body);
    if (ENVS[env].csp) res.setHeader('content-security-policy', ENVS[env].csp);
    return send(TYPES['.js'], body + ';\nrunAll(TESTS).then(r=>postMessage(r))');
  }
  if (opt.page) {
    const root = path.dirname(path.resolve(opt.page)), file = path.resolve(root, '.' + decodeURIComponent(url.pathname === '/page' ? '/' + path.basename(opt.page) : url.pathname));
    if (!file.startsWith(root + path.sep) || !fs.existsSync(file) || !fs.statSync(file).isFile()) { res.statusCode = 404; return res.end(); }
    const type = TYPES[path.extname(file)] || 'application/octet-stream';
    // 主页面和同源子框架的 HTML 都注入录制脚本；Worker 入口脚本在首行前引入，不改变行号。
    if (type === 'text/html') return send(type, inject(fs.readFileSync(file, 'utf8'), '<script src="/__record.js"></script>'));
    if (/worker$/.test(req.headers['sec-fetch-dest'] || '')) { const code = fs.readFileSync(file, 'utf8'); return send(type, (/^\s*(import|export)\b/m.test(code) ? 'import "/__record.js";' : 'importScripts("/__record.js");') + code); }
    res.setHeader('content-type', type); return res.end(fs.readFileSync(file));
  }
  if (!ENVS[name]) { res.statusCode = 404; return res.end(); }
  const env = ENVS[name], next = envs[envs.indexOf(name) + 1], inChild = url.searchParams.has('child');
  if (env.csp && name !== 'workerEnforce') res.setHeader('content-security-policy', env.csp);
  if (env.reportOnly) res.setHeader('content-security-policy-report-only', env.reportOnly);
  if (env.isolated) { res.setHeader('cross-origin-opener-policy', 'same-origin'); res.setHeader('cross-origin-embedder-policy', 'require-corp'); }
  const body = name.startsWith('worker') ? `<script>const w=new Worker('/__tests.js?env=${name}');w.onmessage=e=>(${report(name, next)})(e.data);w.onerror=e=>(${report(name, next)})({'Worker 失败':e.message})</script>`
    : name === 'iframe' && !inChild ? `<script>self.finish=${report(name, next)}</script><iframe src="/iframe?child"></iframe>`
    : `<script src="/__tests.js?env=${name}"></script><script>runAll(TESTS).then(${inChild ? 'r=>parent.finish(r)' : report(name, next)})</script>`;
  send('text/html', `<!doctype html><body>${body}`);
});
(async () => {
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const base = `http://127.0.0.1:${server.address().port}/`; let side, failed = false;
  try {
    side = await launch(engine, target, opt.hook);
    // Chrome 由页面自己跳到下一个环境；Moli 逐个打开。
    for (const e of envs) { if (engine === 'moli' || e === envs[0]) await side.open(base + e); await withTimeout(done(e), 60000, e); }
  } catch (e) { failed = true; console.error('失败：' + e.message); }
  fs.writeFileSync(outFile, JSON.stringify({engine, version: side?.version, case: opt.case || opt.page, hook: opt.hook, collectedAt: new Date().toISOString(), results}, null, 1));
  console.log(`${side?.version} -> ${outFile} ${Object.entries(results).map(([k, v]) => `${k}:${v.steps ? v.steps.length : Object.keys(v).length}`).join(' ')}`);
  await side?.close(); process.exit(failed ? 1 : 0);
})();
