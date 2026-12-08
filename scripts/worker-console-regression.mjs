import assert from 'node:assert/strict';
import {setTimeout as delay} from 'node:timers/promises';
import {Cdp} from './quick-page.mjs';

const endpoint = process.env.MOLI_ENDPOINT ?? 'http://127.0.0.1:19335';
const meta = await fetch(new URL('/json/version', endpoint)).then(response => response.json());
assert.equal(new URL(meta.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
const cdp = await Cdp.connect(meta.webSocketDebuggerUrl, 15000);
const summaries = [];

/**
 * 核对单个 Worker 的实时/缓冲日志发布者。
 * @param {boolean} early 是否在脚本执行前启用 Runtime。
 * @returns {Promise<void>} 完整检查完成。
 * @throws {Error} 重复执行、重复事件、来源或对象句柄丢失时失败，finally 关闭 Context。
 */
async function check(early) {
  const logs = [];
  const consoleEntries = [];
  let child;
  let setupError;
  const {browserContextId} = await cdp.send('Target.createBrowserContext');
  const attached = async params => {
    if (params.targetInfo.type !== 'worker') return;
    child = params.sessionId;
    try {
      await cdp.send('Console.enable', {}, child);
      if (early) await cdp.send('Runtime.enable', {}, child);
      await cdp.send('Runtime.runIfWaitingForDebugger', {}, child);
    } catch (error) { setupError = error; }
  };
  const logged = (params, session) => { if (session === child) logs.push(params); };
  const legacy = (params, session) => { if (session === child) consoleEntries.push(params); };
  cdp.on('Target.attachedToTarget', attached);
  cdp.on('Runtime.consoleAPICalled', logged);
  cdp.on('Console.messageAdded', legacy);
  try {
    const {targetId} = await cdp.send('Target.createTarget', {browserContextId, url: 'about:blank'});
    const {sessionId} = await cdp.send('Target.attachToTarget', {targetId, flatten: true});
    await cdp.send('Runtime.enable', {}, sessionId);
    await cdp.send('Target.setAutoAttach', {autoAttach: true, waitForDebuggerOnStart: early, flatten: true}, sessionId);
    const source = 'console.log(456);console.log(123);console.log({tag:"inspectable"});postMessage(1)';
    await cdp.send('Runtime.evaluate', {expression: `globalThis.__workerRuns=[]; const b=new Blob([${JSON.stringify(source)}],{type:"application/javascript"});globalThis.__worker=new Worker(URL.createObjectURL(b));__worker.onmessage=e=>__workerRuns.push(e.data);`}, sessionId);
    for (let attempt = 0; attempt < 100; attempt += 1) {
      if (setupError) throw setupError;
      const result = await cdp.send('Runtime.evaluate', {expression: '__workerRuns.length', returnByValue: true}, sessionId);
      if (result.result.value === 1) break;
      await delay(30);
    }
    const runs = await cdp.send('Runtime.evaluate', {expression: '__workerRuns', returnByValue: true}, sessionId);
    assert.deepEqual(runs.result.value, [1]);
    assert(child);
    if (!early) {
      assert.equal(logs.length, 0);
      await cdp.send('Runtime.enable', {}, child);
    }
    await delay(150);
    assert.equal(logs.length, 3, JSON.stringify(logs));
    assert.deepEqual(logs.slice(0, 2).map(event => event.args[0].value), [456, 123]);
    assert(logs.every(event => event.stackTrace.callFrames[0].scriptId));
    const object = logs[2].args[0];
    assert(object.objectId);
    const properties = await cdp.send('Runtime.getProperties', {objectId: object.objectId, ownProperties: true}, child);
    assert.equal(properties.result.find(property => property.name === 'tag').value.value, 'inspectable');
    await cdp.send('Runtime.evaluate', {expression: 'console.log(456);console.log(123)'}, child);
    await delay(150);
    assert.equal(logs.length, 5);
    assert.deepEqual(logs.slice(3).map(event => event.args[0].value), [456, 123]);
    assert.equal(consoleEntries.length, 5);
    summaries.push({early, executions: runs.result.value.length, runtimeEvents: logs.length, consoleEvents: consoleEntries.length, realScriptIds: true, inspectableObject: true, intentionalRepeatedValues: true});
  } finally {
    cdp.off('Target.attachedToTarget', attached);
    cdp.off('Runtime.consoleAPICalled', logged);
    cdp.off('Console.messageAdded', legacy);
    await cdp.send('Target.disposeBrowserContext', {browserContextId});
  }
}

try { await check(true); await check(false); console.log(JSON.stringify(summaries)); }
finally { cdp.socket.close(); }
