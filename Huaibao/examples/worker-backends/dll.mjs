import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {startFixture, ready, waitMessages} from './fixture.mjs';

const require = createRequire(import.meta.url);
const {createBrowser} = require('../../../bindings/node');
const libraryPath = resolve(process.env.MOLI_EMBED_LIBRARY ?? 'target/quick-dev/huaibao.dll');
const fixture = await startFixture();
const browsers = [];

try {
  const browser = await createBrowser({libraryPath});
  browsers.push(browser);
  const native = await browser.newPage({workerBackends: {fileChecksum: 'native'}, autoAdvanceClock: true});
  await native.goto(fixture.url);
  await ready(native);
  const baseline = await browser.runtimeStats();
  const expression = `startWorkerSearch(${JSON.stringify(fixture.source)}, 2)`;
  await native.evaluate(expression);
  const nativeMessages = await waitMessages(native, 1);
  assert.equal(nativeMessages.events[0].worker, 0);
  assert.equal(await native.evaluate('(() => { const event = new MessageEvent("custom"); __workerSearch.workers[0].dispatchEvent(event); return event.isTrusted; })()'), false);
  const afterNative = await browser.runtimeStats();
  assert.equal(afterNative.registeredIsolates, baseline.registeredIsolates);
  await native.evaluate(`stopWorkerSearch(); startWorkerSearch(${JSON.stringify(fixture.source)}, 1)`);
  await delay(150);
  assert.deepEqual(await native.evaluate('__workerSearch.events'), []);
  const second = await createBrowser({libraryPath});
  browsers.push(second);
  const independent = await second.newPage({workerBackends: {fileChecksum: 'native'}});
  await independent.goto(fixture.url);
  await ready(independent);
  const completion = await independent.evaluate(`(async () => {
    ${expression};
    const worker = __workerSearch.workers[0];
    const message = new Promise((resolve, reject) => {
      worker.addEventListener('message', event => resolve(event.data), {once:true});
      worker.addEventListener('error', event => reject(new Error(event.message)), {once:true});
    });
    const advanced = await huaibao.clock.advance(10, {timeoutMs:1000});
    return {advanced:advanced.advancedMs, frozen:advanced.frozen, data:await message};
  })()`);
  assert.deepEqual(completion, {advanced:10, frozen:true, data:'prefix1003'});
  await waitMessages(independent, 1);
  await independent.huaibao.clock.resume();
  const longSource = fixture.source.replace('0, 32768,', '0, 9223372036854775807,').replace('c2cd675bd9babe964d348148c32a19a148eb5aad3596a05c487baab2fb817350', createHash('sha256').update('unmatched-target').digest('hex'));
  await independent.evaluate(`startWorkerSearch(${JSON.stringify(longSource)}, 1)`);
  await second.close();
  browsers.pop();
  await native.goto(fixture.url + '/new-document');
  await ready(native);
  await native.evaluate(expression);
  await waitMessages(native, 1);
  const delayedSource = fixture.source.replace('c2cd675bd9babe964d348148c32a19a148eb5aad3596a05c487baab2fb817350', createHash('sha256').update('prefix8fff').digest('hex'));
  await native.evaluate(`startWorkerSearch(${JSON.stringify(delayedSource)}, 1)`);
  assert.equal(await native.evaluate('new Promise(resolve => setTimeout(() => resolve(true), 1000))'), true);
  await waitMessages(native, 1, 'prefix8fff');
  await native.close();
  const js = await browser.newPage();
  await js.goto(fixture.url);
  await ready(js);
  const beforeJs = await browser.runtimeStats();
  await js.evaluate(expression);
  const jsMessages = await waitMessages(js, 2);
  const afterJs = await browser.runtimeStats();
  assert.equal(afterJs.registeredIsolates - beforeJs.registeredIsolates, 2);
  await js.close();
  for (const workerBackends of [null, {unknown: 'native'}, {fileChecksum: 'other'}]) await assert.rejects(browser.newPage({workerBackends}));
  console.log(JSON.stringify({native: nativeMessages, js: jsMessages, completionWhileFrozen: true, nativeAddedIsolates: afterNative.registeredIsolates - baseline.registeredIsolates, jsAddedIsolates: afterJs.registeredIsolates - beforeJs.registeredIsolates, isolateCounts: {nativeBefore: baseline.registeredIsolates, nativeAfter: afterNative.registeredIsolates, jsBefore: beforeJs.registeredIsolates, jsAfter: afterJs.registeredIsolates}, multipleEngines: true, otherEngineCloseIsolation: true, navigationReset: true, duplicateAfterCompletion: true, autoClock: true, invalidOptions: 3}));
} finally {
  await Promise.allSettled(browsers.map(browser => browser.close()));
  await fixture.close();
}
