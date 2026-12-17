/**
 * S379 探针：在 Chromium 或 Moli 上采集 DOMRectList、createEvent、document 命名属性、location.hash、无 Location 302 的细节。
 * 用法：node s379-probe.cjs <chromium|moli> <playwright目录|SDK目录>；输出 JSON。
 */
const {resolve} = require('node:path');
const http = require('node:http');
const [kind, dir] = process.argv.slice(2);
const html = '<!doctype html><body><div id="d">x<br>y</div><form name="f1" id="fid"></form><form name="dup"></form><img name="dup"><img name="pic" id="picid"><embed name="em"><object name="ob"></object><iframe name="fr"></iframe><a name="anc"></a><input name="inp"><div id="onlyid"></div><img id="imgid"><span name="sp"></span></body>';
const probe = `(async () => {
  const d = document.getElementById('d');
  const list = d.getClientRects();
  const desc = Object.getOwnPropertyDescriptor(list, 0);
  const T = f => { try { return f(); } catch (e) { return 'throw:' + e.name; } };
  const rects = {
    tag: Object.prototype.toString.call(list), isArray: Array.isArray(list), isList: T(() => list instanceof DOMRectList), length: list.length,
    ownKeys: Reflect.ownKeys(list).map(String), desc0: desc && {writable: desc.writable, enumerable: desc.enumerable, configurable: desc.configurable, isRect: desc.value instanceof DOMRect},
    item0: T(() => list.item(0) === list[0]), itemOut: T(() => list.item(99)), iterIsArrayValues: list[Symbol.iterator] === Array.prototype.values, spread: T(() => [...list].length),
    sameObject: d.getClientRects() === list, protoKeys: Object.getOwnPropertyNames(DOMRectList.prototype),
    assign: (() => { 'use strict'; try { list[0] = 1; return 'ok'; } catch (e) { return e.name; } })(),
    del: delete list[0], afterDel: list.length + ':' + (list[0] instanceof DOMRect),
    newIndex: (() => { 'use strict'; try { list[5] = 1; return 'ok:' + list[5]; } catch (e) { return e.name; } })(),
    rangeTag: Object.prototype.toString.call(document.createRange().getClientRects()),
    emptyTag: Object.prototype.toString.call(document.createElement('p').getClientRects()), emptyLen: document.createElement('p').getClientRects().length,
    illegal: (() => { try { DOMRectList.prototype.item.call([], 0); return 'ok'; } catch (e) { return e.name + ':' + e.message; } })(),
    lengthIllegal: (() => { try { Object.getOwnPropertyDescriptor(DOMRectList.prototype, 'length').get.call({}); return 'ok'; } catch (e) { return e.name + ':' + e.message; } })(),
  };
  const ce = {};
  for (const n of ['Event', 'Events', 'HTMLEvents', 'UIEvent', 'UIEvents', 'MouseEvent', 'MouseEvents', 'KeyboardEvent', 'KeyEvents', 'CustomEvent', 'MessageEvent', 'FocusEvent', 'CompositionEvent', 'TextEvent', 'StorageEvent', 'TouchEvent', 'DeviceMotionEvent', 'DeviceOrientationEvent', 'BeforeUnloadEvent', 'DragEvent', 'HashChangeEvent', 'SubmitEvent', 'PointerEvent', 'WheelEvent', 'ErrorEvent', 'PopStateEvent', 'ProgressEvent', 'PageTransitionEvent', 'InputEvent', 'AnimationEvent', 'TransitionEvent', 'SVGEvents', 'SVGZoomEvents', 'MutationEvent', 'MutationEvents', 'CloseEvent', 'PromiseRejectionEvent', 'ClipboardEvent', 'beforeunloadevent', 'dragevent']) {
    try { const e = document.createEvent(n); ce[n] = e.constructor.name + (e.type === '' ? '' : ':' + e.type); } catch (e) { ce[n] = e.name; }
  }
  const nm = n => { const v = document[n]; if (v === undefined) return 'undefined'; const t = Object.prototype.toString.call(v); return v && v.length !== undefined && !(v instanceof Element) && v !== window ? t + ':' + v.length : t; };
  const named = {};
  for (const n of ['f1', 'fid', 'dup', 'pic', 'picid', 'em', 'ob', 'fr', 'anc', 'inp', 'onlyid', 'imgid', 'sp']) named[n] = nm(n);
  named.inOp = 'f1' in document; named.own = Object.prototype.hasOwnProperty.call(document, 'f1');
  named.ownNames = Object.getOwnPropertyNames(document).filter(k => ['f1', 'pic', 'dup', 'em'].includes(k));
  const fd = Object.getOwnPropertyDescriptor(document, 'f1'); named.desc = fd && {w: fd.writable, e: fd.enumerable, c: fd.configurable};
  named.frIsWindow = T(() => document.fr === frames[0]);
  named.shadowBuiltin = (() => { const f = document.createElement('form'); f.name = 'title'; document.body.append(f); const r = typeof document.title; f.remove(); return r; })();
  named.shadowCreate = (() => { const f = document.createElement('form'); f.name = 'createElement'; document.body.append(f); const r = typeof document.createElement; f.remove(); return r; })();
  named.assign = (() => { document.f1 = 5; const r = document.f1; delete document.f1; return r; })();
  named.afterRemove = (() => { document.getElementsByName('f1')[0].remove(); return typeof document.f1; })();
  named.dynamic = (() => { const i = document.createElement('img'); i.name = 'later'; document.body.append(i); const r = document.later === i; i.remove(); return r + ':' + typeof document.later; })();
  named.collectionLive = T(() => { const c = document.dup; const i = document.createElement('img'); i.name = 'dup'; document.body.append(i); return c.length; });
  named.collectionCtor = T(() => document.dup.constructor.name);
  return {rects, createEvent: ce, named};
})()`;

