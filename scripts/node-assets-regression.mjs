import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Worker } from 'node:worker_threads';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
assert(args.every(value => value === '--release' || !value.startsWith('--')) && args.filter(value => !value.startsWith('--')).length <= 1, 'usage: node-assets-regression.mjs [Core library] [--release]');
const release = args.includes('--release');
const libraryName = process.platform === 'win32' ? 'huaibao.dll' : process.platform === 'darwin' ? 'libhuaibao.dylib' : 'libhuaibao.so';
const libraryPath = resolve(args.find(value => !value.startsWith('--')) ?? resolve(root, `target/${release ? 'release' : 'quick-dev'}/${libraryName}`));
const modulePath = resolve(root, release ? 'bindings/node/release/index.js' : 'bindings/node/index.js');
const { createBrowser } = createRequire(import.meta.url)(modulePath);
const browsers = [];
const requests = [];
let assertions = 0;
let runDir;

/** 比较真实结果；参数为实际值、期望值和标签，返回空；失败抛断言，不将静态配置当运行证据。 */
function equal(actual, expected, label) { assert.deepEqual(actual, expected, label); assertions++; }

/** 限定fixture等待；参数为Promise和标签，返回结果；超时拒绝，不表示Core已取消。 */
async function bounded(promise, label) {
  let timer;
  try { return await Promise.race([promise, new Promise((_, fail) => { timer = setTimeout(() => fail(new Error(`asset regression timeout: ${label}`)), 20000); })]); }
  finally { clearTimeout(timer); }
}

/** 创建独占时间戳临时目录；无参数，返回data目录；I/O错误传播，最多四个fixture文件，不修改已有运行目录。 */
async function fixtureDirectory() {
  const parent = resolve(root, '.codex_artifacts');
  await mkdir(parent, { recursive: true });
  for (let offset = 0; offset < 10; offset++) {
    const time = new Date(Date.now() + offset * 1000).toISOString().replace(/[-:]/g, '').replace('T', '_').slice(0, 15);
    const candidate = resolve(parent, time);
    try { await mkdir(candidate); runDir = candidate; const data = resolve(candidate, 'data'); await mkdir(resolve(data, 'local'), { recursive: true }); return data; }
    catch (error) { if (error.code !== 'EEXIST') throw error; }
  }
  throw new Error('Cannot reserve an independent fixture timestamp');
}

/** 创建真实owner并登记收尾；无参数，返回Browser；原生错误传播，不额外缓存资产。 */
async function browser() { const value = await bounded(createBrowser({ libraryPath }), 'createBrowser'); browsers.push(value); return value; }

/** 读取页面已加载的三项资产；参数为Page，返回快照；脚本错误传播，返回值不包含宿主对象。 */
async function snapshot(page) { return bounded(page.evaluate('({ua:navigator.userAgent,hc:navigator.hardwareConcurrency,fixed:globalThis.fixedAsset,dir:globalThis.dirAsset})'), 'snapshot'); }

/** 建页导航并核对资产；参数为Browser、options、URL和期望快照，返回Page；配置或实际加载失败直接抛错。 */
async function page(browser, options, url, expected) {
  const value = await bounded(browser.newPage(options), 'newPage');
  await bounded(value.goto(url), 'goto');
  equal(await snapshot(value), expected, 'profile/fixed-file/directory body snapshot');
  return value;
}

/** 从独立Node环境读取同一Core资产；参数为options/URL，返回快照；等待Worker真实退出，异常时只终止本测试Worker。 */
async function workerSnapshot(options, url) {
  const worker = new Worker(`const {parentPort,workerData}=require('node:worker_threads');const {createBrowser}=require(workerData.modulePath);(async()=>{const browser=await createBrowser({libraryPath:workerData.libraryPath});let result;try{const page=await browser.newPage(workerData.options);await page.goto(workerData.url);result=await page.evaluate('({ua:navigator.userAgent,hc:navigator.hardwareConcurrency,fixed:globalThis.fixedAsset,dir:globalThis.dirAsset})');}finally{await browser.close();}parentPort.postMessage(result);})().catch(error=>{throw error});`, { eval: true, workerData: { options, url, modulePath, libraryPath } });
  const exit = new Promise((done, fail) => { worker.once('error', fail); worker.once('exit', done); });
  const message = new Promise((done, fail) => { worker.once('message', done); worker.once('error', fail); worker.once('exit', code => fail(new Error(`Worker exited before asset result: ${code}`))); });
  try { const [result, code] = await bounded(Promise.all([message, exit]), 'Worker assets and exit'); equal(code, 0, 'asset Worker natural exit'); return result; }
  catch (error) { await worker.terminate(); await exit.catch(() => {}); throw error; }
}

