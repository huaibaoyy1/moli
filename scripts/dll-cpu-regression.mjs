import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';

const require = createRequire(import.meta.url), release = process.argv.includes('--release');
const { createBrowser } = require(release ? '../bindings/node/release/index.js' : '../bindings/node/index.js');
const libraryPath = resolve(release ? 'target/release/huaibao.dll' : 'target/quick-dev/huaibao.dll');
const browser = await createBrowser({ libraryPath });
let other, page, recording = false, checks = 0;
try {
  if (release) {
    assert.equal(browser.huaibao, undefined); checks++;
    await assert.rejects(browser._control({ op: 'diagnosticCpuStart' })); checks++;
    await assert.rejects(browser._control({ op: 'diagnosticCpuStop' })); checks++;
    page = await browser.newPage();
    assert.equal(await page.evaluate('6*7'), 42); checks++;
    assert.equal(await page.evaluate('typeof huaibao.webidl.webidlinstall'), 'function'); checks++;
    assert.equal(await page.evaluate('typeof huaibao.diagnostics'), 'undefined'); checks++;
  } else {
    const cpu = browser.huaibao.diagnostics.cpu;
    await assert.rejects(cpu.stop(), /not active/); checks++;
    await assert.rejects(browser._control({ op: 'diagnosticCpuStart', extra: 1 }), /only op/); checks++;
    assert.equal((await cpu.start()).started, true); recording = true; checks++;
    other = await createBrowser({ libraryPath });
    await assert.rejects(other.huaibao.diagnostics.cpu.start(), /already active/); checks++;
    page = await other.newPage({ resources: { local: [{ url: "https://moli.cpu.fixture/", body: "<title>CPU fixture</title><div>local</div>", contentType: "text/html" }] } });
    await page.goto('https://moli.cpu.fixture/');
    assert.equal(await page.evaluate('Promise.resolve(7)'), 7); checks++;
    assert.equal(await page.evaluate('typeof huaibao.diagnostics'), 'undefined'); checks++;
    assert.equal(await page.evaluate('function cpuFixture(){let s=0;for(let i=0;i<2000000;i++)s+=Math.sqrt(i);return s>0;}cpuFixture();'), true); checks++;
    assert.equal(await page.evaluate(`new Promise((resolve,reject)=>{const frame=document.createElement('iframe');frame.onload=()=>resolve(frame.contentDocument.title==='cpu-ok');frame.onerror=()=>reject(Error('frame failed'));frame.srcdoc='<script>function iframeCpuFixture(){let s=0;for(let i=0;i<2000000;i++)s+=Math.sqrt(i);return s>0;}document.title=iframeCpuFixture()?"cpu-ok":"cpu-bad";</script>';document.body.appendChild(frame);})`), true); checks++;
    assert.equal(await page.evaluate(`new Promise((resolve,reject)=>{const url=URL.createObjectURL(new Blob(['let s=0;for(let i=0;i<2000000;i++)s+=Math.sqrt(i);postMessage(s>0);']));const worker=new Worker(url);worker.onmessage=event=>{worker.terminate();URL.revokeObjectURL(url);resolve(event.data);};worker.onerror=()=>reject(Error('worker failed'));})`), true); checks++;
    await page.close(); page = null;
    const result = await other.huaibao.diagnostics.cpu.stop(); recording = false;
    assert.equal(result.dataLoss, false); checks++;
    assert(result.profiles.length >= 2); checks++;
    assert(result.profiles.reduce((sum, item) => sum + item.samples, 0) > 0); checks++;
    for (const item of result.profiles) { assert(Number.isSafeInteger(item.isolateId)); assert(Array.isArray(item.profile.nodes)); assert(Array.isArray(item.profile.samples)); assert.equal(item.profile.samples.length, item.profile.timeDeltas.length); } checks++;
    await assert.rejects(cpu.stop(), /not active/); checks++;
    assert.equal((await cpu.start()).started, true); recording = true;
    const empty = await cpu.stop(); recording = false;
    assert.deepEqual(empty, { profiles: [], dataLoss: false }); checks++;
  }
  console.log(JSON.stringify({ release, checks, libraryPath, passed: true }));
} finally {
  try { if (recording) await browser.huaibao.diagnostics.cpu.stop(); }
  finally { try { await page?.close(); } finally { try { await other?.close(); } finally { await browser.close(); } } }
}
