/**
 * 复杂网页录制：在页面脚本之前注入，按顺序记录原生接口调用与事件，两边用同一份，差异才可比。
 * 会替换函数对象，网页可能察觉；它只用来找第一处不同，不能用来判断函数外形。覆盖范围见 pages/coverage.html。
 */
(() => {
  const G = globalThis; // Worker 里 self 是原型上的 getter，直接读会把录制脚本自己记进去。
  const LIMIT = 50000, KEY = Symbol.for('chrome-diff'), inWindow = typeof document !== 'undefined';
  const apply = Reflect.apply, construct = Reflect.construct, ownKeys = Reflect.ownKeys, tagOf = Object.prototype.toString, slice = String.prototype.slice, descOf = Object.getOwnPropertyDescriptor, define = Object.defineProperty, protoOf = Object.getPrototypeOf, setProto = Object.setPrototypeOf, E = Error;
  const post = G.fetch, later = G.setTimeout, path = location.pathname;
  let shared = null; if (inWindow && G !== top) try { shared = top[KEY]; } catch {}
  const state = shared || {log: [], internal: []}, {log, internal} = state, label = shared ? `[iframe ${path}] ` : '';
  const originals = new WeakMap(), wrapped = new WeakMap();
  // 页面可从 self[Symbol] 看到它，只供同源子框架汇总和覆盖率自检使用。
  define(G, KEY, {value: {...state, has: f => originals.has(f)}});
  const JS = /^(Object|Function|Array|Promise|Symbol|Reflect|Proxy|String|Number|Boolean|BigInt|RegExp|Date|Map|Set|Weak|Iterator|Async|Generator|.*Error$|.*Array$|.*ArrayBuffer|DataView|Atomics|Intl|Temporal|FinalizationRegistry|DisposableStack|JSON|Math)/;
  // 时间类结果两边必然不同，只记占位。
  const TIME = /^(Performance\.(now|timeOrigin)|Event\.timeStamp|PerformanceEntry\.|Performance(Navigation|Resource)Timing\.|IdleDeadline\.)/;
  let busy = false, seed = 1;
  Math.random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
  const brief = v => { const t = typeof v; if (t === 'string') return JSON.stringify(apply(slice, v.replace(/127\.0\.0\.1:\d+/g, '127.0.0.1'), [0, 80])); if (t === 'function') return 'fn'; if (v === null || t !== 'object') return t === 'symbol' ? 'symbol' : String(v); return apply(tagOf, v, []); };
  const from = () => { const line = (new E().stack || '').split('\n').slice(1).find(x => !x.includes('/__record.js') && !x.includes('new Proxy')) || ''; return line.trim().replace(/https?:\/\/127\.0\.0\.1:\d+/g, '').replace(/^at /, ''); };
  /** 执行一次原生调用并记录；没有页面来源的调用是引擎或宿主发起的，单独存放，避免打乱页面步骤的先后比较。 */
  const record = (op, args, run) => {
    if (busy) return run();
    busy = true; let head, at; try { head = `${label}${op}(${args.map(brief).join(', ')})`; at = from(); } finally { busy = false; }
    const list = at.includes('/') ? log : internal, i = list.length; if (i < LIMIT) list.push(head);
    let end;
    try { const r = run(); busy = true; end = '-> ' + (TIME.test(op) ? '<时间>' : brief(r)); return r; }
    catch (e) { end = '!! ' + (e && e.name) + ': ' + (e && e.message); throw e; }
    finally { busy = false; if (i < LIMIT) list[i] = at.includes('/') ? `${head} ${end} @ ${at}` : `${head} ${end}`; }
  };
  const wrap = (fn, op, traps) => { if (wrapped.has(fn)) return wrapped.get(fn); const p = new Proxy(fn, traps || {apply: (f, self_, args) => record(op, args, () => apply(f, self_, args))}); wrapped.set(fn, p); originals.set(p, fn); return p; };
  const patch = (owner, name, skip) => { for (const k of ownKeys(owner)) {
    if (skip.includes(k)) continue;
    const d = descOf(owner, k); if (!d.configurable && !(d.writable && typeof d.value === 'function')) continue; let hit = false;
    for (const t of ['value', 'get', 'set']) if (typeof d[t] === 'function' && !(t === 'value' && d[t].prototype) && !originals.has(d[t])) { d[t] = wrap(d[t], `${name}.${String(k)}${t === 'set' ? '=' : ''}`); hit = true; }
    if (hit) define(owner, k, d);
  } };
  const listeners = new WeakMap(), add = EventTarget.prototype.addEventListener, remove = EventTarget.prototype.removeEventListener;
  const listen = cb => { if (typeof cb !== 'function') return cb; if (!listeners.has(cb)) listeners.set(cb, function (e) { const was = busy; busy = true; if (log.length < LIMIT) log.push(`${label}事件 ${e.type} 目标=${brief(e.target)} trusted=${e.isTrusted}`); busy = was; return apply(cb, this, [e]); }); return listeners.get(cb); };
  EventTarget.prototype.addEventListener = wrap(add, '', {apply: (f, self_, [type, cb, ...r]) => record('EventTarget.addEventListener', [type, cb, ...r], () => apply(f, self_, [type, listen(cb), ...r]))});
  EventTarget.prototype.removeEventListener = wrap(remove, '', {apply: (f, self_, [type, cb, ...r]) => record('EventTarget.removeEventListener', [type, cb, ...r], () => apply(f, self_, [type, listeners.get(cb) || cb, ...r]))});
  const ctors = [];
  for (const n of Object.getOwnPropertyNames(G)) { if (!/^[A-Z]/.test(n) || JS.test(n)) continue; const d = descOf(G, n), C = d.value; if (typeof C === 'function' && C.prototype && d.configurable) ctors.push([n, C, d]); }
  for (const [n, C] of ctors) if (C.name === n) { patch(C.prototype, n, ['constructor']); patch(C, n, ['prototype', 'length', 'name']); }
  for (const [n, C, d] of ctors) { const op = 'new ' + C.name; define(G, n, {...d, value: wrap(C, op, {apply: (f, self_, args) => record(C.name, args, () => apply(f, self_, args)), construct: (f, args, target) => record(op, args, () => construct(f, args, target === wrapped.get(f) ? f : target))})}); }
  // 保持 x.constructor === X 与接口间的继承关系，避免页面因代理对象走错分支。
  for (const [, C] of ctors) { const c = descOf(C.prototype, 'constructor'); if (c && c.value === C && c.configurable) define(C.prototype, 'constructor', {...c, value: wrapped.get(C)}); const parent = protoOf(C); if (wrapped.has(parent)) setProto(C, wrapped.get(parent)); }
  patch(G, inWindow ? 'window' : 'worker', ['self', 'window', 'frames', 'parent', 'event', 'eval', 'Function', 'parseInt', 'parseFloat', 'isNaN', 'isFinite', 'escape', 'unescape', 'decodeURI', 'decodeURIComponent', 'encodeURI', 'encodeURIComponent', 'huaibao']);
  // 页面常用来检查环境的内建函数；toString 对代理返回原函数的文字。
  for (const [o, name, keys] of [[Object, 'Object', ['getOwnPropertyDescriptor', 'getOwnPropertyDescriptors', 'getOwnPropertyNames']], [Reflect, 'Reflect', ['ownKeys']]]) for (const k of keys) o[k] = wrap(o[k], `${name}.${k}`);
  Function.prototype.toString = wrap(Function.prototype.toString, '', {apply: (f, self_, args) => record('Function.toString', [], () => apply(f, originals.get(self_) || self_, args))});
  if (shared) return;
  const send = env => { const was = busy; busy = true; apply(post, G, ['/__result', {method: 'POST', body: JSON.stringify({env, result: {steps: log, internal}})}]); busy = was; };
  // Worker 没有“加载完成”，定时覆盖上报，以最后一份为准。
  if (!inWindow) { const tick = () => { send('worker ' + path); apply(later, G, [tick, 400]); }; return void apply(later, G, [tick, 400]); }
  let sent = false; const finish = () => { if (!sent) { sent = true; send('page'); } };
  apply(add, G, ['load', () => apply(later, G, [finish, 1500])]); apply(later, G, [finish, 15000]);
})();
