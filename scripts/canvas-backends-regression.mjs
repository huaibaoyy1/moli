import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
const require = createRequire(import.meta.url), { createBrowser } = require('../bindings/node/index.js');
const baseline = process.argv.includes('--baseline'), originalOnly = process.argv.includes('--original-only');
const file = resolve(process.argv.find(v => v.endsWith('.json')) ?? `doc/evidence/CANVAS_BACKENDS_${baseline ? 'BEFORE' : originalOnly ? 'DISABLED' : 'AFTER'}_20261019.json`);
const sdkDefault = process.argv.includes('--sdk-default');
const library = resolve(process.env.MOLI_EMBED_LIBRARY ?? (sdkDefault ? 'bindings/node/build/huaibao.dll' : 'target/quick-dev/huaibao.dll'));

/** 绘制可区分后端的固定场景；无参数，返回RGBA及反射快照，失败向evaluate抛错；不安装hook或读取后端内部槽。 */
function scene() {
  const canvas = document.createElement('canvas'); canvas.width = 32; canvas.height = 32;
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = 'rgba(240,30,10,0.8)'; ctx.fillRect(0.3, 0.7, 21.4, 20.6);
  ctx.beginPath(); ctx.moveTo(1.2, 3.4); ctx.bezierCurveTo(12, 2, 21, 29, 28, 23); ctx.lineWidth = 2.75; ctx.strokeStyle = 'blue'; ctx.stroke();
  return { pixels: Array.from(ctx.getImageData(0, 0, 32, 32).data), keys: Object.getOwnPropertyNames(ctx), proto: Object.getPrototypeOf(ctx) === CanvasRenderingContext2D.prototype, ctor: canvas.constructor.name };
}
const expression = `(${scene.toString()})()`;
const workerScene = scene.toString().replace("document.createElement('canvas')", 'new OffscreenCanvas(32,32)').replace('CanvasRenderingContext2D.prototype', 'OffscreenCanvasRenderingContext2D.prototype');
const workerSource = `postMessage((${workerScene})());`;
/** 对完整像素而非长度取哈希；value为读回结果，返回哈希，无异常；Node侧不改变页面输入。 */
function hash(value) { return createHash('sha256').update(Buffer.from(value.pixels)).digest('hex'); }

/** 读取原入口配置；无参数，返回原资源/profile配置，解析或定位失败抛错；不运行或改写站点JS。 */
async function starbucksOptions() {
  const installed = createRequire('D:/Chrome_forAI/package.json');
  const { parse } = installed('@babel/parser'), traverse = installed('@babel/traverse').default, generate = installed('@babel/generator').default, t = installed('@babel/types');
  const path = require('node:path'), context = { path, __dirname: resolve('starbucks') };
  const ast = parse(await readFile('starbucks/moli-st.js', 'utf8')); let options;
  for (const node of ast.program.body) if (t.isVariableDeclaration(node)) for (const d of node.declarations) if (t.isIdentifier(d.id) && (d.id.name.startsWith('DEFAULT_') || d.id.name === 'TRANSPORT_PROFILE')) context[d.id.name] = Function(...Object.keys(context), 'return (' + generate(d.init).code + ')')(...Object.values(context));
  traverse(ast, { CallExpression(p) { if (t.isIdentifier(p.node.callee, { name: 'createConfiguredPage' })) { assert.equal(options, undefined); options = Function(...Object.keys(context), 'return (' + generate(p.node.arguments[1]).code + ')')(...Object.values(context)); } } });
  assert.ok(options?.resources?.local?.length);
  assert.equal(options.fingerprint.mode ?? 'full', 'full');
  return options;
}

