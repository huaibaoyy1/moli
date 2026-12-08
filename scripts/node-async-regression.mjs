import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { pbkdf2, createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { dirname, resolve } from 'node:path';
import { promisify } from 'node:util';
import { fileURLToPath } from 'node:url';
import { Worker } from 'node:worker_threads';

const file = fileURLToPath(import.meta.url);
const root = resolve(dirname(file), '..');
const args = process.argv.slice(2);
const release = args.includes('--release');
const childMode = args.find(value => value.startsWith('--child='))?.slice(8);
assert(args.every(value => value === '--release' || /^--child=(pool|keepalive|natural|only-worker)$/.test(value) || !value.startsWith('--')) && args.filter(value => !value.startsWith('--')).length <= 1, 'usage: node-async-regression.mjs [Core library] [--release]');
const libraryName = process.platform === 'win32' ? 'huaibao.dll' : process.platform === 'darwin' ? 'libhuaibao.dylib' : 'libhuaibao.so';
const libraryPath = resolve(args.find(value => !value.startsWith('--')) ?? resolve(root, `target/${release ? 'release' : 'quick-dev'}/${libraryName}`));
const modulePath = resolve(root, release ? 'bindings/node/release/index.js' : 'bindings/node/index.js');
const nativePath = resolve(dirname(modulePath), 'build/huaibao.node');
let assertions = 0;

/** 比较实际结果；参数为实际/期望/说明，返回空，失败抛断言；不把超时当作取消成功。 */
function equal(actual, expected, label) { assert.deepEqual(actual, expected, label); assertions++; }

/** 限定测试等待；参数为Promise/标签/毫秒，返回原结果，超时拒绝；不宣称Core任务已取消。 */
async function bounded(promise, label, ms = 12000) {
  let timer;
  try { return await Promise.race([promise, new Promise((_, fail) => { timer = setTimeout(() => fail(new Error(`test deadline: ${label}; Core cancellation is not implied`)), ms); })]); }
  finally { clearTimeout(timer); }
}

/** 启动隔离进程固定libuv池；参数为场景/池大小，返回实际摘要，失败拒绝并仅结束本测试子进程。 */
async function child(mode, pool) {
  const started = Date.now();
  const proc = spawn(process.execPath, [file, libraryPath, ...(release ? ['--release'] : []), `--child=${mode}`], { cwd: root, env: { ...process.env, UV_THREADPOOL_SIZE: String(pool) }, windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'] });
  let stdout = '', stderr = '';
  proc.stdout.setEncoding('utf8').on('data', value => { stdout += value; });
  proc.stderr.setEncoding('utf8').on('data', value => { stderr += value; });
  const exited = new Promise((done, fail) => { proc.once('error', fail); proc.once('close', (code, signal) => done({ code, signal })); });
  let result;
  try { result = await bounded(exited, `child ${mode} UV=${pool}`, 45000); }
  catch (error) { proc.kill(); throw new Error(`${error.message}\n${stdout}\n${stderr}`, { cause: error }); }
  equal(result.code, 0, `child ${mode} UV=${pool}: ${stderr}`);
  const record = stdout.split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line)).find(value => value.scenario === mode);
  assert(record, `child ${mode} exited without completion evidence: ${stdout}\n${stderr}`);
  equal(record.failed, 0, `child ${mode} no failed assertions`);
  console.log(JSON.stringify({ ...record, wallMs: Date.now() - started, naturalProcessExit: true }));
  return record;
}

/** 读取实际输入身份；无参数，返回库/addon的SHA256，读取失败拒绝；不以包名代替实际二进制证据。 */
async function identity() {
  const hashes = await Promise.all([libraryPath, nativePath].map(async path => createHash('sha256').update(await readFile(path)).digest('hex')));
  return { libraryPath, librarySha256: hashes[0], modulePath, nativePath, nativeSha256: hashes[1] };
}

/** 验证跨Browser并行与共享池空闲；参数为真实SDK/原生模块，返回证据，任何失败向上传播并关闭所有fixture。 */
async function poolRegression(createBrowser, native) {
  const browsers = [];
  const blocked = [];
  let arrived;
  const allArrived = new Promise(done => { arrived = done; });
  let workerArrived;
  const workerPending = new Promise(done => { workerArrived = done; });
  const server = createServer((req, res) => {
    if (req.url === '/worker-pending') { res.end('ready'); workerArrived(); return; }
    if (!req.url.startsWith('/barrier?')) { res.statusCode = 404; res.end('missing'); return; }
    blocked.push(res);
    if (blocked.length === 6) arrived();
  });
  await bounded(new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); }), 'HTTP fixture startup');
  const url = `http://127.0.0.1:${server.address().port}`;
  let pending = [];
  let worker;
  try {
    const created = native.createEngine();
    equal(created instanceof Promise, true, 'ABI2 native engine creation returns Promise');
    const handle = await bounded(created, 'native creation');
    await assert.rejects(native.call(handle, 'not JSON'), /invalid request JSON/); assertions++;
    equal(JSON.parse(await bounded(native.call(handle, '{"op":"closeEngine"}'), 'direct native close')), null, 'native close completion');
    await assert.rejects(native.call(handle, '{"op":"newPage"}'), /invalid|closed|unknown|unavailable/i); assertions++;
    browsers.push(...await bounded(Promise.all(Array.from({ length: 6 }, () => createBrowser({ libraryPath }))), 'six owner creation'));
    const pages = await bounded(Promise.all(browsers.map(browser => browser.newPage())), 'six Page creation');
    pending = pages.map((page, index) => page.goto(`${url}/barrier?${index}`));
    for (const promise of pending) promise.catch(() => {});
    await bounded(allArrived, 'all six native HTTP requests reach barrier');
    equal(blocked.length, 6, 'six native owners execute despite limited libuv pool');
    const poolWork = await bounded(Promise.all([readFile(file, 'utf8'), promisify(pbkdf2)('moli', 'fixture', 1000, 16, 'sha256')]), 'fs/crypto finish while every owner waits on HTTP');
    equal(poolWork[0].includes('poolRegression'), true, 'real fs read completed');
    equal(poolWork[1].length, 16, 'real crypto pool work completed');
    equal(blocked.every(res => !res.writableEnded), true, 'fs/crypto complete before releasing network barrier');
    for (const res of blocked) res.end('<!doctype html><title>async barrier</title>');
    await bounded(Promise.all(pending), 'six navigations finish');
    equal(await bounded(pages[0].evaluate('document.title'), 'fixture title'), 'async barrier', 'native navigation result');
    const fast = await bounded(Promise.all(Array.from({ length: 32 }, (_, index) => native.call(browsers[0]._handle, JSON.stringify({ op: 'evaluate', page: pages[0]._id, script: String(index) })).then(JSON.parse))), '32 fast native completions');
    equal(fast.map(value => value.value), Array.from({ length: 32 }, (_, index) => index), 'fast callback results preserve request ownership');
    await assert.rejects(pages[0].evaluate('throw new Error("async-regression-error")'), /async-regression-error/); assertions++;
    equal(await bounded(pages[0].evaluate('42'), 'recovery after error'), 42, 'owner remains usable after error');
    equal(await bounded(Promise.all(browsers.map(browser => browser.close())), 'all six owners close'), Array(6).fill(undefined), 'every Browser close returns void');
    const observer = release ? null : await createBrowser({ libraryPath });
    if (observer) browsers.push(observer);
    const before = observer ? await observer.runtimeStats() : null;
    if (before) { equal(before.liveEngineHandles, 1, 'normal close removes all six business owner handles'); equal(before.registeredIsolates, 0, 'normal close removes all six Page isolates'); }
    worker = new Worker(`const {parentPort}=require('node:worker_threads');const {createBrowser}=require(${JSON.stringify(modulePath)});(async()=>{const browser=await createBrowser({libraryPath:${JSON.stringify(libraryPath)}});const page=await browser.newPage();parentPort.postMessage('created');await page.evaluate(${JSON.stringify(`new Promise(()=>{fetch(${JSON.stringify(`${url}/worker-pending`)})})`)});parentPort.postMessage('unexpected-resolution')})().catch(error=>{throw error});`, { eval: true });
    const exit = new Promise((done, fail) => { worker.once('error', fail); worker.once('exit', done); });
    await bounded(Promise.race([workerPending, exit.then(code => { throw new Error(`pending Worker exited early: ${code}`); })]), 'Worker executes unresolved Page Promise');
    const code = await bounded(worker.terminate(), 'Worker terminate asynchronous native cleanup');
    equal(code, 1, 'forced Worker exits after pending Promise cleanup');
    await bounded(exit, 'Worker exit event');
    worker = null;
    if (observer) {
      const after = await bounded(observer.runtimeStats(), 'dev owner cleanup stats');
      equal(after.liveEngineHandles, before.liveEngineHandles, 'Worker owner handle removed before exit');
      equal(after.registeredIsolates, before.registeredIsolates, 'Worker Page isolate removed before exit');
      await bounded(observer.close(), 'observer close');
    }
    return { actualHTTPBarrierArrivals: blocked.length, fsAndCryptoFinishedBeforeBarrierRelease: true, workerPendingPromiseTermination: true, workerOwnerCountersVerified: !release };
  } finally {
    for (const res of blocked) if (!res.writableEnded) res.end('fixture cleanup');
    if (worker) await bounded(worker.terminate(), 'failure Worker cleanup');
    await bounded(Promise.allSettled(pending), 'pending navigation cleanup');
    await bounded(Promise.allSettled(browsers.map(browser => browser.close())), 'Browser fixture cleanup');
    server.closeAllConnections();
    await bounded(new Promise(done => server.close(done)), 'HTTP fixture close');
  }
}

