// Page 超时与宿主控制防劫持示例。从仓库根目录运行：node Huaibao/examples/host-controls/timeout-node.mjs
// 需要配套版本的 Node SDK 与 Core 动态库；预期最后一行输出 passed=true，整体约 15 秒（含一次 7 秒硬截止）。
import assert from 'node:assert/strict';
import sdk from '../../../bindings/node/index.js';

let browser;
try {
  browser = await sdk.createBrowser();
  const page = await browser.newPage();
  const other = await browser.newPage();

  // 1. 页面替换或修改 window.huaibao 不影响宿主调用：宿主走安装时保存的原始方法。
  await page.evaluate(`huaibao.clock.state = () => 'HIJACKED'; globalThis.huaibao = { clock: { state: () => 'REPLACED' } }; 1`);
  const state = await page.huaibao.clock.state();
  assert.equal(typeof state.now, 'number');
  assert.equal(typeof state.frozen, 'boolean');
  assert.equal(await page.evaluate('huaibao.clock.state()'), 'REPLACED');

  // 2. 参数非法时同步抛 TypeError，原设置不变。
  assert.throws(() => page.setDefaultTimeout(0), TypeError);
  assert.throws(() => page.setDefaultTimeout(1.5), TypeError);

  // 3. 软超时：Promise 超过 2 秒未完成只拒绝本次调用，Page 继续可用。
  page.setDefaultTimeout(2000);
  let started = Date.now();
  await assert.rejects(page.evaluate('new Promise(() => {})'), /timed out/);
  const softMs = Date.now() - started;
  assert.ok(softMs >= 1900 && softMs < 6000, `soft timeout took ${softMs} ms`);
  assert.equal(await page.evaluate('1 + 1'), 2);

  // 4. 硬截止：同步死循环超过“超时 + 5 秒”只关闭本 Page，同 Browser 其他 Page 不受影响。
  started = Date.now();
  await assert.rejects(page.evaluate('while (true) {}'), /; Page closed$/);
  const hardMs = Date.now() - started;
  assert.ok(hardMs >= 6900 && hardMs < 15000, `hard deadline took ${hardMs} ms`);
  await assert.rejects(page.evaluate('1'), /closed/);
  await page.close();
  assert.equal(await other.evaluate('2 + 2'), 4);
  const fresh = await browser.newPage();
  assert.equal(await fresh.evaluate('3 + 3'), 6);
  console.log(JSON.stringify({ softMs, hardMs }));
  console.log('passed=true');
} finally {
  await browser?.close();
}
