/** 原生结果合同示例；参数--rounds=N为1至100轮，错误退出非零；从仓库根运行，依赖quick DLL与Node addon，结束关闭全部资源。 */
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {startFixture} from './fixture.mjs';

const {createBrowser} = createRequire(import.meta.url)('../../../bindings/node');
const libraryPath = resolve(process.env.MOLI_EMBED_LIBRARY ?? 'target/quick-dev/huaibao.dll');
const rounds = Number(process.argv.find(value => value.startsWith('--rounds='))?.slice(9) ?? 5);
assert(Number.isInteger(rounds) && rounds >= 1 && rounds <= 100);
const fixture = await startFixture();
const template = fixture.source.split('}).apply(null,')[0];
const hash = value => createHash('sha256').update(value).digest('hex');

/** 生成自有固定候选脚本；end/level为边界、target为摘要，返回脚本，不执行；非法level用于验证真正错误。 */
function source(end, level, target) { return `${template}}).apply(null, [999, ${end}, 255, "000", ${level}, 1, "prefix", 1.0, "${target}"]);`; }

const hit = source(32, 2, hash('prefix103'));
const miss = source(32, 2, hash('prefix9d40'));
const cases = [
  {name: 'hit-starts-at-zero', sources: [hit, hit], value: 'prefix103'},
  {name: 'miss-is-false', sources: [miss, miss], value: false},
  {name: 'script-end-extends-floor', sources: [source(50000, 2, hash('prefix9d40'))], value: 'prefix9d40'},
  {name: 'batch-uses-global-end', sources: [miss, source(50000, 2, hash('prefix9d40'))], value: 'prefix9d40'},
  {name: 'integer-timing-is-native', sources: [hit.replace('1.0', '1')], value: 'prefix103'},
  {name: 'integer-timing-miss-is-false', sources: [miss.replace('1.0', '1')], value: false},
  {name: 'invalid-is-error', sources: [source(32, 99, hash('prefix103'))], error: true},
];
let browser;
const results = [];
try {
  browser = await createBrowser({libraryPath});
  for (let round = 0; round < rounds; round++) for (const test of cases) {
    const page = await browser.newPage({workerBackends: {fileChecksum: 'native'}});
    try {
      await page.goto(fixture.url);
      const baseline = await browser.runtimeStats();
      let timeout;
      const start = performance.now();
      const first = await Promise.race([
        page.evaluate(`new Promise(resolve => {
          globalThis.results = []; globalThis.workers = [];
          ${JSON.stringify(test.sources)}.forEach((source, index) => {
            const url = URL.createObjectURL(new Blob([source], {type:'application/javascript'}));
            const worker = new Worker(url); workers.push(worker);
            worker.onmessage = event => { const value = {index, data:event.data, type:typeof event.data, trusted:event.isTrusted, message:event instanceof MessageEvent, target:event.target === worker}; results.push(value); resolve(value); };
            worker.onerror = event => { event.preventDefault(); const value = {index, error:true, event:event instanceof ErrorEvent}; results.push(value); resolve(value); };
          });
        })`),
        new Promise((_, reject) => { timeout = setTimeout(() => reject(new Error('native result host timeout')), 3000); }),
      ]).finally(() => clearTimeout(timeout));
      const elapsedMs = performance.now() - start;
      await delay(20);
      assert.equal((await page.evaluate('results')).length, 1);
      assert.equal((await browser.runtimeStats()).registeredIsolates, baseline.registeredIsolates);
      if (test.error) assert.deepEqual(first, {index: 0, error: true, event: true});
      else assert.deepEqual(first, {index: 0, data: test.value, type: typeof test.value, trusted: true, message: true, target: true});
      results.push({round, name: test.name, elapsedMs: +elapsedMs.toFixed(2)});
    } finally { await page.close(); }
  }
  console.log(JSON.stringify({passed: true, libraryPath, sha256: hash(await readFile(libraryPath)), rounds, results}));
} finally {
  await browser?.close();
  await fixture.close();
}