/** 验证仅Worker加载addon的两轮退出；无参数，返回父环境加载证据及退出码，失败拒绝；父环境不得require SDK或native。 */
async function onlyWorkerRegression() {
  const cache = createRequire(import.meta.url).cache;
  equal(Object.hasOwn(cache, nativePath), false, 'only-worker parent has not required native');
  equal(Object.hasOwn(cache, modulePath), false, 'only-worker parent has not required SDK');
  const markers = new Map();
  const arrivals = [];
  const codes = [];
  const server = createServer((req, res) => {
    const ready = markers.get(req.url);
    if (!ready) { res.statusCode = 404; res.end('missing'); return; }
    arrivals.push(req.url);
    res.end('pending');
    ready();
  });
  await bounded(new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); }), 'only-worker HTTP startup');
  let worker;
  try {
    /** 父环境始终不加载addon，确保每轮Worker退出都真正经过“最后一个加载环境关闭”的边界。 */
    for (let round = 1; round <= 2; round++) {
      const route = `/worker-only/${round}`;
      const arrived = new Promise(done => { markers.set(route, done); });
      const pending = `new Promise(()=>{fetch(${JSON.stringify(`http://127.0.0.1:${server.address().port}${route}`)})})`;
      worker = new Worker(`const {parentPort}=require('node:worker_threads');const {createBrowser}=require(${JSON.stringify(modulePath)});(async()=>{const browser=await createBrowser({libraryPath:${JSON.stringify(libraryPath)}});const page=await browser.newPage();parentPort.postMessage({round:${round},value:await page.evaluate('40+2')});await page.evaluate(${JSON.stringify(pending)});parentPort.postMessage('unexpected-resolution')})().catch(error=>{throw error});`, { eval: true });
      const evaluated = new Promise((done, fail) => { worker.once('message', done); worker.once('error', fail); });
      const exited = new Promise((done, fail) => { worker.once('exit', done); worker.once('error', fail); });
      const [message] = await bounded(Promise.race([Promise.all([evaluated, arrived]), exited.then(code => { throw new Error(`only-worker round ${round} exited before pending Promise marker: ${code}`); })]), `only-worker round ${round} enters pending Promise`);
      equal(message, { round, value: 42 }, `only-worker round ${round} creates and evaluates real Page`);
      const code = await bounded(worker.terminate(), `only-worker round ${round} async cleanup`);
      equal(code, 1, `only-worker round ${round} termination code`);
      equal(await bounded(exited, `only-worker round ${round} exit event`), code, `only-worker round ${round} confirmed exit`);
      worker = null;
      codes.push(code);
      equal(Object.hasOwn(cache, nativePath), false, `only-worker parent native cache remains empty after round ${round}`);
      equal(Object.hasOwn(cache, modulePath), false, `only-worker parent SDK cache remains empty after round ${round}`);
    }
    equal(arrivals, ['/worker-only/1', '/worker-only/2'], 'both Worker unresolved Promises execute before termination');
    return { parentRequiredNative: Object.hasOwn(cache, nativePath), parentRequiredSDK: Object.hasOwn(cache, modulePath), workerRounds: codes.length, workerTerminationCodes: codes, actualPendingHTTPMarkers: arrivals.length };
  } finally {
    if (worker) await bounded(worker.terminate(), 'only-worker failure cleanup');
    server.closeAllConnections();
    await bounded(new Promise(done => server.close(done)), 'only-worker HTTP close');
  }
}

