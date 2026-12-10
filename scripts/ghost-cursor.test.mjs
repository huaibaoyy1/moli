import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import * as module from './ghost-cursor.mjs';

const { generatePath } = module;
const source = readFileSync(new URL('./ghost-cursor.mjs', import.meta.url), 'utf8');
const isolated = source.replace('export function generatePath', 'function generatePath');
const from = { x: -10, y: 20 }, to = { x: 300, y: 200 };
let vmAvailable = false;
try { vmAvailable = runInNewContext('value', { value: 7 }) === 7; } catch {}
const vmSkip = vmAvailable ? false : 'host-capability: vm.runInNewContext 未保留 contextObject（value:7）';
console.log(JSON.stringify({ execPath: process.execPath, version: process.version, vmContextObject: vmAvailable }));

/** 在独立Realm执行真实模块函数体；@param {string} code 断言表达式；@param {object} globals 注入宿主桩；@returns {*} 表达式结果；@throws {*} 原始异常；仅测试移除ESM关键字，不改算法。 */
function sandbox(code, globals = {}) { return runInNewContext(`(() => { ${isolated}\n return (${code}); })()`, globals, { timeout: 5000 }); }

/** 检查完整输出约束；@param {object[]} points 轨迹；@returns {void} 无返回值；@throws {AssertionError} 非有限或时间倒退；预算断言避免以墙钟性能当复杂度证据。 */
function valid(points) {
  assert.ok(points.length >= 2 && points.length <= 10000);
  assert.equal(points[0].timeOffsetMs, 0);
  for (let i = 0; i < points.length; i++) {
    assert.deepEqual(Object.keys(points[i]), ['x', 'y', 'timeOffsetMs']);
    for (const value of Object.values(points[i])) assert.ok(Number.isFinite(value));
    assert.ok(points[i].timeOffsetMs >= 0 && points[i].timeOffsetMs <= 86400000000);
    if (i) assert.ok(points[i].timeOffsetMs >= points[i - 1].timeOffsetMs);
  }
}

test('命名出口、无宿主安装且保留完整上游许可', () => {
  assert.deepEqual(Object.keys(module), ['generatePath', 'loadTraceLibrary']);
  assert.equal(Object.hasOwn(globalThis, 'generatePath'), false);
  assert.doesNotMatch(source, /^\s*import\s/m);
  const license = readFileSync(new URL('../doc/references/GHOST_CURSOR_LICENSE.txt', import.meta.url), 'utf8');
  assert.ok(source.replaceAll('\r\n', '\n').includes(license.slice(license.indexOf('MIT License')).trim()));
});

test('固定seed向量、输出独立且不修改输入', () => {
  const a = Object.freeze({ ...from }), b = Object.freeze({ ...to }), options = Object.freeze({ seed: 1 });
  const points = generatePath(a, b, options);
  valid(points);
  assert.deepEqual(points[0], { ...a, timeOffsetMs: 0 });
  assert.deepEqual(points.at(-1), { x: b.x, y: b.y, timeOffsetMs: points.at(-1).timeOffsetMs });
  // S359 金标准，与 ghost.rs 的 matches_standalone_golden 共用同一组值。
  const golden = generatePath({ x: -10, y: 20 }, { x: 100, y: 80 }, { seed: 42, durationMs: 300 });
  assert.equal(golden.length, 17);
  assert.deepEqual([golden[1].x, golden[1].y], [-8, 21]);
  assert.ok(Math.abs(golden[1].timeOffsetMs - 34.21797124979397) < 1e-12);
  const golden2 = generatePath({ x: 50, y: 60 }, { x: 770, y: 600 }, { seed: 2 });
  assert.equal(golden2.length, 68);
  assert.deepEqual([golden2[30].x, golden2[30].y], [591, 402]);
  assert.deepEqual(points, generatePath(a, b, options));
  points[0].x = 42;
  assert.equal(generatePath(a, b, options)[0].x, -10);
  assert.notDeepEqual(generatePath(a, b, { seed: 0 }), generatePath(a, b, { seed: 0xffffffff }));
});

