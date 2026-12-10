/**
 * huaibao 原生输入黑盒回归：S357 元素输入定位规则（click/pointerDown/pointerUp/mouseMoveTo）、S358 原生滚轮 wheel、
 * S366 嵌套未知字段拒绝（mouseMove 点、profile 嵌套段、回放库轨迹）。
 * 经 Node SDK 真实调用，断言页面可见的事件序列、坐标、滚动位置与 isTrusted。
 *
 * 用法：node scripts/huaibao-input-regression.cjs [SDK目录=bindings/node]
 * 依赖：SDK 目录内可加载当前源码对应的 Core；页面只用 resources.local，不访问网络。
 * 输出：每个用例一行 PASS/FAIL；任一失败时退出码 1。
 */
'use strict';
const assert = require('node:assert/strict');
const {resolve} = require('node:path');

const html = `<!doctype html><html><body style="margin:0;height:4000px">
<button id="near" style="position:absolute;left:100px;top:900px;width:120px;height:40px">near</button>
<button id="far" style="position:absolute;left:100px;top:2500px;width:120px;height:40px">far</button>
<div id="box" style="position:absolute;left:400px;top:100px;width:200px;height:200px;overflow:auto"><div style="height:1000px"></div></div></body></html>`;
const recorder = `(() => { globalThis.log = []; for (const type of ['pointermove','pointerdown','pointerup','click']) document.addEventListener(type, event => log.push([type, event.clientX, event.clientY, event.target.id || event.target.nodeName]), true); return 1; })()`;

/** 读取并清空页面事件记录；参数为 Page；返回 [类型, clientX, clientY, 目标] 数组。 */
async function take(page) { const rows = JSON.parse(await page.evaluate('JSON.stringify(log)')); await page.evaluate('log.length = 0, 1'); return rows; }

