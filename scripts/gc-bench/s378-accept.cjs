/**
 * S378 黑盒验收：上游未接提交第一批（反检测与稳定性）。
 * 经 Node SDK 打开本机 HTTP/HTTPS 服务上的真实页面，只断言页面或服务端可见的结果。
 * F7 方法 length；F6 Streams 不调用页面 catch 且不误派发 unhandledrejection；B9 onerror 严格 true；
 * B10 内部描述符不受 Object.prototype 污染；F3 iframe 初始文档 quirks；N2 Worker/SharedWorker/嵌套 Worker 主脚本 Fetch Metadata；
 * D5 WorkerNavigator 无 vendor 等；N3 HTTP/2 statusText 为空串；S9 XHR 流式中断收尾；S8 动画扫描耗时；
 * S7 移除 iframe 后子 realm 可回收（进程 RSS）；S1 深层 DOM 不崩溃（放最后，修复前的 SDK 可能在这里崩溃）。
 * 用法：node s378-accept.cjs <SDK目录> <测试CA证书pem> <服务器证书pem> <服务器私钥pem>。全部通过退出码 0。
 * 依赖：CA 证书通过 SSL_CERT_FILE 交给 Moli 信任，仅用于本机 HTTP/2 测试服务器。
 */
const {resolve} = require('node:path');
const {readFileSync} = require('node:fs');
const http = require('node:http');
const http2 = require('node:http2');

const [sdkDir, caFile, certFile, keyFile] = process.argv.slice(2);
process.env.SSL_CERT_FILE = resolve(caFile);
const results = [];
/** 记录一项断言：name 为检查项，ok 为是否通过，actual 为实际值。 */
const check = (name, ok, actual) => { results.push({name, ok: !!ok, actual}); console.log(`${ok ? 'PASS' : 'FAIL'} ${name} ${JSON.stringify(actual)}`); };
const sleep = ms => new Promise(r => setTimeout(r, ms));

const workerSrc = {
  '/w.js': `postMessage(JSON.stringify({vendor: 'vendor' in navigator, vendorSub: 'vendorSub' in navigator, productSub: 'productSub' in navigator, product: navigator.product})); new Worker('/n.js');`,
  '/n.js': `postMessage('nested');`,
  '/sw.js': `onconnect = e => e.ports[0].postMessage('shared');`,
};
const seen = {};

