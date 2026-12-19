/**
 * 浏览器对照（oracle）：同一套页面探针分别跑服务器无头 Chromium 与被测 Moli SDK，输出每项实际值（JSON）供逐项比对。
 * 覆盖 S376/S378 已改项与第二批候选项；只打开本机 HTTP/HTTPS 测试服务器，Chromium 用临时独立 profile。
 * 用法：node chromium-oracle.cjs <chromium|moli> <playwright 模块目录|Moli SDK 目录> <测试CA pem> <服务器证书pem> <服务器私钥pem>
 *   例：node chromium-oracle.cjs chromium /root/.claude/tools/ui-shot/node_modules/playwright ca.pem srv.pem srv.key > chromium.json
 *       node chromium-oracle.cjs moli ./dl-s378 ca.pem srv.pem srv.key > moli.json
 * 证据须标注为“服务器无头 Chromium <版本>”，不等同于真实 Chrome 当前版本；Chromium 已知崩溃项记录为 rendererCrashed。
 */
const {resolve} = require('node:path');
const {readFileSync} = require('node:fs');
const http = require('node:http');
const http2 = require('node:http2');

const [kind, driverDir, caFile, certFile, keyFile] = process.argv.slice(2);

/**
 * 创建驱动。
 * @param {'chromium'|'moli'} kind 驱动类型
 * @param {string} dir Playwright 模块目录或 Moli SDK 目录
 * @returns {Promise<{label: string, close: Function, newPage: Function}>} newPage() 返回 {goto, eval, close, crashed}；
 *   eval 统一返回页面值反序列化后的结果（Moli SDK 的 evaluate 只返回字符串，所以在页面内先 JSON.stringify）。
 */
async function makeDriver(kind, dir) {
  if (kind === 'chromium') {
    const browser = await require(dir).chromium.launch({headless: true});
    const context = await browser.newContext({ignoreHTTPSErrors: true});
    return {label: `headless Chromium ${browser.version()}`, close: () => browser.close(), async newPage() {
      const p = await context.newPage(); let crashed = false; p.on('crash', () => { crashed = true; });
      return {goto: u => p.goto(u), eval: src => p.evaluate(`(async () => await (${src}))()`), close: () => p.close(), crashed: () => crashed};
    }};
  }
  process.env.SSL_CERT_FILE = resolve(caFile);
  const browser = await require(resolve(dir)).createBrowser();
  return {label: `Moli SDK ${resolve(dir)}`, close: () => browser.close(), async newPage() {
    const p = await browser.newPage();
    return {goto: u => p.goto(u), eval: async src => JSON.parse(await p.evaluate(`(async () => JSON.stringify(await (${src})))()`)), close: () => p.close(), crashed: () => false};
  }};
}
const seen = {};
const workerSrc = {
  '/w.js': `postMessage(JSON.stringify({vendor: 'vendor' in navigator, vendorSub: 'vendorSub' in navigator, productSub: 'productSub' in navigator, product: navigator.product})); new Worker('/n.js');`,
  '/n.js': `postMessage('nested');`,
  '/sw.js': `onconnect = e => e.ports[0].postMessage('shared');`,
};
const page = '<!doctype html><body><input id="i"><video id="v"></video></body>';

