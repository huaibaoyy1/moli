import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { createHash } from 'node:crypto';
const require = createRequire(import.meta.url), { createBrowser } = require('../bindings/node');
const output = resolve('doc/evidence/PAGE_INIT_VALIDATION_20261020.json');
const source = `(()=>{globalThis.initCount=(globalThis.initCount||0)+1;Math.random=()=>0.125;Object.defineProperty(globalThis,'atobb0',{value:atob,enumerable:false,configurable:true,writable:true});})();`;
const snapshot = `({count:globalThis.initCount,random:Math.random(),native:typeof atobb0==='function'&&Function.prototype.toString.call(atobb0).includes('[native code]'),same:globalThis.atobb0===atob})`;
const html = `<!doctype html><script>window.firstInit=${snapshot};</script><script defer src="/defer.js"></script><script type="module" src="/module.js"></script><body><pre id="result">fixture</pre>`;
const oracle = `<!doctype html><body><pre id="result"></pre><script>(()=>{const f=document.createElement('iframe');document.body.appendChild(f);const w=f.contentWindow;Object.defineProperty(w,'atobb0',{value:w.atob,enumerable:false,configurable:true,writable:true});const data={at:new Date().toISOString(),ua:navigator.userAgent,realm:'main and ordinary about:blank iframe',mathKeys:Object.getOwnPropertyNames(Math),alias:{same:w.atobb0===w.atob,parentDifferent:w.atob!==atob,native:Function.prototype.toString.call(w.atobb0),name:w.atobb0.name,length:w.atobb0.length,decoded:w.atobb0('QQ==')}};f.remove();document.querySelector('#result').textContent=JSON.stringify(data);})();</script>`;
const server = createServer((request, response) => {
  const route = request.url.split('?')[0], scripts = {'/defer.js': `window.deferredInit=${snapshot};`, '/module.js': `window.moduleInit=${snapshot};`, '/worker': "postMessage({init:typeof initCount,random:Math.random()});"};
  response.setHeader('content-type', Object.hasOwn(scripts, route) ? 'application/javascript' : 'text/html');
  response.end(scripts[route] ?? (route === '/oracle' ? oracle : html + (route === '/cross' ? "<script>parent.postMessage({kind:'init-cross',value:firstInit},'*');</script>" : '')));
});
server.listen(0, '127.0.0.1'); await once(server, 'listening');
const url = `http://127.0.0.1:${server.address().port}`;
if (process.argv.includes('--oracle-server')) { console.log(JSON.stringify({ url: url + '/oracle' })); await new Promise(done => process.once('SIGINT', done)); await new Promise(done => server.close(done)); }
else {
  const library = resolve(process.env.MOLI_EMBED_LIBRARY ?? 'target/quick-dev/huaibao.dll');
  const result = { at: new Date().toISOString(), role: 'Moli SUT; Codex oracle recorded separately', library, sha256: createHash('sha256').update(await readFile(library)).digest('hex'), source, cases: [], complete: false };
  const browser = await createBrowser({libraryPath: library});
  try {
    const page = await browser.newPage({canvasBackend: 'original'});
    try { await exercise('DLL', page.addInitScript.bind(page), page.evaluate.bind(page), page.goto.bind(page)); } finally { await page.close(); }
    const empty = await browser.newPage();
    try { assert.equal(await empty.evaluate("typeof initCount"), 'undefined'); result.cases.push('Page isolation'); } finally { await empty.close(); }
    const errors = await browser.newPage();
    try {
      await assert.rejects(errors.addInitScript(42), /source string/);
      await assert.rejects(errors.addInitScript('broken ???'), /compile|Syntax|Unexpected/);
      await assert.rejects(errors.addInitScript("globalThis.partial=1;throw Error('init failed');"), /init failed/);
      assert.equal(await errors.evaluate('partial'), 1);
      await errors.goto(url); assert.equal(await errors.evaluate('typeof partial'), 'undefined');
      await errors.addInitScript("if(self!==top)throw Error('child expected failure');");
      await errors.addInitScript('globalThis.afterError=true;');
      assert.equal(await errors.evaluate("(()=>{const f=document.createElement('iframe');document.body.appendChild(f);const v=f.contentWindow.afterError;f.remove();return v;})()"), true);
      result.cases.push('DLL invalid/throw rollback, partial side effect and child exception continuation');
    } finally { await errors.close(); }
    const closed = await browser.newPage(); await closed.close(); await assert.rejects(closed.addInitScript(source), /closed/); result.cases.push('closed Page rejects');
    const reentrant = await browser.newPage();
    try {
      await reentrant.addInitScript(source);
      await reentrant.addInitScript("if(self!==top&&parent===top){const f=document.createElement('iframe');document.body.appendChild(f);globalThis.nestedDuringInit=f.contentWindow.initCount;f.remove();}");
      assert.equal(await reentrant.evaluate("(()=>{const f=document.createElement('iframe');document.body.appendChild(f);const value=f.contentWindow.nestedDuringInit;f.remove();return value;})()"), 1);
      result.cases.push('DLL init creates nested iframe reentrantly');
    } finally { await reentrant.close(); }
    const retired = await browser.newPage();
    try {
      await retired.addInitScript("if(self!==top){parent.retiredBeforeNext=(parent.retiredBeforeNext||0)+1;frameElement.remove();}");
      await retired.addInitScript("if(self!==top)parent.retiredSecond=true;");
      const observed = await retired.evaluate("(()=>{const f=document.createElement('iframe');document.body.appendChild(f);const w=f.contentWindow;return {connected:f.isConnected,windowNull:w===null,first:globalThis.retiredBeforeNext,second:globalThis.retiredSecond===true}})()");
      assert.deepEqual(observed,{connected:false,windowNull:true,first:1,second:false}); result.cases.push('DLL retired child owner does not run later preloads');
    } finally { await retired.close(); }
    if (process.env.MOLI_ENDPOINT) {
      const version = await (await fetch(new URL('/json/version', process.env.MOLI_ENDPOINT))).json(); assert.equal(new URL(version.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
      const { Cdp } = await import('./quick-page.mjs'), cdp = await Cdp.connect(version.webSocketDebuggerUrl, 10000);
      try {
        const page = await require('../starbucks/moli-page.cjs').createConfiguredPage(cdp, {canvasBackend: 'original'});
        try {
          const evaluate = async expression => { const r = await page.send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true}); if (r.exceptionDetails) throw Error(JSON.stringify(r.exceptionDetails)); return r.result.value; };
          const goto = async target => { await page.send('Page.navigate', {url: target}); for (let i = 0; i < 80; i++) { if (await evaluate("document.readyState==='complete'&&typeof firstInit==='object'")) return; await new Promise(done => setTimeout(done, 25)); } throw Error('CDP fixture navigation timeout'); };
          await exercise('CDP', page.addInitScript, evaluate, goto);
          await assert.rejects(page.addInitScript(42), /source string/);
          await assert.rejects(page.addInitScript("globalThis.cdpPartial=1;throw Error('cdp init failed');"), /cdp init failed/);
          assert.equal(await evaluate('cdpPartial'), 1); await goto(url + '/?error-cleanup'); assert.equal(await evaluate('typeof cdpPartial'), 'undefined');
          result.cases.push('CDP invalid/throw cleanup and current partial side effect');
        } finally { await page.close(); }
      } finally { cdp.socket.close(); }
    }
    result.complete = true;
  } catch (error) { result.error = error.stack; process.exitCode = 1; }
  finally {
    await browser.close(); await new Promise(done => server.close(done));
    try { const old = JSON.parse(await readFile(output,'utf8')); result.attempts = [...(old.attempts ?? []), ...(!old.complete ? [{at:old.at,cases:old.cases,error:old.error,note:'retirement fixture originally read isConnected before first contentWindow access triggered initialization; corrected to capture Window first'}] : [])]; } catch (error) { if (error.code !== 'ENOENT') throw error; }
    await writeFile(output, JSON.stringify(result, null, 2) + '\n');
  }
  console.log(JSON.stringify({output, complete: result.complete, cases: result.cases, error: result.error}));

  /** 验证同一公开入口的生命周期；参数为入口名及三个宿主函数，返回空Promise，任一断言/超时失败拒绝；每个iframe夹具使用唯一回调且清理自己的节点。 */
  async function exercise(name, addInitScript, evaluate, goto) {
    await addInitScript(source); check(await evaluate(snapshot));
    for (let i = 0; i < 2; i++) { await goto(url + '/?round=' + i); check(await evaluate('firstInit')); check(await evaluate('deferredInit')); check(await evaluate('moduleInit')); }
    const nested = await evaluate(`(()=>{const a=document.createElement('iframe');document.body.appendChild(a);const b=a.contentDocument.createElement('iframe');a.contentDocument.body.appendChild(b);const rows=[a.contentWindow,b.contentWindow].map(w=>({count:w.initCount,random:w.Math.random(),native:Function.prototype.toString.call(w.atobb0).includes('[native code]'),same:w.atobb0===w.atob}));a.remove();return rows;})()`);
    nested.forEach(check);
    const frames = await evaluate(`new Promise((resolve,reject)=>{const rows=[],frames=[],key='initFrame'+Date.now();window[key]=w=>{rows.push({count:w.initCount,random:w.Math.random(),native:Function.prototype.toString.call(w.atobb0).includes('[native code]'),same:w.atobb0===w.atob});if(rows.length===2){clearTimeout(timer);delete window[key];frames.forEach(f=>f.remove());resolve(rows);}};const timer=setTimeout(()=>{delete window[key];frames.forEach(f=>f.remove());reject(Error('frame callback timeout '+JSON.stringify(rows)))},3000);const a=document.createElement('iframe');a.srcdoc='<script>parent["'+key+'"](window)<'+ '/script>';frames.push(a);document.body.appendChild(a);const b=document.createElement('iframe');const inner="javascript:(window.parent.parent['"+key+"'](window),'')";b.src='javascript:'+JSON.stringify('<iframe src="'+inner+'"></iframe>');frames.push(b);document.body.appendChild(b);})`);
    frames.forEach(check);
    const childHttp = await evaluate(`new Promise((resolve,reject)=>{const f=document.createElement('iframe');f.onload=()=>{const r=f.contentWindow.firstInit;f.remove();resolve(r);};f.src=${JSON.stringify(url + '/child')};document.body.appendChild(f);setTimeout(()=>{f.remove();reject(Error('HTTP iframe timeout'))},3000);})`); check(childHttp);
    const crossOrigin = url.replace('127.0.0.1', 'localhost');
    for (const sandbox of [false, true]) {
      const observed = await evaluate(`new Promise((resolve,reject)=>{const f=document.createElement('iframe');${sandbox ? "f.setAttribute('sandbox','allow-scripts');" : ''}const listener=e=>{if(e.data?.kind!=='init-cross'||e.source!==f.contentWindow)return;clearTimeout(timer);removeEventListener('message',listener);f.remove();resolve(e.data.value);};addEventListener('message',listener);const timer=setTimeout(()=>{removeEventListener('message',listener);f.remove();reject(Error('cross-origin init timeout'))},4000);f.src=${JSON.stringify(crossOrigin + '/cross')};document.body.appendChild(f);})`); check(observed);
    }
    const worker = await evaluate(`new Promise((resolve,reject)=>{const worker=new Worker(${JSON.stringify(url + '/worker')});worker.onmessage=e=>{worker.terminate();resolve(e.data)};worker.onerror=e=>{worker.terminate();reject(Error(e.message))}})`); assert.equal(worker.init, 'undefined');
    const orderSource = "(globalThis.initOrder??=[]).push('a');Promise.resolve().then(()=>initOrder.push('micro'));";
    await addInitScript(orderSource); await addInitScript("initOrder.push('b');");
    const order = await evaluate("(()=>{const f=document.createElement('iframe');document.body.appendChild(f);const result=Array.from(f.contentWindow.initOrder);f.remove();return result;})()"); assert.deepEqual(order, ['a','b']);
    result.cases.push(name + ': current/main inline/defer/module/reload/nested immediate/srcdoc/JSURL/HTTP/cross-origin/sandbox/Worker exclusion/preload order');
  }
}

/** 核对完整观测而非只看一个标志；参数为Realm快照，无返回值，断言失败抛错；每个新Realm只执行一次，别名必须是自身atob。 */
function check(value) { assert.deepEqual(value, {count: 1, random: 0.125, native: true, same: true}); }