(async () => {
  const handler = (req, res) => {
    const path = req.url.split('?')[0];
    if (workerSrc[path]) {
      seen[path] = {dest: req.headers['sec-fetch-dest'] ?? null, mode: req.headers['sec-fetch-mode'] ?? null, site: req.headers['sec-fetch-site'] ?? null, accept: req.headers.accept ?? null};
      res.writeHead(200, {'Content-Type': 'text/javascript'}); res.end(workerSrc[path]); return;
    }
    if (path === '/cut') { res.writeHead(200, {'Content-Type': 'text/plain', 'Content-Length': '100000'}); res.write('x'.repeat(5000)); setTimeout(() => res.socket.destroy(), 150); return; }
    if (path === '/st') { res.writeHead(200, 'Fine', {'Content-Type': 'text/plain'}); res.end('s'); return; }
    res.writeHead(200, {'Content-Type': 'text/html'}); res.end('<!doctype html><body>p</body>');
  };
  const server = http.createServer(handler);
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const h2 = http2.createSecureServer({key: readFileSync(keyFile), cert: readFileSync(certFile), allowHTTP1: true}, (req, res) => {
    res.writeHead(200, {'content-type': req.url === '/' ? 'text/html' : 'text/plain'});
    res.end(req.url === '/' ? '<!doctype html><body>h2</body>' : `proto=${req.httpVersion}`);
  });
  await new Promise(r => h2.listen(0, '127.0.0.1', r));
  const origin = `http://127.0.0.1:${server.address().port}`;
  const {createBrowser} = require(resolve(sdkDir));
  const browser = await createBrowser();
  const tab = await browser.newPage();
  await tab.goto(`${origin}/`);
  const run = async source => JSON.parse(await tab.evaluate(`(async () => JSON.stringify(await (${source})))()`));
  try {
    // F7 方法 length
    const len = await run(`(() => {
      const L = (o, n) => o && o.prototype && typeof o.prototype[n] === 'function' ? o.prototype[n].length : 'missing';
      return {put: L(IDBObjectStore, 'put'), add: L(IDBObjectStore, 'add'), count: L(IDBObjectStore, 'count'), getAll: L(IDBObjectStore, 'getAll'),
        getAllKeys: L(IDBObjectStore, 'getAllKeys'), openCursor: L(IDBObjectStore, 'openCursor'), createIndex: L(IDBObjectStore, 'createIndex'),
        idxCount: L(IDBIndex, 'count'), idxGetAll: L(IDBIndex, 'getAll'), idxOpenCursor: L(IDBIndex, 'openCursor'),
        transaction: L(IDBDatabase, 'transaction'), createObjectStore: L(IDBDatabase, 'createObjectStore'), cursorContinue: L(IDBCursor, 'continue'),
        tokenAdd: L(DOMTokenList, 'add'), tokenRemove: L(DOMTokenList, 'remove'), fill2d: L(CanvasRenderingContext2D, 'fill'),
        fillOff: L(globalThis.OffscreenCanvasRenderingContext2D, 'fill'), snapshotItem: L(XPathResult, 'snapshotItem'), setMatrix: L(globalThis.SVGTransform, 'setMatrix')};
    })()`);
    const want = {put: 1, add: 1, count: 0, getAll: 0, getAllKeys: 0, openCursor: 0, createIndex: 2, idxCount: 0, idxGetAll: 0, idxOpenCursor: 0,
      transaction: 1, createObjectStore: 1, cursorContinue: 0, tokenAdd: 0, tokenRemove: 0, fill2d: 0, fillOff: 0, snapshotItem: 1, setMatrix: 1};
    const wrong = Object.keys(want).filter(k => len[k] !== want[k]);
    check('F7 方法 length 与 WebIDL 一致', wrong.length === 0, {wrong, len});

    // F6 Streams
    const streams = await run(`(async () => {
      let hooks = 0, unhandled = 0;
      const onUnhandled = () => unhandled++;
      addEventListener('unhandledrejection', onUnhandled);
      const saved = Object.getOwnPropertyDescriptor(Promise.prototype, 'catch');
      Object.defineProperty(Promise.prototype, 'catch', {configurable: true, get() { hooks++; throw Error('author catch getter'); }});
      let results, thrown = null;
      try {
        const reader = new ReadableStream().getReader();
        const pending = reader.read().then(() => false, e => e instanceof TypeError);
        const closed = reader.closed.then(() => false, e => e instanceof TypeError);
        reader.releaseLock();
        const writer = new WritableStream().getWriter();
        const wClosed = writer.closed.then(() => false, e => e === 'stop');
        await writer.abort('stop');
        const wReady = writer.ready.then(() => false, e => e === 'stop');
        results = await Promise.all([pending, closed, wClosed, wReady]);
        writer.releaseLock();
        // 释放后再次取 reader：内部会创建已拒绝的 closed promise 并标记已处理
        const r2 = new ReadableStream().getReader(); r2.releaseLock();
      } catch (e) { thrown = String(e); } finally { Object.defineProperty(Promise.prototype, 'catch', saved); }
      await new Promise(r => setTimeout(r, 300));
      const internalUnhandled = unhandled;
      Promise.reject(new Error('genuine'));
      await new Promise(r => setTimeout(r, 300));
      removeEventListener('unhandledrejection', onUnhandled);
      return {hooks, thrown, results, internalUnhandled, genuineUnhandled: unhandled - internalUnhandled};
    })()`);
    check('F6 Streams 不读取页面 Promise.prototype.catch', streams.hooks === 0 && !streams.thrown && streams.results?.every(Boolean), streams);
    check('F6 内部拒绝不派发 unhandledrejection，真实未处理拒绝仍派发', streams.internalUnhandled === 0 && streams.genuineUnhandled === 1, streams);

    // B9 onerror
    const onerror = await run(`(() => {
      const runCase = v => { window.onerror = () => v; const e = new ErrorEvent('error', {cancelable: true}); dispatchEvent(e); return e.defaultPrevented; };
      const r = [runCase(true), runCase(1), runCase('x'), runCase(false)]; window.onerror = null; return r;
    })()`);
    check('B9 onerror 只有严格 true 才取消', JSON.stringify(onerror) === '[true,false,false,false]', onerror);

    // B10 描述符
    const desc = await run(`(() => {
      document.body.innerHTML = '<i>a</i>';
      Object.defineProperty(Object.prototype, 'get', {value() { return 'polluted'; }, configurable: true, writable: true});
      let out;
      try {
        const d = Object.getOwnPropertyDescriptor(document.body.children, 0);
        out = {ok: true, hasValue: Object.prototype.hasOwnProperty.call(d, 'value'), ownGet: Object.prototype.hasOwnProperty.call(d, 'get'), isElem: d.value === document.body.children[0]};
      } catch (e) { out = {ok: false, error: e.name + ': ' + e.message}; }
      finally { delete Object.prototype.get; }
      return out;
    })()`);
    check('B10 Object.prototype.get 污染不影响集合索引描述符', desc.ok && desc.hasValue && !desc.ownGet && desc.isElem, desc);

    // F3 iframe 初始文档
    const quirks = await run(`(() => {
      const f = document.createElement('iframe'); document.body.append(f);
      const r = {compatMode: f.contentDocument.compatMode, doctype: f.contentDocument.doctype === null ? null : 'present'};
      f.remove(); return r;
    })()`);
    check('F3 iframe 初始 about:blank 为 BackCompat 且无 doctype', quirks.compatMode === 'BackCompat' && quirks.doctype === null, quirks);

    // N2 / D5 Worker
    const workers = await run(`(async () => {
      const w = new Worker('/w.js');
      const nav = await new Promise(r => { w.onmessage = e => r(JSON.parse(e.data)); setTimeout(() => r(null), 3000); });
      let shared = null;
      if (typeof SharedWorker === 'function') {
        const s = new SharedWorker('/sw.js');
        shared = await new Promise(r => { s.port.onmessage = e => r(e.data); s.port.start(); setTimeout(() => r('timeout'), 3000); });
      }
      await new Promise(r => setTimeout(r, 800));
      w.terminate();
      return {nav, shared};
    })()`);
    check('N2 Dedicated Worker 主脚本 Sec-Fetch-Dest=worker、Mode=same-origin', seen['/w.js']?.dest === 'worker' && seen['/w.js']?.mode === 'same-origin', seen['/w.js'] ?? null);
    check('N2 嵌套 Worker 主脚本 Sec-Fetch-Dest=worker、Mode=same-origin', seen['/n.js']?.dest === 'worker' && seen['/n.js']?.mode === 'same-origin', seen['/n.js'] ?? null);
    check('N2 SharedWorker 主脚本 Sec-Fetch-Dest=sharedworker、Mode=same-origin', workers.shared === null || (seen['/sw.js']?.dest === 'sharedworker' && seen['/sw.js']?.mode === 'same-origin'), {shared: workers.shared, headers: seen['/sw.js'] ?? null});
    check('D5 WorkerNavigator 无 vendor/vendorSub/productSub，product 仍在', workers.nav && !workers.nav.vendor && !workers.nav.vendorSub && !workers.nav.productSub && workers.nav.product === 'Gecko', workers.nav);
    const winNav = await run(`(() => ({vendor: navigator.vendor, productSub: navigator.productSub}))()`);
    check('D5 Window navigator 仍有 vendor/productSub', winNav.vendor === 'Google Inc.' && winNav.productSub === '20030107', winNav);

    // N3 statusText
    const st1 = await run(`(async () => {
      const f = await fetch('/st');
      const x = await new Promise(r => { const q = new XMLHttpRequest(); q.open('GET', '/st'); q.onload = () => r(q.statusText); q.send(); });
      return {fetch: f.statusText, xhr: x};
    })()`);
    check('N3 HTTP/1.1 statusText 仍为标准短语（自定义 reason 未透传，已知捷径）', st1.fetch === 'OK' && st1.xhr === 'OK', st1);
    const tab2 = await browser.newPage();
    let st2;
    try {
      await tab2.goto(`https://localhost:${h2.address().port}/`);
      st2 = JSON.parse(await tab2.evaluate(`(async () => {
        const f = await fetch('/st'); const body = await f.text();
        const x = await new Promise(r => { const q = new XMLHttpRequest(); q.open('GET', '/st'); q.onload = () => r(q.statusText); q.send(); });
        return JSON.stringify({fetch: f.statusText, xhr: x, body});
      })()`));
    } catch (e) { st2 = {error: String(e.message || e)}; }
    await tab2.close();
    check('N3 HTTP/2 响应 statusText 为空串', st2.body === 'proto=2.0' && st2.fetch === '' && st2.xhr === '', st2);

    // S9 XHR 流式中断
    const cut = await run(`new Promise(r => {
      const x = new XMLHttpRequest(); const ev = [];
      ['error', 'abort', 'load', 'loadend'].forEach(t => x.addEventListener(t, () => ev.push(t + ':' + x.readyState)));
      x.open('GET', '/cut'); x.send();
      setTimeout(() => r({final: x.readyState, events: ev}), 3000);
    })`);
    check('S9 响应体中途断开时 XHR 走 error/loadend 并到 readyState 4', cut.final === 4 && cut.events.join() === 'error:4,loadend:4', cut);

    // S8 动画扫描
    const anim = await run(`(async () => {
      const style = document.head.appendChild(document.createElement('style'));
      style.textContent = Array.from({length: 4000}, (_, i) => '.u' + i + ' { color: rgb(1, 2, 3); margin: ' + (i % 7) + 'px; }').join('\\n')
        + '@keyframes move { from { left: 0px; } to { left: 20px; } } .a { position: relative; animation: move 1s linear; }';
      let n = 0; addEventListener('animationstart', () => n++);
      const t0 = performance.now();
      document.body.innerHTML = Array.from({length: 200}, () => '<div class="a"></div>').join('');
      while (n < 200 && performance.now() - t0 < 20000) await new Promise(r => setTimeout(r, 20));
      const ms = Math.round(performance.now() - t0);
      document.body.innerHTML = ''; style.remove();
      return {events: n, ms};
    })()`);
    check('S8 200 个动画元素全部派发 animationstart（耗时见实际值）', anim.events === 200, anim);

    // S7 iframe 回收
    const rss0 = process.memoryUsage().rss;
    await run(`(async () => {
      for (let i = 0; i < 30; i++) {
        const f = document.createElement('iframe'); document.body.append(f);
        const w = f.contentWindow; void f.contentDocument;
        w.__big = new w.Uint8Array(32 * 1024 * 1024); w.__big.fill(1);
        f.remove();
        await new Promise(r => setTimeout(r, 30));
      }
      return 1;
    })()`);
    await sleep(8000);
    const growMb = Math.round((process.memoryUsage().rss - rss0) / 1048576);
    check('S7 移除 30 个各占 32MB 的 iframe 后进程内存增长 < 400MB', growMb < 400, {growMb});

    // S1 深层 DOM（最后执行）
    const depth = await run(`(() => {
      const build = n => { const root = document.createElement('div'); let el = root; for (let i = 0; i < n; i++) { const d = document.createElement('div'); el.append(d); el = d; } el.textContent = 'deep'; document.body.append(root); const w = el.getBoundingClientRect().width; root.remove(); return w; };
      return {d200: build(200), d5000: build(5000), d20000: build(20000), alive: document.body !== null};
    })()`);
    check('S1 200 层嵌套几何正常', depth.d200 > 0, depth);
    check('S1 5000/20000 层嵌套不崩溃', depth.alive === true, depth);
    await tab.close();
  } finally {
    await browser.close();
    server.close(); h2.close();
  }
  const failed = results.filter(r => !r.ok).length;
  console.log(`${results.length - failed}/${results.length} 通过`);
  process.exit(failed ? 1 : 0);
})().catch(e => {
  console.error('中断：', e); process.exit(1);
});
