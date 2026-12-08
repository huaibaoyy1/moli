import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { setTimeout as pause } from 'node:timers/promises';
import { Cdp } from './quick-page.mjs';

const baseline = process.argv.includes('--baseline');
const exe = process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : 'target/quick-dev/moli.exe';
const fixture = createServer((req, res) => {
  res.setHeader('content-type', 'text/html');
  res.end(req.url === '/frame' ? '<p id="child">frame</p>' : '<style>#top { color: red }</style><p id="top">main</p><iframe src="/frame"></iframe>');
});
const locator = createServer();
await Promise.all([fixture, locator].map(server => new Promise(done => server.listen(0, '127.0.0.1', done))));
const address = `http://127.0.0.1:${locator.address().port}`;
const url = `http://127.0.0.1:${fixture.address().port}/`;
await new Promise(done => locator.close(done));
const processHandle = spawn(exe, ['serve', '--host', '127.0.0.1', '--port', new URL(address).port, '--http-no-proxy', '*', '--log-level', 'warn'], { windowsHide: true, stdio: 'ignore' });
const exited = once(processHandle, 'exit');
let cdp, bidi;
try {
  let version;
  for (let attempt = 0; attempt < 100 && !version; attempt++) {
    version = await fetch(`${address}/json/version`, { signal: AbortSignal.timeout(250) }).then(res => res.json()).catch(() => null);
    if (!version) await pause(50);
  }
  assert.ok(version, 'Moli 未启动');
  cdp = await Cdp.connect(version.webSocketDebuggerUrl, 10000);
  const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
  const send = (method, params) => cdp.send(method, params, sessionId);
  const evaluate = async (expression, options = {}) => {
    const response = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true, ...options });
    assert.equal(response.exceptionDetails, undefined, JSON.stringify(response.exceptionDetails));
    return response.result;
  };
  await send('Page.enable');
  await send('DOM.enable');
  await send('Runtime.enable');
  const loaded = once(cdp, 'Page.loadEventFired', { signal: AbortSignal.timeout(10000) });
  await send('Page.navigate', { url });
  await loaded;
  const nativeKeys = '(o) => Reflect.ownKeys(o).filter(k => typeof k === "string" && /^__(?:moli|lm)/.test(k)).sort()';
  const names = ['__moliHostBidiWindowRemoteValue', '__moliHostResolveInternalNodeReference'];
  const pageKeys = (await evaluate(`(${nativeKeys})(window)`)).value;
  const frameKeys = (await evaluate(`(${nativeKeys})(frames[0])`)).value;
  const workerKeys = (await evaluate(`(async () => {
    const url = URL.createObjectURL(new Blob([${JSON.stringify(`onmessage=()=>postMessage((${nativeKeys})(self))`)}], {type:'application/javascript'}));
    const worker = new Worker(url);
    try { return await new Promise((resolve, reject) => {worker.onmessage = e => resolve(e.data); worker.onerror = reject; worker.postMessage(0);}); }
    finally {worker.terminate(); URL.revokeObjectURL(url);}
  })()`)).value;
  assert.deepEqual([pageKeys, frameKeys, workerKeys], [baseline ? names : [], baseline ? names : [], []]);
  const remoteWindow = async expression => {
    const row = await evaluate(expression, { returnByValue: false, serializationOptions: { serialization: 'deep', maxDepth: 0 } });
    return { className: row.className, subtype: row.subtype, deepType: row.deepSerializedValue?.type, hasObject: Boolean(row.objectId) };
  };
  const raw = { top: await remoteWindow('window'), frame: await remoteWindow('frames[0]') };

  const { frameTree } = await send('Page.getFrameTree');
  const { executionContextId } = await send('Page.createIsolatedWorld', { frameId: frameTree.frame.id, worldName: 'moli-native-test' });
  const isolatedKeys = (await evaluate(`(${nativeKeys})(window)`, { contextId: executionContextId })).value;
  assert.deepEqual(isolatedKeys, baseline ? names : []);
  const { root } = await send('DOM.getDocument');
  const { nodeId } = await send('DOM.querySelector', { nodeId: root.nodeId, selector: '#top' });
  const isolatedOwnNode = (await evaluate('document.querySelector("#top")', { contextId: executionContextId, returnByValue: false })).objectId;
  for (const context of [{}, { executionContextId }]) {
    const { object } = await send('DOM.resolveNode', { nodeId, objectGroup: 'window-test', ...context });
    assert.equal(object.subtype, 'node');
    assert.ok(object.objectId);
    const read = await send('Runtime.callFunctionOn', { objectId: object.objectId, functionDeclaration: 'function () { return this.id; }', returnByValue: true });
    assert.equal(read.result.value, 'top');
    if (context.executionContextId) {
      const identity = await send('Runtime.callFunctionOn', { objectId: object.objectId, arguments: [{ objectId: isolatedOwnNode }], functionDeclaration: 'function (expected) { return this === expected; }', returnByValue: true });
      assert.equal(identity.result.value, true);
    }
  }
  await send('Runtime.releaseObjectGroup', { objectGroup: 'window-test' });
  const styleAdded = once(cdp, 'CSS.styleSheetAdded', { signal: AbortSignal.timeout(10000) });
  await send('CSS.enable');
  const [style] = await styleAdded;
  await send('CSS.setStyleSheetText', { styleSheetId: style.header.styleSheetId, text: '#top { color: blue }' });
  assert.equal((await evaluate('document.querySelector("style").textContent')).value, '#top { color: blue }');

  bidi = await Cdp.connect(`${address.replace('http:', 'ws:')}/session`, 10000);
  await bidi.send('session.new', { capabilities: {} });
  const { context } = await bidi.send('browsingContext.create', { type: 'tab' });
  await bidi.send('browsingContext.navigate', { context, url, wait: 'complete' });
  const { contexts: [tree] } = await bidi.send('browsingContext.getTree', { root: context });
  const child = tree.children[0].context;
  const run = (expression, target = { context }, awaitPromise = false) => bidi.send('script.evaluate', { expression, target, awaitPromise });
  const topWindow = await run('window');
  const childWindow = await run('frames[0]');
  const childSelf = await run('window', { context: child });
  const calledWindow = await bidi.send('script.callFunction', { functionDeclaration: 'async () => window', target: { context }, awaitPromise: true });
  const fakeWindow = await run('({__moliBidiRemoteValue:true,type:"window",targetWindow:true})');
  assert.deepEqual([topWindow.result, childWindow.result, childSelf.result, calledWindow.result], [context, child, child, context].map(context => ({ type: 'window', value: { context } })));
  if (!baseline) assert.equal(fakeWindow.result.type, 'object');
  await bidi.send('session.end');
  console.log(JSON.stringify({ pageKeys, frameKeys, isolatedKeys, workerKeys, raw, cdp: { node: true, isolatedNode: true, styleEdit: true }, bidi: { top: topWindow.result.type, child: childWindow.result.type, childSelf: childSelf.result.type, awaitedCall: calledWindow.result.type, spoof: fakeWindow.result.type } }));
} finally {
  cdp?.socket.close();
  bidi?.socket.close();
  if (processHandle.exitCode === null) processHandle.kill();
  await Promise.all([exited, new Promise(done => fixture.close(done))]);
}
