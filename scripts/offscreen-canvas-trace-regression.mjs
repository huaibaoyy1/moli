import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdir, readdir, readFile, rmdir, unlink } from 'node:fs/promises';
import { createServer } from 'node:http';
import { join, resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { Cdp } from './quick-page.mjs';

const exe = resolve(process.argv.slice(2).find(arg => !arg.startsWith('--')) ?? 'target/quick-dev/moli.exe');
const traceEnabled = !process.argv.includes('--trace-off');
const stamp = new Date().toLocaleString('sv-SE', { timeZone: 'Asia/Shanghai' }).replaceAll(/[-:]/g, '').replace(' ', '_');
const cwd = resolve('.codex_artifacts', stamp);
const fixture = createServer((_request, response) => {
  response.setHeader('Content-Type', 'text/html; charset=utf-8');
  response.end('<!doctype html><title>constructor trace</title>');
});
const locator = createServer();
const probe = `(() => {
  new URL('https://fixture.invalid/');
  new TextEncoder().encode('probe');
  new ReadableStream();
  const hasMatrix = typeof DOMMatrix === 'function';
  if (hasMatrix) new DOMMatrix();
  const message = new MessageEvent('probe');
  const descriptor = Object.getOwnPropertyDescriptor(message, 'isTrusted');
  const trusted = message.isTrusted;
  const errorName = call => { try { call(); } catch (caught) { return caught.name; } };
  const errors = [errorName(() => ReadableStream()), errorName(() => MessageEvent()), errorName(() => descriptor.get.call({}))];
  if (hasMatrix) errors.push(errorName(() => DOMMatrix()));
  const canvas = new OffscreenCanvas(300, 150);
  const widthArg = [];
  let observed = 0;
  Object.defineProperty(widthArg, 0, {get() { observed++; return 2; }});
  const converted = new OffscreenCanvas(widthArg, 4);
  let error;
  try { new OffscreenCanvas(300); } catch (caught) { error = caught.name; }
  return [canvas.width, canvas.height, converted.width, observed, error, hasMatrix, trusted, descriptor.enumerable, descriptor.configurable, errors];
})()`;

let server, cdp, stopped;
await mkdir(cwd);
try {
  await Promise.all([fixture, locator].map(host => new Promise((ok, fail) => { host.once('error', fail); host.listen(0, '127.0.0.1', ok); })));
  const address = `http://127.0.0.1:${locator.address().port}`;
  await new Promise(done => locator.close(done));
  server = spawn(exe, ['serve', '--host', '127.0.0.1', '--port', new URL(address).port, '--trace', traceEnabled ? '1' : '0', '--trace_stack', 'top', '--http-no-proxy', '*'], { cwd, stdio: 'ignore', windowsHide: true });
  stopped = once(server, 'exit');
  let version;
  for (let i = 0; i < 100 && !version; i++) {
    version = await fetch(`${address}/json/version`, { signal: AbortSignal.timeout(250) }).then(r => r.json()).catch(() => null);
    if (!version) await delay(40);
  }
  assert.ok(version);
  cdp = await Cdp.connect(version.webSocketDebuggerUrl, 12000);
  const { targetId } = await cdp.send('Target.createTarget', { url: `http://127.0.0.1:${fixture.address().port}/` });
  const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
  const workerScript = `postMessage(${probe});`;
  const expression = `Promise.all([${probe},new Promise((done,fail)=>{const url=URL.createObjectURL(new Blob([${JSON.stringify(workerScript)}],{type:'application/javascript'}));const w=new Worker(url);w.onmessage=e=>{w.terminate();URL.revokeObjectURL(url);done(e.data);};w.onerror=fail;})])\n//# sourceURL=http://fixture.invalid/window-constructor.js`;
  const evaluated = await cdp.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }, sessionId);
  assert.equal(evaluated.exceptionDetails, undefined, JSON.stringify(evaluated));
  const matrixAvailable = evaluated.result.value.map(row => row[5]);
  assert.equal(matrixAvailable[0], true);
  for (const row of evaluated.result.value) {
    assert.deepEqual(row.slice(0, 5), [300, 150, 2, 1, 'TypeError']);
    assert.deepEqual(row.slice(6, 9), [false, true, false]);
    assert.deepEqual(row[9], Array(row[5] ? 4 : 3).fill('TypeError'));
  }
  const parts = (await readdir(cwd)).filter(name => /^moli-webidl-\d+-\d+\.log$/.test(name));
  const log = (await Promise.all(parts.map(name => readFile(join(cwd, name), 'utf8')))).join('\n');
  const lines = log.split(/\r?\n/);
  const constructor = lines.filter(line => /operation="OffscreenCanvas\.constructor"/.test(line));
  const windowRows = constructor.filter(line => line.includes('window-constructor.js') && !line.includes('blob:'));
  const workerRows = constructor.filter(line => line.includes('blob:'));
  const audit = Object.fromEntries(['URL.constructor', 'TextEncoder.constructor', 'ReadableStream.constructor', 'DOMMatrix.constructor', 'MessageEvent.constructor', 'Event.isTrusted'].map(name => {
    const matched = lines.filter(line => line.includes(`operation="${name}"`));
    return [name, { window: matched.filter(line => line.includes('window-constructor.js') && !line.includes('blob:')).length, worker: matched.filter(line => line.includes('blob:')).length }];
  }));
  console.log(JSON.stringify({ traceEnabled, getterRows: lines.filter(line => line.includes('OffscreenCanvas.width')).length, offscreenWindow: windowRows.length, offscreenWorker: workerRows.length, audit, matrixAvailable }));
  for (const rows of [windowRows, workerRows]) {
    assert.equal(rows.length, traceEnabled ? 3 : 0);
    if (!traceEnabled) continue;
    assert(rows.some(line => line.includes('args="300,150"') && line.includes('status="returned"')));
    assert(rows.some(line => line.includes('args="300"') && line.includes('status="threw"')));
  }
  for (const name of ['URL.constructor', 'TextEncoder.constructor']) {
    assert.deepEqual(audit[name], { window: traceEnabled ? 1 : 0, worker: traceEnabled ? 1 : 0 }, name);
  }
  for (const name of ['ReadableStream.constructor', 'DOMMatrix.constructor', 'MessageEvent.constructor', 'Event.isTrusted']) {
    const expected = traceEnabled ? 2 : 0;
    assert.deepEqual(audit[name], { window: expected, worker: name === 'DOMMatrix.constructor' && !matrixAvailable[1] ? 0 : expected }, name);
    if (!traceEnabled) continue;
    const matches = lines.filter(line => line.includes(`operation="${name}"`) && (line.includes('window-constructor.js') || line.includes('blob:')));
    for (const group of [matches.filter(line => !line.includes('blob:')), matches.filter(line => line.includes('blob:'))]) {
      if (group.length) assert(group.some(line => line.includes('status="returned"')) && group.some(line => line.includes('status="threw"')), name);
    }
  }
} finally {
  cdp?.socket.close();
  if (server && server.exitCode === null && server.signalCode === null) { server.kill(); await stopped; }
  fixture.closeAllConnections();
  await new Promise(done => fixture.close(done));
  if (locator.listening) await new Promise(done => locator.close(done));
  for (const name of await readdir(cwd)) if (/^moli-webidl-\d+-\d+\.log$/.test(name)) await unlink(join(cwd, name));
  if (!(await readdir(cwd)).length) await rmdir(cwd);
}
