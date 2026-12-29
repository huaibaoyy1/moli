/**
 * 开发版 moli 的日志回归：node scripts/step-trace-regression.mjs <moli 可执行文件>
 *
 * 打开本地测试页，逐档核对日志是否记到了该记的内容，页面结果是否与不开日志时相同。
 * 日志目录故意带中文：Windows 按本地编码打开路径时会在这里失败。
 */
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

assert.ok(process.argv[2], '用法：node scripts/step-trace-regression.mjs <moli 可执行文件>');
const exe = resolve(process.argv[2]);
const files = {
  '/app.js': `function check(a, b) { const c = a ^ b; return c > 100 ? '大' : 'small'; }
function other(x) { return x + 1; }`,
  '/worker.js': 'function inWorker(x) { return x * 3; } postMessage(inWorker(14));',
  '/': `<!doctype html><meta charset=utf-8><script src=app.js></script><script>
const canvas = document.createElement('canvas'); canvas.width = 20;
const worker = new Worker('worker.js');
worker.onmessage = e => { document.title = [check(37, 75), other(1), typeof BroadcastChannel, canvas.width, e.data].join(); };
</script>`,
};
const web = createServer((request, response) => {
  const body = files[request.url];
  response.statusCode = body === undefined ? 404 : 200;
  response.setHeader('content-type', request.url.endsWith('.js') ? 'text/javascript; charset=utf-8' : 'text/html; charset=utf-8');
  response.end(body);
});
const listen = async server => { server.listen(0, '127.0.0.1'); await once(server, 'listening'); return server.address().port; };
const root = mkdtempSync(join(tmpdir(), 'moli-日志-'));

/** 用给定参数跑一遍测试页，返回页面标题、日志文件名和按行解析的记录。 */
async function run(name, webPort, args) {
  const cwd = join(root, name);
  mkdirSync(cwd);
  const probe = createServer();
  const port = await listen(probe);
  probe.close();
  await once(probe, 'close');
  const child = spawn(exe, ['serve', '--host', '127.0.0.1', '--port', String(port), '--http-no-proxy', '*', ...args], { cwd, stdio: ['ignore', 'ignore', 'pipe'], windowsHide: true });
  let stderr = '';
  child.stderr.on('data', data => { stderr += data; });
  const exited = once(child, 'exit');
  const call = async (method, path, body) => {
    const response = await fetch(`http://127.0.0.1:${port}${path}`, { method, headers: { 'content-type': 'application/json' }, body: body && JSON.stringify(body), signal: AbortSignal.timeout(20000) });
    return (await response.json()).value;
  };
  try {
    let session;
    for (let i = 0; i < 100 && !session && child.exitCode === null; i++) {
      session = await call('POST', '/session', { capabilities: { alwaysMatch: { browserName: 'moli' } } }).then(value => value.sessionId, () => undefined);
      if (!session) await delay(100);
    }
    assert.ok(session, `moli 没有启动：${stderr.slice(-2000)}`);
    await call('POST', `/session/${session}/url`, { url: `http://127.0.0.1:${webPort}/` });
    let title = '';
    for (let i = 0; i < 200 && !title; i++) {
      title = await call('GET', `/session/${session}/title`);
      if (!title) await delay(50);
    }
    await call('DELETE', `/session/${session}`);
    const names = readdirSync(cwd);
    const rows = names.flatMap(file => readFileSync(join(cwd, file), 'utf8').split('\n').filter(Boolean).map(line => ({ file, ...JSON.parse(line) })));
    return { title, names, rows };
  } catch (error) {
    error.message += `\nmoli 输出：${stderr.slice(-2000)}`;
    throw error;
  } finally {
    child.kill();
    await exited;
  }
}

try {
  const webPort = await listen(web);
  const steps = filter => ['--trace', '1', '--trace_calls', '1', '--trace_steps', filter];
  const [off, native, one, all] = await Promise.all([
    run('off', webPort, []),
    run('native', webPort, ['--trace', '1']),
    run('one', webPort, steps('app.js@check')),
    run('all', webPort, steps('*')),
  ]);

  assert.equal(off.title, '大,2,function,20,42');
  assert.deepEqual(off.names, [], '不开日志时不应产生文件');
  for (const result of [native, one, all]) assert.equal(result.title, off.title, '开日志改变了页面结果');

  const isWidth = row => row.operation === 'HTMLCanvasElement.width' && row.args?.[0] === '20';
  assert.ok(native.names.every(name => name.startsWith('moli-webidl-')));
  assert.ok(native.rows.some(isWidth), '第一档没有记到原生调用');

  for (const { rows, names } of [one, all]) {
    assert.ok(names.length >= 2 && names.every(name => name.startsWith('moli-steps-')), `页面与 Worker 应各有一份日志：${names}`);
    assert.ok(rows.some(isWidth), '逐步日志里没有原生调用');
    const exit = name => rows.find(row => row.k === 'exit' && row.f === name)?.ret;
    assert.equal(exit('check'), '"大"');
    assert.equal(exit('other'), '2');
    assert.equal(exit('inWorker'), '42');
    const xor = rows.find(row => row.op === 'BitwiseXor' && row.at.includes('app.js:1:'));
    assert.deepEqual([xor?.in, xor?.out], [['37', '75'], '110'], '没有记到运算的输入和结果');
  }
  const stepped = rows => new Set(rows.filter(row => row.k === 'step').map(row => row.at.replace(/^.*\//, '').split(':').slice(0, 2).join(':')));
  assert.deepEqual([...stepped(one.rows)], ['app.js:1'], '范围之外的函数也被逐步记录');
  assert.ok(stepped(all.rows).has('app.js:2') && stepped(all.rows).has('worker.js:1'), '全部记录时漏了脚本');
  console.log(`通过：第一档 ${native.rows.length} 条，指定范围 ${one.rows.length} 条，全部 ${all.rows.length} 条`);
} finally {
  web.close();
  rmSync(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
}
