import assert from 'node:assert/strict';
import test from 'node:test';
import { readFile } from 'node:fs/promises';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { loadConfig, run } from './concurrent.mjs';

const options = { concurrency: 2, holdMs: 1, sampleMs: 100, url: 'https://fixture.invalid/', options: { resources: { local: [] } } };

/** 创建测试用屏障；无参数，返回Promise与完成函数，无外部I/O，不代替真实Core行为证明。 */
function gate() { let done; const promise = new Promise(resolve => { done = resolve; }); return { promise, done }; }

test('继承quick顶层身份/堆上限与resources，不从profile推导独立配置', async () => {
  const config = await loadConfig(fileURLToPath(new URL('./concurrent.options.json', import.meta.url)));
  const quick = JSON.parse(await readFile(config.quickFile, 'utf8'));
  const input = JSON.parse(await readFile(new URL('./concurrent.options.json', import.meta.url), 'utf8'));
  for (const [name, value] of Object.entries(quick.resources)) {
    if (name !== 'local') assert.deepEqual(config.options.resources[name], value);
  }
  assert.equal(config.options.resources.local.length, (quick.resources.local?.length ?? 0) + 3);
  for (const key of ['userAgent', 'userAgentData', 'memory']) {
    assert.deepEqual(config.options[key], quick[key], `${key}只来源于quick根字段`);
    assert.equal(Object.hasOwn(config.options, key), Object.hasOwn(quick, key), `${key}缺省时不注入profile回退`);
  }
  assert.equal(config.holdMs, input.holdMs);
});

test('快任务先独立关闭，慢任务随后完成，所有任务后仍等手动停止', async t => {
  t.mock.method(console, 'log', () => {});
  const stop = new AbortController();
  const firstClosed = gate();
  const allClosed = gate();
  const events = [];
  let count = 0;
  let finished = false;
  let timedOut = false;
  const before = process.listenerCount('SIGINT');
  const factory = async () => {
    const id = ++count;
    return {
      newPage: async () => ({ goto: async () => { if (id === 2) await firstClosed.promise; }, evaluate: async () => { events.push(`ready-${id}`); return { ready: 'complete' }; } }),
      close: async () => { events.push(`close-${id}`); if (id === 1) firstClosed.done(); else allClosed.done(); }
    };
  };
  const pending = run(options, factory, stop).then(result => { finished = true; return result; });
  const guard = setTimeout(() => { timedOut = true; firstClosed.done(); allClosed.done(); stop.abort(); }, 2000);
  try {
    await allClosed.promise;
    await delay(20);
    assert.equal(timedOut, false, '关闭不能依赖慢任务先完成');
    assert(events.indexOf('close-1') < events.indexOf('ready-2'));
    assert.equal(finished, false, '任务全关闭后不能自动退出');
    stop.abort();
    const summary = await pending;
    assert.equal(summary.readyPages, 2);
    assert.equal(summary.closedBrowsers, 2);
    assert.equal(summary.remainingOwners, 0);
    assert.equal(summary.closeFailures, 0);
    assert.equal(process.listenerCount('SIGINT'), before);
  } finally {
    clearTimeout(guard);
    firstClosed.done();
    stop.abort();
    await pending;
  }
});

test('加载与关闭失败明确统计，不将残留owner算作已回收', async t => {
  t.mock.method(console, 'log', () => {});
  t.mock.method(console, 'error', () => {});
  const stop = new AbortController();
  const attempted = gate();
  let closeCount = 0;
  const factory = async () => ({ newPage: async () => { throw new Error('fixture load failure'); }, close: async () => { closeCount++; attempted.done(); throw new Error('fixture close failure'); } });
  const pending = run({ ...options, concurrency: 1 }, factory, stop);
  await attempted.promise;
  stop.abort();
  const summary = await pending;
  assert.equal(summary.failedPages, 1);
  assert.equal(summary.closedBrowsers, 0);
  assert.equal(summary.closeFailures, 1);
  assert.equal(summary.remainingOwners, 1);
  assert.equal(closeCount, 1);
});

test('观察期间手动停止，取消定时等待并关闭自己的Browser', async t => {
  t.mock.method(console, 'log', () => {});
  const stop = new AbortController();
  const ready = gate();
  let closeCount = 0;
  const factory = async () => ({ newPage: async () => ({ goto: async () => {}, evaluate: async () => { ready.done(); return {}; } }), close: async () => { closeCount++; } });
  const pending = run({ ...options, concurrency: 1, holdMs: 10000 }, factory, stop);
  await ready.promise;
  stop.abort();
  const summary = await pending;
  assert.equal(closeCount, 1);
  assert.equal(summary.closedBrowsers, 1);
  assert.equal(summary.remainingOwners, 0);
});
