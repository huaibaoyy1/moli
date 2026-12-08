import assert from 'node:assert/strict';
import {readFile, writeFile} from 'node:fs/promises';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {Cdp} from './quick-page.mjs';
const require = createRequire(import.meta.url), {createBrowser} = require('../bindings/node'), {createConfiguredPage} = require('../starbucks/moli-page.cjs');
const endpoint = process.env.MOLI_ENDPOINT;
assert.ok(endpoint, '必须显式指定自有Moli SUT，不自动连接浏览器');
const version = await (await fetch(endpoint + '/json/version')).json();
assert.equal(new URL(version.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 15000), browser = await createBrowser();
const file = resolve(process.argv[2] ?? 'doc/evidence/PAGE_OPTIONS_UNIFIED_20261019.json');
const report = {at: new Date().toISOString(), role: 'Moli DLL and Moli CDP; no browser oracle', version, rows: []};
const base = resolve('Huaibao/examples/page-options/fixtures'), profile = JSON.parse(await readFile(base + '/profile.json', 'utf8'));
const url = 'https://moli.fixture/unified';
const probe = `(async()=>{const c=document.createElement('canvas');c.width=8;c.height=8;const x=c.getContext('2d'),g=x.createLinearGradient(0,0,8,0);g.addColorStop(0,'red');g.addColorStop(1,'blue');x.fillStyle=g;x.fillRect(0,0,8,8);const worker=await new Promise((resolve,reject)=>{const w=new Worker('data:application/javascript,'+encodeURIComponent('postMessage({hc:navigator.hardwareConcurrency,dm:navigator.deviceMemory,ua:navigator.userAgent})'));w.onmessage=e=>{w.terminate();resolve(e.data)};w.onerror=e=>{w.terminate();reject(Error(e.message))}});return {proof:globalThis.resourceProof,ua:navigator.userAgent,languages:navigator.languages,hc:navigator.hardwareConcurrency,dm:navigator.deviceMemory,touch:navigator.maxTouchPoints,dnt:navigator.doNotTrack,inner:[innerWidth,innerHeight],screen:[screen.width,screen.height],dpr:devicePixelRatio,media:matchMedia('(width:800px)').matches,client:document.documentElement.clientWidth,heap:performance.memory.jsHeapSizeLimit,tiny:x.fillStyle===g,pixels:Array.from(x.getImageData(0,0,8,8).data),worker}})()`;

/** 执行真实CDP求值；page/expression为会话与脚本，返回按值结果，页面异常抛错；只针对自有Moli。 */
async function evaluate(page, expression) {
  const value = await page.send('Runtime.evaluate', {expression, returnByValue: true, awaitPromise: true});
  assert.ok(!value.exceptionDetails, JSON.stringify(value.exceptionDetails)); return value.result.value;
}

/** 两入口原样消费同一个对象；options为JSON创建配置，返回两侧快照，差异抛错；始终关闭自建Page。 */
async function compare(options) {
  const before = JSON.stringify(options), native = await browser.newPage(options); let remote;
  try {
    remote = await createConfiguredPage(cdp, options);
    await native.goto(url); await remote.send('Page.navigate', {url});
    for (let i = 0; i < 30 && !await evaluate(remote, "document.readyState==='complete'"); i++) await new Promise(done => setTimeout(done, 100));
    const a = await native.evaluate(probe), b = await evaluate(remote, probe);
    assert.deepEqual(b, a, '同一个options的DLL/CDP可见值必须相同');
    assert.equal(JSON.stringify(options), before, '入口不得改写调用者options');
    assert.equal(a.proof, 'shared-options'); assert.equal(a.ua, options.userAgent);
    assert.deepEqual(a.languages, ['fr-FR','fr']); assert.equal(a.hc, 6); assert.equal(a.touch, 3);
    assert.equal(a.heap, options.memory.jsHeapSizeLimit); assert.equal(a.tiny, true);
    assert.deepEqual(a.worker, {hc: 6, dm: a.dm, ua: options.userAgent});
    const full = options.fingerprint.mode !== 'emulation-only';
    assert.equal(a.dm === 32, full); assert.equal(a.dnt === '1', full);
    if (!full) { assert.deepEqual(a.inner, [800,600]); assert.deepEqual(a.screen, [1600,900]); assert.equal(a.dpr, 2); assert.equal(a.media, true); }
    return {native: a, cdp: b};
  } finally { if (remote) await remote.close(); await native.close(); }
}

try {
  for (const mode of ['full', 'emulation-only']) for (const source of ['inline','file']) {
    const options = {baseDir: base, proxy: null, canvasBackend: 'tiny-skia', emulation: {file: resolve('browser-profile.json')}, userAgent: 'UnifiedOptions/1', acceptLanguage: 'fr-FR,fr;q=0.9', userAgentData: {brands:[{brand:'Chromium',version:'155'}], mobile:false,platform:'Windows'}, memory:{jsHeapSizeLimit:4395630592}, workerGlobalCount:399,
      fingerprint:{mode,name:'same-options',cap:'shape',...(source==='file'?{file:'profile.json'}:{profile})},resources:{local:[{url,file:'page.html',contentType:'text/html; charset=utf-8'}]}};
    report.rows.push({name: mode + '-' + source, options, ...await compare(options)});
  }
  const omitted = {proxy:null,canvasBackend:'tiny-skia',userAgent:'UnifiedOptions/1',memory:{jsHeapSizeLimit:4395630592},fingerprint:{name:'cwd-default',cap:'shape',file:'Huaibao/examples/page-options/fixtures/profile.json'},resources:{local:[{url,file:'Huaibao/examples/page-options/fixtures/page.html',contentType:'text/html'}]}};
  report.rows.push({name:'省略mode和baseDir', ...await compare(omitted)});
  const {browserContextIds: before} = await cdp.send('Target.getBrowserContexts');
  const invalid = [
    {fingerprint:{mode:'unknown',name:'bad',cap:'shape',profile:{}}},
    {fingerprint:{name:'bad',cap:'shape',file:'missing.json',profile:{}}},
    {fingerprint:{name:'bad',cap:'shape',file:'missing-file-should-not-exist.json'}},
    {fingerprint:{name:'bad',cap:'shape',profile:[]}},
    {fingerprint:{mode:'emulation-only',name:'bad',cap:'shape',profile:{navigator:{maxTouchPoints:17}}}},
    {canvasBackend:'bad'}, {unrecognizedOption:true}, {browserContextId:'must-not-overwrite-owner'},
  ];
  for (const options of invalid) { await assert.rejects(browser.newPage(options)); await assert.rejects(createConfiguredPage(cdp, options)); }
  const {browserContextIds: after} = await cdp.send('Target.getBrowserContexts');
  assert.deepEqual(after.sort(), before.sort(), '配置失败不得遗留Context');
  report.invalidCases = invalid.length; report.complete = true;
} catch (error) { report.error = error.stack; process.exitCode = 1; }
finally { await browser.close(); cdp.socket.close(); await writeFile(file, JSON.stringify(report)); }
console.log(JSON.stringify({file,complete:report.complete,cases:report.rows.length,error:report.error}));
