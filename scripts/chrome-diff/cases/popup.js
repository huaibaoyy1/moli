// 弹窗：窗口与文档的自有属性、归属、基本读写。
self.TESTS = (() => {
  const t = [], a = (n, f) => t.push([n, () => { try { const v = f(); return typeof v === 'object' && v ? JSON.stringify(v) : String(v); } catch (e) { return `${e.name}: ${e.message}`; } }]);
  const w = open('about:blank', '', 'width=300,height=200'), d = w?.document;
  a('有窗口', () => !!w);
  if (!w) return t;
  a('document 自有', () => Reflect.ownKeys(d).map(String)); a('body 自有', () => Reflect.ownKeys(d.body).map(String)); a('location 自有', () => Reflect.ownKeys(w.location).map(String));
  a('document 原型', () => [Object.prototype.toString.call(d), Object.getPrototypeOf(d) === w.HTMLDocument?.prototype, Object.getPrototypeOf(d) === HTMLDocument.prototype, d.constructor === HTMLDocument, d instanceof w.Document]);
  a('窗口原型', () => [Object.prototype.toString.call(w), Object.getPrototypeOf(w) === w.Window?.prototype, w.constructor === Window, w instanceof Window, w.Window === Window]);
  a('窗口缺少', () => { const o = new Set(Object.getOwnPropertyNames(w)); return Object.getOwnPropertyNames(self).filter(k => !o.has(k) && !/^(TESTS|MODE|show|err|runAll|TRAPPED|USE_STANDARD|huaibao|\d+|lib)$/.test(k)).join(); }); a('窗口多出', () => { const o = new Set(Object.getOwnPropertyNames(self)); return Object.getOwnPropertyNames(w).filter(k => !o.has(k)).join(); });
  a('窗口数量', () => Object.getOwnPropertyNames(w).length > 1000);
  for (const k of ['closed', 'name', 'length', 'origin', 'isSecureContext', 'innerWidth', 'devicePixelRatio', 'status']) a(`w.${k}`, () => [typeof w[k], k === 'innerWidth' ? w[k] > 0 : w[k]]);
  for (const k of ['self', 'window', 'top', 'parent', 'frames']) a(`w.${k}===w`, () => w[k] === w); a('opener', () => w.opener === self);
  for (const k of ['Array', 'Object', 'Function', 'Promise', 'Error', 'HTMLElement', 'Event', 'Node', 'navigator', 'screen', 'history', 'localStorage', 'performance', 'crypto', 'customElements', 'fetch', 'setTimeout', 'eval', 'JSON', 'Math', 'console', 'getComputedStyle', 'matchMedia', 'document', 'location']) a(`w.${k}`, () => [typeof w[k], w[k] === self[k], k in w]);
  for (const k of ['URL', 'documentURI', 'baseURI', 'referrer', 'readyState', 'title', 'compatMode', 'cookie', 'domain', 'hidden', 'characterSet', 'contentType']) a(`d.${k}`, () => [typeof d[k], Object.hasOwn(d, k), /127\.0\.0\.1:\d+/.test(d[k]) ? '本机' : d[k]]);
  a('defaultView', () => d.defaultView === w); a('eval', () => [w.eval('1+1'), w.eval('this===window'), w.eval('var zz=5;typeof zz'), w.zz, typeof self.zz]);
  a('数组归属', () => w.eval('[]') instanceof Array); a('函数归属', () => w.eval('(function(){return this})()') === w);
  a('write', () => { d.open(); d.write('<p id=a>x</p><script>self.Q=typeof document+(this===self)<\/script>'); d.close(); return [d.getElementById('a')?.textContent, w.Q, d.documentElement.outerHTML, Reflect.ownKeys(d).map(String)]; });
  a('写法', () => [d.write === Document.prototype.write, typeof d.open, d.write.length, d.open.length]);
  a('createElement', () => { const e = d.createElement('div'); return [e.ownerDocument === d, e instanceof HTMLElement, e instanceof (w.HTMLElement ?? HTMLElement)]; });
  a('postMessage', () => [typeof w.postMessage, w.postMessage.length]); a('expando', () => { w.foo = 1; return [w.foo, Object.getOwnPropertyDescriptor(w, 'foo')]; });
  a('close', () => { w.close(); return [w.closed]; });
  return t;
})();