if (!childMode) {
  const cases = [];
  for (const pool of [1, 4]) cases.push(await child('pool', pool));
  cases.push(await child('keepalive', 1));
  cases.push(await child('natural', 1));
  cases.push(await child('only-worker', 1));
  console.log(JSON.stringify({ passed: assertions + cases.reduce((sum, row) => sum + row.passed, 0), failed: 0, mode: release ? 'release' : 'dev', requiredABI: 2, node: process.version, collectedAt: new Date().toISOString(), cases: cases.length, browserOracle: 'not used; native Moli DLL lifecycle and concurrency only', ...await identity() }));
} else if (childMode === 'only-worker') {
  const details = await onlyWorkerRegression();
  console.log(JSON.stringify({ scenario: childMode, pool: Number(process.env.UV_THREADPOOL_SIZE), passed: assertions, failed: 0, ...details }));
} else {
  const require = createRequire(import.meta.url);
  const native = require(nativePath);
  native.load(libraryPath);
  const { createBrowser } = require(modulePath);
  let details = {};
  if (childMode === 'pool') details = await poolRegression(createBrowser, native);
  else {
    const browser = await createBrowser({ libraryPath });
    const page = await browser.newPage();
    /** 此处不加本进程测试定时器，防止其掩盖pending TSFN的保活及空闲owner的自然退出行为。 */
    equal(await page.evaluate('new Promise(resolve=>setTimeout(()=>resolve(73),150))'), 73, 'native pending work keeps process alive');
    if (childMode === 'keepalive') { equal(await browser.close(), undefined, 'explicit close waits owner exit'); await browser.close(); }
    details = { pendingPromiseKeepsAlive: true, explicitlyClosed: childMode === 'keepalive' };
  }
  console.log(JSON.stringify({ scenario: childMode, pool: Number(process.env.UV_THREADPOOL_SIZE), passed: assertions, failed: 0, ...details }));
}
