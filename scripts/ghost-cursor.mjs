/*
MIT License

Copyright (c) 2021 Xetera

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
*/

/** 源于ghost-cursor纯轨迹思路（5525a783fcf833a60f1b0746a8f80653ccfee2ba）；改为局部种子、固定积分与严格预算，不包含浏览器控制。 */

const MAX_TIME = 86400000000;
const MAX_POINTS = 10000;
const NODES = [0.1252334085114689, 0.3678314989981802, 0.5873179542866175, 0.7699026741943047, 0.9041172563704749, 0.9815606342467192];
const WEIGHTS = [0.2491470458134028, 0.2334925365383548, 0.2031674267230659, 0.1600783285433462, 0.1069393259953184, 0.0471753363865118];

/** 校验原始数值；@param {*} value 字段值；@param {string} name 错误字段；@returns {number} 原值；@throws {TypeError} 类型或有限性错误，不做强制转换。 */
function number(value, name) {
  if (typeof value !== 'number') throw new TypeError(`${name} must be a number`);
  if (!Number.isFinite(value)) throw new TypeError(`${name} must be finite`);
  return value;
}

/** 拒绝非普通数据形状及未知键；@param {*} value 对象；@param {string[]} keys 允许字段；@param {string} name 参数名；无返回值；@throws {TypeError} 非法形状；透明Proxy不承诺可识别。 */
function object(value, keys, name) {
  if (value === null || typeof value !== 'object') throw new TypeError(`${name} must be a plain object`);
  const proto = Object.getPrototypeOf(value);
  if (proto !== null && (Object.getPrototypeOf(proto) !== null || !Object.hasOwn(proto, 'constructor') || typeof proto.constructor !== 'function' || Function.prototype.toString.call(proto.constructor) !== Function.prototype.toString.call(Object))) throw new TypeError(`${name} must be a plain object`);
  for (const key of Reflect.ownKeys(value)) if (typeof key !== 'string' || !keys.includes(key)) throw new TypeError(`${name} has an unknown field`);
}

/** 一次读取坐标以隔离调用方后续变化；@param {*} value 起点或终点；@param {string} name 参数名；@returns {{x:number,y:number}} 独立坐标；@throws {TypeError} 缺字段/非法数值。 */
function point(value, name) {
  object(value, ['x', 'y'], name);
  if (!Object.hasOwn(value, 'x') || !Object.hasOwn(value, 'y')) throw new TypeError(`${name} requires x and y`);
  return { x: number(value.x, `${name}.x`), y: number(value.y, `${name}.y`) };
}

/** 拒绝数值溢出而非返回坏轨迹；@param {number} value 中间值；@returns {number} 原值；@throws {TypeError} 非有限计算结果，不静默截断。 */
function finite(value) {
  if (!Number.isFinite(value)) throw new TypeError('Path calculation overflow');
  return value;
}

/** 三轮de Casteljau避免依赖Bezier库；@param {number} a 首坐标；@param {number} b/c 两控制坐标；@param {number} d 末坐标；@param {number} t 参数；@returns {number} 坐标；@throws {TypeError} 溢出。 */
function position(a, b, c, d, t) {
  const ab = finite(a + finite(b - a) * t), bc = finite(b + finite(c - b) * t), cd = finite(c + finite(d - c) * t);
  const abc = finite(ab + finite(bc - ab) * t), bcd = finite(bc + finite(cd - bc) * t);
  return finite(abc + finite(bcd - abc) * t);
}

/** 固定12点积分使每段成本恒定；@param {object} a/b/c/d 四控制点；@returns {number} 三次曲线长度；@throws {TypeError} 中间溢出；不按总点数嵌套积分。 */
function length(a, b, c, d) {
  const ax = finite(b.x - a.x), ay = finite(b.y - a.y), bx = finite(c.x - b.x), by = finite(c.y - b.y), cx = finite(d.x - c.x), cy = finite(d.y - c.y);
  const speed = t => {
    const u = 1 - t;
    const dx = finite(3 * u * u * ax + 6 * u * t * bx + 3 * t * t * cx);
    const dy = finite(3 * u * u * ay + 6 * u * t * by + 3 * t * t * cy);
    return finite(Math.hypot(dx, dy));
  };
  let sum = 0;
  for (let i = 0; i < NODES.length; i++) sum = finite(sum + WEIGHTS[i] * finite(speed(0.5 * (1 - NODES[i])) + speed(0.5 * (1 + NODES[i]))));
  return finite(0.5 * sum);
}

