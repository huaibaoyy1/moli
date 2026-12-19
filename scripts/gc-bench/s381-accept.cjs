/**
 * S381 Node 绑定加固验收：宿主控制防劫持、按 Page 超时、卡死隔离。
 * 用法：node scripts/gc-bench/s381-accept.cjs <SDK目录> [只跑名称匹配该正则的检查]
 * 输出每项 PASS/FAIL 与汇总；任一失败时退出码为 1。
 */
const {resolve} = require('node:path');
const http = require('node:http');
const sdk = require(resolve(process.argv[2]));

const results = [];
/** 记录一项检查；name 为检查名，fn 返回 true 或说明字符串，抛错记为失败。 */
const only = process.argv[3] ? new RegExp(process.argv[3]) : null;
async function check(name, fn) {
  if (only && !only.test(name) && name !== 'Browser 关闭正常') return;
  const started = Date.now();
  try {
    const value = await fn();
    results.push({name, ok: value === true, detail: value === true ? '' : String(value), ms: Date.now() - started});
  } catch (error) {
    results.push({name, ok: false, detail: 'threw: ' + error.message.slice(0, 200), ms: Date.now() - started});
  }
  const last = results.at(-1);
  console.log(`${last.ok ? 'PASS' : 'FAIL'} ${name} (${last.ms}ms)${last.detail ? ' -- ' + last.detail : ''}`);
}
/** 返回 Promise 的结局文本，便于断言拒绝信息。 */
const settle = promise => promise.then(value => ({ok: true, value}), error => ({ok: false, message: error.message}));

