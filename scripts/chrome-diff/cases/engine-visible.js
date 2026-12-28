// 引擎自己不应触发网页可见的属性读取或构造：先包装，再触发，最后看记录。
self.TESTS = [];
(() => {
  if (typeof document === 'undefined') return;
  const seen = [], log = name => { if (!new Error().stack.split('\n').slice(3).some(line => /__tests|<anonymous>:\d/.test(line))) seen.push(name); };
  const spy = (owner, key) => { const d = Object.getOwnPropertyDescriptor(owner, key); if (d?.get) Object.defineProperty(owner, key, {...d, get() { log(key); return d.get.call(this); }}); };
  spy(HTMLElement.prototype, 'onload'); spy(HTMLElement.prototype, 'onerror'); spy(Document.prototype, 'onreadystatechange'); spy(Document.prototype, 'body'); spy(self, 'onload'); spy(self, 'onpageshow');
  const Params = URLSearchParams; let made = 0;
  self.URLSearchParams = new Proxy(Params, {construct(target, args, base) { made++; return Reflect.construct(target, args, base); }});
  const loaded = new Promise(resolve => addEventListener('load', () => setTimeout(resolve, 100)));
  self.TESTS = [
    ['new URL 不经过网页可见的构造器', () => { const url = new URL('https://a.test/?x=1'); return [made, url.searchParams.get('x'), url.searchParams instanceof Params, Object.getPrototypeOf(url.searchParams) === Params.prototype]; }],
    ['searchParams 与 href 同步', () => { const url = new URL('https://a.test/?x=1'); url.searchParams.append('y', '2'); return url.href; }],
    ['加载期间引擎的可见读取', async () => { await loaded; return seen.join(); }],
    ['onload 内容属性仍生效', async () => { const img = document.createElement('img'); const done = new Promise(resolve => { self.imageDone = resolve; }); img.setAttribute('onload', 'imageDone("内容属性")'); img.src = 'data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7'; return done; }],
    ['未知事件的 on 属性不会被调用', () => { const el = document.createElement('div'), calls = []; el.ony = () => calls.push('handler'); el.addEventListener('y', () => calls.push('listener')); el.dispatchEvent(new Event('y')); return calls.join(); }],
    ['重新定义的 onclick 不会被调用', () => { const el = document.createElement('div'), calls = []; Object.defineProperty(el, 'onclick', {value: () => calls.push('own')}); el.dispatchEvent(new Event('click')); return calls.join(); }],
    ['目标阶段阻止传播', () => { const el = document.createElement('div'), calls = []; el.addEventListener('click', () => calls.push('capture'), {capture: true}); el.onclick = e => { calls.push('handler'); e.stopPropagation(); }; el.addEventListener('click', () => calls.push('bubble')); el.dispatchEvent(new Event('click', {bubbles: true})); return calls.join(); }],
    ['window.onerror 收到五个参数', () => { let got; const old = self.onerror; self.onerror = (...args) => { got = args.length; return true; }; self.dispatchEvent(new ErrorEvent('error', {message: 'm', filename: 'f', error: 1})); self.onerror = old; return got; }],
    ['window 上的普通处理函数', () => { let got; self.onresize = e => { got = e.type; }; self.dispatchEvent(new Event('resize')); self.onresize = null; return got; }],
    ['body 属性转给 window', () => { document.body.setAttribute('onhashchange', 'self.bodyHash = event.type'); self.dispatchEvent(new Event('hashchange')); return self.bodyHash; }],
    ['全 TrustedScript 的 Function', () => { const p = trustedTypes.createPolicy('f' + Math.random(), {createScript: s => s}); return new Function(p.createScript('return 42'))(); }],
    ['处理函数按登记先后调用', () => {
      const run = setup => { const el = document.createElement('div'), calls = []; setup(el, calls, name => () => calls.push(name)); el.dispatchEvent(new Event('click')); return calls.join(); };
      return [
        run((el, _, f) => { el.addEventListener('click', f('a')); el.onclick = f('h'); el.addEventListener('click', f('b')); }),
        run((el, _, f) => { el.onclick = f('h1'); el.addEventListener('click', f('a')); el.onclick = f('h2'); }),
        run((el, _, f) => { el.onclick = f('h1'); el.addEventListener('click', f('a')); el.onclick = null; el.onclick = f('h2'); }),
        run((el, calls, f) => { self.attributeCalls = calls; el.addEventListener('click', f('a')); el.setAttribute('onclick', 'attributeCalls.push("h")'); }),
        run((el, calls, f) => { el.addEventListener('click', () => { calls.push('a'); el.onclick = null; }); el.onclick = f('h'); }),
        run((el, calls, f) => { el.addEventListener('click', f('a')); el.onclick = e => { calls.push('h'); e.stopImmediatePropagation(); }; el.addEventListener('click', f('b')); }),
      ];
    }],
    ['body 的内容属性属于 window', () => ['onresize', 'onmessage', 'onpageshow', 'onblur', 'onstorage', 'onclick'].map(name => {
      const body = document.body; body.setAttribute(name, 'self.bodyCalls = (self.bodyCalls || 0) + 1'); self.bodyCalls = 0;
      const row = [name, typeof self[name], typeof body[name], self[name] === body[name], self[name]?.name]; self.dispatchEvent(new Event(name.slice(2))); row.push(self.bodyCalls);
      body.dispatchEvent(new Event(name.slice(2))); row.push(self.bodyCalls); body.removeAttribute(name); row.push(typeof self[name]); return row;
    })],
    ['设置处理函数不留下可见属性', () => { const el = document.createElement('div'); el.onclick = () => {}; el.setAttribute('onkeydown', '1'); el.onkeydown; return Reflect.ownKeys(el).map(String); }],
    ['没有颜色表的占位 GIF', () => Promise.all(['R0lGODlhAQABAAAAACH5BAEKAAEALAAAAAABAAEAAAICTAEAOw==', 'R0lGODlhAQABAAAAACwAAAAAAQABAAA=', 'R0lGODlhAQABAAAAACw='].map(data => new Promise(resolve => {
      const img = new Image(), ctx = document.createElement('canvas').getContext('2d');
      img.onload = () => { ctx.drawImage(img, 0, 0); resolve('load ' + img.naturalWidth + ' ' + ctx.getImageData(0, 0, 1, 1).data); }; img.onerror = () => resolve('error'); img.src = 'data:image/gif;base64,' + data;
    })))],
    ['onload 属性仍生效', async () => { const script = document.createElement('script'); script.src = '/empty.js'; const done = new Promise(resolve => { script.onload = event => resolve(event.type); }); document.head.append(script); return done; }],
  ];
})();