/** 生成纯数值轨迹；@param {{x:number,y:number}} from 精确起点；@param {{x:number,y:number}} to 精确终点；@param {{seed?:number,spreadOverride?:number,moveSpeed?:number,durationMs?:number}} options 局部uint32种子、同侧弯曲幅度、正速度及总时长；@returns {{x:number,y:number,timeOffsetMs:number}[]} 相对毫秒、单调不减的独立点数组；@throws {TypeError|Error} 非法字段/类型、溢出/点数或自然时长超限、缺平台随机源；不派发事件、不安装全局属性，显式seed可在无宿主VM使用。 */
export function generatePath(from, to, options = {}) {
  const a = point(from, 'from'), d = point(to, 'to');
  object(options, ['seed', 'spreadOverride', 'moveSpeed', 'durationMs'], 'options');
  const seed = Object.hasOwn(options, 'seed') ? options.seed : undefined;
  const spreadOverride = Object.hasOwn(options, 'spreadOverride') ? options.spreadOverride : undefined;
  const moveSpeed = Object.hasOwn(options, 'moveSpeed') ? options.moveSpeed : undefined;
  const durationMs = Object.hasOwn(options, 'durationMs') ? options.durationMs : undefined;
  if (seed !== undefined && (!Number.isInteger(number(seed, 'seed')) || seed < 0 || seed > 0xffffffff)) throw new TypeError('seed must be uint32');
  if (spreadOverride !== undefined && number(spreadOverride, 'spreadOverride') < 0) throw new TypeError('spreadOverride must be nonnegative');
  if (moveSpeed !== undefined && number(moveSpeed, 'moveSpeed') <= 0) throw new TypeError('moveSpeed must be positive');
  if (durationMs !== undefined && (number(durationMs, 'durationMs') < 0 || durationMs > MAX_TIME)) throw new TypeError('durationMs exceeds the time budget');
  const dx = finite(d.x - a.x), dy = finite(d.y - a.y), distance = finite(Math.hypot(dx, dy));
  if (distance === 0) return [{ x: a.x, y: a.y, timeOffsetMs: 0 }, { x: d.x, y: d.y, timeOffsetMs: durationMs ?? 0 }];
  let state = seed;
  if (state === undefined) {
    if (typeof globalThis.crypto?.getRandomValues !== 'function') throw new Error('A platform crypto.getRandomValues source or explicit seed is required');
    state = globalThis.crypto.getRandomValues(new Uint32Array(1))[0];
  }
  const random = () => { state = (Math.imul(1664525, state) + 1013904223) >>> 0; return state / 4294967296; };
  const side = random() >= 0.5 ? 1 : -1;
  const spread = spreadOverride ?? Math.min(200, Math.max(2, distance));
  const nx = dy / distance, ny = -dx / distance;
  const anchor = () => {
    const t = random(), r = random(), offset = finite(side * spread * r);
    return { x: finite(a.x + dx * t + nx * offset), y: finite(a.y + dy * t + ny * offset) };
  };
  let b = anchor(), c = anchor();
  if (b.x > c.x) [b, c] = [c, b];
  const curveLength = finite(length(a, b, c, d) * 0.8);
  const countSpeed = moveSpeed === undefined ? random() : finite(25 / moveSpeed);
  const count = Math.max(2, Math.ceil(finite((Math.log2(Math.log2(curveLength / 100 + 1) + 1) + 25 * countSpeed) * 3)));
  if (count > MAX_POINTS) throw new TypeError('Path exceeds 10000 points');
  const speed = moveSpeed === undefined ? 0.5 + 0.5 * random() : moveSpeed;
  const points = new Array(count);
  // 均匀参数采样与固定积分各只遍历一次，避免上游逐点重复积分随点数平方增长。
  for (let i = 0; i < count; i++) {
    const t = i / (count - 1);
    const p = i === 0 ? a : i === count - 1 ? d : { x: position(a.x, b.x, c.x, d.x, t), y: position(a.y, b.y, c.y, d.y, t) };
    points[i] = { x: p.x, y: p.y, timeOffsetMs: 0 };
  }
  let total = 0;
  for (let i = 1; i < count; i++) {
    const p0 = points[i - 1], p1 = points[i];
    const p2 = points[i + 1] ?? { x: finite(2 * p1.x - p0.x), y: finite(2 * p1.y - p0.y) };
    const p3 = points[i + 2] ?? { x: finite(2 * p2.x - p1.x), y: finite(2 * p2.y - p1.y) };
    total = finite(total + finite(Math.round(finite(length(p0, p1, p2, p3) / speed))));
    if (total > MAX_TIME) throw new TypeError('Natural path duration exceeds the time budget');
    points[i].timeOffsetMs = total;
  }
  if (durationMs !== undefined) {
    for (let i = 1; i < count; i++) points[i].timeOffsetMs = finite(durationMs * (total === 0 ? i / (count - 1) : points[i].timeOffsetMs / total));
    points[count - 1].timeOffsetMs = durationMs;
  }
  return points;
}
