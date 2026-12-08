import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { startFixture } from './api-ownership-fixture.mjs';

const args = process.argv.slice(2);
const baseline = args.includes('--baseline');
const release = args.includes('--release');
const label = baseline ? 'BEFORE' : release ? 'RELEASE' : 'QUICK';
const { createBrowser } = createRequire(import.meta.url)(resolve(release ? 'bindings/node/release/index.js' : 'bindings/node/index.js'));
const libraryPath = resolve(`target/${release ? 'release' : 'quick-dev'}/huaibao.dll`);
const output = { libraryPath, librarySha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex'), collectedAt: new Date().toISOString(), probes: {} };
const contracts = ['event', 'performance', 'canvas', 'audio', 'navigation-svg-attr', 'storage-observer', 'worker', 'factory', 'detached', 'popup', 'trusted'];
const fixture = await startFixture();
let browser;
try {
  browser = await createBrowser({ libraryPath });
  const page = await browser.newPage();
  await page.goto(fixture.url);
  for (const name of ['instance', ...baseline ? [] : contracts]) {
    const file = name === 'instance' ? 'scripts/instance-ownership-probe.js' : name === 'trusted' ? 'scripts/trusted-events-probe.js' : `scripts/${name}-ownership-probe.js`;
    try { output.probes[name] = await page.evaluate(await readFile(file, 'utf8')); }
    catch (error) { output.probes[name] = { failures: [`probe exception: ${error.message}`] }; }
  }
} finally { try { await browser?.close(); } finally { await fixture.close(); } }
if (!baseline) {
  const oracle = JSON.parse(await readFile('doc/evidence/API_OWNERSHIP_20261015_ORACLE.json', 'utf8'));
  const rows = new Map(oracle.rows.map(row => [row.name, row]));
  output.extraOwnProperties = (output.probes.instance.rows || []).flatMap(row => {
    const expected = rows.get(row.name);
    if (!expected?.own || !row.own) return [];
    const keys = new Set(expected.own.map(value => value.key));
    const extra = row.own.filter(value => !keys.has(value.key)).map(value => value.key);
    return extra.length ? [{ name: row.name, extra }] : [];
  });
  const previous = JSON.parse(await readFile('doc/evidence/API_OWNERSHIP_20261015_BEFORE.json', 'utf8'));
  const previousRows = new Map(previous.probes.instance.rows.map(row => [row.name, row]));
  output.unavailableRegressions = (output.probes.instance.rows || []).filter(row => previousRows.get(row.name)?.own && !row.own);
  output.expectedSampleNames = oracle.rows.map(row => row.name);
}
await writeFile(`doc/evidence/API_OWNERSHIP_20261016_${label}.json`, JSON.stringify(output, null, 2));
console.log(JSON.stringify({ label, rows: output.probes.instance.rows?.length, extraOwnProperties: output.extraOwnProperties, failures: Object.fromEntries(Object.entries(output.probes).filter(([key]) => key !== 'instance').map(([key, value]) => [key, value.failures])) }));
if (!baseline) {
  for (const name of contracts) assert.deepEqual(output.probes[name].failures, [], `${name} regressions`);
  assert.deepEqual(output.extraOwnProperties, [], 'instance properties absent from the current browser oracle');
  assert.deepEqual(output.unavailableRegressions, [], 'previously usable factories must still return instances');
  assert.deepEqual(output.probes.instance.rows.map(row => row.name), output.expectedSampleNames, 'the entire instance inventory must execute');
}
