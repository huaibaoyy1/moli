import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { resolve } from 'node:path';
import { createRequire } from 'node:module';
import { Worker } from 'node:worker_threads';
import { readFile } from 'node:fs/promises';

const args = process.argv.slice(2);
const release = args.includes('--release');
assert(args.every(value => value === '--release' || !value.startsWith('--')) && args.filter(value => !value.startsWith('--')).length <= 1, 'usage: node-embed-regression.mjs [Core library] [--release]');
const libraryPath = resolve(args.find(value => !value.startsWith('--')) ?? `target/${release ? 'release' : 'quick-dev'}/huaibao.dll`);
const modulePath = resolve(release ? 'bindings/node/release/index.js' : 'bindings/node/index.js');
const require = createRequire(import.meta.url);
const { createBrowser } = require(modulePath);
const baseDir = resolve('Huaibao/resource-options-example');
const requests = [];
const barriers = [];
let assertions = 0;
let ticks = 0;
const browsers = [];

/** 比较实际值；参数为实际/期望/标签，返回空，失败抛断言；只记录真实结果。 */
function equal(actual, expected, label) { assert.deepEqual(actual, expected, label); assertions++; }
/** 断言操作真实拒绝；参数为Promise/错误模式，返回空，错误未传播时抛断言。 */
async function rejects(operation, pattern) { await assert.rejects(operation, pattern); assertions++; }
/** 启动独占HTTP fixture；参数为处理器，返回server/url，监听错误拒绝，收尾必须关闭。 */
async function listen(handler) {
  const server = createServer(handler);
  await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); });
  return { server, url: `http://127.0.0.1:${server.address().port}` };
}
/** 创建真实Core owner；无参数，返回Browser，原生初始化错误传播并统一登记收尾。 */
async function browser() { const value = await createBrowser({ libraryPath }); browsers.push(value); return value; }