const server = createServer((req, res) => { requests.push(req.url); res.setHeader('Content-Type', 'text/plain'); res.end(req.url === '/policy' ? 'policy-network' : 'unexpected-network'); });
try {
  const data = await fixtureDirectory();
  const profileFile = resolve(data, 'profile.json');
  const fixedFile = resolve(data, 'fixed.js');
  const dirFile = resolve(data, 'local', 'dir.js');
  const otherFile = resolve(data, 'other.json');
  /** 写入一个版本；参数version为正整数，返回空Promise；I/O错误拒绝，始终复用三个fixture文件。 */
  async function version(version) { await Promise.all([writeFile(profileFile, JSON.stringify({ navigator: { hardwareConcurrency: version } })), writeFile(fixedFile, `globalThis.fixedAsset=${version};`), writeFile(dirFile, `globalThis.dirAsset=${version};`)]); }
  await version(1);
  await writeFile(otherFile, JSON.stringify({ navigator: { hardwareConcurrency: 9 } }));
  await bounded(new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); }), 'HTTP fixture startup');
  const url = `http://127.0.0.1:${server.address().port}`;
  const target = `${url}/fixture`;
  const html = '<!doctype html><title>asset-fixture</title><script src="/fixed.js"></script><script src="/dir.js"></script>';
  const options = { baseDir: data, proxy: null, userAgent: 'AssetFixture/1.0', fingerprint: { name: 'shared-assets', cap: 'shape', file: './profile.json' }, resources: { localDir: './local', blockUrls: [`${url}/policy`], local: [{ url: target, body: html, contentType: 'text/html' }, { url: `${url}/fixed.js`, file: './fixed.js', contentType: 'application/javascript' }] } };
  const expected = version => ({ ua: 'AssetFixture/1.0', hc: version, fixed: version, dir: version });
  const first = await browser();
  const second = await browser();
  equal(await first.refreshAssets(), undefined, 'refreshAssets resolves void');
  const old = await page(first, options, target, expected(1));
  await version(2);
  const peer = await page(second, options, target, expected(1));
  equal(await second.refreshAssets(), undefined, 'another Browser switches the shared generation');
  await page(first, options, target, expected(2));
  equal(await snapshot(old), expected(1), 'refresh preserves existing Page realm');
  await old.goto(target);
  equal(await snapshot(old), expected(1), 'ordinary navigation does not refresh bound profile/fixed/directory assets');
  await peer.goto(target);
  equal(await snapshot(peer), expected(1), 'old generation survives another Browser refresh');
  const isolated = { ...options, fingerprint: { name: 'other-assets', cap: 'shape', file: './other.json' }, resources: { localDir: './local', local: [{ url: target, body: html, contentType: 'text/html' }, { url: `${url}/fixed.js`, body: 'globalThis.fixedAsset=9;', contentType: 'application/javascript' }] } };
  const other = await page(second, isolated, target, { ua: 'AssetFixture/1.0', hc: 9, fixed: 9, dir: 2 });
  await old.evaluate(`fetch(${JSON.stringify(`${url}/policy`)}).then(()=>true,()=>false)`);
  equal(requests.length, 0, 'local assets and blocked Page policy make no HTTP requests');
  equal(await other.evaluate(`fetch(${JSON.stringify(`${url}/policy`)}).then(response=>response.text())`), 'policy-network', 'other Page policy remains independent');
  equal(requests, ['/policy'], 'only the explicitly permitted Page contacted fixture');
  await writeFile(profileFile, '{');
  await first.refreshAssets();
  await assert.rejects(second.newPage(options), /fingerprint|profile|JSON|parse|key|line|column/i); assertions++;
  await writeFile(profileFile, JSON.stringify({ navigator: { hardwareConcurrency: 3 } }));
  await page(second, options, target, { ua: 'AssetFixture/1.0', hc: 3, fixed: 2, dir: 2 });
  await version(4);
  await Promise.all([first.close(), second.close()]);
  const third = await browser();
  await page(third, options, target, { ua: 'AssetFixture/1.0', hc: 3, fixed: 2, dir: 2 });
  await third.refreshAssets();
  await page(third, options, target, expected(4));
  const workers = await Promise.all([workerSnapshot(options, target), workerSnapshot(options, target)]);
  equal(workers, [expected(4), expected(4)], 'independent Node environments share the current generation');
  await version(5);
  equal(await workerSnapshot(options, target), expected(4), 'Worker teardown does not clear current shared assets');
  await Promise.all(browsers.map(value => value.close()));
  const nativePath = resolve(dirname(modulePath), 'build', 'huaibao.node');
  const [librarySha256, nativeSha256] = await Promise.all([libraryPath, nativePath].map(async file => createHash('sha256').update(await readFile(file)).digest('hex')));
  console.log(JSON.stringify({ passed: assertions, failed: 0, mode: release ? 'release' : 'dev', node: process.version, libraryPath, librarySha256, nativePath, nativeSha256, modulePath, collectedAt: new Date().toISOString(), realm: 'Moli embedded Document; Node main and Worker environments', requests, browserOracle: 'not used; native asset contract regression' }));
} finally {
  await Promise.allSettled(browsers.map(value => value.close()));
  server.closeAllConnections();
  await new Promise(done => server.close(done));
  /** 只删除本脚本独占且位于工作区临时根下的目录，不清理其他运行或用户fixture。 */
  if (runDir && dirname(runDir) === resolve(root, '.codex_artifacts')) await rm(runDir, { recursive: true, force: true });
}
