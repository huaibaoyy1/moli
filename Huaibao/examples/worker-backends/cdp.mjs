import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {setTimeout as delay} from 'node:timers/promises';
import {Cdp} from '../../../scripts/quick-page.mjs';
import {startFixture, ready, waitMessages} from './fixture.mjs';

const endpoint = process.env.MOLI_ENDPOINT ?? 'http://127.0.0.1:9333';
const info = await fetch(new URL('/json/version', endpoint), {signal: AbortSignal.timeout(5000)}).then(response => response.json());
assert.equal(new URL(info.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
const cdp = await Cdp.connect(info.webSocketDebuggerUrl, 15000);
const fixture = await startFixture();
const pages = new Set();

/**
 * 在创建目标前设置独立 Page 后端。
 * @param {object} options 当前 PageOptions。
 * @returns {Promise<object>} 页面适配器。
 * @throws {Error} 配置或创建失败时清理自建 Context。
 */
async function newPage(options = {}) {
  const {browserContextId} = await cdp.send('Target.createBrowserContext');
  const page = {browserContextId, close: () => cdp.send('Target.disposeBrowserContext', {browserContextId})};
  pages.add(page);
  try {
    await cdp.send('Emulation.setHuaibaoPageOptions', {browserContextId, ...options});
    const {targetId} = await cdp.send('Target.createTarget', {browserContextId, url: 'about:blank'});
    const {sessionId} = await cdp.send('Target.attachToTarget', {targetId, flatten: true});
    page.evaluate = async expression => {
      const result = await cdp.send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true}, sessionId);
      assert.equal(result.exceptionDetails, undefined, JSON.stringify(result.exceptionDetails));
      return result.result.value;
    };
    page.goto = async url => { await cdp.send('Page.navigate', {url}, sessionId); await ready(page); };
    await page.goto(fixture.url);
    return page;
  } catch (error) { pages.delete(page); await page.close(); throw error; }
}

try {
  const js = await newPage();
  const native = await newPage({workerBackends: {fileChecksum: 'native'}});
  assert.equal(await native.evaluate('new MessageEvent("message").isTrusted'), false);
  const expression = `startWorkerSearch(${JSON.stringify(fixture.source)}, 2)`;
  await js.evaluate(expression);
  const jsMessages = await waitMessages(js, 2);
  await native.evaluate('Object.defineProperty(Object.prototype, "id", {get() { throw new Error("unexpected public task getter"); }, set() { throw new Error("unexpected public task setter"); }, configurable: true})');
  const advanced = await native.evaluate(`(async () => {
    ${expression};
    return huaibao.clock.advance(10, { timeoutMs: 1000 });
  })()`);
  assert.equal(advanced.advancedMs, 10);
  assert.equal(advanced.frozen, true);
  const nativeMessages = await waitMessages(native, 1);
  await native.evaluate('huaibao.clock.resume()');
  await native.evaluate('delete Object.prototype.id');
  assert.equal(nativeMessages.events[0].worker, 0);
  assert.equal(await native.evaluate('(() => { const event = new MessageEvent("custom"); __workerSearch.workers[0].dispatchEvent(event); return event.isTrusted; })()'), false);
  const different = fixture.source.replace('c2cd675bd9babe964d348148c32a19a148eb5aad3596a05c487baab2fb817350', createHash('sha256').update('prefix1004').digest('hex'));
  await native.evaluate(`startWorkerSearch(${JSON.stringify(different)}, 2)`);
  await waitMessages(native, 1, 'prefix1004');
  await native.evaluate(`stopWorkerSearch(); startWorkerSearch(${JSON.stringify(fixture.source)}, 1)`);
  await delay(150);
  assert.deepEqual(await native.evaluate('__workerSearch.events'), []);
  await native.goto(fixture.url + '/next');
  await native.evaluate(expression);
  await waitMessages(native, 1);
  const other = await newPage({workerBackends: {fileChecksum: 'native'}});
  await other.evaluate(expression);
  await waitMessages(other, 1);
  await native.goto(fixture.url + '/network');
  await native.evaluate(`startWorkerSearch('', 2, ${JSON.stringify(fixture.url + '/file-checksum-worker.js')})`);
  await waitMessages(native, 1);
  await native.goto(fixture.url + '/data-url');
  await native.evaluate(`startWorkerSearch('', 2, ${JSON.stringify('data:application/javascript,' + encodeURIComponent(fixture.source))})`);
  await waitMessages(native, 1);
  await native.goto(fixture.url + '/cancel');
  await native.evaluate(`startWorkerSearch(${JSON.stringify(fixture.source)}, 1); stopWorkerSearch()`);
  await delay(150);
  assert.deepEqual(await native.evaluate('__workerSearch.events'), []);
  await native.goto(fixture.url + '/invalid-script');
  await native.evaluate(`startWorkerSearch(${JSON.stringify(fixture.source.replace('"000"', '"bad"'))}, 1)`);
  await delay(150);
  assert.deepEqual(await native.evaluate('__workerSearch.errors'), []);
  assert.deepEqual(await native.evaluate('__workerSearch.events'), []);
  await native.evaluate(expression);
  await waitMessages(native, 1);
  await native.goto(fixture.url + '/ordinary');
  await native.evaluate('startWorkerSearch("postMessage(\\"ordinary\\")", 1)');
  for (let attempt = 0; attempt < 100 && await native.evaluate('__workerSearch.events.length') === 0; attempt += 1) await delay(30);
  assert.equal(await native.evaluate('__workerSearch.events[0].data'), 'ordinary');
  const active = await newPage({workerBackends: {fileChecksum: 'native'}});
  const longSource = fixture.source.replace('0, 32768,', '0, 9223372036854775807,').replace('c2cd675bd9babe964d348148c32a19a148eb5aad3596a05c487baab2fb817350', createHash('sha256').update('unmatched-target').digest('hex'));
  await active.evaluate(`startWorkerSearch(${JSON.stringify(longSource)}, 1)`);
  await active.goto(fixture.url + '/retire-active-search');
  await active.evaluate(expression);
  await waitMessages(active, 1);
  await active.goto(fixture.url + '/close-active-search');
  await active.evaluate(`startWorkerSearch(${JSON.stringify(longSource)}, 1)`);
  await active.close();
  pages.delete(active);
  const autoClock = await newPage({workerBackends: {fileChecksum: 'native'}, autoAdvanceClock: true});
  const delayedSource = fixture.source.replace('c2cd675bd9babe964d348148c32a19a148eb5aad3596a05c487baab2fb817350', createHash('sha256').update('prefix8fff').digest('hex'));
  await autoClock.evaluate(`startWorkerSearch(${JSON.stringify(delayedSource)}, 1)`);
  assert.equal(await autoClock.evaluate('new Promise(resolve => setTimeout(() => resolve(true), 1000))'), true);
  await waitMessages(autoClock, 1, 'prefix8fff');
  for (const workerBackends of [null, {unknown: 'native'}, {fileChecksum: 'other'}]) await assert.rejects(newPage({workerBackends}));
  console.log(JSON.stringify({js: jsMessages, native: nativeMessages, clockAdvance: advanced, distinctTargets: true, duplicateAfterCompletion: true, navigationReset: true, activeNavigationCancellation: true, activeCloseCancellation: true, isolatedPages: true, networkSource: true, dataUrl: true, termination: true, unsupportedWidthDiscarded: true, ordinaryWorker: true, autoClock: true, invalidOptions: 3}));
} finally {
  await Promise.allSettled([...pages].map(page => page.close()));
  cdp.socket.close();
  await fixture.close();
}
