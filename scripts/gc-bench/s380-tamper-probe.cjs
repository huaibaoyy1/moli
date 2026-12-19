/**
 * S380 防篡改探针：被 Rust 原生替换的内建（Date、Intl 构造器、locale 方法）在页面看来是否与原生一致。
 * 逐项采集 toString、name/length、自有键顺序与描述符、prototype 关系、new 行为、错误接收者、子类化、
 * getter 内调用栈帧数。Moli 用 country=JP 创建 Page，Chromium 用 ja-JP + Asia/Tokyo 上下文。
 * 用法：node s380-tamper-probe.cjs <chromium|moli> <playwright目录|SDK目录>；输出 JSON，用 oracle-diff.py 比对。
 */
const {resolve} = require('node:path');
const http = require('node:http');
const [kind, dir] = process.argv.slice(2);
const SRC = `(() => {
  const T = f => { try { const v = f(); return typeof v === 'object' && v !== null ? Object.prototype.toString.call(v) : String(v); } catch (e) { return 'throw:' + e.name + ':' + e.message; } };
  const desc = o => Reflect.ownKeys(o).map(k => { const d = Object.getOwnPropertyDescriptor(o, k); return String(k) + ':' + ('value' in d ? 'v' : 'a') + (d.writable ? 'w' : '') + (d.enumerable ? 'e' : '') + (d.configurable ? 'c' : ''); }).join(',');
  const fnInfo = f => [Function.prototype.toString.call(f), f.name, f.length, desc(f), T(() => new f()).slice(0, 80), Object.getPrototypeOf(f) === Function.prototype, 'prototype' in f].join(' | ');
  const out = {};
  const ctors = {Date, ...Object.fromEntries(['Collator', 'DateTimeFormat', 'DisplayNames', 'DurationFormat', 'ListFormat', 'NumberFormat', 'PluralRules', 'RelativeTimeFormat', 'Segmenter', 'Locale'].filter(n => Intl[n]).map(n => [n, Intl[n]]))};
  for (const [n, C] of Object.entries(ctors)) {
    out['ctor.' + n] = [Function.prototype.toString.call(C), C.name, C.length, desc(C), C.prototype.constructor === C, desc(C.prototype).split(',').slice(0, 3).join(','), desc(n === 'Date' ? {Date: Object.getOwnPropertyDescriptor(globalThis, 'Date')} : {}) && (d => [d.writable, d.enumerable, d.configurable].join('/'))(Object.getOwnPropertyDescriptor(n === 'Date' ? globalThis : Intl, n))].join(' | ');
    out['callNoNew.' + n] = T(() => C(n === 'DisplayNames' ? undefined : undefined)).slice(0, 90);
    out['subclass.' + n] = T(() => { class S extends C {} const s = n === 'DisplayNames' ? new S(undefined, {type: 'region'}) : n === 'Locale' ? new S('en') : new S(); return [s instanceof S, s instanceof C, Object.getPrototypeOf(s) === S.prototype].join(''); });
    out['bind.' + n] = T(() => { const B = C.bind(null); return n === 'DisplayNames' ? new B(undefined, {type: 'region'}) instanceof C : n === 'Locale' ? new B('en') instanceof C : new B() instanceof C; });
    out['proto.' + n] = T(() => Object.getPrototypeOf(C) === Function.prototype && Object.getPrototypeOf(C.prototype) === Object.prototype);
  }
  const methods = {
    'Number.toLocaleString': Number.prototype.toLocaleString, 'BigInt.toLocaleString': BigInt.prototype.toLocaleString,
    'String.localeCompare': String.prototype.localeCompare, 'String.toLocaleUpperCase': String.prototype.toLocaleUpperCase, 'String.toLocaleLowerCase': String.prototype.toLocaleLowerCase,
    'Date.toString': Date.prototype.toString, 'Date.toLocaleString': Date.prototype.toLocaleString, 'Date.parse': Date.parse, 'Date.now': Date.now,
    'DTF.resolvedOptions': Intl.DateTimeFormat.prototype.resolvedOptions, 'NF.resolvedOptions': Intl.NumberFormat.prototype.resolvedOptions,
  };
  for (const [n, f] of Object.entries(methods)) out['method.' + n] = fnInfo(f);
  out['keys.String.prototype'] = Reflect.ownKeys(String.prototype).map(String).join(',');
  out['keys.Number.prototype'] = Reflect.ownKeys(Number.prototype).map(String).join(',');
  out['keys.Intl'] = Reflect.ownKeys(Intl).map(String).join(',');
  out['keys.Date.prototype'] = Reflect.ownKeys(Date.prototype).map(String).join(',');
  out['recv.localeCompare.null'] = T(() => String.prototype.localeCompare.call(null, 'a'));
  out['recv.localeCompare.undef'] = T(() => String.prototype.localeCompare.call(undefined, 'a'));
  out['recv.upper.null'] = T(() => String.prototype.toLocaleUpperCase.call(null));
  out['recv.number.str'] = T(() => Number.prototype.toLocaleString.call('1'));
  out['recv.number.obj'] = T(() => Number.prototype.toLocaleString.call(new Number(5)));
  out['recv.bigint.num'] = T(() => BigInt.prototype.toLocaleString.call(1));
  out['recv.string.num'] = T(() => String.prototype.toLocaleUpperCase.call(12));
  out['recv.dtfRO.bad'] = T(() => Intl.DateTimeFormat.prototype.resolvedOptions.call({}));
  out['legacyChain'] = T(() => { const o = Object.create(Intl.DateTimeFormat.prototype); return Intl.DateTimeFormat.call(o) === o; });
  out['dateCallType'] = typeof Date() + ':' + (Date(0) === Date());
  out['dateNewTypes'] = [new Date(2026, 0, 1).getHours(), new Date('2026-01-01T00:00').getHours(), new Date(0) instanceof Date].join(',');
  const frames = () => new Error().stack.split('\\n').slice(1, 3).map(l => l.trim().replace(/ \\(.*\\)$/, '').replace(/:\\d+:\\d+$/, '')).join(' < ');
  const stackDepth = f => { let n = ''; try { f({get hour() { n = frames(); }}); } catch (e) { n = e.name; } return n; };
  out['stack.dtf'] = stackDepth(o => new Intl.DateTimeFormat('en', o));
  out['stack.toLocale'] = stackDepth(o => new Date(0).toLocaleString('en', o));
  out['stack.number'] = (() => { let n = ''; (1).toLocaleString('en', {get style() { n = frames(); return undefined; }}); return n; })();
  out['stack.compare'] = (() => { let n = ''; 'a'.localeCompare('b', 'en', {get usage() { n = frames(); return undefined; }}); return n; })();
  out['errTz'] = T(() => new Intl.DateTimeFormat('en', {timeZone: 'Bad/Zone'}));
  out['errLocale'] = T(() => new Intl.NumberFormat('en_US'));
  out['errCompare'] = T(() => 'a'.localeCompare('b', 'en_US'));
  out['localeArgReads'] = (() => { let reads = 0; const p = new Proxy(['de'], {get(t, k) { reads++; return Reflect.get(t, k); }}); new Intl.NumberFormat(p).format(1); return reads; })();
  out['optionReads'] = (() => { const seen = []; const o = new Proxy({}, {get(t, k) { seen.push(String(k)); return undefined; }}); new Intl.DateTimeFormat(undefined, o); return seen.join(','); })();
  out['frozenOpts'] = T(() => new Intl.DateTimeFormat(undefined, Object.freeze({timeZone: undefined})).resolvedOptions().timeZone);
  return out;
})()`;
(async () => {
  const server = http.createServer((q, res) => { res.writeHead(200, {'Content-Type': 'text/html'}); res.end('<!doctype html><body></body>'); });
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const url = `http://127.0.0.1:${server.address().port}/`;
  let r;
  if (kind === 'chromium') {
    const b = await require(dir).chromium.launch(); const c = await b.newContext({locale: 'ja-JP', timezoneId: 'Asia/Tokyo'}); const p = await c.newPage(); await p.goto(url);
    r = await p.evaluate(SRC); await b.close();
  } else {
    const b = await require(resolve(dir)).createBrowser(); const p = await b.newPage({country: 'JP'}); await p.goto(url);
    r = JSON.parse(await p.evaluate(`JSON.stringify(${SRC})`)); await b.close();
  }
  server.close();
  console.log(JSON.stringify(r));
})().catch(e => { console.error(e); process.exit(1); });
