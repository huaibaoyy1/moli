import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { Cdp } from './quick-page.mjs';

const libraryPath = resolve(process.argv[2] ?? 'target/quick-dev/huaibao.dll');
const { createBrowser } = createRequire(import.meta.url)(resolve('bindings/node/index.js'));
const requests = [];
const checks = [];
const samples = {};
const server = createServer((req, res) => {
  requests.push({ url: req.url, headers: req.headers });
  res.setHeader('Content-Type', 'text/html');
  res.setHeader('Accept-CH', 'Sec-CH-UA-Full-Version-List, Sec-CH-UA-Arch, Sec-CH-UA-Bitness');
  res.end('<!doctype html><title>page-options</title><body>native fixture</body>');
});
let browser;
let failure;

/** 比较原生结果；参数为实际值、期望值及标签，无返回值；不匹配抛断言，只登记真实检查。 */
function equal(actual, expected, label) { assert.deepEqual(actual, expected, label); checks.push(label); }
/** 限定宿主等待；参数为Promise及标签，返回结果，超时拒绝；超时不代表取消Core操作。 */
async function bounded(operation, label) {
  let timer;
  try { return await Promise.race([operation, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error(`page options timeout: ${label}`)), 15000); })]); }
  finally { clearTimeout(timer); }
}
/** 创建同一份配置的独立身份；参数version/limit指定版本与显示上限，返回PageOptions；不读取文件，不模拟标准API。 */
function options(version, limit) {
  return {
    proxy: null, userAgent: `Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/${version}.0.0.0 Safari/537.36`, acceptLanguage: 'zh-CN,zh;q=0.9',
    userAgentData: { brands: [{ brand: 'Chromium', version: String(version) }], mobile: false, platform: 'Windows', platformVersion: '19.0.0', architecture: 'x86', model: '', bitness: '64', wow64: false, uaFullVersion: `${version}.0.1.2`, fullVersionList: [{ brand: 'Chromium', version: `${version}.0.1.2` }], formFactors: ['Desktop'] },
    memory: { jsHeapSizeLimit: limit },
    fingerprint: { name: 'conflicting-profile', cap: 'shape', profile: { navigator: { userAgent: 'IgnoredProfile/777', userAgentData: { brands: [{ brand: 'Wrong', version: '777' }], platform: 'Wrong', mobile: true }, languages: ['zh-CN', 'zh'], language: 'zh-CN', platform: 'Win32', hardwareConcurrency: 6, deviceMemory: 16 }, performance: { memory: { jsHeapSizeLimit: 1 } } } },
  };
}
const identityProbe = `(async()=>({ua:navigator.userAgent,data:navigator.userAgentData.toJSON(),high:await navigator.userAgentData.getHighEntropyValues(['architecture','bitness','uaFullVersion','fullVersionList','platformVersion','wow64','formFactors']),limit:performance.memory.jsHeapSizeLimit,consoleLimit:console.memory.jsHeapSizeLimit,languages:navigator.languages,hc:navigator.hardwareConcurrency,dm:navigator.deviceMemory,tag:Object.prototype.toString.call(navigator.userAgentData)}))()`;
/** 检查身份与请求共同来源；参数为快照和配置，返回空，差异抛断言；高熵通过原生Promise读取。 */
function identity(actual, config, label) {
  equal(actual.ua, config.userAgent, `${label}: userAgent`);
  equal(actual.data, { brands: config.userAgentData.brands, mobile: false, platform: 'Windows' }, `${label}: UAData low entropy`);
  for (const field of ['architecture', 'bitness', 'uaFullVersion', 'fullVersionList', 'platformVersion', 'wow64', 'formFactors']) equal(actual.high[field], config.userAgentData[field], `${label}: ${field}`);
  equal([actual.limit, actual.consoleLimit], [config.memory.jsHeapSizeLimit, config.memory.jsHeapSizeLimit], `${label}: heap limits`);
  equal([actual.languages, actual.hc, actual.dm], [['zh-CN', 'zh'], 6, 16], `${label}: retained fingerprint fields`);
  equal(actual.tag, '[object NavigatorUAData]', `${label}: native UAData`);
}