(async () => {
  const server = http.createServer((req, res) => {
    if (req.url === '/hang.js') { res.writeHead(200, {'content-type': 'application/javascript'}); return; } // 永不结束，阻塞解析
    if (req.url === '/slow') return res.writeHead(200, {'content-type': 'text/html'}) || res.end('<!doctype html><script src="/hang.js"></script><p>never</p>');
    if (req.url === '/frame') { res.writeHead(200, {'content-type': 'text/html'}); return res.end('<!doctype html><iframe src="/child"></iframe>'); }
    res.writeHead(200, {'content-type': 'text/html'}); res.end('<!doctype html><body>ok</body>');
  });
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await sdk.createBrowser();

  await check('宿主 clock.state 不受修改子对象/替换全局影响', async () => {
    const page = await browser.newPage();
    await page.evaluate(`huaibao.clock.state = () => 'HIJACKED'; huaibao.timers.list = () => 'HIJACKED'; globalThis.huaibao = {clock: {state: () => 'REPLACED'}}; 1`);
    const state = await page.huaibao.clock.state(); const timers = await page.huaibao.timers.list();
    await page.close();
    return typeof state?.now === 'number' && Array.isArray(timers) || JSON.stringify({state, timers});
  });
  await check('宿主调用不受 delete/抛错 getter/JSON/Promise.then 篡改影响', async () => {
    const page = await browser.newPage();
    await page.evaluate(`delete window.huaibao; Object.defineProperty(window, 'huaibao', {get() { throw new Error('trap'); }}); JSON.parse = () => { throw new Error('json'); }; JSON.stringify = () => 'x'; Promise.prototype.then = function () { throw new Error('then'); }; 1`);
    await page.huaibao.clock.freeze();
    const advanced = await page.huaibao.clock.advance(1000);
    const state = await page.huaibao.clock.state();
    await page.close();
    return state.frozen === true || JSON.stringify({advanced, state});
  });
  await check('页面自身的 huaibao 仍可正常调用', async () => {
    const page = await browser.newPage();
    const value = await page.evaluate('typeof huaibao.clock.state().now');
    await page.close();
    return value === 'number' || value;
  });
  await check('导航后的新 Realm 宿主调用正常，且读不到私有表', async () => {
    const page = await browser.newPage();
    await page.goto(`${base}/frame`);
    await page.evaluate(`globalThis.huaibao = null; 1`);
    const state = await page.huaibao.clock.state();
    const leaked = await page.evaluate(`Object.getOwnPropertyNames(window).filter(k => k !== 'huaibao' && /moli|huaibao/i.test(k)).concat(Object.getOwnPropertySymbols(window).map(String))`);
    await page.close();
    return (typeof state.now === 'number' && leaked.length === 0) || JSON.stringify({state, leaked});
  });
  await check('非法组名/方法名被拒绝', async () => {
    const page = await browser.newPage();
    const bad = await settle(page._call({op: 'huaibaoControl', page: page._id, group: 'clock.constructor', method: 'state', args: []}));
    const unknown = await settle(page._call({op: 'huaibaoControl', page: page._id, group: 'clock', method: 'nope', args: []}));
    await page.close();
    return (!bad.ok && /invalid huaibao control name/.test(bad.message) && !unknown.ok && /not a function/.test(unknown.message)) || JSON.stringify({bad, unknown});
  });
  await check('参数非法时宿主方法同步抛 TypeError', async () => {
    const page = await browser.newPage();
    let threw = false; try { page.huaibao.clock.advance(NaN); } catch (error) { threw = error instanceof TypeError; }
    await page.close();
    return threw || 'no sync TypeError';
  });
  await check('setDefaultTimeout 非法值同步抛 TypeError', async () => {
    const page = await browser.newPage();
    const bad = [0, -1, 1.5, '1000', 86400001, NaN].filter(v => { try { page.setDefaultTimeout(v); return true; } catch (e) { return !(e instanceof TypeError); } });
    await page.close();
    return bad.length === 0 || 'accepted: ' + JSON.stringify(bad);
  });
  await check('超时 45 秒时 35 秒的 Promise 能等到（旧版 30 秒即失败）', async () => {
    const page = await browser.newPage(); page.setDefaultTimeout(45000);
    const value = await page.evaluate('new Promise(r => setTimeout(() => r(42), 35000))');
    await page.close();
    return value === 42 || value;
  });
  await check('goto 加载超时：拒绝且信息可读', async () => {
    const page = await browser.newPage(); page.setDefaultTimeout(3000);
    const started = Date.now(); const outcome = await settle(page.goto(`${base}/slow`)); const ms = Date.now() - started;
    const after = await settle(page.evaluate('1 + 1'));
    await page.close().catch(() => {});
    console.log('   goto 结局', JSON.stringify({ms, outcome, after}));
    return !outcome.ok || 'goto resolved unexpectedly';
  });
  await check('一个 Page 卡死期间，其他 Page 照常响应且不被作废', async () => {
    const pages = await Promise.all([0, 1, 2, 3].map(() => browser.newPage()));
    pages[0].setDefaultTimeout(1000);
    const stuck = settle(pages[0].evaluate('while (true) {}'));
    let rounds = 0, worst = 0; const deadline = Date.now() + 5000;
    while (Date.now() < deadline) { const t = Date.now(); await Promise.all(pages.slice(1).map(p => p.evaluate('1'))); worst = Math.max(worst, Date.now() - t); rounds++; }
    const result = await stuck;
    const others = await Promise.all(pages.slice(1).map(p => p.evaluate('2')));
    const closedCall = await settle(pages[0].evaluate('1'));
    const closeOk = await settle(pages[0].close());
    await Promise.all(pages.slice(1).map(p => p.close()));
    console.log('   卡死期间', JSON.stringify({rounds, worstMs: worst, result, closedCall, closeOk}));
    return (!result.ok && /; Page closed$/.test(result.message) && others.every(v => v === 2) && !closedCall.ok && closeOk.ok && worst < 500) || 'see detail above';
  });
  await check('Browser 关闭正常', async () => { await browser.close(); return true; });
  server.close();
  const failed = results.filter(r => !r.ok).length;
  console.log(`\n${results.length - failed}/${results.length} passed`);
  process.exit(failed ? 1 : 0);
})().catch(error => { console.error('FATAL', error); process.exit(2); });
