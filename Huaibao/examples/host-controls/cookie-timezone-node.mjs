import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { readFile } from 'node:fs/promises';
import sdk from '../../../bindings/node/index.js';

const seen = new Map();
const zoneExpression = `(() => {
  const winter = new Date('2024-01-15T12:00:00Z');
  const summer = new Date('2024-07-15T12:00:00Z');
  return [Intl.DateTimeFormat().resolvedOptions().timeZone, winter.getTimezoneOffset(), summer.getTimezoneOffset(), new Date(2024, 0, 15).toISOString(), Intl.DateTimeFormat('en-US', {timeZone:'UTC'}).resolvedOptions().timeZone];
})()`;

const server = createServer((req, res) => {
  seen.set(req.url, req.headers.cookie ?? '');
  if (req.url === '/worker.js') {
    res.setHeader('Content-Type', 'application/javascript');
    return res.end(`postMessage(${zoneExpression});`);
  }
  res.setHeader('Content-Type', 'text/html');
  res.end(req.url === '/child' ? '<!doctype html><p>child</p>' : '<!doctype html><iframe src="/child"></iframe>');
});
server.listen(0, '127.0.0.1');
await once(server, 'listening');
const base = `http://127.0.0.1:${server.address().port}`;
const urls = name => `${base}/${name}`;
const newYork = ['America/New_York', 300, 240, '2024-01-15T05:00:00.000Z', 'UTC'];
const tokyo = ['Asia/Tokyo', -540, -540, '2024-01-14T15:00:00.000Z', 'UTC'];
const berlin = ['Europe/Berlin', -60, -120, '2024-01-14T23:00:00.000Z', 'UTC'];
let a, b, baseline, browser, peer;
try {
  browser = await sdk.createBrowser();
  peer = await sdk.createBrowser();
  baseline = await browser.newPage();
  const system = await baseline.evaluate(zoneExpression);
  [a, b] = await Promise.all([browser.newPage({ timeZone: 'America/New_York' }), peer.newPage({ country: 'JP' })]);
  await assert.rejects(browser.newPage({ timeZone: 'Invalid/NoSuchZone' }), /invalid Page timeZone/i);
  assert.equal(await a.huaibao.setCookie('a=1; b=2=3'), 2);
  assert.deepEqual(await a.huaibao.cookies(), []);
  await Promise.all([a.goto(urls('first-a')), b.goto(urls('first-b'))]);
  assert.deepEqual(seen.get('/first-a').split('; ').sort(), ['a=1', 'b=2=3']);
  assert.equal(seen.get('/first-b'), '');
  assert.equal((await a.huaibao.cookies()).length, 2);
  await assert.rejects(a.huaibao.setCookie('a=changed; invalid'), /name=value/);
  assert.equal((await a.huaibao.cookies()).find(row => row.name === 'a').value, '1');
  assert.equal(await a.huaibao.setCookie('a=4; c=5'), 2);
  await a.goto(urls('next-a'));
  assert.deepEqual(seen.get('/next-a').split('; ').sort(), ['a=4', 'b=2=3', 'c=5']);
  await a.goto(`${base.replace('127.0.0.1', 'localhost')}/other-host`);
  assert.equal(seen.get('/other-host'), '');
  await a.goto(urls('read-time'));
  const worker = `new Promise((yes, no) => { const worker = new Worker('/worker.js'); worker.onmessage = event => { worker.terminate(); yes(event.data); }; worker.onerror = no; })`;
  assert.deepEqual(await Promise.all([a.evaluate(zoneExpression), b.evaluate(zoneExpression)]), [newYork, tokyo]);
  assert.deepEqual(await a.evaluate(`frames[0].eval(${JSON.stringify(zoneExpression)})`), newYork);
  assert.deepEqual(await Promise.all([a.evaluate(worker), b.evaluate(worker)]), [newYork, tokyo]);
  assert.deepEqual(await baseline.evaluate(zoneExpression), system);
  const reorder = await readFile(new URL('../webidl-debug/reorder.js', import.meta.url), 'utf8');
  assert.equal((await a.evaluate(reorder)).passed, true);
  await assert.rejects(a.reset({ timeZone: 'Invalid/NoSuchZone' }), /invalid Page timeZone/i);
  assert.deepEqual(await a.evaluate(zoneExpression), newYork);
  await a.reset({ timeZone: 'Europe/Berlin' });
  assert.deepEqual(await a.evaluate(zoneExpression), berlin);
  await a.reset();
  assert.deepEqual(await a.evaluate(zoneExpression), berlin);
  assert.deepEqual(await b.evaluate(zoneExpression), tokyo);
  assert.deepEqual(await a.huaibao.cookies(), []);
  console.log(JSON.stringify({ passed: true, firstRequestCookie: true, sameHostUpdates: true, hostIsolation: true, malformedBatchAtomic: true, pageTimezone: true, iframeTimezone: true, workerTimezone: true, otherPageUnaffected: true, invalidResetPreservesPage: true, resetTimezone: true, cookieReset: true, webidlCrossRealm: true }));
} finally {
  try {
    await Promise.allSettled([a?.close(), b?.close(), baseline?.close()]);
    await Promise.allSettled([browser?.close(), peer?.close()]);
  } finally { server.closeAllConnections(); await new Promise(done => server.close(done)); }
}
