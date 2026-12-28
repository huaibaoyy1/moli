// 用各种错误的 this 调用访问器与方法：接口原型自身、空对象、以原型为原型的假对象、代理；窗口与文档的自有成员另测。只比较报错文字。
self.TESTS = (() => {
  const t = [], seen = new Set(), skip = /^(Array|Object|Promise|Reflect|Function|Proxy|Date|Map|Set|WeakMap|WeakSet|WeakRef|RegExp|String|Number|Boolean|Symbol|BigInt|.*Array|ArrayBuffer|SharedArrayBuffer|DataView|Error|.*Error|Iterator|FinalizationRegistry|DisposableStack|AsyncDisposableStack|huaibao)$/;
  const one = (f, r) => { try { const v = f.call(r, undefined); if (v instanceof Promise) return v.then(() => 'P', e => `P ${e?.name}: ${e?.message}`); return typeof v === 'object' && v ? '对象' : typeof v; } catch (e) { return `${e?.name}: ${e?.message}`; } };
  const add = (name, f, make) => t.push([name, async () => { const out = []; for (const m of make) { let r; try { r = m(); } catch { out.push('-'); continue; } out.push(await one(f, r)); } return [...new Set(out)].length === 1 ? out[0] : out.join(' | '); }]);
  for (const n of Object.getOwnPropertyNames(self).sort()) {
    let C; try { C = self[n]; } catch { continue; } if (typeof C !== 'function' || !C.prototype || seen.has(C) || !/^[A-Z]/.test(n) || skip.test(n)) continue; seen.add(C);
    const P = C.prototype;
    for (const k of Reflect.ownKeys(P)) { if (k === 'constructor') continue; const d = Object.getOwnPropertyDescriptor(P, k); for (const s of ['get', 'set', 'value']) if (typeof d[s] === 'function') add(`${n}#${String(k)} ${s}`, d[s], [() => P, () => Object.create(P), () => new Proxy(Object.create(P), {}), () => 1]); }
  }
  // 窗口自有访问器：this 为 null/undefined 时等于窗口，不测；方法只测不会弹窗、不会导航的。
  for (const k of Object.getOwnPropertyNames(self).sort()) { const d = Object.getOwnPropertyDescriptor(self, k); for (const s of ['get', 'set']) if (typeof d[s] === 'function') add(`self.${k} ${s}`, d[s], [() => ({}), () => Object.create(self), () => new Proxy(self, {})]); if (typeof d.value === 'function' && !/^[A-Z]/.test(k) && /^(atob|btoa|fetch|setTimeout|clearTimeout|queueMicrotask|structuredClone|getComputedStyle|getSelection|matchMedia|postMessage|stop|focus|blur|scroll|scrollTo|scrollBy|moveTo|moveBy|resizeTo|resizeBy|captureEvents|releaseEvents|requestAnimationFrame|cancelAnimationFrame|requestIdleCallback|cancelIdleCallback|createImageBitmap|reportError|find|getScreenDetails|importScripts|close)$/.test(k)) add(`self.${k}()`, d.value, [() => ({}), () => Object.create(self), () => new Proxy(self, {})]); }
  if (self.document) for (const o of [['document', document], ['location', location]]) for (const k of Object.getOwnPropertyNames(o[1])) { const d = Object.getOwnPropertyDescriptor(o[1], k); for (const s of ['get', 'set', 'value']) if (typeof d[s] === 'function') add(`${o[0]}.${k} ${s}`, d[s], [() => ({}), () => Object.create(o[1])]); }
  // 迭代器与命名空间对象的 next / 方法。
  const it = { URLSearchParams: () => new URLSearchParams('a=1').entries(), Headers: () => new Headers({ a: 1 }).entries(), FormData: () => new FormData().entries(), stream: () => new ReadableStream().values() };
  for (const [k, f] of Object.entries(it)) { let i; try { i = f(); } catch { continue; } const p = Object.getPrototypeOf(i); for (const m of Reflect.ownKeys(p)) { const d = Object.getOwnPropertyDescriptor(p, m); if (typeof d.value === 'function') add(`${k} 迭代器 ${String(m)}`, d.value, [() => ({}), () => p]); } }
  return t;
})();
