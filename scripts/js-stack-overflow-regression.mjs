import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { createServer } from 'node:http';
import { resolve } from 'node:path';
import { promisify } from 'node:util';

const executable = resolve(process.argv[2] ?? 'target/quick-dev/moli.exe');
const selected = process.argv[3];
const cases = ['window', 'classic', 'module'];
assert(!selected || cases.includes(selected), '未知回归场景');

const server = createServer((_request, response) => {
  response.setHeader('Content-Type', 'text/html; charset=utf-8');
  response.end('<!doctype html><title>JS stack recovery</title><body></body>');
});

// 只比较错误类型，避免依赖 V8 版本的栈深和错误文案。
const recursion = `function check() {
  function recurse() { return recurse(); }
  try { recurse(); } catch (error) { return error instanceof RangeError && error.name === 'RangeError'; }
  return false;
}`;

/** 返回与真实 EXE 入口一致的页面表达式；kind 为 Window 或 Blob Worker 类型，错误通过 Promise 传播。 */
function expression(kind) {
  if (kind === 'window') return `(async () => {
    ${recursion}
    const first = check();
    await new Promise(done => setTimeout(done, 0));
    document.body.textContent = 'alive';
    return { first, second: check(), alive: document.body.textContent === 'alive' };
  })()`;

  const workerSource = `${recursion}
    const startup = check();
    self.onmessage = event => {
      if (event.data === 'recurse') postMessage([startup, check()]);
      if (event.data === 'ping') postMessage('pong');
    };`;
  return `(async () => {
    const url = URL.createObjectURL(new Blob([${JSON.stringify(workerSource)}], {type:'text/javascript'}));
    const worker = new Worker(url, {type:${JSON.stringify(kind)}});
    try {
      return await new Promise((done, reject) => {
        worker.onerror = event => reject(new Error(event.message));
        worker.onmessage = event => {
          const [first, second] = event.data;
          worker.onmessage = reply => done({ first, second, alive: reply.data === 'pong' });
          worker.postMessage('ping');
        };
        worker.postMessage('recurse');
      });
    } finally { worker.terminate(); URL.revokeObjectURL(url); }
  })()`;
}

await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); });
try {
  const url = `http://127.0.0.1:${server.address().port}/`;
  for (const kind of selected ? [selected] : cases) {
    const args = ['fetch', url, '--http-no-proxy', '*', '--wait', 'load', '--timeout', '10000', '--eval', expression(kind)];
    const { stdout } = await promisify(execFile)(executable, args, { timeout: 16000, windowsHide: true }).catch(error => {
      throw new Error(`${kind} 子进程失败 (${error.code ?? error.signal}): ${error.stderr?.trim() || error.message}`);
    });
    const value = JSON.parse(stdout);
    assert.deepEqual(value, { first: true, second: true, alive: true }, kind);
    console.log(JSON.stringify({ kind, ...value }));
  }
} finally {
  server.closeAllConnections();
  await new Promise(done => server.close(done));
}