const fixture = await listen((req, res) => {
  requests.push({ url: req.url, ua: req.headers['user-agent'] });
  res.setHeader('Content-Type', 'text/html');
  if (req.url.startsWith('/barrier')) {
    barriers.push(res);
    if (barriers.length === 2) { for (const item of barriers) item.end('<title>parallel</title>'); }
    else { setTimeout(() => { if (!res.writableEnded) { res.statusCode = 500; res.end('<title>barrier-timeout</title>'); } }, 8000).unref(); }
    return;
  }
  if (req.url.startsWith('/fixture')) return res.end('<!doctype html><title>node embed</title><link rel="stylesheet" href="/style.css"><script src="/assets/fixed.js"></script><script src="/assets/main.js?v=2"></script><script src="/ads/blocked.js"></script><body>fixture</body>');
  if (req.url.startsWith('/plain')) return res.end('<!doctype html><title>plain</title><body>plain</body>');
  res.setHeader('Content-Type', 'text/javascript');
  res.end('globalThis.networkResource = true;');
});
const proxyRequests = [[], []];
const proxies = await Promise.all(proxyRequests.map((records, index) => listen((req, res) => { records.push(req.url); res.setHeader('Content-Type', 'text/html'); res.end(`<title>proxy-${index}</title>`); })));
const heartbeat = setInterval(() => ticks++, 20);
try {
  const engine = await browser();
  const userAgent = 'MoliEmbedFixture/1.0';
  const profile = { navigator: { userAgent: 'IgnoredProfileFixture/9.0', languages: ['zh-CN', 'zh'], language: 'zh-CN', hardwareConcurrency: 6, deviceMemory: 16, maxTouchPoints: 2, doNotTrack: '1' } };
  const page = await engine.newPage({ baseDir, proxy: null, userAgent, fingerprint: { name: 'fixture', cap: 'shape', profile }, resources: { blockUrls: ['*://*/ads/*'], blockTypes: ['Stylesheet'], localDir: './local', local: [{ url: `${fixture.url}/assets/fixed.js*`, file: './fixed.js' }] } });
  equal(await page.evaluate('["__moliHostResolveInternalNodeReference","__moliHostBidiWindowRemoteValue"].map(name=>name in globalThis)'), [false, false], 'frontend host helpers stay off the page global');
  const speechNames = ['webkitSpeechGrammar', 'webkitSpeechGrammarList', 'webkitSpeechRecognition', 'webkitSpeechRecognitionError', 'webkitSpeechRecognitionEvent'];
  equal(await page.evaluate(`(${JSON.stringify(speechNames)}).map(name=>[name,typeof globalThis[name],globalThis[name]?.name])`), speechNames.map(name => [name, 'function', name === 'webkitSpeechRecognitionError' ? 'SpeechRecognitionErrorEvent' : name.slice(6)]), 'prefixed speech interfaces alias the standard constructors');
  equal(await page.evaluate(`(${JSON.stringify(speechNames)}).some(name=>('W'+name.slice(1)) in globalThis)`), false, 'Rust CamelCase aliases are not exposed to JavaScript');
  equal(await page.evaluate('(()=>{const node=document.createElement("div"),child=document.createElement("span");node.insertAdjacentText("beforeend","a");const added=node.insertAdjacentElement("beforeend",child);return [node.outerHTML,added===child]})()'), ['<div>a<span></span></div>', true], 'active insertAdjacentElement/Text remain available after unused bridge removal');
  equal((await page.goto(`${fixture.url}/fixture`)).url, `${fixture.url}/fixture`, 'actual goto URL');
  equal(await page.evaluate('({title:document.title,ready:document.readyState,fixed:globalThis.fixedValue,dir:globalThis.dirValue,network:globalThis.networkResource??false})'), { title: 'node embed', ready: 'complete', fixed: 'fixed-file', dir: 'directory', network: false }, 'native local and block');
  equal(requests.map(item => item.url), ['/fixture'], 'local and blocked HTTP count zero');
  equal(requests[0].ua, userAgent, 'top-level network identity ignores conflicting profile UA');
  equal(await page.evaluate('({ua:navigator.userAgent,languages:navigator.languages,hc:navigator.hardwareConcurrency,dm:navigator.deviceMemory,touch:navigator.maxTouchPoints,dnt:navigator.doNotTrack})'), { ua: userAgent, languages: ['zh-CN', 'zh'], hc: 6, dm: 16, touch: 2, dnt: '1' }, 'top-level UA and remaining native fingerprint');
  equal(await page.evaluate('let retained = 7; retained'), 7, 'multi-statement evaluation');
  equal(await page.evaluate('retained + 1'), 8, 'same realm lexical state');
  equal(await page.evaluate('Promise.resolve({answer:42})'), { answer: 42 }, 'native Promise await');
  equal(await page.evaluate('(()=>{const value={version:1};queueMicrotask(()=>{value.version=2});return Promise.resolve(value)})()'), { version: 2 }, 'fulfilled Promise is serialized after preceding microtasks');
  equal(await page.evaluate('(()=>{const f=function(){};f.value=4;return {empty:function(){},f,toJSON(){throw new Error("toJSON must not run")}}})()'), { empty: {}, f: { value: 4 }, toJSON: {} }, 'nested functions use own enumerable properties without calling toJSON');
  equal(await page.evaluate('({omitted:undefined,array:[undefined,1]})'), { array: [null, 1] }, 'undefined object values are omitted and array values become null');
  equal(await page.evaluate(`(async()=>{
    const f=document.createElement('iframe');document.body.appendChild(f);
    const frameValue=await f.contentWindow.eval('Promise.resolve(6)');
    const differentArray=f.contentWindow.Array!==Array;f.remove();
    const u=URL.createObjectURL(new Blob(['onmessage=event=>Promise.resolve(event.data+1).then(value=>postMessage(value))'],{type:'text/javascript'}));
    const w=new Worker(u);
    try {
      const workerValue=await new Promise((resolve,reject)=>{
        const timer=setTimeout(()=>reject(new Error('worker timeout')),5000);
        w.onmessage=event=>{clearTimeout(timer);resolve(event.data)};
        w.onerror=event=>{clearTimeout(timer);reject(new Error(event.message))};
        w.postMessage(6);
      });
      return {frameValue,differentArray,workerValue};
    } finally {w.terminate();URL.revokeObjectURL(u)}
  })()`), { frameValue: 6, differentArray: true, workerValue: 7 }, 'ordinary iframe and Worker Promise realms remain functional');
  equal(await page.evaluate('({kind:"undefined",value:3})'), { kind: 'undefined', value: 3 }, 'envelope does not consume user object');
  equal(await page.evaluate('undefined'), undefined, 'undefined');
  equal(Number.isNaN(await page.evaluate('NaN')), true, 'NaN');
  equal(await page.evaluate('Infinity'), Infinity, 'Infinity');
  equal(Object.is(await page.evaluate('-0'), -0), true, 'negative zero');
  equal(await page.evaluate('1234567890123456789n'), 1234567890123456789n, 'BigInt');
  await rejects(page.evaluate('throw new Error("embed-fixture-error")'), /embed-fixture-error/);
  await rejects(page.evaluate('(()=>{const value={};value.self=value;return value})()'), /serializ|exception|value|reference chain/i);
  await rejects(page.evaluate('(function(){return 1})'), /function|return|value/i);
  for (const [script, label] of [
    ['({nested:{value:Symbol("fixture")}})', 'nested Symbol'],
    ['({nested:{value:1n}})', 'nested BigInt'],
    ['({get value(){throw new Error("embed-getter-error")}})', 'throwing getter'],
  ]) {
    await rejects(page.evaluate(script), /serializ|exception|value|symbol|bigint|embed-getter-error|internal error/i);
    equal(await page.evaluate('1+2'), 3, `${label} rejection does not poison the next evaluation`);
  }
  await rejects(page.evaluate(() => 1), /source string/);
  await rejects(page.goto(`${fixture.url}/plain`, 'http://invalid'), /exactly|expects|URL/);
  await rejects(engine.newPage({ resources: { local: [{ url: '*', file: 'missing-fixture-file' }] } }), /local resource|No such|找不到|cannot find/i);
  await rejects(engine.newPage({ resources: { blockTypes: ['InvalidType'] } }), /unsupported resource type/);
  await rejects(engine.newPage({ fingerprint: { name: 'bad', cap: 'shape', file: 'missing', profile: {} } }), /exactly one/);
  await rejects(engine.newPage(new Date()), /plain JSON/);
  await rejects(engine.newPage({ extra: Symbol('fixture') }), /finite JSON/);
  await page.evaluate('document.cookie="embed=one";localStorage.setItem("persist","one")');
  await page.goto(`${fixture.url}/plain`);
  equal(await page.evaluate('({cookie:document.cookie,stored:localStorage.getItem("persist"),ua:navigator.userAgent})'), { cookie: 'embed=one', stored: 'one', ua: userAgent }, 'goto preserves Page storage and independent identity');
  const other = await engine.newPage();
  await other.goto(`${fixture.url}/plain`);
  equal(await other.evaluate('({cookie:document.cookie,stored:localStorage.getItem("persist")})'), { cookie: '', stored: null }, 'independent Page contexts');
  equal(await other.evaluate('navigator.userAgent === "MoliEmbedFixture/1.0"'), false, 'top-level identity does not leak');
  const order = [];
  await Promise.all([page.evaluate('new Promise(resolve=>setTimeout(()=>resolve("first"),150))').then(value => order.push(value)), other.evaluate('"second"').then(value => order.push(value))]);
  equal(order, ['second', 'first'], 'different Pages in one Browser advance independently');
  const independent = await browser();
  const peer = await independent.newPage();
  await Promise.all([page.goto(`${fixture.url}/barrier?a=1`), peer.goto(`${fixture.url}/barrier?b=1`)]);
  equal(barriers.length, 2, 'different Browsers enter HTTP barrier concurrently');
  equal(await page.evaluate('document.title'), 'parallel', 'first barrier fulfilled');
  equal(await peer.evaluate('document.title'), 'parallel', 'second barrier fulfilled');
  equal(ticks > 0, true, 'Node event loop remains responsive');
  const profileFile = resolve('D:/Chrome_forAI/script/Finerprints/43c829.json');
  const source = JSON.parse(await readFile(profileFile, 'utf8'));
  const full = await engine.newPage({ userAgent, fingerprint: { name: '_main155', cap: 'shape', file: profileFile } });
  await full.goto(`${fixture.url}/plain`);
  equal(await full.evaluate('({ua:navigator.userAgent,hc:navigator.hardwareConcurrency,dm:navigator.deviceMemory,languages:navigator.languages})'), { ua: userAgent, hc: source.navigator.hardwareConcurrency, dm: source.navigator.deviceMemory, languages: source.navigator.languages }, 'real profile retains hardware/languages but not UA ownership');
  equal(await full.evaluate('document.featurePolicy.features()'), source.featurePolicy.features.split(','), 'real profile FeaturePolicy instance');
  equal(await full.evaluate('(()=>{const gl=document.createElement("canvas").getContext("webgl2");return [Object.prototype.toString.call(gl.getParameter(3386)),Object.prototype.toString.call(gl.getParameter(33901))]})()'), ['[object Int32Array]', '[object Float32Array]'], 'WebGL native typed arrays');
  equal(await full.evaluate('(()=>{const ctx=document.createElement("canvas").getContext("2d");const gradient=ctx.createLinearGradient(0,0,10,10);gradient.addColorStop(0,"red");return true})()'), true, 'Canvas factory valid receiver');
  equal(await full.evaluate('(()=>{const canvas=document.createElement("canvas");canvas.width=canvas.height=5;return canvas.toDataURL()})()'), source.canvas.dataurl.shape['5'], 'Canvas data URL configured bytes');
  equal(await full.evaluate('(async()=>{const context=new OfflineAudioContext(1,5000,44100);const buffer=await context.startRendering();return Array.from(buffer.getChannelData(0).slice(0,9),value=>Number.isNaN(value)?"NaN":value)})()'), source.canvas.Audioredings.shape.split(',').map(value => value === 'NaN' ? value : Math.fround(Number(value))), 'Audio configured readings');
  const proxyPages = await Promise.all(proxies.map(proxy => engine.newPage({ proxy: proxy.url })));
  const proxyNavigation = await Promise.all(proxyPages.map(page => page.goto('http://moli-embed-fixture.invalid/plain')));
  console.log(JSON.stringify({ proxyNavigation, proxyRequests, proxyStates: await Promise.all(proxyPages.map(page => page.evaluate('({url:location.href,title:document.title,ready:document.readyState})'))) }));
  equal(await proxyPages[0].evaluate('document.title'), 'proxy-0', 'first Page proxy');
  equal(await proxyPages[1].evaluate('document.title'), 'proxy-1', 'second Page proxy');
  equal(proxyRequests.map(records => records.length), [1, 1], 'per-Page proxy real HTTP counts');
  const denied = await engine.newPage({ resources: { blockUrls: [`${fixture.url}/denied`] } });
  await rejects(denied.goto(`${fixture.url}/denied`), /BLOCKED|blocked/i);
  equal(requests.filter(item => item.url === '/denied').length, 0, 'main navigation explicit block');
  const closedProxy = await listen((req, res) => res.end('unused'));
  const unavailable = closedProxy.url;
  await new Promise(done => closedProxy.server.close(done));
  const badProxy = await engine.newPage({ proxy: unavailable });
  await rejects(badProxy.goto('http://moli-embed-fixture.invalid/plain'), /connect|proxy|refused|error/i);
  const pending = other.evaluate('Promise.resolve(99)');
  const close = other.close();
  equal(await pending, 99, 'close waits queued operation');
  equal(await close, undefined, 'Page close returns void');
  await other.close();
  await rejects(other.evaluate('1'), /closed/);
  await rejects(other.goto(`${fixture.url}/plain`), /closed/);
  const closingHost = await browser();
  const closingHostPage = await closingHost.newPage();
  const queuedBeforeClose = closingHostPage.evaluate('Promise.resolve(101)');
  const hostClosed = closingHost.close();
  equal(await queuedBeforeClose, 101, 'Browser close preserves previously queued ordinary operation');
  equal(await hostClosed, undefined, 'Browser close drains ordinary queue after independent broker cancellation');
  equal(await independent.close(), undefined, 'Browser close returns void');
  await independent.close();
  await rejects(peer.evaluate('1'), /closed/);
  await rejects(independent.newPage(), /closed/);
  const native = require(release ? '../bindings/node/release/build/huaibao.node' : '../bindings/node/build/huaibao.node');
  const created = native.createEngine();
  equal(created instanceof Promise, true, 'ABI2 owner creation is asynchronous');
  const handle = await created;
  await rejects(native.call(handle, 'not JSON'), /invalid request JSON/);
  await rejects(native.call(handle, '{"op":"unknown"}'), /invalid engine command/);
  equal(JSON.parse(await native.call(handle, '{"op":"closeEngine"}')), null, 'ABI direct cleanup');
  await new Promise((done, fail) => {
    const worker = new Worker(`const {parentPort}=require('node:worker_threads');const {createBrowser}=require(${JSON.stringify(modulePath)});(async()=>{const browser=await createBrowser({libraryPath:${JSON.stringify(libraryPath)}});const page=await browser.newPage();parentPort.postMessage(await page.evaluate('2+3'));})().catch(error=>{throw error});`, { eval: true });
    worker.once('message', value => { try { equal(value, 5, 'Node Worker loads native boundary'); } catch (error) { fail(error); } });
    worker.once('error', fail);
    worker.once('exit', code => code === 0 ? done() : fail(new Error(`Worker exited ${code}`)));
  });
  const observer = await browser();
  if (release) {
    equal(typeof observer.runtimeStats, 'undefined', 'release wrapper has no diagnostics method');
    const types = await readFile(resolve('bindings/node/release/index.d.ts'), 'utf8');
    equal(/RuntimeStats|runtimeStats/.test(types), false, 'release declarations have no diagnostics type or method');
    await rejects(observer._call({ op: 'runtimeStats' }), /invalid engine command|unknown variant/i);
    await Promise.all(browsers.filter(value => value !== observer).map(value => value.close()));
  } else {
    equal(typeof observer.runtimeStats, 'function', 'dev wrapper exposes diagnostics');
    equal((await observer.runtimeStats()).registeredIsolates > 0, true, 'runtime diagnostics observes active Page isolates');
    await Promise.all(browsers.filter(value => value !== observer).map(value => value.close()));
    const released = await observer.runtimeStats();
    equal(released.registeredIsolates, 0, 'all business isolates unregistered after close');
    equal(released.liveEngineHandles, 1, 'only diagnostic engine remains');
  }
  await observer.close();
  console.log(JSON.stringify({ passed: assertions, failed: 0, mode: release ? 'release' : 'dev', node: process.version, realm: 'Moli embedded Document; Node main and Worker environments', collectedAt: new Date().toISOString(), libraryPath, modulePath, browserOracle: 'not used', proxyRequests, actualHTTPBarrierArrivals: barriers.length }));
} finally {
  clearInterval(heartbeat);
  await Promise.allSettled(browsers.map(value => value.close()));
  for (const { server } of [fixture, ...proxies]) { server.closeAllConnections(); await new Promise(done => server.close(done)); }
}
