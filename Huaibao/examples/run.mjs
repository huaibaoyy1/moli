import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { execFile, fork } from 'node:child_process';
import { readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { check, examples, expression, root } from '../../scripts/huaibao-docs-check.mjs';

const args = process.argv.slice(2);
/** 读取命令选项；name为长选项，fallback为缺省，返回字符串；缺值抛错，不将命令文本交给shell。 */
function option(name, fallback) { const index = args.indexOf(name); if (index < 0) return fallback; assert(args[index + 1] && !args[index + 1].startsWith('--'), `missing ${name}`); return args[index + 1]; }
const libraryPath = resolve(option('--library', resolve(root, 'target/quick-dev/huaibao.dll')));
const exePath = resolve(option('--exe', resolve(root, 'target/quick-dev/moli.exe')));
const mode = option('--mode', 'page');
assert(['node', 'page', 'both'].includes(mode), '--mode must be node, page or both');
const selected = option('--case', '');
const output = args.includes('--output') ? resolve(option('--output')) : null;
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;

/** 在独占Node进程执行一个文档示例；row为已审核代码，baseUrl为本地fixture，返回JSON结果；失败原样传播，Page/Browser总是关闭。 */
async function execute(row, baseUrl) {
  const { createBrowser } = createRequire(import.meta.url)(resolve(root, 'bindings/node/index.js'));
  let browser;
  let page;
  try {
    browser = await createBrowser({ libraryPath });
    page = await browser.newPage();
    await page.goto(`${baseUrl}/fixture`);
    const source = expression(row.source);
    const value = await new AsyncFunction('page', 'baseUrl', 'assert', `return (\n${source}\n);`)(page, baseUrl, assert);
    return { value, valueWasUndefined: value === undefined };
  } finally { try { await page?.close(); } finally { await browser?.close(); } }
}

/** 在独立开发版 EXE 打开本地网址，再执行页面原样示例；返回实际结果，异常或超时标记失败。 */
function runPage(row, baseUrl) {
  return new Promise(done => {
    const started = performance.now();
    const args = ['fetch', `${baseUrl}/fixture`, '--http-no-proxy', '*', '--layout', '--wait', 'load', '--timeout', '10000', '--eval-file', '-'];
    const child = execFile(exePath, args, { cwd: root, timeout: 15000, windowsHide: true }, (error, stdout, stderr) => {
      const details = { method: row.method, mode: row.mode, durationMs: performance.now() - started, exit: child.exitCode, stdout, stderr };
      if (error) { done({ ...details, error: error.message }); return; }
      try { done({ ...details, ...JSON.parse(stdout) }); }
      catch (error) { done({ ...details, error: error.message }); }
    });
    child.stdin.on('error', () => {});
    child.stdin.end(`(async()=>{ const value = await (${expression(row.source)}); return JSON.stringify({ value, valueWasUndefined: value === undefined }); })()`);
  });
}

/** 启动独占本地HTTP fixture；无参数，返回服务器/地址/请求记录；监听失败传播，不访问外部网站。 */
async function fixture() {
  const requests = [];
  const server = createServer(async (request, response) => {
    const chunks = [];
    for await (const part of request) chunks.push(part);
    const body = Buffer.concat(chunks).toString('utf8');
    requests.push({ method: request.method, url: request.url, body, cookie: request.headers.cookie ?? '' });
    if (request.url.startsWith('/api/echo')) { response.setHeader('content-type', 'application/json'); response.end(JSON.stringify({ method: request.method, url: request.url, body, cookie: request.headers.cookie ?? '' })); return; }
    if (request.url.startsWith('/api/slow')) { setTimeout(() => { if (!response.destroyed) response.end('slow response'); }, 50); return; }
    response.setHeader('content-type', 'text/html');
    response.end('<!doctype html><title>Huaibao examples</title><style>body{margin:0;height:2000px}#target{position:absolute;left:10px;top:10px;width:800px;height:600px}</style><button id="target" type="button">示例目标</button>');
  });
  await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); });
  return { server, baseUrl: `http://127.0.0.1:${server.address().port}`, requests };
}

/** 子进程隔离示例与真实15秒预算；row为标记，baseUrl为fixture，返回实际结果；超时只结束本工具子进程，不动用户EXE。 */
function run(row, baseUrl) {
  return new Promise(done => {
    const started = performance.now();
    const child = fork(fileURLToPath(import.meta.url), ['--worker', '--case', row.method, '--mode', row.mode, '--library', libraryPath, '--base-url', baseUrl], { cwd: root, stdio: ['ignore', 'pipe', 'pipe', 'ipc'] });
    let stdout = '', stderr = '', result;
    child.stdout.on('data', data => { stdout = (stdout + data).slice(-10000); });
    child.stderr.on('data', data => { stderr = (stderr + data).slice(-10000); });
    const timer = setTimeout(() => { result = { error: 'example exceeded 15000ms real-time budget' }; child.kill(); }, 15000);
    child.on('message', value => { result = value; });
    child.once('error', error => { result = { error: error.message }; });
    child.once('exit', (exit, signal) => { clearTimeout(timer); done({ method: row.method, mode: row.mode, durationMs: performance.now() - started, exit, signal, stdout, stderr, ...(result ?? { error: 'worker exited without result' }) }); });
  });
}

try {
  const rows = await examples();
  if (args.includes('--worker')) {
    const row = rows.find(row => row.method === selected && row.mode === mode);
    assert(row, 'example not found');
    try { process.send?.(await execute(row, option('--base-url'))); }
    catch (error) { process.send?.({ error: error.stack || String(error) }); process.exitCode = 1; }
  } else if (args.includes('--list')) {
    console.log(rows.map(row => `${row.method}\t${row.mode}`).join('\n'));
  } else {
    await check();
    assert(args.includes('--all') || selected, 'usage: node Huaibao/examples/run.mjs --list | --all | --case clock.freeze [--mode page|node|both]');
    const targets = rows.filter(row => (!selected || row.method === selected) && (mode === 'both' || row.mode === mode));
    assert(targets.length, 'no matching example');
    const { server, baseUrl, requests } = await fixture();
    const results = [];
    try {
      for (const row of targets) { const value = await (row.mode === 'page' ? runPage(row, baseUrl) : run(row, baseUrl)); results.push(value); console.log(`${value.error || value.exit !== 0 ? 'FAIL' : 'PASS'} ${row.method}:${row.mode}`); if (selected) console.log(JSON.stringify(value.error ? { error: value.error } : { result: value.value, valueWasUndefined: value.valueWasUndefined })); }
    } finally { server.closeAllConnections(); await new Promise(done => server.close(done)); }
    const artifacts = {};
    for (const [kind, path] of [['page', exePath], ['node', libraryPath]]) {
      if (targets.some(row => row.mode === kind)) artifacts[kind] = { path, sha256: createHash('sha256').update(await readFile(path)).digest('hex') };
    }
    const result = { collectedAt: new Date().toISOString(), node: process.version, artifacts, source: 'marked examples read directly from detailed manuals', fixture: 'exclusive loopback HTTP; no external traffic, browser, CDP or build', passed: results.filter(row => !row.error && row.exit === 0).length, failed: results.filter(row => row.error || row.exit !== 0).length, tests: results, requests, limits: ['existing development artifacts only', 'no live browser oracle', 'no release rebuild or verification'] };
    if (output) await writeFile(output, JSON.stringify(result, null, 2));
    console.log(JSON.stringify({ passed: result.passed, failed: result.failed, output }));
    if (result.failed) process.exitCode = 1;
  }
} catch (error) { console.error(error.stack || String(error)); process.exitCode = 1; }