(async () => {
  const server = http.createServer((req, res) => {
    const path = req.url.split('?')[0];
    if (workerSrc[path]) {
      seen[path] = {dest: req.headers['sec-fetch-dest'] ?? null, mode: req.headers['sec-fetch-mode'] ?? null};
      res.writeHead(200, {'Content-Type': 'text/javascript'}); res.end(workerSrc[path]); return;
    }
    if (path === '/cut') { res.writeHead(200, {'Content-Type': 'text/plain', 'Content-Length': '100000'}); res.write('x'.repeat(5000)); setTimeout(() => res.socket.destroy(), 150); return; }
    if (path === '/st') { res.writeHead(200, 'Fine', {'Content-Type': 'text/plain'}); res.end('s'); return; }
    if (path === '/r302') { res.writeHead(302, {'Content-Type': 'text/plain'}); res.end('no location'); return; }
    res.writeHead(200, {'Content-Type': 'text/html'}); res.end(page);
  });
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const h2 = http2.createSecureServer({key: readFileSync(keyFile), cert: readFileSync(certFile), allowHTTP1: true}, (req, res) => {
    res.writeHead(200, {'content-type': req.url === '/' ? 'text/html' : 'text/plain'});
    res.end(req.url === '/' ? '<!doctype html><body>h2</body>' : `proto=${req.httpVersion}`);
  });
  await new Promise(r => h2.listen(0, '127.0.0.1', r));
  const origin = `http://127.0.0.1:${server.address().port}`;
  const driver = await makeDriver(kind, driverDir);
  const out = {browser: driver.label, collectedAt: new Date().toISOString()};
  const tab = await driver.newPage();
  await tab.goto(`${origin}/`);
  const run = src => tab.eval(src);
  try {
    console.error('->', 'lengths');
    out.lengths = await run(`(() => {
      const L = (o, n) => o && o.prototype && typeof o.prototype[n] === 'function' ? o.prototype[n].length : 'missing';
      return {put: L(IDBObjectStore, 'put'), add: L(IDBObjectStore, 'add'), count: L(IDBObjectStore, 'count'), getAll: L(IDBObjectStore, 'getAll'),
        getAllKeys: L(IDBObjectStore, 'getAllKeys'), openCursor: L(IDBObjectStore, 'openCursor'), createIndex: L(IDBObjectStore, 'createIndex'),
        idxCount: L(IDBIndex, 'count'), idxGetAll: L(IDBIndex, 'getAll'), idxOpenCursor: L(IDBIndex, 'openCursor'),
        transaction: L(IDBDatabase, 'transaction'), createObjectStore: L(IDBDatabase, 'createObjectStore'), cursorContinue: L(IDBCursor, 'continue'),
        tokenAdd: L(DOMTokenList, 'add'), tokenRemove: L(DOMTokenList, 'remove'), fill2d: L(CanvasRenderingContext2D, 'fill'),
        fillOff: L(globalThis.OffscreenCanvasRenderingContext2D, 'fill'), snapshotItem: L(XPathResult, 'snapshotItem'), setMatrix: L(globalThis.SVGTransform, 'setMatrix'),
        animate: L(Element, 'animate')};
    })()`);
    console.error('->', 'streams');
    out.streams = await run(`(async () => {
      let hooks = 0, thrown = null;
      const saved = Object.getOwnPropertyDescriptor(Promise.prototype, 'catch');
      Object.defineProperty(Promise.prototype, 'catch', {configurable: true, get() { hooks++; throw Error('author catch getter'); }});
      try { const r = new ReadableStream().getReader(); r.read().then(() => 0, () => 0); r.releaseLock(); const w = new WritableStream().getWriter(); await w.abort('stop'); }
      catch (e) { thrown = String(e); } finally { Object.defineProperty(Promise.prototype, 'catch', saved); }
      return {hooks, thrown};
    })()`);
    console.error('->', 'onerror');
    out.onerror = await run(`(() => { const c = v => { window.onerror = () => v; const e = new ErrorEvent('error', {cancelable: true}); dispatchEvent(e); return e.defaultPrevented; }; const r = [c(true), c(1), c('x'), c(false)]; window.onerror = null; return r; })()`);
    console.error('->', 'descriptor');
    // Chromium 130 在这一项上渲染进程崩溃，放到独立页面并记录崩溃，避免拖垮后续探针
    out.descriptor = await (async () => {
      const p = await driver.newPage();
      await p.goto(`${origin}/`);
      const r = await Promise.race([p.eval(`(() => { document.body.insertAdjacentHTML('beforeend', '<i>a</i>'); Object.defineProperty(Object.prototype, 'get', {value() {}, configurable: true, writable: true});
        try { const d = Object.getOwnPropertyDescriptor(document.body.children, 0); return {ok: true, hasValue: Object.prototype.hasOwnProperty.call(d, 'value')}; } catch (e) { return {ok: false, error: e.name}; } finally { delete Object.prototype.get; } })()`).catch(e => ({error: String(e.message).slice(0, 80)})),
        new Promise(r => setTimeout(() => r('TIMEOUT'), 8000))]);
      await p.close().catch(() => {});
      return {result: r, rendererCrashed: p.crashed()};
    })();
    console.error('->', 'iframeInitial');
    out.iframeInitial = await run(`(() => { const f = document.createElement('iframe'); document.body.append(f); const r = {compatMode: f.contentDocument.compatMode, doctype: f.contentDocument.doctype === null ? null : 'present'}; f.remove(); return r; })()`);
    console.error('->', 'workers');
    out.workers = await run(`(async () => {
      const w = new Worker('/w.js'); const nav = await new Promise(r => { w.onmessage = e => r(JSON.parse(e.data)); setTimeout(() => r(null), 3000); });
      const s = new SharedWorker('/sw.js'); const shared = await new Promise(r => { s.port.onmessage = e => r(e.data); s.port.start(); setTimeout(() => r('timeout'), 3000); });
      await new Promise(r => setTimeout(r, 800)); w.terminate(); return {nav, shared};
    })()`);
    console.error('->', 'workerHeaders');
    out.workerHeaders = seen;
    console.error('->', 'statusTextHttp1');
    out.statusTextHttp1 = await run(`(async () => { const f = await fetch('/st'); const x = await new Promise(r => { const q = new XMLHttpRequest(); q.open('GET', '/st'); q.onload = () => r(q.statusText); q.send(); }); return {fetch: f.statusText, xhr: x}; })()`);
    const t2 = await driver.newPage();
    await t2.goto(`https://localhost:${h2.address().port}/`);
    console.error('->', 'statusTextHttp2');
    out.statusTextHttp2 = await t2.eval(`(async () => { const f = await fetch('/st'); const body = await f.text(); return {fetch: f.statusText, body}; })()`);
    await t2.close();
    console.error('->', 'xhrCut');
    out.xhrCut = await run(`new Promise(r => { const x = new XMLHttpRequest(); const ev = []; ['error', 'abort', 'load', 'loadend'].forEach(t => x.addEventListener(t, () => ev.push(t + ':' + x.readyState))); x.open('GET', '/cut'); x.send(); setTimeout(() => r({final: x.readyState, events: ev}), 3000); })`);
    // S376 对照
    console.error('->', 'blob');
    out.blob = await run(`(async () => {
      const err = f => { try { f(); return 'ok'; } catch (e) { return e.name; } };
      const ab = new ArrayBuffer(1); new Uint8Array(ab)[0] = 65;
      const mutated = await new Blob([ab, {toString() { new Uint8Array(ab)[0] = 66; return 'S'; }}]).text();
      const moved = new ArrayBuffer(2); new Uint8Array(moved).set([67, 68]);
      const transferred = await new Blob([moved, {toString() { structuredClone(moved, {transfer: [moved]}); return 'S'; }}]).text();
      const lm = v => new File([], 'f', {lastModified: v}).lastModified;
      return {mutated, transferred, resizable: err(() => new Blob([new ArrayBuffer(4, {maxByteLength: 8})])), nan: lm(NaN), wrap: lm(2 ** 64 + 8192)};
    })()`);
    console.error('->', 'streamReason');
    out.streamReason = await run(`(async () => { Object.defineProperty(Array.prototype, '0', {get() { return 'hijacked'; }, set(v) {}, configurable: true}); try { let reason = null; try { await new ReadableStream({start(c) { c.error('orig'); }}).getReader().read(); } catch (e) { reason = e; } const t = new ReadableStream().tee(); return {reason, teeOwn: Object.prototype.hasOwnProperty.call(t, '0')}; } finally { delete Array.prototype[0]; } })()`);
    console.error('->', 'pattern');
    out.pattern = await run(`(() => { const input = document.getElementById('i'); /(sentinel)/.exec('sentinel'); const exec = RegExp.prototype.exec; RegExp.prototype.exec = () => null; input.pattern = 'a'; input.value = 'a'; const hijacked = input.checkValidity(); RegExp.prototype.exec = exec; const dollar = RegExp.$1; input.pattern = '(a+)+$'; input.value = 'a'.repeat(30) + '!'; const t0 = performance.now(); const mismatch = input.validity.patternMismatch; return {hijacked, dollar, mismatch, ms: Math.round(performance.now() - t0)}; })()`);
    console.error('->', 'redirect');
    out.redirect = await run(`(async () => { const o = async m => { try { const r = await fetch('/r302', {redirect: m}); return r.type + ':' + r.status; } catch (e) { return e.name; } }; return {error: await o('error'), follow: await o('follow'), manual: await o('manual')}; })()`);
    console.error('->', 'xmlSerializer');
    out.xmlSerializer = await run(`(() => { const s = new XMLSerializer(); const e = f => { try { return 'ok:' + f(); } catch (x) { return x.name; } }; return {none: e(() => s.serializeToString()), plain: e(() => s.serializeToString({}))}; })()`);
    console.error('->', 'media');
    out.media = await run(`(() => { const v = document.createElement('video'); v.setAttributeNS('urn:x', 'controls', ''); v.setAttributeNS('urn:x', 'crossorigin', 'use-credentials'); return {controls: v.controls, crossOrigin: v.crossOrigin}; })()`);
    // 第二批候选与悬而未决项
    console.error('->', 'createEvent');
    out.createEvent = await run(`(() => Object.fromEntries(['BeforeUnloadEvent', 'DragEvent', 'HashChangeEvent', 'SubmitEvent', 'TouchEvent'].map(n => { try { return [n, document.createEvent(n).constructor.name]; } catch (e) { return [n, e.name]; } })))()`);
    console.error('->', 'svgText');
    out.svgText = await run(`(() => { document.body.insertAdjacentHTML('beforeend', '<svg id="s" width="300" height="60"><text id="t" x="0" y="20" font-size="16">hello world</text></svg>'); const t = document.getElementById('t'); const b = t.getBBox(); const r = {computedTextLength: t.getComputedTextLength(), substring: t.getSubStringLength(0, 5), bbox: [b.x, b.y, b.width, b.height].map(v => Math.round(v * 100) / 100)}; document.getElementById('s').remove(); return r; })()`);
    console.error('->', 'fontFace');
    out.fontFace = await run(`(async () => { const st = s => new FontFace('probe' + Math.random(), s).status; const loadLocal = async n => { try { await new FontFace('p' + Math.random(), 'local("' + n + '")').load(); return 'loaded'; } catch (e) { return e.name; } }; return {statusUrl: st('url(/missing.woff2)'), statusLocal: st('local("Arial")'), localMissing: await loadLocal('NoSuchFont-ZZZ'), localDejaVu: await loadLocal('DejaVu Sans')}; })()`);
    console.error('->', 'clientRects');
    out.clientRects = await run(`(() => { const r = document.body.getClientRects(); return {isDOMRectList: typeof DOMRectList === 'function' && r instanceof DOMRectList, tag: Object.prototype.toString.call(r)}; })()`);
    console.error('->', 'documentNamed');
    out.documentNamed = await run(`(() => { document.body.insertAdjacentHTML('beforeend', '<form name="probeForm"></form>'); const r = {type: typeof document.probeForm, isForm: document.probeForm instanceof HTMLFormElement}; return r; })()`);
    console.error('->', 'fetchResourceTiming');
    out.fetchResourceTiming = await run(`(async () => { await fetch('/st?rt=1'); await new Promise(r => setTimeout(r, 100)); return performance.getEntriesByType('resource').filter(e => e.name.includes('rt=1')).map(e => e.initiatorType); })()`);
    console.error('->', 'hash');
    out.hash = {};
    for (const [name, start, value] of [['clearExisting', '/p#abc', ''], ['emptyOnPlain', '/q', '']]) {
      const p = await driver.newPage();
      await p.goto(origin + start);
      out.hash[name] = await p.eval(`(async () => { window.__m = 1; let hc = 0; addEventListener('hashchange', () => hc++); location.hash = ${JSON.stringify(value)}; await new Promise(r => setTimeout(r, 500)); return {href: location.href.replace(location.origin, ''), marker: window.__m ?? null, hashchange: hc}; })()`);
      await p.close();
    }
  } finally {
    await driver.close(); server.close(); h2.close();
  }
  console.log(JSON.stringify(out, null, 1));
})().catch(e => { console.error(e); process.exit(1); });
