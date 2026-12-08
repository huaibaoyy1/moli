import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {setTimeout as delay} from 'node:timers/promises';
import {Cdp} from './quick-page.mjs';

const endpoint = process.env.MOLI_ENDPOINT ?? 'http://127.0.0.1:19335';
const meta = await fetch(new URL('/json/version', endpoint)).then(response => response.json());
const cdp = await Cdp.connect(meta.webSocketDebuggerUrl, 15000);
const {browserContextId} = await cdp.send('Target.createBrowserContext');
const target = createHash('sha256').update('prefix9d40').digest('hex');
const unsupported = `(function(){throw new Error('JS must not run')}).apply(null,[0,50000,255,"missing",2,1,"prefix",1.0,"${target}"]);`;
const valid = unsupported.replace('"missing"', '"000"');

try {
  await cdp.send('Emulation.setHuaibaoPageOptions', {browserContextId, workerBackends: {fileChecksum: 'native'}});
  const {targetId} = await cdp.send('Target.createTarget', {browserContextId, url: 'about:blank'});
  const {sessionId} = await cdp.send('Target.attachToTarget', {targetId, flatten: true});
  const evaluate = async expression => {
    const out = await cdp.send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true}, sessionId);
    assert.equal(out.exceptionDetails, undefined, JSON.stringify(out.exceptionDetails));
    return out.result.value;
  };
  const workers = async () => (await cdp.send('Target.getTargets')).targetInfos.filter(info => info.type === 'worker' && info.browserContextId === browserContextId);
  assert.equal((await workers()).length, 0);
  await evaluate(`globalThis.__discardEvents=[];globalThis.__discardErrors=[];globalThis.__discardWorkers=[];globalThis.__startDiscardProbe=source=>{const url=URL.createObjectURL(new Blob([source],{type:'application/javascript'}));const worker=new Worker(url);URL.revokeObjectURL(url);worker.onmessage=e=>__discardEvents.push(e.data);worker.onerror=e=>{__discardErrors.push(e.message);e.preventDefault()};__discardWorkers.push(worker);};__startDiscardProbe(${JSON.stringify(unsupported)});`);
  await delay(150);
  assert.deepEqual(await evaluate('__discardEvents'), []);
  assert.deepEqual(await evaluate('__discardErrors'), []);
  assert.equal((await workers()).length, 0);
  await evaluate(`__startDiscardProbe(${JSON.stringify(valid)})`);
  for (let attempt = 0; attempt < 100 && await evaluate('__discardEvents.length') === 0; attempt += 1) await delay(30);
  assert.deepEqual(await evaluate('__discardEvents'), ['prefix9d40']);
  assert.equal((await workers()).length, 1);
  await evaluate(`__startDiscardProbe(${JSON.stringify(valid)})`);
  await delay(150);
  assert.deepEqual(await evaluate('__discardEvents'), ['prefix9d40']);
  assert.deepEqual(await evaluate('__discardErrors'), []);
  assert.equal((await workers()).length, 1);
  await evaluate('__discardWorkers.forEach(worker=>worker.terminate())');
  console.log(JSON.stringify({unsupportedWidth: 'silent-discard', unsupportedWorkerTargets: 0, validWorkerTargets: 1, duplicateWorkerTargets: 1, messages: ['prefix9d40'], errors: [], discardedTargetDoesNotClaimSearch: true}));
} finally {
  await cdp.send('Target.disposeBrowserContext', {browserContextId});
  cdp.socket.close();
}
