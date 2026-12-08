import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { setTimeout as sleep } from 'node:timers/promises';
import sdk from '../../../bindings/node/index.js';

let requests = 0;
const server = createServer(async (request, response) => {
  if (request.url !== '/slow') { response.writeHead(404).end(); return; }
  requests++;
  await sleep(800);
  response.writeHead(200, { 'content-type': 'text/html' }).end('<!doctype html><p>late</p>');
});
server.listen(0, '127.0.0.1');
await once(server, 'listening');
let browser, page, stop;
try {
  browser = await sdk.createBrowser();
  page = await browser.newPage({ network: { timeoutMs: 5000, maxRetries: 0, rules: [{ urlPattern: '/slow$', timeoutMs: 200, maxRetries: 1 }] } });
  let notify, reject;
  const handled = new Promise((resolve, fail) => { notify = resolve; reject = fail; });
  stop = page.huaibao.network.onRequestFailed(async event => {
    try {
      assert.equal(event.resourceType, 'document');
      assert.equal(event.attempts, 2);
      assert.equal(event.reason, 'timeout');
      await page.close();
      notify(event);
    } catch (error) { reject(error); }
  });
  await assert.rejects(page.goto(`http://127.0.0.1:${server.address().port}/slow`));
  await Promise.race([handled, sleep(3000, undefined, { ref: false }).then(() => { throw Error('missing final failure'); })]);
  assert.equal(requests, 2);
  console.log(JSON.stringify({ passed: true, requests, closedFromFailureHandler: true }));
} finally {
  try { await stop?.(); await page?.close(); } finally {
    try { await browser?.close(); } finally { server.closeAllConnections(); await new Promise(done => server.close(done)); }
  }
}