test('各方向、负坐标、零spread及端点原值', () => {
  for (const end of [{ x: -400, y: -200 }, { x: -10, y: -200 }, { x: 400, y: 20 }, { x: 300, y: 200 }]) {
    const points = generatePath(from, end, { seed: 42, spreadOverride: 0, durationMs: 123.5 });
    valid(points);
    assert.deepEqual(points[0], { ...from, timeOffsetMs: 0 });
    assert.deepEqual(points.at(-1), { ...end, timeOffsetMs: 123.5 });
  }
  const points = generatePath({ x: -0, y: -0 }, { x: 10, y: 1 }, { seed: 1 });
  assert.ok(Object.is(points[0].x, -0) && Object.is(points[0].y, -0));
});

test('零距离不取随机源且仍严格校验配置', () => {
  assert.deepEqual(generatePath(from, from), [{ ...from, timeOffsetMs: 0 }, { ...from, timeOffsetMs: 0 }]);
  assert.deepEqual(generatePath(from, from, { durationMs: 17 }), [{ ...from, timeOffsetMs: 0 }, { ...from, timeOffsetMs: 17 }]);
  assert.throws(() => generatePath(from, from, { moveSpeed: 0 }), TypeError);
  assert.throws(() => generatePath(from, from, { seed: null }), TypeError);
});

test('类型、null、非有限值与数值范围统一TypeError', () => {
  for (const value of [null, undefined, [], 1, '1', new Date(), new (class Point { constructor() { this.x = 1; this.y = 2; } })()]) {
    assert.throws(() => generatePath(value, to, { seed: 1 }), TypeError);
    assert.throws(() => generatePath(from, value, { seed: 1 }), TypeError);
  }
  for (const value of [null, '1', new Number(1), NaN, Infinity, -Infinity]) {
    assert.throws(() => generatePath({ x: value, y: 1 }, to, { seed: 1 }), TypeError);
    for (const key of ['seed', 'spreadOverride', 'moveSpeed', 'durationMs']) assert.throws(() => generatePath(from, to, { seed: 1, [key]: value }), TypeError);
  }
  for (const options of [null, [], new Date(), { seed: -1 }, { seed: 0x100000000 }, { seed: 1.1 }, { spreadOverride: -1 }, { moveSpeed: 0 }, { moveSpeed: -1 }, { durationMs: -1 }, { durationMs: 86400000001 }]) assert.throws(() => generatePath(from, to, options), TypeError);
  assert.throws(() => generatePath({ x: 1 }, to, { seed: 1 }), TypeError);
});

test('全own keys拒绝未知字段，已知undefined按缺省', () => {
  for (const key of ['extra', Symbol('extra')]) {
    const options = { seed: 1 };
    Object.defineProperty(options, key, { value: undefined });
    assert.throws(() => generatePath(from, to, options), TypeError);
    const point = { ...from };
    Object.defineProperty(point, key, { value: undefined });
    assert.throws(() => generatePath(point, to, { seed: 1 }), TypeError);
  }
  assert.deepEqual(generatePath(from, to, { seed: 1, spreadOverride: undefined, moveSpeed: undefined, durationMs: undefined }), generatePath(from, to, { seed: 1 }));
});

test('null原型普通对象与非普通继承拒绝', () => {
  assert.deepEqual(generatePath(Object.assign(Object.create(null), from), to, Object.assign(Object.create(null), { seed: 1 })), generatePath(from, to, { seed: 1 }));
  assert.throws(() => generatePath(Object.create({ x: 1, y: 2 }), to, { seed: 1 }), TypeError);
});

