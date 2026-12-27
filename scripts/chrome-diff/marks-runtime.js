/**
 * 全量记号的页面端：早于网页脚本执行，提供 __mk$。同源子框架与主页面共用一份日志，Worker 各自一份。
 * 时间、随机数在两边固定成同一序列；函数文字还原成网页原文。只用于本地对照。
 */
(() => {
  const G = globalThis, KEY = Symbol.for('chrome-diff-marks'), inWindow = typeof document !== 'undefined', here = new Error().stack.match(/https?:\/\/[^/]+/)[0]; // 取自本脚本的地址，blob Worker 里 location 不能用
  const {apply, construct, ownKeys} = Reflect, {getOwnPropertyDescriptor: descOf, defineProperty: define, getPrototypeOf: protoOf} = Object;
  const Xhr = XMLHttpRequest, xp = Xhr.prototype, open = xp.open, sendXhr = xp.send, textOf = descOf(xp, 'responseText').get, geval = G.eval, every = G.setInterval, stringify = JSON.stringify, parseJson = JSON.parse;
  const slice = String.prototype.slice, charCode = String.prototype.charCodeAt, includes = String.prototype.includes, join = Array.prototype.join;
  /** 与本地服务器同步通信；同步是为了不丢日志，也让 eval 能当场拿到插好记号的代码。 */
  const ask = (path, body) => { const x = new Xhr(); apply(open, x, ['POST', here + path, false]); apply(sendXhr, x, [body]); return apply(textOf, x, []); };
  let shared; if (inWindow && G !== top) try { shared = top[KEY]; } catch {}
  const setup = shared ? null : parseJson(ask('/__m/hello', stringify({worker: !inWindow, path: location.pathname, href: location.protocol === 'blob:' || location.protocol === 'data:' ? 'blob' : ''})));
  const st = shared || {names: new WeakMap(), ids: new WeakMap(), swap: new Map(), originals: new WeakMap(), next: 0, count: 0, longs: new Map()};
  define(G, KEY, {value: st});
  // 从原型认出类型，不读对象自身属性，避免触发网页的 getter。
  for (const n of ownKeys(G)) { if (typeof n !== 'string' || !/^[A-Z]/.test(n)) continue; const d = descOf(G, n), C = d && d.value; if (typeof C !== 'function') continue; const p = descOf(C, 'prototype'); if (p && p.value && typeof p.value === 'object' && !st.names.has(p.value)) st.names.set(p.value, C.name || n); }
  st.names.set(Function.prototype, 'Function');
  if (!shared) {
    const TA = protoOf(Uint8Array.prototype), get = (o, k) => o && descOf(o, k) && descOf(o, k).get, taBuffer = get(TA, 'buffer'), taOffset = get(TA, 'byteOffset'), taLength = get(TA, 'byteLength'), abLength = get(ArrayBuffer.prototype, 'byteLength'), imageData = G.ImageData && get(ImageData.prototype, 'data'), domMessage = G.DOMException && get(DOMException.prototype, 'message'), domName = G.DOMException && get(DOMException.prototype, 'name'), U8 = Uint8Array, imul = Math.imul;
    const isView = ArrayBuffer.isView, getId = st.ids.get.bind(st.ids), setId = st.ids.set.bind(st.ids), nameOf = st.names.get.bind(st.names), getSwap = st.swap.get.bind(st.swap), getLong = st.longs.get.bind(st.longs), setLong = st.longs.set.bind(st.longs), clearLong = st.longs.clear.bind(st.longs);
    const hashText = s => { let h = 2166136261; for (let i = 0; i < s.length; i++) h = imul(h ^ apply(charCode, s, [i]), 16777619); return (h >>> 0).toString(16); };
    const hashBytes = (buffer, offset, length) => { const b = new U8(buffer, offset, length > 8388608 ? 8388608 : length); let h = 2166136261; for (let i = 0; i < b.length; i++) h = imul(h ^ b[i], 16777619); return `${length}字节#${(h >>> 0).toString(16)}`; };
    const describe = v => {
      let p = v, name; for (let i = 0; i < 20 && (p = protoOf(p)); i++) if ((name = nameOf(p))) break;
      let extra = ''; try {
        if (isView(v) && apply(taBuffer, v, [])) extra = hashBytes(apply(taBuffer, v, []), apply(taOffset, v, []), apply(taLength, v, []));
        else if (name === 'ImageData') { const d = apply(imageData, v, []); extra = hashBytes(apply(taBuffer, d, []), apply(taOffset, d, []), apply(taLength, d, [])); }
        else if (name === 'ArrayBuffer') extra = hashBytes(v, 0, apply(abLength, v, []));
        else if (name === 'DOMException') extra = apply(domName, v, []) + ': ' + apply(domMessage, v, []);
        else if (/Error$/.test(name)) { const m = descOf(v, 'message'); if (m && typeof m.value === 'string') extra = m.value; }
      } catch {}
      return `@${++st.next}:${name || 'object'}${extra ? ' ' + clean(extra) : ''}`;
    };
    const clean = s => { const j = stringify(s); return apply(slice, j, [1, j.length - 1]); };
    const text = v => {
      switch (typeof v) {
        case 'string': { if (v.length <= 100) return stringify(v); let s = getLong(v); if (!s) { s = `~${stringify(apply(slice, v, [0, 60]))} ${v.length}字#${hashText(v)}`; if (st.longs.size > 2000) clearLong(); setLong(v, s); } return s; }
        case 'number': return v === 0 && 1 / v < 0 ? '-0' : '' + v;
        case 'object': if (v === null) return 'null'; // 其余对象与函数相同
        case 'function': { let s = getId(v); if (!s) setId(v, s = describe(v)); return s; }
        case 'symbol': return 'symbol';
        case 'bigint': return v + 'n';
        default: return typeof v === 'undefined' ? 'undefined' : '' + v;
      }
    };
    let buffer = [], sent = 0, expected = null, chunk = 0, from = 0, replay = setup.replay, off = false; const unstable = new Set(setup.unstable);
    st.flush = () => { if (!buffer.length) return; const body = apply(join, buffer, ['\n']) + '\n'; buffer = []; try { ask(`/__m/log?realm=${setup.realm}`, body); } catch {} };
    const parseValue = s => { if (s === 'undefined') return [undefined]; if (s === 'null') return [null]; if (s === 'true') return [true]; if (s === 'false') return [false]; if (s === '-0') return [-0]; if (s[0] === '"') return [parseJson(s)]; if (/^-?(\d|Infinity)|^NaN$/.test(s) && !/n$/.test(s)) return [+s]; return null; };
    /** 纠正后继续：同一位置的基础值与 Chrome 不同时，日志记 Moli 的原值，返回 Chrome 的值。Chrome 自己两遍都不同的（如 blob 地址）不纠正。 */
    const correct = (id, v, s) => {
      const i = st.count - 1; if (!expected || i >= from + expected.length) { from += expected ? expected.length : 0; const body = ask(`/__m/expect?realm=${setup.realm}&chunk=${chunk++}`, ''); expected = body ? body.split('\n') : []; if (!expected.length) { replay = false; return v; } }
      const line = expected[i - from], cut = line.indexOf(' '); if (+line.slice(0, cut) !== id) { replay = false; return v; }
      const want = line.slice(cut + 1); if (want === s || unstable.has(id) || (v !== null && (typeof v === 'object' || typeof v === 'function'))) return v; const parsed = parseValue(want); return parsed ? parsed[0] : v;
    };
    st.mark = (id, v) => {
      if (off) return v;
      if (typeof v === 'function') { const other = getSwap(v); if (other) v = other; }
      off = true; let s;
      try { s = text(v); st.count++; buffer[buffer.length] = id + ' ' + s; if (replay) v = correct(id, v, s); if (buffer.length >= 20000) st.flush(); } finally { off = false; }
      return v;
    };
    st.mark.code = s => { if (typeof s !== 'string' || off) return s; const c = ask('/__m/code?kind=eval', s); return c || s; };
    let tick = 0; st.now = () => ++tick; const BASE = 1800000000000;
    let seed = 1; st.random = () => (seed = seed * 16807 % 2147483647) / 2147483647; st.base = BASE; st.long = new Map();
  }
  const mark = st.mark, code = mark.code;
  define(G, '__mk$', {value: mark});
  /** 换上代理并登记原函数，toString 时返回原函数的文字。 */
  const swap = (owner, key, handler, slot = 'value') => { const d = owner && descOf(owner, key); if (!d || typeof d[slot] !== 'function' || !(d.configurable || d.writable)) return; const old = d[slot], p = new Proxy(old, handler); st.originals.set(p, old); if (slot === 'value') define(owner, key, {...d, value: p}); else define(owner, key, {...d, [slot]: p}); return p; };
  const longText = st.long;
  swap(Function.prototype, 'toString', {apply: (f, self_, args) => { const t = apply(f, st.originals.get(self_) || self_, args); if (!apply(includes, t, ['__mk$'])) return t; let o = longText.get(t); if (o === undefined) longText.set(t, o = ask('/__m/source', t) || t); return o; }});
  // 间接 eval、Function 构造器：先让服务器插记号，再执行。
  const evalProxy = new Proxy(geval, {apply: (f, self_, [s]) => geval(code(s))}); st.originals.set(evalProxy, geval); st.swap.set(geval, evalProxy);
  for (const [sample, prefix] of [[Function, 'function'], [protoOf(async function () {}).constructor, 'async function'], [protoOf(function* () {}).constructor, 'function*'], [protoOf(async function* () {}).constructor, 'async function*']]) {
    const make = (f, args) => { if (!args.every(a => typeof a === 'string')) return construct(f, args); const body = args.length ? args[args.length - 1] : '', c = ask('/__m/code?kind=function', `${prefix} anonymous(${args.slice(0, -1).join(',')}\n) {\n${body}\n}`); if (!c) return construct(f, args); return geval(`(${c})`); };
    const p = new Proxy(sample, {apply: (f, _, args) => make(f, args), construct: (f, args) => make(f, args)}); st.originals.set(p, sample); define(sample.prototype, 'constructor', {...descOf(sample.prototype, 'constructor'), value: p}); if (prefix === 'function') define(G, 'Function', {...descOf(G, 'Function'), value: p});
  }
  for (const k of ['setTimeout', 'setInterval']) swap(G, k, {apply: (f, self_, [cb, ...r]) => apply(f, self_, [typeof cb === 'string' ? code(cb) : cb, ...r])});
  if (setup ? setup.fixed : st.fixed) {
    st.fixed = true; const D = Date, now = () => st.base + st.now();
    Math.random = new Proxy(Math.random, {apply: () => st.random()});
    const date = swap(G, 'Date', {apply: () => String(new D(now())), construct: (f, args, t) => construct(f, args.length ? args : [now()], t === date ? f : t)}); define(D.prototype, 'constructor', {...descOf(D.prototype, 'constructor'), value: date}); swap(D, 'now', {apply: now});
    if (G.Performance) { swap(Performance.prototype, 'now', {apply: () => st.now()}); swap(Performance.prototype, 'timeOrigin', {apply: () => st.base}, 'get'); }
    if (G.PerformanceEntry) for (const k of ['startTime', 'duration']) swap(PerformanceEntry.prototype, k, {apply: () => 0}, 'get');
    swap(Event.prototype, 'timeStamp', {apply: () => st.now()}, 'get');
    swap(G, 'requestAnimationFrame', {apply: (f, self_, [cb, ...r]) => apply(f, self_, [typeof cb === 'function' ? function () { return apply(cb, this, [st.now()]); } : cb, ...r])});
  }
  // blob:、data: 的 Worker 源码在页面里，拿出来插好记号再启动；普通地址由服务器处理。
  const objectUrl = G.URL && URL.createObjectURL, B = G.Blob;
  const workerUrl = (u, o) => { const s = String(u); if (!/^(blob|data):/.test(s)) return u; try { const x = new Xhr(); apply(open, x, ['GET', s, false]); apply(sendXhr, x, []); const c = ask(`/__m/code?kind=worker${o && o.type === 'module' ? '&module' : ''}`, apply(textOf, x, [])); return c ? apply(objectUrl, URL, [new B([c], {type: 'text/javascript'})]) : u; } catch { return u; } };
  for (const k of ['Worker', 'SharedWorker']) { const C = G[k]; if (!C) continue; const p = swap(G, k, {construct: (f, [u, ...r], t) => construct(f, [workerUrl(u, r[0]), ...r], t === p ? f : t)}); define(C.prototype, 'constructor', {...descOf(C.prototype, 'constructor'), value: p}); }
  if (inWindow) {
    // 动态插入的内联脚本：插入前换成带记号的文本，执行后还原。
    const scriptText = descOf(HTMLScriptElement.prototype, 'text'), attr = Element.prototype.getAttribute, all = DocumentFragment.prototype.querySelectorAll, allIn = Element.prototype.querySelectorAll, seen = new WeakSet();
    const prepare = node => { const list = []; if (!node || typeof node !== 'object') return list; const add = s => { try { if (seen.has(s)) return; const t = apply(scriptText.get, s, []); if (!t || apply(attr, s, ['src']) !== null || !/^$|javascript|^module$/i.test(apply(attr, s, ['type']) || '')) return; const c = ask('/__m/code?kind=script', t); if (!c) return; seen.add(s); apply(scriptText.set, s, [c]); list.push([s, t]); } catch {} }; add(node); for (const q of [all, allIn]) try { for (const s of apply(q, node, ['script'])) add(s); } catch {} return list; };
    const insert = {apply: (f, self_, args) => { const list = args.flatMap(prepare); try { return apply(f, self_, args); } finally { for (const [s, t] of list) try { apply(scriptText.set, s, [t]); } catch {} } }};
    for (const [P, keys] of [[Node.prototype, ['appendChild', 'insertBefore', 'replaceChild']], [Element.prototype, ['append', 'prepend', 'before', 'after', 'replaceWith']]]) for (const k of keys) swap(P, k, insert);
    for (const k of ['write', 'writeln']) swap(Document.prototype, k, {apply: (f, self_, args) => apply(f, self_, args.map(a => typeof a === 'string' && /<script/i.test(a) ? ask('/__m/html', a) || a : a))});
  } else for (const o of [G, protoOf(G)]) swap(o, 'postMessage', {apply: (f, self_, args) => { st.flush(); return apply(f, self_, args); }});
  if (shared) return;
  // 只用一个固定定时器：定时器编号对网页可见，不能忽多忽少。加载完成且 1.5 秒没有新记号即结束。
  let loaded = !inWindow, last = -1, quiet = 0, ended = false;
  if (inWindow) addEventListener('load', () => { loaded = true; });
  apply(every, G, [() => { st.flush(); if (!inWindow || ended) return; quiet = loaded && st.count === last ? quiet + 1 : 0; last = st.count; if (quiet >= 8) { ended = true; ask('/__m/done', ''); } }, 200]);
})();
