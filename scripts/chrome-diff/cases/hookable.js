// 只在 Moli 上有意义：逐个成员尝试 huaibao.webidl.webidlinstall，得到“能不能用原生 hook 顶替”的完整清单。
self.TESTS = [];
(() => {
  const w = self.huaibao && huaibao.webidl, seen = new Set(), JS = /^(Object|Function|Array|Promise|Symbol|Reflect|Proxy|String|Number|Boolean|BigInt|RegExp|Date|Map|Set|Weak|Iterator|Async|Generator|.*Error$|.*Array$|.*ArrayBuffer|DataView|Atomics|Intl|Temporal|FinalizationRegistry|DisposableStack|JSON|Math)/;
  const check = fn => () => { if (!w) return '没有 huaibao'; try { w.webidlrestore(w.webidlinstall(fn, () => {})); return '可接管'; } catch (e) { return '不可接管'; } };
  const each = (owner, label, skip) => { for (const k of Reflect.ownKeys(owner)) { if (skip.includes(k)) continue; const d = Object.getOwnPropertyDescriptor(owner, k); for (const t of ['value', 'get', 'set']) if (typeof d[t] === 'function' && !(t === 'value' && d[t].prototype) && !seen.has(d[t])) { seen.add(d[t]); TESTS.push([`${label}${String(k)} ${t}`, check(d[t])]); } } };
  for (const n of Object.getOwnPropertyNames(self).sort()) { if (!/^[A-Z]/.test(n) || JS.test(n)) continue; const C = self[n]; if (typeof C !== 'function' || !C.prototype || C.name !== n) continue; TESTS.push([`构造器 ${n}`, check(C)]); each(C.prototype, `原型 ${n}.`, ['constructor']); each(C, `静态 ${n}.`, ['prototype', 'length', 'name']); }
  each(self, '全局 ', ['huaibao', 'TESTS', 'runAll', 'show', 'err', 'eval', 'parseInt', 'parseFloat', 'isNaN', 'isFinite', 'decodeURI', 'decodeURIComponent', 'encodeURI', 'encodeURIComponent', 'escape', 'unescape']);
})();
