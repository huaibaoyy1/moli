// 容易写成自造文字的报错：每条是一次会失败的调用，比较错误类型与全文。
(() => {
  const win = typeof document === 'object';
  const T = [];
  const t = (name, f) => T.push([name, async () => {
    const one = (e) => e && typeof e === 'object' && 'message' in e ? `${e.name}: ${e.message}` : 'value ' + String(e);
    let r;
    try { r = f(); } catch (e) { return one(e); }
    if (!(r instanceof Promise)) return 'ok ' + (typeof r === 'object' ? Object.prototype.toString.call(r) : String(r));
    const v = await Promise.race([r.then((v) => 'resolved ' + (v && typeof v === 'object' ? Object.prototype.toString.call(v) : String(v)), (e) => 'P ' + one(e)), new Promise((k) => setTimeout(k, 1500, 'timeout'))]);
    return v;
  }]);
  const code = (list) => list.trim().split('\n').forEach((line) => { const s = line.trim(); if (s) t(s, () => (0, eval)(`(()=>{${/\breturn\b/.test(s) ? s : 'return ' + s}})()`)); });
  code(`
return typeof clients=='undefined'?'无':clients.openWindow('/a')
return typeof clients=='undefined'?'无':clients.openWindow('http://[')
return typeof clients=='undefined'?'无':clients.claim()
return typeof clients=='undefined'?'无':clients.matchAll({type:'x'})
return typeof clients=='undefined'?'无':clients.get()
return typeof clients=='undefined'?'无':clients.matchAll({includeUncontrolled:true,type:'window'}).then(c=>c.length?c[0].focus():'空')
return typeof clients=='undefined'?'无':clients.matchAll({includeUncontrolled:true,type:'window'}).then(c=>c.length?c[0].navigate('/a'):'空')
return new EventSource('http://[')
return new XMLHttpRequest().open('a b','/a')
return new DOMMatrix('a')

`);
self.TESTS=T;
})();