(async () => {
  let serverHits = 0;
  const server = http.createServer((req, res) => {
    if (req.url.startsWith('/r302')) { res.writeHead(302, {'Content-Type': 'text/plain'}); res.end('no location'); return; }
    if (req.url.startsWith('/r303loc')) { res.writeHead(303, {'Location': '/target'}); res.end(); return; }
    if (req.url.startsWith('/r304')) { res.writeHead(304); res.end(); return; }
    if (req.url.startsWith('/target')) { res.writeHead(200, {'Content-Type': 'text/plain'}); res.end('target'); return; }
    serverHits++;
    res.writeHead(200, {'Content-Type': 'text/html'}); res.end(html);
  });
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const origin = `http://127.0.0.1:${server.address().port}`;
  let browser, newPage;
  if (kind === 'chromium') {
    browser = await require(dir).chromium.launch();
    const ctx = await browser.newContext();
    newPage = async () => { const p = await ctx.newPage(); return {goto: u => p.goto(u), eval: s => p.evaluate(s), close: () => p.close()}; };
  } else {
    browser = await require(resolve(dir)).createBrowser();
    newPage = async () => { const p = await browser.newPage(); return {goto: u => p.goto(u), eval: async s => JSON.parse(await p.evaluate(`(async () => JSON.stringify(await (${s})))()`)), close: () => p.close()}; };
  }
  const out = {};
  try {
    const p = await newPage();
    await p.goto(`${origin}/`);
    Object.assign(out, await p.eval(probe));
    out.redirect = await p.eval(`(async () => {
      const o = async (u, m) => { try { const r = await fetch(u, {redirect: m}); return r.type + ':' + r.status + ':' + r.redirected + ':' + (await r.text()).slice(0, 12); } catch (e) { return e.name; } };
      const x = u => new Promise(r => { const q = new XMLHttpRequest(); q.open('GET', u); q.onload = () => r(q.status + ':' + q.responseText.slice(0, 12)); q.onerror = () => r('error'); q.send(); });
      return {noLocError: await o('/r302', 'error'), noLocFollow: await o('/r302', 'follow'), noLocManual: await o('/r302', 'manual'), locFollow: await o('/r303loc', 'follow'), locManual: await o('/r303loc', 'manual'), locError: await o('/r303loc', 'error'), xhrNoLoc: await x('/r302'), xhrLoc: await x('/r303loc')};
    })()`);
    await p.close();
    out.hash = {};
    for (const [name, start, value] of [['clearExisting', '/p#abc', ''], ['setHashOnly', '/p#abc', '#'], ['emptyOnPlain', '/q', ''], ['hashOnPlain', '/q', '#'], ['withQuery', '/s?a=1#x', ''], ['newValue', '/t', 'y']]) {
      const q = await newPage();
      await q.goto(origin + start);
      const before = serverHits;
      out.hash[name] = await q.eval(`(async () => { window.__m = 1; let hc = 0, ps = 0, last = null; addEventListener('hashchange', e => { hc++; last = e.newURL.replace(location.origin, ''); }); addEventListener('popstate', () => ps++); location.hash = ${JSON.stringify(value)}; const sync = location.href.replace(location.origin, ''); await new Promise(r => setTimeout(r, 400)); return {sync, href: location.href.replace(location.origin, ''), hash: location.hash, marker: window.__m ?? null, hashchange: hc, popstate: ps, newURL: last, histLen: history.length}; })()`);
      out.hash[name].reload = serverHits - before;
      await q.close();
    }
  } finally { await browser.close(); server.close(); }
  console.log(JSON.stringify(out, null, 1));
})().catch(e => { console.error(e); process.exit(1); });
