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

/** 路径形状沿用ghost-cursor的随机三次贝塞尔思路（5525a783fcf833a60f1b0746a8f80653ccfee2ba）；时长、速度曲线、采样与过冲为本地拟人化实现，与原生ghost.rs逐步一致。 */

const MAX_TIME = 86400000000;
const FRAME = 1000 / 60;
const MAX_FRAMES = 9000;
const TABLE = 64;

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

/** 最小加加速度进度曲线；@param {number} x 归一化时间[0,1]；@returns {number} 归一化行程[0,1]，起止速度与加速度为0，速度呈钟形。 */
function minimumJerk(x) { return x * x * x * (10 + x * (-15 + 6 * x)); }

/** 四舍五入到整数像素；@param {number} value 坐标；@returns {number} floor(value+0.5)，与Rust实现一致（不用Math.round避免负半值差异）。 */
function pixel(value) { return Math.floor(value + 0.5); }

/**
 * 生成拟人鼠标轨迹（纯数值，不派发事件）。
 *
 * 时长按Fitts定律随距离对数增长（给moveSpeed时为弧长/平均速度，给durationMs时为该值）；速度沿弧长按最小加加速度钟形分布、峰值略靠前；
 * 采样按约16.7ms一帧并带±6%抖动（总时长超过9000帧时按比例放大帧距）；中间点取整数像素并省略位置不变的帧；
 * 距离≥200px时35%概率越过目标3–8%（最多40px）再以一小段修正移动回到终点。
 *
 * @param {{x:number,y:number}} from 精确起点（首点原样保留，时间0）。
 * @param {{x:number,y:number}} to 精确终点（末点原样保留）。
 * @param {{seed?:number,spreadOverride?:number,moveSpeed?:number,durationMs?:number}} options seed为uint32可复现种子，缺省取一次平台安全随机；spreadOverride为控制点法向最大偏移（像素，非负，0为直线），缺省min(120,max(2,距离×0.25))；moveSpeed为平均速度px/ms（正数）；durationMs为总时长0..86400000000毫秒。
 * @returns {{x:number,y:number,timeOffsetMs:number}[]} 2..约9600点，时间单调不减；有durationMs时末点时间精确等于它。零距离返回两项相同坐标、时间0与durationMs??0。
 * @throws {TypeError} 非法字段/类型、几何溢出、自然时长超过86400000000ms（显式durationMs不能掩盖）。
 * @throws {Error} 未给seed且平台缺crypto.getRandomValues。
 */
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
  // 先用murmur3 fmix32打散种子：LCG对相邻小种子的首个输出几乎相同（seed 1..5首值都≈0.236），不打散会让小种子总是同侧弯曲、同一过冲判定。
  state ^= state >>> 16; state = Math.imul(state, 0x85ebca6b); state ^= state >>> 13; state = Math.imul(state, 0xc2b2ae35); state = (state ^ (state >>> 16)) >>> 0;
  const random = () => { state = (Math.imul(1664525, state) + 1013904223) >>> 0; return state / 4294967296; };
  // 随机数抽取顺序是与Rust实现的共同合同：过冲判定 → (过冲幅度/侧偏) → 弯曲侧 → 两个控制点 → 时长参数 → 每帧(帧距, 抖动)。
  const ux = dx / distance, uy = dy / distance;
  let tx = d.x, ty = d.y;
  if (random() < 0.35 && distance >= 200) {
    const magnitude = Math.min(40, distance * (0.03 + 0.05 * random()));
    const lateral = (random() - 0.5) * 0.5 * magnitude;
    tx = finite(d.x + ux * magnitude + uy * lateral);
    ty = finite(d.y + uy * magnitude - ux * lateral);
  }
  const mx = finite(tx - a.x), my = finite(ty - a.y), mainDistance = finite(Math.hypot(mx, my));
  const nx = my / mainDistance, ny = -mx / mainDistance;
  const side = random() >= 0.5 ? 1 : -1;
  const spread = spreadOverride ?? Math.min(120, Math.max(2, distance * 0.25));
  const anchor = () => {
    const t = 0.1 + 0.8 * random(), offset = side * spread * random();
    return { t, x: finite(a.x + mx * t + nx * offset), y: finite(a.y + my * t + ny * offset) };
  };
  let b = anchor(), c = anchor();
  if (b.t > c.t) [b, c] = [c, b];
  // 64段弦长表近似弧长，速度曲线作用在弧长上而不是贝塞尔参数上；每帧用单调游标反查，整体O(64+帧数)。
  const table = new Array(TABLE + 1).fill(0);
  let px = a.x, py = a.y;
  for (let i = 1; i <= TABLE; i++) {
    const t = i / TABLE, qx = position(a.x, b.x, c.x, tx, t), qy = position(a.y, b.y, c.y, ty, t);
    table[i] = finite(table[i - 1] + Math.hypot(qx - px, qy - py));
    px = qx; py = qy;
  }
  const curveLength = table[TABLE];
  const fittsA = 90 + 40 * random(), fittsB = 130 + 40 * random(), skew = 0.8 + 0.2 * random(), correctionRoll = random();
  const correction = finite(Math.hypot(d.x - tx, d.y - ty));
  const mainTime = finite(moveSpeed === undefined ? fittsA + fittsB * Math.log2(curveLength / 32 + 1) : curveLength / moveSpeed);
  const correctionTime = correction === 0 ? 0 : finite(moveSpeed === undefined ? 110 + 60 * correctionRoll + 20 * Math.sqrt(correction) : 2 * correction / moveSpeed);
  const natural = finite(mainTime + correctionTime);
  if (natural > MAX_TIME) throw new TypeError('Natural path duration exceeds the time budget');
  const total = durationMs ?? natural;
  const mainEnd = natural === 0 ? total : total * (mainTime / natural);
  const frame = Math.max(FRAME, total / MAX_FRAMES);
  const points = [{ x: a.x, y: a.y, timeOffsetMs: 0 }];
  let lastX = a.x, lastY = a.y, cursor = 0, time = 0;
  for (;;) {
    time = finite(time + frame * (1 + (random() - 0.5) * 0.12));
    if (time >= total) break;
    const jitter = (random() - 0.5) * 1.2;
    let x, y;
    if (time < mainEnd) {
      const tau = time / mainEnd;
      const target = minimumJerk(Math.pow(tau, skew)) * curveLength;
      while (cursor < TABLE - 1 && table[cursor + 1] < target) cursor++;
      const span = table[cursor + 1] - table[cursor];
      const t = (cursor + (span > 0 ? Math.min(1, Math.max(0, (target - table[cursor]) / span)) : 0)) / TABLE;
      const wobble = jitter * Math.sin(Math.PI * tau);
      x = position(a.x, b.x, c.x, tx, t) + nx * wobble;
      y = position(a.y, b.y, c.y, ty, t) + ny * wobble;
    } else {
      const tau = (time - mainEnd) / (total - mainEnd), s = minimumJerk(tau), wobble = jitter * Math.sin(Math.PI * tau);
      x = tx + (d.x - tx) * s + nx * wobble;
      y = ty + (d.y - ty) * s + ny * wobble;
    }
    x = pixel(finite(x)); y = pixel(finite(y));
    if (x === lastX && y === lastY) continue;
    points.push({ x, y, timeOffsetMs: time });
    lastX = x; lastY = y;
  }
  if (points.length > 1 && lastX === d.x && lastY === d.y) points.pop();
  points.push({ x: d.x, y: d.y, timeOffsetMs: total });
  return points;
}
