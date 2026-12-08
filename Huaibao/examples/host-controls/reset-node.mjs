import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { once } from 'node:events';
import sdk from '../../../bindings/node/index.js';

let assetRequests = 0;
const server = createServer((request, response) => {
  if (request.url === '/asset.js') {
    assetRequests++;
    response.writeHead(200, { 'content-type': 'application/javascript' });
    return response.end('globalThis.assetRan = true;');
  }
  const rejected = request.url === '/reject';
  response.writeHead(200, { 'content-type': 'text/html; charset=utf-8', 'set-cookie': `${rejected ? 'rejected' : 'approved'}=fixture; Path=/; HttpOnly` });
  response.end(`<!doctype html><script src="/asset.js"></script><p>${rejected ? 'REJECT_PAGE' : 'ALLOW_PAGE'}</p>`);
});
server.listen(0, '127.0.0.1');
await once(server, 'listening');
const base = `http://127.0.0.1:${server.address().port}`;
const fingerprint = count => ({ name: `reset-example-${count}`, cap: 'shape', profile: { navigator: { hardwareConcurrency: count } } });
let browser, page;
try {
  browser = await sdk.createBrowser();
  page = await browser.newPage({ fingerprint: fingerprint(4) });
  const oldNetwork = page.huaibao.network;
  const reject = oldNetwork.onResponse(({ text }) => !text.includes('REJECT_PAGE'), { mode: 'beforeParse' });
  try { await assert.rejects(page.goto(`${base}/reject`, { referrerPolicy: 'no-referrer' }), /navigation rejected/); } finally { await reject(); }
  assert.equal(assetRequests, 0);
  assert.deepEqual(await page.huaibao.cookies(), []);

  await page.reset({ fingerprint: fingerprint(3) });
  await assert.rejects(oldNetwork.state(), /retired/);
  const allow = page.huaibao.network.onResponse(({ text }) => text.includes('ALLOW_PAGE'), { mode: 'beforeParse' });
  try { await page.goto(`${base}/allow`, { referrerPolicy: 'no-referrer' }); } finally { await allow(); }
  assert.equal(await page.evaluate('globalThis.assetRan'), true);
  assert.equal(assetRequests, 1);
  await page.reset();
  assert.deepEqual(await page.huaibao.cookies(), []);
  assert.equal(await page.evaluate('navigator.hardwareConcurrency'), 3);
  console.log(JSON.stringify({ passed: true, rejectedBeforeParsing: true, samePageReset: true, configurationInherited: true }));
} finally {
  try { await page?.close(); } finally {
    try { await browser?.close(); } finally { server.closeAllConnections(); await new Promise(resolve => server.close(resolve)); }
  }
}
