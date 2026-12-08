import assert from 'node:assert/strict';
import {once} from 'node:events';
import {readFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {setTimeout as delay} from 'node:timers/promises';

/**
 * 启动自有静态测试源。
 * @returns {Promise<{url: string, source: string, close: Function}>} 测试地址、源码和关闭函数。
 * @throws {Error} 文件或监听失败时抛出，宿主须在 finally 中关闭。
 */
export async function startFixture() {
  const source = await readFile(new URL('./file-checksum-worker.js', import.meta.url), 'utf8');
  const page = await readFile(new URL('./checksum-page.js', import.meta.url), 'utf8');
  const server = createServer((request, response) => {
    const script = request.url?.startsWith('/file-checksum-worker.js') ? source : request.url === '/checksum-page.js' ? page : null;
    response.setHeader('content-type', script === null ? 'text/html; charset=utf-8' : 'application/javascript; charset=utf-8');
    response.end(script ?? '<!doctype html><html><head><script src="/checksum-page.js"></script></head><body>Worker search fixture</body></html>');
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  return {url: `http://127.0.0.1:${server.address().port}`, source, close: () => new Promise(resolve => server.close(resolve))};
}

/**
 * 等待 Page 的示例入口建立。
 * @param {{evaluate: Function}} page CDP 或 DLL 页面适配器。
 * @returns {Promise<void>} 初始化完成。
 * @throws {Error} 超时或页面执行失败时抛出，不修改配置。
 */
export async function ready(page) {
  for (let attempt = 0; attempt < 100; attempt += 1) {
    if (await page.evaluate('typeof startWorkerSearch === "function"')) return;
    await delay(30);
  }
  throw new Error('Worker 测试页初始化超时');
}

/**
 * 等待并核对原生消息数量，保留 Worker 供宿主采样。
 * @param {{evaluate: Function}} page 被测页面。
 * @param {number} expected 应收到的消息数。
 * @param {string} expectedData 应回传的候选字符串。
 * @returns {Promise<object>} 消息记录。
 * @throws {Error} Worker 报错、超时或重复消息时失败。
 */
export async function waitMessages(page, expected, expectedData = 'prefix1003') {
  let state;
  for (let attempt = 0; attempt < 150; attempt += 1) {
    state = await page.evaluate('({events: __workerSearch.events, errors: __workerSearch.errors, listeners: __workerSearch.listeners})');
    assert.deepEqual(state.errors, []);
    if (state.events.length >= expected) break;
    await delay(30);
  }
  await delay(100);
  state = await page.evaluate('({events: __workerSearch.events, errors: __workerSearch.errors, listeners: __workerSearch.listeners})');
  assert.deepEqual(state.errors, []);
  assert.equal(state.events.length, expected);
  assert.equal(state.listeners, expected);
  for (const event of state.events) {
    assert.equal(event.data, expectedData);
    assert.equal(event.messageEvent, true);
    assert.equal(event.type, 'message');
    assert.equal(event.target, true);
    assert.equal(event.trusted, true);
  }
  return state;
}
