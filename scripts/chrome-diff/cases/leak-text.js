// 网页能读到的各种文字（脚本地址、堆栈、报错、性能条目、事件字段）里不得出现引擎内部字样；同时与 Chrome 逐项对照。
self.TESTS = (() => {
  const t = [], bad = /moli|__lm|huaibao|lightweight|lexmount/i;
  // 端口、行列号、UUID 归一，留下可比较的结构。
  const norm = v => String(v).replace(/127\.0\.0\.1:\d+/g, '本机').replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, 'UUID').replace(/:\d+:\d+/g, ':行:列');
  const a = (n, f) => t.push([n, async () => { let v; try { v = await f(); } catch (e) { v = `${e?.name}: ${e?.message}\n${e?.stack}`; } v = Array.isArray(v) ? v.map(String).join(' ¦ ') : String(v); return (bad.test(v) ? '【内部字样】' : '') + norm(v); }]);
  const wait = (ms, f) => new Promise(r => { const k = setTimeout(() => r('超时'), ms); f(v => { clearTimeout(k); r(v); }); });
  const run = (html, ms = 1500) => wait(ms, done => { self.LEAK = v => done(v); const s = document.createElement('div'); for (const [type, text] of html) { const e = document.createElement('script'); if (type) e.type = type; e.textContent = text; s.append(e); } document.body.append(s); });
  const stack = 'new Error("x").stack';
  if (self.document) {
    a('内联模块', () => run([['module', `LEAK([import.meta.url, ${stack}, document.currentScript])`]]));
    a('内联模块 第二个', () => run([['module', `LEAK([import.meta.url, import.meta.resolve('./x.js'), Object.keys(import.meta)])`]]));
    a('内联模块 报错事件', () => wait(1500, done => { const h = e => { e.preventDefault(); removeEventListener('error', h); done([e.filename, e.message, e.error?.stack]); }; addEventListener('error', h); run([['module', 'undefinedName1()']], 100); }));
    a('内联模块 语法错误', () => wait(1500, done => { const h = e => { e.preventDefault(); removeEventListener('error', h); done([e.filename, e.message, e.error?.stack]); }; addEventListener('error', h); run([['module', 'let a = ;']], 100); }));
    a('内联模块 导入失败', () => wait(1500, done => { const h = e => { e.preventDefault(); removeEventListener('error', h); done([e.filename, e.message]); }; addEventListener('error', h); run([['module', 'import "bare-name"']], 100); }));
    a('内联模块 动态导入裸名', () => run([['module', `import('bare').catch(e => LEAK([e.name, e.message, e.stack]))`]]));
    a('内联模块 动态导入 404', () => run([['module', `import('./404.js').catch(e => LEAK([e.name, e.message, e.stack]))`]]));
    a('内联模块 导出缺失', () => wait(1500, done => { const h = e => { e.preventDefault(); removeEventListener('error', h); done([e.filename, e.message]); }; addEventListener('error', h); run([['module', 'import {nope} from "/empty.js"']], 100); }));
    a('经典内联', () => run([['', `LEAK([${stack}, document.currentScript?.outerHTML.slice(0, 20)])`]]));
    a('经典动态导入 blob', async () => { const u = URL.createObjectURL(new Blob([`export default [import.meta.url, ${stack}]`], { type: 'text/javascript' })); return (await import(u)).default; });
    a('内联处理函数', () => { const e = document.createElement('i'); e.setAttribute('onclick', `self.L1 = ${stack}`); e.click(); return [self.L1, e.onclick]; });
    a('javascript: 链接', () => wait(800, done => { self.LEAK = done; const f = document.body.appendChild(document.createElement('iframe')); f.src = `javascript:parent.LEAK([${stack}, typeof arguments, location.href])`; }));
    a('iframe srcdoc', () => wait(1500, done => { self.LEAK = done; const f = document.createElement('iframe'); f.srcdoc = `<script>parent.LEAK([${stack}, location.href, document.baseURI, document.referrer])<\/script>`; document.body.append(f); }));
    a('iframe srcdoc 模块', () => wait(1500, done => { self.LEAK = done; const f = document.createElement('iframe'); f.srcdoc = `<script type=module>parent.LEAK([import.meta.url, ${stack}])<\/script>`; document.body.append(f); }));
    a('iframe 内 eval', () => { const f = document.body.appendChild(document.createElement('iframe')); return [f.contentWindow.eval(stack), f.contentWindow.Function('return ' + stack)()]; });
    a('计算字体', () => [getComputedStyle(document.body).fontFamily, getComputedStyle(document.body).font]);
    a('序列化', () => document.documentElement.outerHTML.replace(/<script[\s\S]*?<\/script>/g, ''));
    a('弹窗 javascript:', () => wait(1500, done => { self.LEAK = v => { done(v); w?.close(); }; const w = open(`javascript:opener.LEAK([(()=>{try{return Function.prototype.toString.call(arguments.callee)}catch(e){return e.name}})(), typeof __moliSource, ${stack}])`); if (!w) done('无窗口'); }));
    a('推送', async () => { const g = await navigator.serviceWorker?.getRegistration(); return g ? 'has' : 'none'; });
  }
  a('eval 堆栈', () => (0, eval)(stack)); a('Function 堆栈', () => Function('return ' + stack)()); a('定时器堆栈', () => new Promise(r => setTimeout(() => r(new Error('x').stack))));
  a('定时器字符串', () => wait(500, done => { self.LEAK2 = done; setTimeout(`LEAK2(${stack})`); }));
  a('fetch 失败', () => fetch('http://127.0.0.1:1/')); a('fetch 坏协议', () => fetch('zz://a')); a('fetch blob 不存在', () => fetch('blob:' + location.origin + '/none'));
  if (self.XMLHttpRequest) a('xhr 失败', () => wait(1500, done => { const x = new XMLHttpRequest(); x.open('GET', 'http://127.0.0.1:1/'); x.onerror = e => done([x.status, x.statusText, x.responseURL, x.getAllResponseHeaders()]); x.send(); }));
  if (self.Worker) for (const [n, type, src] of [['worker blob', 'classic', `postMessage([${stack}, location.href, self.name])`], ['worker 模块', 'module', `postMessage([import.meta.url, ${stack}])`], ['worker 报错', 'classic', 'undefinedName2()'], ['worker importScripts', 'classic', `try{importScripts('/404.js')}catch(e){postMessage([e.name, e.message, e.stack])}`]]) a(n, () => wait(2000, done => { const w = new Worker(URL.createObjectURL(new Blob([src])), { type }); w.onmessage = e => done(e.data); w.onerror = e => { e.preventDefault(); done(['error', e.message, e.filename, e.lineno]); }; }));
  a('worker 不存在', () => wait(1500, done => { if (!self.Worker) return done('无'); const w = new Worker('/404.js'); w.onerror = e => done([e.type, e.message, e.filename]); }));
  a('性能条目', () => [...new Set(performance.getEntries().map(e => [e.entryType, e.name, e.initiatorType].join()))].sort());
  a('克隆失败', () => structuredClone(() => {})); a('克隆窗口', () => structuredClone(self)); a('postMessage 失败', () => new MessageChannel().port1.postMessage(Symbol()));
  if (self.WebAssembly) { a('wasm 编译失败', () => WebAssembly.compile(new Uint8Array(4))); a('wasm 流', () => WebAssembly.compileStreaming(fetch('/empty.js'))); }
  a('CSS 规则', () => { if (!self.CSSStyleSheet) return '无'; const s = new CSSStyleSheet(); s.insertRule('@keyframes k { from { top: 0 } to { top: 1px } }'); s.cssRules[0].appendRule('50% { top: 3px }'); try { s.insertRule('@@'); } catch (e) { return [s.cssRules[0].cssText, e.message]; } });
  a('URL 对象', () => URL.createObjectURL(new Blob(['a'], { type: 'x/y' }))); a('时间', () => [Intl.DateTimeFormat().resolvedOptions().locale, new Date(0).toString()]);
  a('prepareStackTrace', () => { const o = Error.prepareStackTrace; try { Error.prepareStackTrace = (e, s) => s.map(c => [c.getFileName(), c.getFunctionName(), c.getScriptNameOrSourceURL(), c.isNative(), c.getTypeName()].join('/')); return new Error('x').stack; } finally { Error.prepareStackTrace = o; } });
  a('原生回调堆栈', () => { const o = Error.prepareStackTrace; try { Error.prepareStackTrace = (e, s) => s.map(c => [c.getFileName(), c.getFunctionName(), c.isNative()].join('/')); let r; [1].forEach(() => { const g = new EventTarget(); g.addEventListener('x', () => { r = new Error('x').stack; }); g.dispatchEvent(new Event('x')); }); return r; } finally { Error.prepareStackTrace = o; } });
  return t;
})();
