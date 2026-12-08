import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as delay } from 'node:timers/promises';
import { createBrowser } from '../index.js';
import { createRequire } from 'node:module';
import { loadConfig } from './concurrent.mjs';

const args = process.argv.slice(2);
const config = await loadConfig(fileURLToPath(new URL('./concurrent.options.json', import.meta.url)));
const rounds = Number(args.find(value => value.startsWith('--rounds='))?.split('=')[1] ?? 3);
const restMs = Number(args.find(value => value.startsWith('--rest-ms='))?.split('=')[1] ?? 3000);
const blank = args.includes('--blank');
const diagnostics = args.includes('--diagnostics');
const optimize = args.includes('--optimize-heaps');
assert(Number.isInteger(rounds) && rounds > 0, 'rounds必须为正整数');
assert(Number.isFinite(restMs) && restMs >= 0, 'rest-ms必须非负');
assert(args.every(value => ['--blank', '--diagnostics', '--optimize-heaps'].includes(value) || /^--(?:rounds|rest-ms|concurrency|hold-ms)=/.test(value)), '未知诊断参数');
assert(!optimize || diagnostics, '--optimize-heaps必须同时启用--diagnostics');

/** 无参数；返回同进程RSS/Node堆MiB和JS活跃资源类别，不触发GC或修改工作集；资源类别不代表Rust线程数。 */
function memory() {
  const value = process.memoryUsage();
  const mib = bytes => Math.round(bytes / 1024 / 1024 * 100) / 100;
  return { rssMiB: mib(value.rss), nodeHeapMiB: mib(value.heapUsed), nodeExternalMiB: mib(value.external), nodeResources: process.getActiveResourcesInfo() };
}

const options = blank ? { ...config.options, resources: { ...config.options.resources, local: config.options.resources.local.map(rule => rule.url === config.url ? { url: rule.url, contentType: 'text/html', body: '<!doctype html><title>blank-control</title><body>blank</body>' } : rule) } } : config.options;
let peakRssMiB = 0;
let active = 0;
let round = 0;
let roundPeak = 0;
const rows = [];
const observer = diagnostics ? await createBrowser(config.libraryPath ? { libraryPath: config.libraryPath } : {}) : null;
let probe = null;
if (observer) {
  try {
    assert.equal(typeof observer.runtimeStats, 'function', 'memory diagnostics requires the dev Node wrapper');
    await observer.runtimeStats();
    probe = createRequire(import.meta.url)('../build/memory-probe.node');
  } catch (error) { await observer.close(); throw new Error('内存诊断需要dev/quick DLL和memory-probe.node；release不提供诊断', { cause: error }); }
}
/** 参数为阶段名；返回内存快照并记录真实采样峰值，不卸载DLL、不强制GC或trim。 */
function sample(phase) {
  const value = memory();
  peakRssMiB = Math.max(peakRssMiB, value.rssMiB);
  roundPeak = Math.max(roundPeak, value.rssMiB);
  console.log(JSON.stringify({ phase, round, active, peakRssMiB, roundPeakRssMiB: roundPeak, ...value }));
  return value;
}

/** 参数为无活跃业务Page的阶段；返回RSS与原生注册/Windows heap快照；诊断observer本身占一个engine，统计失败明确报错，不扫描浏览器对象。 */
async function checkpoint(phase) {
  const value = sample(phase);
  if (!observer) return value;
  const native = await observer.runtimeStats();
  assert.equal(native.registeredIsolates, 0, 'checkpoint时业务isolate必须全部退出');
  assert.equal(native.liveEngineHandles, 1, 'checkpoint只能剩诊断observer的engine');
  const heap = probe.snapshot();
  console.log(JSON.stringify({ checkpoint: phase, round, native, heap }));
  if (optimize && phase === 'round-closed') {
    assert.equal(native.registeredIsolates, 0, '只能在业务isolate清零后进行空闲堆对照');
    const maintenance = probe.optimizeFreeHeap();
    const after = probe.snapshot();
    console.log(JSON.stringify({ allocatorMaintenance: true, round, maintenance, after }));
  }
  return { ...value, native, heap };
}

console.log(JSON.stringify({ pid: process.pid, node: process.version, mode: blank ? 'blank-control' : 'saved-page', concurrency: config.concurrency, holdMs: config.holdMs, rounds, restMs, diagnostics, optimize, library: config.libraryPath ?? process.env.MOLI_EMBED_LIBRARY ?? resolve('bindings/node/build/moli_embed.dll'), at: new Date().toISOString() }));
await checkpoint('baseline');
const timer = setInterval(() => sample('sample'), 1000);
try {
  /** 各轮仅在前轮全部关闭后开始；每任务独立观察/关闭，轮间驻留值用于识别持续累积，不改现有交互脚本的退出语义。 */
  for (round = 1; round <= rounds; round++) {
    roundPeak = memory().rssMiB;
    let errors = 0;
    await Promise.all(Array.from({ length: config.concurrency }, async () => {
      const browser = await createBrowser(config.libraryPath ? { libraryPath: config.libraryPath } : {});
      active++;
      try {
        const page = await browser.newPage(options);
        await page.goto(config.url);
        await page.evaluate('document.readyState');
        sample('ready');
        await delay(config.holdMs);
      } catch (error) { errors++; console.error(`[round ${round}] ${error.message}`); }
      finally { await browser.close(); active--; sample('closed'); }
    }));
    const immediate = await checkpoint('round-closed');
    await delay(restMs);
    const settled = await checkpoint('round-settled');
    rows.push({ round, errors, peakRssMiB: roundPeak, immediate, settled });
    if (errors) process.exitCode = 1;
  }
} finally { clearInterval(timer); if (observer) await observer.close(); }
console.log(JSON.stringify({ summary: true, mode: blank ? 'blank-control' : 'saved-page', active, peakRssMiB, rounds: rows, at: new Date().toISOString() }));
