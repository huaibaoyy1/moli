import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { setTimeout as wait } from 'node:timers/promises';
import sdk from '../../../bindings/node/index.js';

const rejectHome = process.argv.includes('--reject-home');
const server = createServer((request, response) => {
  if (request.url === '/start') return response.writeHead(302, { location: '/home' }).end();
  response.setHeader('Content-Type', 'text/html; charset=utf-8');
  response.setHeader('Set-Cookie', 'home=fixture; Path=/; HttpOnly; SameSite=Lax');
  response.end(`<!doctype html><p>${rejectHome ? 'STOP_HERE' : 'CONTINUE_HOME'}</p>`);
});
server.listen(0, '127.0.0.1');
await once(server, 'listening');
let browser, page;
try {
  browser = await sdk.createBrowser();
  page = await browser.newPage();
  const url = `http://127.0.0.1:${server.address().port}/start`;
  let received = false, allowed = false;
  const stop = page.huaibao.network.onResponse(response => {
    received = true;
    allowed = response.status === 200 && response.text.includes('CONTINUE_HOME');
    return false;
  }, { mainDocument: true });
  try { await page.goto(url); } finally { await stop(); }
  assert.equal(received, true);
  if (!allowed) {
    await page.close();
    console.log(JSON.stringify({ passed: rejectHome, closed: true }));
  } else {
    await page.evaluate("setTimeout(() => document.body.dataset.timer = 'done', 200); true");
    assert.deepEqual(await page.huaibao.pause(), { paused: true });
    await wait(400);
    const cookies = await page.huaibao.cookies({ domain: '127.0.0.1' });
    assert.ok(cookies.some(cookie => cookie.name === 'home' && cookie.httpOnly));
    assert.ok(!(await page.huaibao.dom()).includes('data-timer="done"'));
    assert.deepEqual(await page.huaibao.resume(), { paused: false });
    await wait(300);
    assert.ok((await page.huaibao.dom()).includes('data-timer="done"'));
    console.log(JSON.stringify({ passed: !rejectHome, received, cookieName: 'home', resumed: true }));
  }
} finally {
  try { await page?.close(); } finally {
    try { await browser?.close(); } finally { server.closeAllConnections(); await new Promise(resolve => server.close(resolve)); }
  }
}
