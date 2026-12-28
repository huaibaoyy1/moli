/** 两边共用：把任意结果写成可比较的文字，并逐条执行 self.TESTS。只用于本地对照，不进入产品代码。 */
function show(v, d = 0) {
  if (v === null) return 'null';
  const t = typeof v;
  if (t === 'string') return JSON.stringify(v);
  if (t === 'function') return 'fn ' + v.name + '/' + v.length;
  if (t !== 'object') return t === 'bigint' ? v + 'n' : String(v);
  const tag = Object.prototype.toString.call(v).slice(8, -1);
  if (Array.isArray(v)) return '[' + v.map(x => show(x, d + 1)).join(', ') + ']';
  if (/^Trusted(HTML|Script|ScriptURL)$/.test(tag)) return tag + '<' + String(v) + '>';
  if (tag === 'Object' && d < 3) return '{' + Object.keys(v).map(k => k + ':' + show(v[k], d + 1)).join(',') + '}';
  return tag;
}
function err(e) {
  return 'throw ' + (e && e.name) + (typeof DOMException !== 'undefined' && e instanceof DOMException ? '(DOM ' + e.code + ')' : '') + ': ' + (e && e.message !== undefined ? e.message : show(e));
}
async function runAll(tests) {
  const out = {};
  for (const [name, fn] of tests) {
    try {
      let r = fn();
      if (r instanceof Promise) r = await Promise.race([r, new Promise(z => setTimeout(() => z('超时'), 1500))]);
      out[name] = show(r);
    } catch (e) { out[name] = err(e); }
  }
  return out;
}
