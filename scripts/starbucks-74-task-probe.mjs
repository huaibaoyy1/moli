import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { createServer } from 'node:http';
import { readFile, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { probeIframePhases } from './starbucks-56-74-probe.mjs';

/** 复测74任务边界并绑定源码和唯一名因果证据；output为长期证据路径，返回摘要；断言/API错误透传，finally关闭自建Browser/服务器，不构建或修改原生实现。 */
async function run(output) {
  const hash = value => createHash('sha256').update(value).digest('hex');
  const server = createServer((request, response) => { response.setHeader('Content-Type', 'text/html'); response.end('<!doctype html><body>74 task boundary</body>'); });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  const libraryPath = resolve('target/quick-dev/huaibao.dll');
  const result = { at: new Date().toISOString(), role: 'Moli SUT; Codex oracle refresh blocked', libraryPath, librarySha256: hash(await readFile(libraryPath)), fixture: `http://127.0.0.1:${server.address().port}`, realm: 'Window and same-origin nested child Windows', probe: probeIframePhases.toString(), rounds: [], sources: [] };
  let browser;
  try {
    const unique = JSON.parse(await readFile('doc/evidence/STARBUCKS_56_VM_UNIQUE_META_20261019.json', 'utf8'));
    const slot = unique.slots.find(row => row.slot === 74);
    assert.equal(unique.targetUsable, true); assert.equal(unique.matchesChrome74, true); assert.equal(slot.length, 9);
    assert.equal(slot.sha256, 'cb773cd3590a7fa7627ad0069d7d17f4b295a461241999a0e9af1ad99393e24d');
    assert.deepEqual(unique.changed, [55, 65, 74]);
    result.uniqueDiagnostic = { path: 'doc/evidence/STARBUCKS_56_VM_UNIQUE_META_20261019.json', sourceSha256: unique.sourceSha256, changed: unique.changed, slot, matchesChrome74: true };
    const paths = ['native_bridge/context_host/child_frame_navigation/commit.rs', 'native_bridge/context_host/document_script_ready_inputs.rs', 'native_bridge/context_host/child_documents/commit.rs', 'native_bridge/context_host/child_frames/registry.rs', 'native_bridge/context_host/security_policy.rs', 'page_task_queue/child_frame_task.rs', 'runtime/page_vm/page_navigation_and_traversal.rs', 'runtime/page_vm/page_child_navigation_commit.rs', 'runtime/page_turn_scheduler.rs', 'script_vm/child_navigation_commit.rs', 'script_vm/child_dynamic_document_script.rs', 'script_vm/child_document_script_owner_hooks.rs', 'script_vm/frame_script_jobs.rs'];
    for (const path of paths) { const file = 'moli-renderer-v8/src/' + path, source = await readFile(file, 'utf8'); result.sources.push({ file, sha256: hash(source), lines: source.split('\n').length }); }
    browser = await createRequire(import.meta.url)(resolve('bindings/node/index.js')).createBrowser({ libraryPath });
    const page = await browser.newPage(); await page.goto(result.fixture);
    for (let round = 0; round < 3; round++) {
      const rows = await page.evaluate(`(${probeIframePhases.toString()})()`);
      for (const row of rows) {
        assert.equal(row.error, undefined); assert.equal(row.delivered, 4);
        const callbacks = row.events.filter(event => event.type === 'callback');
        assert.equal(callbacks.length, 4); assert.deepEqual(callbacks.map(event => event.actual), [0, 1, 2, 3]);
        assert.deepEqual(callbacks.map(event => event.index), row.mode === 'direct' ? [1, 2, 3, 3] : [3, 3, 3, 3]);
      }
      result.rounds.push({ round, rows });
    }
    result.validation = { pass: true, cases: 12, delivered: 48, productionFix: false, currentOracle: false };
  } catch (error) { result.error = error.stack; throw error; }
  finally { await browser?.close(); server.closeAllConnections(); server.close(); await writeFile(output, JSON.stringify(result, null, 2)); }
  console.log(JSON.stringify(result.validation));
}

run(process.argv[2] ?? 'doc/evidence/STARBUCKS_74_TASK_VALIDATION_20261019.json').catch(error => { console.error(error.stack); process.exitCode = 1; });