(async () => {
  const {createBrowser} = require(resolve(process.argv[2] || 'bindings/node'));
  const browser = await createBrowser();
  const results = [];
  /** 每个用例使用新 Page，避免鼠标位置与滚动互相影响；失败记录后继续。 */
  const test = async (name, run) => {
    const page = await browser.newPage({resources: {local: [{url: 'https://pointer.test/', contentType: 'text/html', body: html}]}});
    try { await page.goto('https://pointer.test/'); await page.evaluate(recorder); await run(page); results.push([name, null]); }
    catch (error) { results.push([name, error]); }
    finally { await page.close(); }
  };
  try {
    await test('可见但未居中的元素不滚动，按在中心', async page => {
      await page.huaibao.input.pointerDown('#near');
      await page.huaibao.input.pointerUp();
      assert.equal(await page.evaluate('scrollY'), 0);
      const rows = await take(page);
      assert.deepEqual(rows.find(row => row[0] === 'pointerdown'), ['pointerdown', 160, 920, 'near']);
    });
    await test('轨迹移入元素后 pointerDown 原地按下、不补 pointermove', async page => {
      await page.huaibao.input.mouseMoveTo({x: 20, y: 30}, {x: 130, y: 908}, {seed: 7});
      await take(page);
      await page.huaibao.input.pointerDown('#near');
      await page.huaibao.input.pointerUp('#near');
      const rows = await take(page);
      assert.deepEqual(rows.map(row => row[0]), ['pointerdown', 'pointerup', 'click']);
      assert.ok(rows.every(row => row[1] === 130 && row[2] === 908), JSON.stringify(rows));
      assert.equal(await page.evaluate('scrollY'), 0);
    });
    await test('轨迹移入元素后 click 原地点击', async page => {
      await page.huaibao.input.mouseMoveTo({x: 20, y: 30}, {x: 200, y: 930}, {seed: 3});
      await take(page);
      await page.huaibao.input.click('#near');
      const rows = await take(page);
      assert.deepEqual(rows.map(row => row[0]), ['pointerdown', 'pointerup', 'click']);
      assert.ok(rows.every(row => row[1] === 200 && row[2] === 930), JSON.stringify(rows));
    });
    await test('鼠标在别处时 click 先移动到中心再点击', async page => {
      await page.huaibao.input.mouseMoveTo({x: 0, y: 0}, {x: 10, y: 10}, {seed: 1});
      await take(page);
      await page.huaibao.input.click('#near');
      const rows = await take(page);
      assert.deepEqual(rows.map(row => row[0]), ['pointermove', 'pointerdown', 'pointerup', 'click']);
      assert.deepEqual(rows[1].slice(1, 3), [160, 920]);
    });
    await test('视口外元素只滚最小距离，不居中', async page => {
      const height = await page.evaluate('innerHeight');
      await page.huaibao.input.click('#far');
      const scrollY = await page.evaluate('scrollY');
      assert.equal(scrollY, 2540 - height, `scrollY=${scrollY} innerHeight=${height}`);
      const down = (await take(page)).find(row => row[0] === 'pointerdown');
      assert.deepEqual(down, ['pointerdown', 160, 2520 - scrollY, 'far']);
    });
    await test('wheel 在当前鼠标位置派发 trusted 事件并滚动视口', async page => {
      await page.evaluate(`globalThis.wheels = []; addEventListener('wheel', event => wheels.push([event.deltaY, event.deltaMode, event.isTrusted, event.clientX, event.clientY])); 1`);
      await page.huaibao.input.mouseMove([{x: 50, y: 60, timeOffsetMs: 0}]);
      await take(page);
      await page.huaibao.input.wheel([{deltaY: 100, timeOffsetMs: 0}, {deltaY: 100, timeOffsetMs: 80}, {deltaY: 100, timeOffsetMs: 150}]);
      assert.equal(await page.evaluate('scrollY'), 300);
      assert.deepEqual(JSON.parse(await page.evaluate('JSON.stringify(wheels)')), [[100, 0, true, 50, 60], [100, 0, true, 50, 60], [100, 0, true, 50, 60]]);
      assert.ok(!(await take(page)).some(row => row[0] === 'pointermove'), 'wheel 不应移动鼠标');
    });
    await test('wheel 在可滚动容器上滚动容器而非视口', async page => {
      await page.huaibao.input.mouseMove([{x: 500, y: 200, timeOffsetMs: 0}]);
      await page.huaibao.input.wheel([{deltaY: 120, timeOffsetMs: 0}]);
      assert.deepEqual(JSON.parse(await page.evaluate('JSON.stringify([box.scrollTop, scrollY])')), [120, 0]);
    });
    await test('wheel 被 preventDefault 时不滚动', async page => {
      await page.evaluate(`addEventListener('wheel', event => event.preventDefault(), {passive: false}); 1`);
      await page.huaibao.input.mouseMove([{x: 50, y: 60, timeOffsetMs: 0}]);
      await page.huaibao.input.wheel([{deltaY: 100, timeOffsetMs: 0}]);
      assert.equal(await page.evaluate('scrollY'), 0);
    });
    await test('wheel 非法参数同步抛 TypeError', async page => {
      assert.deepEqual(await page.evaluate('[typeof huaibao.input.wheel, huaibao.input.wheel.length]'), ['function', 1]);
      const result = await page.evaluate(`(() => { const out = []; for (const arg of [undefined, [], [{deltaY: 1}], [{deltaY: 1, timeOffsetMs: 0, extra: 1}], [{deltaY: Infinity, timeOffsetMs: 0}], [{timeOffsetMs: 5}, {timeOffsetMs: 1}]]) { try { huaibao.input.wheel(arg); out.push('no-throw'); } catch (error) { out.push(error.constructor.name); } } return out; })()`);
      assert.deepEqual(result, Array(6).fill('TypeError'));
    });
    await test('嵌套未知字段一律拒绝（mouseMove 点、profile 嵌套段、回放库轨迹）', async page => {
      // serde_v8 不遵守 deny_unknown_fields；原生须在解析前逐层检查键，与独立 JS 一致。
      const {DEFAULT_PROFILE} = await import(resolve(__dirname, 'mouse-calibration/fit.mjs'));
      await page.evaluate(`globalThis.P = ${JSON.stringify(DEFAULT_PROFILE)}; 1`);
      const result = await page.evaluate(`(() => {
        const run = f => { try { f(); return 'no-throw'; } catch (e) { return e.constructor.name; } };
        const nested = mutate => { const p = JSON.parse(JSON.stringify(P)); mutate(p); return {profile: p}; };
        const path = options => () => huaibao.input.generatePath({x: 0, y: 0}, {x: 300, y: 0}, options);
        return [
          run(() => huaibao.input.mouseMove([{x: 1, y: 1, timeOffsetMs: 0, extra: 1}])),
          run(path(nested(p => { p.fitts.extra = 1; }))),
          run(path(nested(p => { p.curvature.bins[3].extra = 1; }))),
          run(path(nested(p => { p.submovement.durationMs.extra = 1; }))),
          run(path(nested(p => { p.wheel.extra = 1; }))),
          run(() => huaibao.input.loadTraceLibrary({schemaVersion: 1, traces: [{points: [[0, 0, 0], [10, 50, 0]], extra: 1}]})),
          run(path({seed: 1, profile: P})),
        ];
      })()`);
      assert.deepEqual(result, [...Array(6).fill('TypeError'), 'no-throw']);
    });
  } finally { await browser.close(); }
  for (const [name, error] of results) console.log(`${error ? 'FAIL' : 'PASS'} ${name}${error ? `\n  ${error.message}` : ''}`);
  process.exitCode = results.some(([, error]) => error) ? 1 : 0;
})().catch(error => { console.error(error); process.exit(1); });
