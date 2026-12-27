// 统计 record.js 实际接管了多少原生成员，结果写进标题，会出现在录制步骤里。
const taken = self[Symbol.for('chrome-diff')].has, JS = /^(Object|Function|Array|Promise|Symbol|Reflect|Proxy|String|Number|Boolean|BigInt|RegExp|Date|Map|Set|Weak|Iterator|Async|Generator|.*Error$|.*Array$|.*ArrayBuffer|DataView|Atomics|Intl|Temporal|FinalizationRegistry|DisposableStack|JSON|Math)/;
const count = {}, missed = [];
const add = (kind, fn, name) => { const c = count[kind] ??= [0, 0]; c[1]++; if (taken(fn)) c[0]++; else missed.push(name); };
const each = (kind, owner, name, skip) => { for (const k of Reflect.ownKeys(owner)) { if (skip.includes(k)) continue; const d = Object.getOwnPropertyDescriptor(owner, k); for (const t of ['value', 'get', 'set']) if (typeof d[t] === 'function' && !(t === 'value' && d[t].prototype)) add(kind, d[t], `${name}.${String(k)}`); } };
for (const n of Object.getOwnPropertyNames(self)) { if (!/^[A-Z]/.test(n) || JS.test(n)) continue; const C = self[n]; if (typeof C !== 'function' || !C.prototype || C.name !== n) continue; add('构造', C, n); each('原型', C.prototype, n, ['constructor']); each('静态', C, n, ['prototype', 'length', 'name']); }
each('全局', self, 'window', ['huaibao', 'taken', 'count', 'missed', 'add', 'each']);
document.title = Object.entries(count).map(([k, [a, b]]) => `${k}${a}/${b}`).join(' ');
document.title = '漏 ' + missed.slice(0, 60).join(' ').slice(0, 74);