try {
  await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); });
  const url = `http://127.0.0.1:${server.address().port}`;
  browser = await createBrowser({ libraryPath });
  const firstOptions = options(150, 4395630592);
  const secondOptions = options(151, 2000000000);
  const first = await browser.newPage(firstOptions);
  const second = await browser.newPage(secondOptions);
  for (const [page, config, label] of [[first, firstOptions, 'first'], [second, secondOptions, 'second']]) {
    await bounded(page.goto(`${url}/${label}`), `${label} goto`);
    samples[label] = await bounded(page.evaluate(identityProbe), label);
    identity(samples[label], config, label);
    const headers = requests.find(item => item.url === `/${label}`).headers;
    equal(headers['user-agent'], config.userAgent, `${label}: HTTP UA`);
    equal(headers['sec-ch-ua'], `"Chromium";v="${config.userAgentData.brands[0].version}"`, `${label}: HTTP brands`);
    equal([headers['sec-ch-ua-mobile'], headers['sec-ch-ua-platform']], ['?0', '"Windows"'], `${label}: HTTP low entropy`);
    await page.evaluate(`fetch(${JSON.stringify(`${url}/${label}-fetch`)}).then(response=>response.text())`);
    const fetchHeaders = requests.find(item => item.url === `/${label}-fetch`).headers;
    equal([fetchHeaders['user-agent'], fetchHeaders['sec-ch-ua']], [headers['user-agent'], headers['sec-ch-ua']], `${label}: fetch identity`);
  }
  identity(await first.evaluate(identityProbe), firstOptions, 'first after second Page');
  samples.frame = await first.evaluate(`(async()=>{const frame=document.createElement('iframe');document.body.appendChild(frame);try{return {value:await frame.contentWindow.eval(${JSON.stringify(identityProbe)}),borrowed:Object.getOwnPropertyDescriptor(Performance.prototype,'memory').get.call(frame.contentWindow.performance).jsHeapSizeLimit}}finally{frame.remove()}})()`);
  identity(samples.frame.value, firstOptions, 'iframe');
  equal(samples.frame.borrowed, firstOptions.memory.jsHeapSizeLimit, 'borrowed getter uses receiver Realm');
  samples.worker = await bounded(first.evaluate(`(async()=>{const code=${JSON.stringify(`onmessage=async()=>postMessage({ua:navigator.userAgent,data:navigator.userAgentData.toJSON(),high:await navigator.userAgentData.getHighEntropyValues(['uaFullVersion','fullVersionList']),memory:'memory' in performance})`)};const url=URL.createObjectURL(new Blob([code],{type:'text/javascript'}));const worker=new Worker(url);try{return await new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(new Error('worker timeout')),5000);worker.onmessage=event=>{clearTimeout(timer);resolve(event.data)};worker.onerror=event=>{clearTimeout(timer);reject(new Error(event.message))};worker.postMessage(0)})}finally{worker.terminate();URL.revokeObjectURL(url)}})()`), 'worker');
  equal(samples.worker.ua, firstOptions.userAgent, 'Worker UA');
  equal(samples.worker.data, samples.first.data, 'Worker UAData');
  equal(samples.worker.high.uaFullVersion, firstOptions.userAgentData.uaFullVersion, 'Worker high entropy');
  equal(samples.worker.memory, false, 'Worker does not gain Window MemoryInfo');
  const profileOnly = await browser.newPage({ fingerprint: firstOptions.fingerprint });
  const defaults = await browser.newPage();
  equal(await profileOnly.evaluate('[navigator.userAgent,performance.memory.jsHeapSizeLimit]'), await defaults.evaluate('[navigator.userAgent,performance.memory.jsHeapSizeLimit]'), 'profile does not select UA or heap limit');
  const uaOnly = await browser.newPage({ userAgent: 'IndependentFixture/2.0' });
  await uaOnly.goto(`${url}/ua-only`);
  const uaOnlyHeader = requests.find(item => item.url === '/ua-only').headers;
  equal(uaOnlyHeader['user-agent'], 'IndependentFixture/2.0', 'UA-only HTTP UA');
  equal((uaOnlyHeader['sec-ch-ua'] ?? '').includes('154'), false, 'wreq cannot backfill Chrome154 brands');
  equal(await uaOnly.evaluate('navigator.userAgentData.brands'), [], 'UA-only custom agent has no stale Chromium brands');
  samples.memory = await first.evaluate(`(async()=>{const before=performance.memory;const snapshot=value=>({used:value.usedJSHeapSize,total:value.totalJSHeapSize,limit:value.jsHeapSizeLimit});const initial=snapshot(before);globalThis.retainedHeap=Array.from({length:200000},(_,i)=>({i,text:'native heap '+i}));await new Promise(resolve=>setTimeout(resolve,80));return {before:initial,after:snapshot(performance.memory),console:snapshot(console.memory)}})()`);
  equal(samples.memory.after.used > samples.memory.before.used, true, 'used heap reflects real allocation');
  equal(samples.memory.after.total >= samples.memory.after.used, true, 'total heap contains used heap');
  equal([samples.memory.after.limit, samples.memory.console.limit], [firstOptions.memory.jsHeapSizeLimit, firstOptions.memory.jsHeapSizeLimit], 'allocation keeps visible configured limit');
  equal(samples.memory.after, samples.memory.console, 'console/performance share native sample');
  for (const [config, pattern] of [
    [{ userAgent: 'bad\r\nInjected: yes' }, /userAgent|header|control/i], [{ userAgent: '' }, /empty/],
    [{ userAgentData: firstOptions.userAgentData }, /userAgent/], [{ memory: {} }, /jsHeapSizeLimit/],
    [{ memory: { jsHeapSizeLimit: 1, extra: 2 } }, /unknown field/], [{ unknownPageField: 1 }, /unknown field/],
    ...[0, -1, 1.5, '4395630592', null, Number.MAX_SAFE_INTEGER + 1].map(value => [{ memory: { jsHeapSizeLimit: value } }, /positive safe integer/]),
  ]) { await assert.rejects(browser.newPage(config), pattern); checks.push('invalid configuration rejected'); }
  equal(await first.evaluate('navigator.userAgent'), firstOptions.userAgent, 'rejected options do not poison existing Page');
  await assert.rejects(browser.newPage({ fingerprint: { name: 'invalid-language', cap: 'shape', profile: { navigator: { languages: ['zh-CN\r\nInjected: yes'] } } } }), /acceptLanguage/);
  checks.push('profile language retains header injection validation');
  if (process.argv[3]) {
    const version = await (await fetch(`${process.argv[3]}/json/version`)).json();
    const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 10000);
    const contexts = [];
    try {
      for (const [config, label] of [[firstOptions, 'cdp-first'], [secondOptions, 'cdp-second']]) {
        const { browserContextId } = await cdp.send('Target.createBrowserContext', { proxyServer: '', disposeOnDetach: true });
        contexts.push(browserContextId);
        const { proxy, ...pageOptions } = config;
        const { targetId } = await cdp.send('Target.createTarget', { browserContextId, url: 'about:blank' });
        const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
        await cdp.send('Emulation.setHuaibaoPageOptions', { browserContextId, ...pageOptions }, sessionId);
        await cdp.send('Page.enable', {}, sessionId);
        await cdp.send('Page.navigate', { url: `${url}/${label}` }, sessionId);
        const result = await cdp.send('Runtime.evaluate', { expression: identityProbe, returnByValue: true, awaitPromise: true }, sessionId);
        equal(result.exceptionDetails, undefined, `${label}: evaluation`);
        identity(result.result.value, config, label);
        const headers = requests.find(item => item.url === `/${label}`).headers;
        equal([headers['user-agent'], headers['sec-ch-ua']], [config.userAgent, `"Chromium";v="${config.userAgentData.brands[0].version}"`], `${label}: HTTP identity`);
        await assert.rejects(cdp.send('Emulation.setHuaibaoPageOptions', { browserContextId, userAgent: 'ShouldNotApply/1', memory: { jsHeapSizeLimit: 0 } }, sessionId), /InvalidParams/);
        await assert.rejects(cdp.send('Emulation.setHuaibaoPageOptions', { browserContextId, userAgent: 'ShouldNotApply/1', fingerprint: { name: 'invalid-language', cap: 'shape', profile: { navigator: { languages: ['zh-CN\r\nInjected: yes'] } } } }, sessionId), /acceptLanguage/);
        checks.push(`${label}: rejected invalid memory and profile header injection`);
        await cdp.send('Page.navigate', { url: `${url}/${label}-after-rejection` }, sessionId);
        const unchanged = await cdp.send('Runtime.evaluate', { expression: '[navigator.userAgent,performance.memory.jsHeapSizeLimit]', returnByValue: true }, sessionId);
        equal(unchanged.result.value, [config.userAgent, config.memory.jsHeapSizeLimit], `${label}: invalid update is atomic`);
      }
    } finally { for (const browserContextId of contexts) await cdp.send('Target.disposeBrowserContext', { browserContextId }); cdp.socket.close(); }
  }
} catch (error) { failure = error; }
finally { try { await browser?.close(); } finally { server.closeAllConnections(); await new Promise(done => server.close(done)); } }
const report = { collectedAt: new Date().toISOString(), sut: { libraryPath, sha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex') }, oracle: '未采集：本脚本仅测试被测Moli原生配置合同', checks, samples, requests, failure: failure?.stack ?? null };
await writeFile(process.argv[4] ?? 'doc/evidence/PAGE_OPTIONS_20261016_CORE.json', JSON.stringify(report, null, 2));
console.log(JSON.stringify({ assertions: checks.length, failure: report.failure }));
if (failure) throw failure;