const server = createServer((request, response) => { const worker = request.url.startsWith('/worker.js'); response.setHeader('content-type', worker ? 'application/javascript' : 'text/html'); response.end(worker ? workerSource : '<!doctype html><body>Canvas backend fixture</body>'); });
await new Promise(resolveListen => server.listen(0, '127.0.0.1', resolveListen));
const url = `http://127.0.0.1:${server.address().port}/`;
const browser = await createBrowser(sdkDefault ? {} : { libraryPath: library });
const result = { at: new Date().toISOString(), role: 'Moli SUT; no browser oracle', library, baseline, originalOnly, checks: [], pages: [] };
try {
  if (baseline) {
    const page = await browser.newPage({ canvasBackend: 'original' });
    try { result.original = await page.evaluate(expression); result.original.sha256 = hash(result.original); }
    finally { await page.close(); }
  } else {
    const before = JSON.parse(await readFile('doc/evidence/CANVAS_BACKENDS_BEFORE_20261019.json', 'utf8'));
    const hashes = new Set();
    for (const backend of originalOnly ? ['original'] : ['original', 'tiny-skia']) {
      const page = await browser.newPage({ canvasBackend: backend });
      try {
        const first = await page.evaluate(expression); hashes.add(hash(first));
        assert.equal(first.proto, true); assert.deepEqual(first.keys, before.original.keys);
        if (backend === 'original') assert.deepEqual(first.pixels, before.original.pixels);
        assert.deepEqual(await page.evaluate(expression), first);
        await page.goto(url);
        assert.deepEqual(await page.evaluate(expression), first, '导航后后端不变');
        const child = await page.evaluate(`(()=>{const f=document.createElement('iframe');document.body.append(f);return f.contentWindow.eval(${JSON.stringify(expression)});})()`);
        assert.equal(hash(child), hash(first), 'iframe继承Page后端');
        const cross = await page.evaluate(`(()=>{const f=document.createElement('iframe');document.body.append(f);try{const c=f.contentDocument.createElement('canvas');c.width=2;c.height=2;const x=c.getContext('2d'),g=x.createLinearGradient(0,0,2,0);CanvasGradient.prototype.addColorStop.call(g,0,'red');CanvasGradient.prototype.addColorStop.call(g,1,'blue');x.fillStyle=g;CanvasRenderingContext2D.prototype.fillRect.call(x,0,0,2,2);let ctor,getter;try{new CanvasGradient()}catch(e){ctor=e.name}try{Object.getOwnPropertyDescriptor(CanvasRenderingContext2D.prototype,'fillStyle').get.call({})}catch(e){getter=e.name}return {draw:x.getImageData(0,0,2,2).data.some(v=>v>0),factory:Object.getPrototypeOf(g)===f.contentWindow.CanvasGradient.prototype,ctor,getter}}finally{f.remove()}})()`);
        assert.deepEqual(cross, { draw: true, factory: true, ctor: 'TypeError', getter: 'TypeError' });
        for (const workerUrl of [url + 'worker.js', 'data:application/javascript,' + encodeURIComponent(workerSource)]) {
          const worker = await page.evaluate(`new Promise((resolve,reject)=>{const w=new Worker(${JSON.stringify(workerUrl)});const timer=setTimeout(()=>{w.terminate();reject(Error('Worker Canvas timeout'))},10000);w.onmessage=e=>{clearTimeout(timer);w.terminate();resolve(e.data)};w.onerror=e=>{clearTimeout(timer);w.terminate();reject(Error(e.message))}})`);
          assert.equal(hash(worker), hash(first), '异步/内联Worker继承Page后端');
        }
        const gradient = await page.evaluate(`(()=>{const c=document.createElement('canvas');c.width=16;c.height=2;const x=c.getContext('2d'),g=x.createLinearGradient(0,0,16,0);g.addColorStop(0,'red');g.addColorStop(1,'blue');x.fillStyle=g;x.fillRect(0,0,16,2);let badReceiver,badColor,badOffset;try{CanvasGradient.prototype.addColorStop.call({},0,'red')}catch(e){badReceiver=e.name}try{g.addColorStop(0,'invalid-color')}catch(e){badColor=e.name}try{g.addColorStop(2,'red')}catch(e){badOffset=e.name}return {same:x.fillStyle===g,gradientProto:Object.getPrototypeOf(g)===CanvasGradient.prototype,gradientKeys:Object.getOwnPropertyNames(g),badReceiver,badColor,badOffset,bytes:Array.from(x.getImageData(0,0,16,1).data)};})()`);
        if (backend === 'tiny-skia') {
          const oracle = JSON.parse(await readFile('doc/evidence/CANVAS_BACKENDS_ORACLE_20261019.json', 'utf8')).result;
          for (const key of ['same', 'gradientProto', 'gradientKeys', 'badReceiver', 'badColor', 'badOffset']) assert.deepEqual(gradient[key], oracle[key], `Codex oracle: ${key}`);
          assert.ok(gradient.bytes[0] > gradient.bytes[2]); assert.ok(gradient.bytes[60] < gradient.bytes[62]);
        }
        result.pages.push({ backend, sha256: hash(first), gradient, cross });
        result.checks.push(`${backend}:原生绘制/反射/重复/导航/iframe/渐变`);
      } finally { await page.close(); }
    }
    if (!originalOnly) {
      const a = await browser.newPage({ canvasBackend: 'original' }), b = await browser.newPage({ canvasBackend: 'tiny-skia' });
      try {
        for (const [page, backend] of [[a, 'original'], [b, 'tiny-skia'], [a, 'original']]) assert.equal(hash(await page.evaluate(expression)), result.pages.find(p => p.backend === backend).sha256, '同时存活Page不能串后端');
      } finally { await b.close(); await a.close(); }
      result.checks.push('同时存活Page后端隔离');
    }
    for (let i = 0; i < (originalOnly ? 2 : 12); i++) {
      const page = await browser.newPage();
      try {
        const first = await page.evaluate(expression), sha = hash(first); assert.ok(first.pixels.every(v => v === 0), '省略后端默认profile零像素');
        await page.goto(url); assert.equal(hash(await page.evaluate(expression)), sha, '默认profile在导航后保持');
        result.pages.push({ backend: 'profile', sha256: sha });
      } finally { await page.close(); }
    }
    await assert.rejects(browser.newPage({ canvasBackend: 'unknown' }), /unknown variant|canvasBackend/);
    if (originalOnly) await assert.rejects(browser.newPage({ canvasBackend: 'tiny-skia' }), /not compiled/);
    result.checks.push('省略选择/导航保持/非法值拒绝');
    if (process.env.MOLI_ENDPOINT) {
      const { Cdp } = await import('./quick-page.mjs'), { createConfiguredPage } = require('../starbucks/moli-page.cjs');
      const version = await (await fetch(process.env.MOLI_ENDPOINT + '/json/version')).json();
      const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 60000); result.cdp = { version, pages: [] };
      const probe = `(()=>{const c=document.createElement('canvas'),x=c.getContext('2d'),g=x.createLinearGradient(0,0,16,0);g.addColorStop(0,'red');g.addColorStop(1,'blue');x.fillStyle=g;return x.fillStyle===g;})()`;
      try {
        await assert.rejects(cdp.send('Emulation.setHardwareConcurrencyOverride', { hardwareConcurrency: 4 }), /wasn't found|UnknownMethod/);
        await assert.rejects(cdp.send('Emulation.setHuaibaoPageOptions', { browserContextId: 'missing-context', canvasBackend: 'original' }), /NoSuchBrowserContext/);
        result.cdp.guards = true;
        for (const backend of ['original', 'tiny-skia', null]) {
          const page = await createConfiguredPage(cdp, { ...(backend ? { canvasBackend: backend } : {}), resources: { allowUrls: [url + '*'] } });
          try {
            const evaluate = async expression => { const out = await page.send('Runtime.evaluate', { expression, returnByValue: true }); assert.ok(!out.exceptionDetails, JSON.stringify(out.exceptionDetails)); return out.result.value; };
            const first = await evaluate(probe);
            if (backend) assert.equal(first, backend === 'tiny-skia', 'CDP必须在初始about:blank已选择指定后端');
            if (backend === 'tiny-skia') {
              await cdp.send('Emulation.setHuaibaoPageOptions', { browserContextId: page.browserContextId, canvasBackend: 'original' });
              const opened = await evaluate("(()=>{globalThis.popupProbe=window.open('about:blank');return !!popupProbe})()");
              if (opened) {
                let target;
                for (let i = 0; i < 30; i++) {
                  const { targetInfos } = await cdp.send('Target.getTargets');
                  target = targetInfos.find(t => t.type === 'page' && t.browserContextId === page.browserContextId && t.targetId !== page.targetId);
                  if (target) break;
                  await new Promise(done => setTimeout(done, 100));
                }
                assert.ok(target, '弹窗必须注册独立Target');
                const { sessionId } = await cdp.send('Target.attachToTarget', { targetId: target.targetId, flatten: true });
                const query = async expression => { const out = await cdp.send('Runtime.evaluate', { expression, returnByValue: true }, sessionId); assert.ok(!out.exceptionDetails, JSON.stringify(out.exceptionDetails)); return out.result.value; };
                assert.equal(await query(probe), true, '原生弹窗继承创建者');
                await cdp.send('Page.navigate', { url }, sessionId);
                for (let i = 0; i < 30 && !await query("document.readyState==='complete'"); i++) await new Promise(done => setTimeout(done, 100));
                assert.equal(await query(probe), true, '协议接管弹窗后不能按Context默认值改后端');
                await cdp.send('Target.closeTarget', { targetId: target.targetId });
                await evaluate('delete globalThis.popupProbe');
              }
              result.cdp.popup = opened ? 'verified' : 'blocked';
            }
            for (let i = 0; i < 3; i++) {
              await page.send('Page.navigate', { url });
              for (let n = 0; n < 30 && !await evaluate("document.readyState==='complete'"); n++) await new Promise(done => setTimeout(done, 100));
              assert.equal(await evaluate(probe), first, 'CDP导航保持Page选择');
            }
            result.cdp.pages.push({ backend: backend ?? 'auto', tiny: first });
          } finally { await page.close(); }
        }
      } finally { cdp.socket.close(); }
      result.checks.push('CDP创建前配置/初始Realm/连续导航');
    }
    if (process.argv.includes('--starbucks')) {
      const options = await starbucksOptions(); result.starbucks = [];
      if (options.fingerprint?.file) {
        const bytes = await readFile(options.fingerprint.file), profile = JSON.parse(bytes);
        const keys = Object.keys(profile.canvas?.ImageData?.shape ?? {});
        result.profile = { file: options.fingerprint.file, sha256: createHash('sha256').update(bytes).digest('hex'), imageDataEntries: keys.length, has17Override: keys.some(key => key.endsWith(',254,257')) };
        assert.equal(result.profile.has17Override, false, '17实绘验收不能命中整块像素覆盖');
      }
      const seed = (await require('node:fs/promises').readdir('starbucks')).find(name => name.startsWith('seed='));
      result.seedSha256 = createHash('sha256').update(await readFile(resolve('starbucks', seed))).digest('hex');
      assert.equal(result.seedSha256, '019a8a625568f2a92b0ce8ef7168cf955e3dc50d4800fdfdeeee4d79c486bcd9');
      for (const backend of originalOnly ? ['original'] : ['original', 'tiny-skia']) {
        const page = await browser.newPage({ ...options, canvasBackend: backend });
        try {
          await page.goto('https://www.starbucks.com/gift');
          let slots;
          for (let i = 0; i < 20; i++) {
            slots = await page.evaluate(`(()=>{const row=globalThis.lopsarr?.findLast(r=>Array.isArray(r.value)&&r.value.length===77&&Array.isArray(r.value[0]));return row?.value.map(v=>Array.isArray(v?.[1])?Array.from(v[1]):null)})()`);
            if (i >= 5 && slots?.[17]?.length) break;
            await new Promise(done => setTimeout(done, 500));
          }
          assert.equal(slots?.length, 77); assert.ok(slots[17]?.length > 0, '17原样脚本必须产生数据');
          result.starbucks.push({ backend, slots: slots.map((bytes, slot) => ({ slot, length: bytes?.length, sha256: bytes ? createHash('sha256').update(Buffer.from(bytes)).digest('hex') : null })) });
        } finally { await page.close(); }
      }
      if (!originalOnly) {
        const [a,b] = result.starbucks.map(item => item.slots);
        result.starbucksChanged = a.filter((item, i) => item.sha256 !== b[i].sha256).map(item => item.slot);
        assert.ok(result.starbucksChanged.every(slot => [17,55].includes(slot)), '新增后端不能改变其他稳定槽');
      }
      result.checks.push('Starbucks原样77项/17实际绘制');
    }
  }
  result.complete = true;
} catch (error) { result.error = error.stack; process.exitCode = 1; }
finally { await browser.close(); await new Promise(done => server.close(done)); await writeFile(file, JSON.stringify(result)); }
console.log(JSON.stringify({ file, complete: result.complete, checks: result.checks, error: result.error }));
