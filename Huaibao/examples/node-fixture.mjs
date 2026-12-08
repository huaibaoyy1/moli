import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {createRequire} from 'node:module';

const require = createRequire(import.meta.url);
const {createBrowser} = require('../../bindings/node');
const server = createServer(async (request, response) => {
  const parts = [];
  for await (const part of request) parts.push(part);
  if (request.url.startsWith('/api/echo')) {
    response.setHeader('content-type', 'application/json');
    response.end(JSON.stringify({method:request.method,url:request.url,body:Buffer.concat(parts).toString('utf8'),cookie:request.headers.cookie ?? ''}));
  } else if (request.url.startsWith('/api/slow')) {
    setTimeout(() => response.end('slow response'), 50);
  } else {
    response.setHeader('content-type', 'text/html');
    response.end('<!doctype html><style>body{margin:0;height:2000px}#target{position:absolute;left:10px;top:10px;width:800px;height:600px}</style><button id="target">目标</button>');
  }
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const baseUrl = `http://127.0.0.1:${server.address().port}`;
let browser;
let page;
try {
  browser = await createBrowser();
  page = await browser.newPage();
  await page.goto(`${baseUrl}/fixture`);
  const state = await page.huaibao.clock.state();
  assert.equal(typeof state.frozen, 'boolean');
  console.log(state);
} finally {
  try { await page?.close(); await browser?.close(); }
  finally { server.closeAllConnections(); await new Promise(done => server.close(done)); }
}