test('跨Realm普通对象及继承配置隔离', { skip: vmSkip }, () => {
  const foreign = runInNewContext('({from:{x:-10,y:20},to:{x:300,y:200},options:{seed:1}})');
  assert.deepEqual(generatePath(foreign.from, foreign.to, foreign.options), generatePath(from, to, { seed: 1 }));
  assert.equal(sandbox(`(() => { Object.prototype.moveSpeed = 0; Object.prototype.durationMs = null; return generatePath({x:0,y:0},{x:10,y:1},{seed:1}).length > 1; })()`), true);
});

test('平台随机源一次uint32，不访问Math.random，无crypto的显式seed可用', { skip: vmSkip }, () => {
  let calls = 0;
  const crypto = { getRandomValues(array) { calls++; assert.equal(array.length, 1); assert.equal(array.BYTES_PER_ELEMENT, 4); array[0] = 123; return array; } };
  const math = Object.create(Math); math.random = () => { throw new Error('Math.random must not be used'); };
  const actual = JSON.parse(sandbox('JSON.stringify(generatePath({x:-10,y:20},{x:300,y:200}))', { crypto, Math: math }));
  assert.equal(calls, 1);
  assert.deepEqual(actual, generatePath(from, to, { seed: 123 }));
  assert.equal(sandbox('generatePath({x:0,y:0},{x:10,y:0},{seed:1}).length > 1'), true);
  assert.equal(sandbox('generatePath({x:0,y:0},{x:0,y:0},{durationMs:17})[1].timeOffsetMs'), 17);
  assert.throws(() => sandbox('generatePath({x:0,y:0},{x:10,y:0})'), /getRandomValues/);
});

test('几何溢出、点数预算、自然时间预算不可被短duration掩盖', () => {
  assert.throws(() => generatePath({ x: -1e308, y: 0 }, { x: 1e308, y: 0 }, { seed: 1 }), TypeError);
  assert.throws(() => generatePath(from, to, { seed: 1, moveSpeed: 1e-9 }), TypeError);
  assert.throws(() => generatePath({ x: 0, y: 0 }, { x: 1e12, y: 0 }, { seed: 2, moveSpeed: 1, durationMs: 0 }), TypeError);
});

test('亚像素距离只剩首末两点，短距离中间点为整数像素，显式时长精确落在末点', () => {
  const zero = generatePath({ x: 0, y: 0 }, { x: 0.000001, y: 0 }, { seed: 4, spreadOverride: 0, durationMs: 10.5 });
  valid(zero);
  assert.deepEqual(zero, [{ x: 0, y: 0, timeOffsetMs: 0 }, { x: 0.000001, y: 0, timeOffsetMs: 10.5 }]);
  const a = { x: 0, y: 0 }, b = { x: 3, y: 0 };
  const raw = generatePath(a, b, { seed: 4, spreadOverride: 0 });
  valid(raw);
  assert.deepEqual(raw.map(point => [point.x, point.y]), [[0, 0], [1, 0], [2, 0], [3, 0]]);
  const scaled = generatePath(a, b, { seed: 4, spreadOverride: 0, durationMs: 1234567.123 });
  valid(scaled);
  assert.equal(scaled.at(-1).timeOffsetMs, 1234567.123);
  assert.ok(scaled.slice(1, -1).every(point => Number.isInteger(point.x) && Number.isInteger(point.y)));
});

test('固定积分每点12次，近10000点仍为O(N)', { skip: vmSkip }, () => {
  for (const speed of [0.38, 0.19]) {
    let calls = 0;
    const math = Object.create(Math); math.hypot = (...args) => { calls++; return Math.hypot(...args); };
    const count = sandbox(`generatePath({x:0,y:0},{x:100,y:50},{seed:7,moveSpeed:${speed}}).length`, { Math: math });
    assert.ok(count > (speed === 0.19 ? 9800 : 4900));
    assert.ok(count <= 10000);
    assert.equal(calls, 12 * count + 1);
  }
});
