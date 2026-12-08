import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {Cdp} from './quick-page.mjs';

const endpoint = process.env.MOLI_ENDPOINT ?? 'http://127.0.0.1:19335';
const meta = await fetch(new URL('/json/version', endpoint)).then(response => response.json());
assert.equal(new URL(meta.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
const cdp = await Cdp.connect(meta.webSocketDebuggerUrl, 15000);
const {browserContextId} = await cdp.send('Target.createBrowserContext');
const results = [];
const urls = ['about:blank', 'data:text/html,<html><body>scope</body></html>', 'http://webidl-scope.test/page', 'https://webidl-scope.test/page'];
const expression = `(async()=>{
  const before = typeof huaibao.webidl.webidlinstall;
  const sheet = new CSSStyleSheet();
  sheet.replaceSync('@counter-style scope { system: cyclic; symbols: "x"; }');
  const rule = sheet.cssRules[0];
  const getter = Object.getOwnPropertyDescriptor(CSSCounterStyleRule.prototype, 'suffix').get;
  const token = huaibao.webidl.webidlinstall(getter, function(){ return 'scope-override'; });
  const value = rule.suffix;
  const restored = huaibao.webidl.webidlrestore(token);
  const frame = document.createElement('iframe');
  document.body.appendChild(frame);
  await new Promise(resolve => setTimeout(resolve, 50));
  const child = typeof frame.contentWindow.huaibao?.webidl?.webidlinstall;
  const childFactory = typeof frame.contentWindow.huaibao?.webidl?.createFunction;
  let rejectsForeignCallback = false;
  try { huaibao.webidl.createFunction({name:'foreign'}, frame.contentWindow.Function.prototype); }
  catch (error) { rejectsForeignCallback = error instanceof TypeError; }
  frame.remove();
  return {url:location.href, install:before, restore:typeof huaibao.webidl.webidlrestore, value, restored, child, childFactory, rejectsForeignCallback};
})()`;

try {
  await cdp.send('Emulation.setHuaibaoPageOptions', {browserContextId, workerBackends: {fileChecksum: 'native'}});
  const {targetId} = await cdp.send('Target.createTarget', {browserContextId, url: 'about:blank'});
  const {sessionId} = await cdp.send('Target.attachToTarget', {targetId, flatten: true});
  await cdp.send('Network.setPageResourceOptions', {baseDir: resolve('.'), resources: {local: ['http', 'https'].map(scheme => ({url: `${scheme}://webidl-scope.test/*`, contentType: 'text/html', body: '<!doctype html><html><body>offline non-loopback scope</body></html>'}))}}, sessionId);
  for (const url of urls) {
    if (url !== 'about:blank') await cdp.send('Page.navigate', {url}, sessionId);
    for (let attempt = 0; attempt < 100; attempt += 1) {
      const out = await cdp.send('Runtime.evaluate', {expression: `location.href === ${JSON.stringify(url)} && document.readyState === "complete"`, returnByValue: true}, sessionId);
      if (out.result?.value) break;
      await delay(30);
    }
    const out = await cdp.send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true}, sessionId);
    assert.equal(out.exceptionDetails, undefined, JSON.stringify(out.exceptionDetails));
    const result = out.result.value;
    assert.equal(result.url, url);
    assert.equal(result.install, 'function');
    assert.equal(result.restore, 'function');
    assert.equal(result.value, 'scope-override');
    assert.equal(result.restored, true);
    assert.equal(result.child, 'function');
    assert.equal(result.childFactory, 'function');
    assert.equal(result.rejectsForeignCallback, true);
    results.push(result);
  }
  const source = `(function(){throw new Error('unexpected JS calculation')}).apply(null,[0,50000,255,"000",2,1,"prefix",1.0,"${createHash('sha256').update('prefix9d40').digest('hex')}"]);`;
  const searched = await cdp.send('Runtime.evaluate', {expression: `new Promise((resolve,reject)=>{const url=URL.createObjectURL(new Blob([${JSON.stringify(source)}],{type:'application/javascript'}));const worker=new Worker(url);const timer=setTimeout(()=>{worker.terminate();URL.revokeObjectURL(url);reject(new Error('search timeout'));},5000);worker.onmessage=event=>{clearTimeout(timer);worker.terminate();URL.revokeObjectURL(url);resolve(event.data);};worker.onerror=event=>{clearTimeout(timer);worker.terminate();URL.revokeObjectURL(url);reject(new Error(event.message));};})`, awaitPromise: true, returnByValue: true}, sessionId);
  assert.equal(searched.exceptionDetails, undefined, JSON.stringify(searched.exceptionDetails));
  assert.equal(searched.result.value, 'prefix9d40');
  results.push({width: '000', floor: 32768, scriptEnd: 50000, found: 40000, candidate: searched.result.value});
  console.log(JSON.stringify(results));
} finally {
  await cdp.send('Target.disposeBrowserContext', {browserContextId});
  cdp.socket.close();
}
