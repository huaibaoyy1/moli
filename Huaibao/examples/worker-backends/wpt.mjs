import assert from 'node:assert/strict';
import {once} from 'node:events';
import {readFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {setTimeout as delay} from 'node:timers/promises';
import {Cdp} from '../../../scripts/quick-page.mjs';

const root = new URL('../../../moli-wpt-compat/fixtures/wpt/', import.meta.url);
const cases = ['ported/worker/worker-basic.html', 'ported/worker/worker-postmessage-validation-basic.html'];
const resources = ['resources/testharness.js', 'resources/testharnessreport.js', 'resources/moli-wpt-adapter.js'];
const files = new Map(await Promise.all([...cases, ...resources].map(async file => ['/wpt/' + file, await readFile(new URL(file, root))])));
const server = createServer((request, response) => {
  const file = files.get(request.url);
  response.writeHead(file ? 200 : 404, {'content-type': request.url?.endsWith('.js') ? 'application/javascript' : 'text/html'});
  response.end(file);
});
server.listen(0, '127.0.0.1');
await once(server, 'listening');
const endpoint = process.env.MOLI_ENDPOINT ?? 'http://127.0.0.1:9333';
const meta = await fetch(new URL('/json/version', endpoint)).then(response => response.json());
assert.equal(new URL(meta.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
const cdp = await Cdp.connect(meta.webSocketDebuggerUrl, 15000);
const results = [];

try {
  for (const backend of ['js', 'native']) {
    for (const file of cases) {
      const {browserContextId} = await cdp.send('Target.createBrowserContext');
      try {
        await cdp.send('Emulation.setHuaibaoPageOptions', {browserContextId, workerBackends: {fileChecksum: backend}});
        const {targetId} = await cdp.send('Target.createTarget', {browserContextId, url: `http://127.0.0.1:${server.address().port}/wpt/${file}`});
        const {sessionId} = await cdp.send('Target.attachToTarget', {targetId, flatten: true});
        let report;
        for (let attempt = 0; attempt < 200; attempt += 1) {
          const output = await cdp.send('Runtime.evaluate', {expression: 'globalThis.__moliWptReport', returnByValue: true}, sessionId);
          report = output.result?.value;
          if (report?.complete) break;
          await delay(30);
        }
        assert.equal(report?.complete, true, JSON.stringify({file, report}));
        assert.equal(report.status.status, 'OK', JSON.stringify(report));
        assert(report.tests.length > 0);
        assert(report.tests.every(test => test.status === 'PASS'), JSON.stringify(report));
        results.push({backend, file, tests: report.tests.length, status: report.status.status});
      } finally { await cdp.send('Target.disposeBrowserContext', {browserContextId}); }
    }
  }
  console.log(JSON.stringify(results));
} finally {
  cdp.socket.close();
  await new Promise(resolve => server.close(resolve));
}
