/** Chromium/Moli 上 document 命名属性的边界：与自有属性/unforgeable/expando 的优先级、Symbol、空名。用法：node named-edge.cjs <chromium|moli> <目录> */
const {resolve} = require('node:path');
const http = require('node:http');
const [kind, dir] = process.argv.slice(2);
const src = `(() => {
  const add = (tag, name) => { const e = document.createElement(tag); e.setAttribute('name', name); document.body.append(e); return e; };
  const out = {};
  document.expandoFirst = 'own';
  add('form', 'expandoFirst');
  out.expandoBeforeElement = typeof document.expandoFirst;
  add('form', 'location'); out.location = Object.prototype.toString.call(document.location);
  add('form', 'cookie'); out.cookie = typeof document.cookie;
  add('img', 'body'); out.body = Object.prototype.toString.call(document.body);
  add('form', 'toString'); out.toStringShadow = typeof document.toString;
  add('form', ''); out.emptyName = typeof document[''];
  const keys = Object.keys(document); out.keysHasLocationForm = keys.filter(k => k === 'location').length; out.keysHead = keys.slice(0, 8);
  out.forIn = (() => { const r = []; for (const k in document) if (['cookie', 'body', 'expandoFirst'].includes(k)) r.push(k); return r; })();
  out.hasOwnBody = Object.prototype.hasOwnProperty.call(document, 'body');
  out.defineOverNamed = (() => { try { Object.defineProperty(document, 'cookie', {value: 1, configurable: true}); return typeof document.cookie; } catch (e) { return e.name; } })();
  out.deleteNamed = (() => { 'use strict'; try { return String(delete document.body); } catch (e) { return e.name; } })();
  const nd = new Document(); const f = nd.createElementNS('http://www.w3.org/1999/xhtml', 'form'); f.setAttribute('name', 'x1'); nd.appendChild(f); out.newDocumentNamed = typeof nd.x1;
  const hd = document.implementation.createHTMLDocument(''); const g = hd.createElement('form'); g.name = 'x2'; hd.body.append(g); out.createdHtmlDocNamed = typeof hd.x2;
  const ifr = document.createElement('iframe'); document.body.append(ifr); ifr.contentDocument.body.innerHTML = '<form name=inner></form>'; out.iframeDocNamed = typeof ifr.contentDocument.inner;
  return out;
})()`;
(async () => {
  const server = http.createServer((q, res) => { res.writeHead(200, {'Content-Type': 'text/html'}); res.end('<!doctype html><body></body>'); });
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const url = `http://127.0.0.1:${server.address().port}/`;
  let r;
  if (kind === 'chromium') {
    const b = await require(dir).chromium.launch(); const p = await b.newPage(); await p.goto(url);
    r = await p.evaluate(src); await b.close();
  } else {
    const b = await require(resolve(dir)).createBrowser(); const p = await b.newPage(); await p.goto(url);
    r = JSON.parse(await p.evaluate(`JSON.stringify(${src})`)); await b.close();
  }
  server.close();
  console.log(JSON.stringify(r));
})().catch(e => { console.error(e); process.exit(1); });
