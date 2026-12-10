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

/** 回放库注册表上限：超过时淘汰最久未使用的库。 */
const MAX_LIBRARIES = 8;
/** 回放库总点数上限，防止一次加载占用过多内存。 */
const MAX_LIBRARY_POINTS = 2000000;
/** 没有 profile 时回放按距离缩放时长使用的 Fitts 参数（S359 缺省范围的中值）。 */
const REPLAY_FITTS = { a: 110, b: 150, defaultWidth: 32 };
const libraries = new Map();
let libraryCounter = 0;

/** 标准正态采样（Box-Muller，两次抽取）；u 取 1-random() 避免 ln(0)；与 Rust 实现同顺序。 */
function normal(random) { const u = 1 - random(), v = random(); return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v); }

/** 对数正态采样：exp(mu + sigma·N(0,1))。 */
function lognormal(random, spec) { return Math.exp(spec.mu + spec.sigma * normal(random)); }

/** 按距离的分段线性表取值；距离小于首项或大于末项时取端点值。 */
function lookup(rows, distance) {
  if (distance <= rows[0][0]) return rows[0][1];
  for (let i = 1; i < rows.length; i++) if (distance <= rows[i][0]) { const [d0, p0] = rows[i - 1], [d1, p1] = rows[i]; return p0 + (p1 - p0) * (distance - d0) / (d1 - d0); }
  return rows[rows.length - 1][1];
}

/** 校验对象只含允许字段且必填字段存在（undefined 视为缺失）；返回原对象；@throws {TypeError} */
function section(value, name, required, optional = []) {
  object(value, [...required, ...optional], name);
  for (const key of required) if (!Object.hasOwn(value, key) || value[key] === undefined) throw new TypeError(`${name}.${key} is required`);
  return value;
}

/** 校验有限数且在闭区间内；@returns {number} 原值；@throws {TypeError} */
function ranged(value, name, min, max) {
  number(value, name);
  if (value < min || value > max) throw new TypeError(`${name} must be within ${min}..${max}`);
  return value;
}

/** 校验 {mean, sd}；@returns {{mean:number, sd:number}} */
function meanSd(value, name, min, max, sdMax) { section(value, name, ['mean', 'sd']); return { mean: ranged(value.mean, `${name}.mean`, min, max), sd: ranged(value.sd, `${name}.sd`, 0, sdMax) }; }

/** 校验对数正态 {mu, sigma}；@returns {{mu:number, sigma:number}} */
function logNormalSpec(value, name) { section(value, name, ['mu', 'sigma']); return { mu: ranged(value.mu, `${name}.mu`, -10, 15), sigma: ranged(value.sigma, `${name}.sigma`, 0, 3) }; }

/** 校验距离-概率表 [[距离px, 概率], ...]：1..32 项、距离严格递增、概率 0..1。 */
function probabilityTable(value, name) {
  if (!Array.isArray(value) || value.length < 1 || value.length > 32) throw new TypeError(`${name} must be an array of 1..32 [distance, probability] pairs`);
  const rows = [];
  for (let i = 0; i < value.length; i++) {
    const row = value[i];
    if (!Array.isArray(row) || row.length !== 2) throw new TypeError(`${name}[${i}] must be [distance, probability]`);
    const distance = ranged(row[0], `${name}[${i}][0]`, 0, 1e6), probability = ranged(row[1], `${name}[${i}][1]`, 0, 1);
    if (i > 0 && distance <= rows[i - 1][0]) throw new TypeError(`${name} distances must strictly increase`);
    rows.push([distance, probability]);
  }
  return rows;
}

/**
 * 校验并规整鼠标 profile（schemaVersion 1，由 scripts/mouse-calibration/fit.mjs 生成）。
 * 必填：fitts、velocityShape、primaryReach、submovement、overshoot、curvature、tremor、sampling；可选：click、wheel（轨迹生成不使用，只校验；null 视为省略，与原生 serde 一致）、source（不校验）。
 * @param {*} value 调用方传入的 profile
 * @returns {object} 只含数值的独立副本
 * @throws {TypeError} 未知字段、缺字段、非有限数或越界
 */
function checkProfile(value) {
  section(value, 'profile', ['schemaVersion', 'fitts', 'velocityShape', 'primaryReach', 'submovement', 'overshoot', 'curvature', 'tremor', 'sampling'], ['click', 'wheel', 'source']);
  if (value.schemaVersion !== 1) throw new TypeError('profile.schemaVersion must be 1');
  section(value.fitts, 'profile.fitts', ['a', 'b', 'residualSd', 'defaultWidth']);
  const fitts = { a: ranged(value.fitts.a, 'profile.fitts.a', 0, 10000), b: ranged(value.fitts.b, 'profile.fitts.b', 0, 10000), residualSd: ranged(value.fitts.residualSd, 'profile.fitts.residualSd', 0, 2), defaultWidth: ranged(value.fitts.defaultWidth, 'profile.fitts.defaultWidth', 0, 10000) };
  if (fitts.b === 0 || fitts.defaultWidth === 0) throw new TypeError('profile.fitts.b and defaultWidth must be positive');
  const shape = value.velocityShape;
  if (!Array.isArray(shape) || shape.length !== 21) throw new TypeError('profile.velocityShape must have 21 numbers');
  const velocityShape = shape.map((item, i) => ranged(item, `profile.velocityShape[${i}]`, 0, 1e6));
  if (velocityShape[0] !== 0 || velocityShape[20] !== 0 || !velocityShape.some(item => item > 0)) throw new TypeError('profile.velocityShape must start and end with 0 and contain a positive value');
  const primaryReach = meanSd(value.primaryReach, 'profile.primaryReach', 0.5, 1.2, 0.5);
  section(value.submovement, 'profile.submovement', ['probability', 'maxCount', 'durationMs']);
  const maxCount = ranged(value.submovement.maxCount, 'profile.submovement.maxCount', 0, 3);
  if (!Number.isInteger(maxCount)) throw new TypeError('profile.submovement.maxCount must be an integer');
  const submovement = { probability: probabilityTable(value.submovement.probability, 'profile.submovement.probability'), maxCount, durationMs: logNormalSpec(value.submovement.durationMs, 'profile.submovement.durationMs') };
  section(value.overshoot, 'profile.overshoot', ['probability', 'ratio', 'maxPx']);
  const overshoot = { probability: probabilityTable(value.overshoot.probability, 'profile.overshoot.probability'), ratio: meanSd(value.overshoot.ratio, 'profile.overshoot.ratio', 0, 1, 1), maxPx: ranged(value.overshoot.maxPx, 'profile.overshoot.maxPx', 0, 10000) };
  section(value.curvature, 'profile.curvature', ['bins']);
  if (!Array.isArray(value.curvature.bins) || value.curvature.bins.length !== 8) throw new TypeError('profile.curvature.bins must have 8 items');
  const bins = value.curvature.bins.map((bin, i) => { const name = `profile.curvature.bins[${i}]`; section(bin, name, ['leftProbability', 'ratio']); return { leftProbability: ranged(bin.leftProbability, `${name}.leftProbability`, 0, 1), ratio: meanSd(bin.ratio, `${name}.ratio`, 0, 1, 1) }; });
  section(value.tremor, 'profile.tremor', ['frequencyHz', 'amplitudePx']);
  const tremor = { frequencyHz: ranged(value.tremor.frequencyHz, 'profile.tremor.frequencyHz', 0, 50), amplitudePx: ranged(value.tremor.amplitudePx, 'profile.tremor.amplitudePx', 0, 10) };
  section(value.sampling, 'profile.sampling', ['frameMs', 'jitterRatio']);
  const sampling = { frameMs: ranged(value.sampling.frameMs, 'profile.sampling.frameMs', 1, 1000), jitterRatio: ranged(value.sampling.jitterRatio, 'profile.sampling.jitterRatio', 0, 0.5) };
  if (value.click != null) {
    section(value.click, 'profile.click', ['dwellMs', 'pressMs', 'landing']);
    logNormalSpec(value.click.dwellMs, 'profile.click.dwellMs'); logNormalSpec(value.click.pressMs, 'profile.click.pressMs');
    section(value.click.landing, 'profile.click.landing', ['sdRatio']); ranged(value.click.landing.sdRatio, 'profile.click.landing.sdRatio', 0, 2);
  }
  if (value.wheel != null) {
    section(value.wheel, 'profile.wheel', ['notchDelta', 'intervalMs', 'burstNotches', 'pauseMs', 'reverseProbability']);
    ranged(value.wheel.notchDelta, 'profile.wheel.notchDelta', 0.001, 10000);
    for (const key of ['intervalMs', 'burstNotches', 'pauseMs']) logNormalSpec(value.wheel[key], `profile.wheel.${key}`);
    ranged(value.wheel.reverseProbability, 'profile.wheel.reverseProbability', 0, 1);
  }
  return { fitts, velocityShape, primaryReach, submovement, overshoot, curvature: { bins }, tremor, sampling };
}

/**
 * 加载回放库并注册到本模块（与原生 huaibao.input.loadTraceLibrary 同格式、同校验）。
 * 库格式（schemaVersion 1，由 scripts/mouse-calibration/build-library.mjs 生成）：`{schemaVersion:1, traces:[{points:[[t,x,y],...], id?, w?, mt?}], source?}`；
 * 每条轨迹首点必须是 [0,0,0]（相对运动起点），t 单调不减，末点为点击位置且与起点距离 ≥1px；2..10000 点；库 1..10000 条、总点数 ≤2000000。
 * @param {*} input 库对象
 * @returns {string} 库 id（`trace-library-<序号>`），传给 generatePath 的 `replay.library`
 * @throws {TypeError} 结构或数值不合法
 * @remarks 注册表最多保留 8 个库，超出淘汰最久未使用的；被淘汰的 id 再使用会抛 TypeError。
 */
export function loadTraceLibrary(input) {
  section(input, 'library', ['schemaVersion', 'traces'], ['source']);
  if (input.schemaVersion !== 1) throw new TypeError('library.schemaVersion must be 1');
  if (!Array.isArray(input.traces) || input.traces.length < 1 || input.traces.length > 10000) throw new TypeError('library.traces must have 1..10000 items');
  let total = 0;
  const traces = input.traces.map((trace, index) => {
    const name = `library.traces[${index}]`;
    section(trace, name, ['points'], ['id', 'w', 'mt']);
    const raw = trace.points;
    if (!Array.isArray(raw) || raw.length < 2 || raw.length > 10000) throw new TypeError(`${name}.points must have 2..10000 items`);
    total += raw.length;
    if (total > MAX_LIBRARY_POINTS) throw new TypeError('library exceeds 2000000 points');
    const points = raw.map((p, i) => {
      if (!Array.isArray(p) || p.length !== 3) throw new TypeError(`${name}.points[${i}] must be [t, x, y]`);
      return [number(p[0], `${name}.points[${i}][0]`), number(p[1], `${name}.points[${i}][1]`), number(p[2], `${name}.points[${i}][2]`)];
    });
    if (points[0][0] !== 0 || points[0][1] !== 0 || points[0][2] !== 0) throw new TypeError(`${name}.points[0] must be [0, 0, 0]`);
    for (let i = 1; i < points.length; i++) if (points[i][0] < points[i - 1][0]) throw new TypeError(`${name}.points time must not decrease`);
    const end = points[points.length - 1], d = Math.hypot(end[1], end[2]);
    if (!(d >= 1)) throw new TypeError(`${name} must end at least 1px away from its start`);
    return { points, d, ex: end[1] / d, ey: end[2] / d, angle: (Math.atan2(end[2], end[1]) * 180 / Math.PI + 360) % 360 };
  });
  const id = `trace-library-${++libraryCounter}`;
  libraries.set(id, traces);
  if (libraries.size > MAX_LIBRARIES) libraries.delete(libraries.keys().next().value);
  return id;
}

/** 校验 replay 选项并取出库（刷新 LRU）；@returns {{library:object[], fallback:'synthetic'|'error'}}；@throws {TypeError} */
function checkReplay(value) {
  section(value, 'replay', ['library'], ['fallback']);
  if (typeof value.library !== 'string') throw new TypeError('replay.library must be a trace library id');
  const fallback = value.fallback === undefined ? 'synthetic' : value.fallback;
  if (fallback !== 'synthetic' && fallback !== 'error') throw new TypeError("replay.fallback must be 'synthetic' or 'error'");
  const library = libraries.get(value.library);
  if (!library) throw new TypeError('unknown trace library');
  libraries.delete(value.library); libraries.set(value.library, library);
  return { library, fallback };
}

/** 把中间点取整并去掉与上一点相同的帧，末点精确为终点；points 首项已是起点。 */
function finish(points, last, d, total) {
  if (points.length > 1 && last.x === d.x && last.y === d.y) points.pop();
  points.push({ x: d.x, y: d.y, timeOffsetMs: total });
  return points;
}

/**
 * 回放：挑一条距离（±25%）与方向（±30°）相近的真人轨迹，按新起止点做“沿弦方向缩放+侧向缩放”变换，时间按 Fitts 比例缩放。
 * 候选打分 |ln(D新/D)|/ln1.25 + 角度差/30°，取分数 ≤2 的前 8 条，用种子随机选一条；没有候选返回 null（由调用方决定兜底）。
 * 随机抽取顺序：选样 → 侧向缩放 U(0.9,1.1) → 时间扰动 U(0.95,1.05)；没有候选时不消耗随机数。
 */
function replayPath(a, d, distance, library, profile, targetWidth, durationMs, random) {
  const dx = d.x - a.x, dy = d.y - a.y, angle = (Math.atan2(dy, dx) * 180 / Math.PI + 360) % 360;
  const candidates = [];
  for (let i = 0; i < library.length; i++) {
    const trace = library[i], diff = Math.abs(angle - trace.angle), turn = Math.min(diff, 360 - diff);
    const score = Math.abs(Math.log(distance / trace.d)) / Math.log(1.25) + turn / 30;
    if (score <= 2) candidates.push([score, i]);
  }
  if (!candidates.length) return null;
  candidates.sort((x, y) => x[0] - y[0] || x[1] - y[1]);
  const pool = candidates.slice(0, 8), trace = library[pool[Math.floor(random() * pool.length)][1]];
  const lateral = 0.9 + 0.2 * random(), jitter = 0.95 + 0.1 * random();
  const fitts = profile ? profile.fitts : REPLAY_FITTS, width = targetWidth ?? fitts.defaultWidth;
  const mt = length => fitts.a + fitts.b * Math.log2(length / width + 1);
  const last = trace.points[trace.points.length - 1][0];
  let scale = Math.min(1.25, Math.max(0.8, mt(distance) / mt(trace.d))) * jitter;
  if (durationMs !== undefined) scale = last === 0 ? 0 : durationMs / last;
  const total = durationMs ?? last * scale;
  if (!Number.isFinite(total) || total > MAX_TIME) throw new TypeError('Replay path duration exceeds the time budget');
  const s = distance / trace.d, ux = dx / distance, uy = dy / distance, nx = uy, ny = -ux;
  const points = [{ x: a.x, y: a.y, timeOffsetMs: 0 }];
  let lastPoint = { x: a.x, y: a.y };
  for (let i = 1; i < trace.points.length - 1; i++) {
    const [t, px, py] = trace.points[i], along = px * trace.ex + py * trace.ey, perp = px * trace.ey - py * trace.ex;
    const x = pixel(finite(a.x + (ux * along + nx * perp * lateral) * s)), y = pixel(finite(a.y + (uy * along + ny * perp * lateral) * s));
    if (x === lastPoint.x && y === lastPoint.y) continue;
    points.push({ x, y, timeOffsetMs: Math.min(total, t * scale) });
    lastPoint = { x, y };
  }
  return finish(points, lastPoint, d, total);
}

/**
 * 按 profile 合成：主运动（三次贝塞尔、侧偏按方向分档、速度按 velocityShape）+ 0..maxCount 次修正子运动（最小加加速度直线），叠加低频震颤。
 * 随机抽取顺序：过冲判定 → 过冲幅度或主运动到达比例(正态) → 子运动次数(逐次判定) → [有修正时]主终点侧偏(正态) → 弯曲侧 → 侧偏比(正态)
 * → [无moveSpeed时]主运动时长残差(正态) → 每段修正时长(对数正态，无moveSpeed时) → 两个震颤相位 → 每帧帧距。
 */
function profilePath(a, d, distance, profile, targetWidth, moveSpeed, durationMs, random) {
  const ux = (d.x - a.x) / distance, uy = (d.y - a.y) / distance, width = targetWidth ?? profile.fitts.defaultWidth;
  const overshoot = random() < lookup(profile.overshoot.probability, distance);
  let reach = overshoot
    ? 1 + Math.min(Math.abs(profile.overshoot.ratio.mean + profile.overshoot.ratio.sd * normal(random)), profile.overshoot.maxPx / distance)
    : Math.min(1, Math.max(0.6, profile.primaryReach.mean + profile.primaryReach.sd * normal(random)));
  const chance = lookup(profile.submovement.probability, distance);
  let count = 0;
  while (count < profile.submovement.maxCount && random() < chance) count++;
  if (reach !== 1 && count === 0) { if (overshoot) count = 1; else reach = 1; }
  const lateral = count > 0 ? normal(random) * 0.02 * distance : 0;
  // 终点序列：主运动终点 → 每次修正消除剩余误差的 70% → 精确终点。
  const ends = [count > 0 ? { x: a.x + ux * distance * reach + uy * lateral, y: a.y + uy * distance * reach - ux * lateral } : { x: d.x, y: d.y }];
  for (let i = 1; i < count; i++) { const prev = ends[i - 1]; ends.push({ x: d.x + (prev.x - d.x) * 0.3, y: d.y + (prev.y - d.y) * 0.3 }); }
  if (count > 0) ends.push({ x: d.x, y: d.y });
  const e = ends[0], mx = finite(e.x - a.x), my = finite(e.y - a.y), primary = finite(Math.hypot(mx, my));
  const nx = my / primary, ny = -mx / primary;
  const bin = profile.curvature.bins[Math.round(((Math.atan2(uy, ux) * 180 / Math.PI + 360) % 360) / 45) % 8];
  const side = random() < bin.leftProbability ? 1 : -1;
  // 两个控制点同向偏移 h 时三次贝塞尔中点偏移 0.75h，所以 h = 目标最大侧偏 / 0.75。
  const h = side * Math.abs(bin.ratio.mean + bin.ratio.sd * normal(random)) * primary / 0.75;
  const b = { x: finite(a.x + mx / 3 + nx * h), y: finite(a.y + my / 3 + ny * h) }, c = { x: finite(a.x + 2 * mx / 3 + nx * h), y: finite(a.y + 2 * my / 3 + ny * h) };
  const table = new Array(TABLE + 1).fill(0);
  let px = a.x, py = a.y;
  for (let i = 1; i <= TABLE; i++) {
    const t = i / TABLE, qx = position(a.x, b.x, c.x, e.x, t), qy = position(a.y, b.y, c.y, e.y, t);
    table[i] = finite(table[i - 1] + Math.hypot(qx - px, qy - py));
    px = qx; py = qy;
  }
  const curveLength = table[TABLE];
  const durations = [finite(moveSpeed === undefined ? (profile.fitts.a + profile.fitts.b * Math.log2(curveLength / width + 1)) * Math.exp(profile.fitts.residualSd * normal(random)) : curveLength / moveSpeed)];
  for (let i = 1; i < ends.length; i++) durations.push(finite(moveSpeed === undefined ? lognormal(random, profile.submovement.durationMs) : 2 * Math.hypot(ends[i].x - ends[i - 1].x, ends[i].y - ends[i - 1].y) / moveSpeed));
  const natural = finite(durations.reduce((sum, value) => sum + value, 0));
  if (natural > MAX_TIME) throw new TypeError('Natural path duration exceeds the time budget');
  const total = durationMs ?? natural, ratio = natural === 0 ? 0 : total / natural, bounds = [0];
  for (const value of durations) bounds.push(bounds[bounds.length - 1] + value * ratio);
  bounds[bounds.length - 1] = total;
  const phase1 = random() * 2 * Math.PI, phase2 = random() * 2 * Math.PI;
  const cumulative = [0];
  for (let k = 1; k < 21; k++) cumulative.push(cumulative[k - 1] + (profile.velocityShape[k - 1] + profile.velocityShape[k]) / 2);
  const progressOf = tau => { const scaled = tau * 20, k = Math.min(19, Math.floor(scaled)), f = scaled - k; return (cumulative[k] + (cumulative[k + 1] - cumulative[k]) * f) / cumulative[20]; };
  const frame = Math.max(profile.sampling.frameMs, total / MAX_FRAMES), amplitude = profile.tremor.amplitudePx, frequency = profile.tremor.frequencyHz;
  const points = [{ x: a.x, y: a.y, timeOffsetMs: 0 }];
  let last = { x: a.x, y: a.y }, cursor = 0, segment = 0, time = 0;
  for (;;) {
    time = finite(time + frame * (1 + (random() - 0.5) * 2 * profile.sampling.jitterRatio));
    if (time >= total) break;
    while (segment < durations.length - 1 && time >= bounds[segment + 1]) segment++;
    const span = bounds[segment + 1] - bounds[segment], tau = span > 0 ? Math.min(1, (time - bounds[segment]) / span) : 1;
    let x, y;
    if (segment === 0) {
      const wanted = progressOf(tau) * curveLength;
      while (cursor < TABLE - 1 && table[cursor + 1] < wanted) cursor++;
      const gap = table[cursor + 1] - table[cursor];
      const t = (cursor + (gap > 0 ? Math.min(1, Math.max(0, (wanted - table[cursor]) / gap)) : 0)) / TABLE;
      x = position(a.x, b.x, c.x, e.x, t); y = position(a.y, b.y, c.y, e.y, t);
    } else {
      const from = ends[segment - 1], to = ends[segment], s = minimumJerk(tau);
      x = from.x + (to.x - from.x) * s; y = from.y + (to.y - from.y) * s;
    }
    const wave = time / 1000 * 2 * Math.PI * frequency;
    const tremor = amplitude * Math.sin(Math.PI * time / total) * (0.7 * Math.sin(wave + phase1) + 0.3 * Math.sin(wave * 1.37 + phase2));
    x = pixel(finite(x + nx * tremor)); y = pixel(finite(y + ny * tremor));
    if (x === last.x && y === last.y) continue;
    points.push({ x, y, timeOffsetMs: time });
    last = { x, y };
  }
  return finish(points, last, d, total);
}

/**
 * 生成拟人鼠标轨迹（纯数值，不派发事件）。
 *
 * 时长按Fitts定律随距离对数增长（给moveSpeed时为弧长/平均速度，给durationMs时为该值）；速度沿弧长按最小加加速度钟形分布、峰值略靠前；
 * 采样按约16.7ms一帧并带±6%抖动（总时长超过9000帧时按比例放大帧距）；中间点取整数像素并省略位置不变的帧；
 * 距离≥200px时35%概率越过目标3–8%（最多40px）再以一小段修正移动回到终点。
 *
 * @param {{x:number,y:number}} from 精确起点（首点原样保留，时间0）。
 * @param {{x:number,y:number}} to 精确终点（末点原样保留）。
 * @param {{seed?:number,spreadOverride?:number,moveSpeed?:number,durationMs?:number,targetWidth?:number,profile?:object,replay?:{library:string,fallback?:'synthetic'|'error'}}} options
 *   seed为uint32可复现种子，缺省取一次平台安全随机；spreadOverride为控制点法向最大偏移（像素，非负，0为直线），缺省min(120,max(2,距离×0.25))；
 *   moveSpeed为平均速度px/ms（正数）；durationMs为总时长0..86400000000毫秒；targetWidth为Fitts公式中的目标宽度（正数px，缺省profile.fitts.defaultWidth或32）；
 *   profile为fit.mjs生成的个人参数（与spreadOverride互斥）；replay为回放选项（library为loadTraceLibrary返回的id，fallback缺省'synthetic'；与spreadOverride/moveSpeed互斥）。
 *   优先级：replay（有相近轨迹时）> profile > 缺省S359算法；不给新选项时输出与S359完全一致。
 * @returns {{x:number,y:number,timeOffsetMs:number}[]} 2..约9600点，时间单调不减；有durationMs时末点时间精确等于它。零距离返回两项相同坐标、时间0与durationMs??0。
 * @throws {TypeError} 非法字段/类型、几何溢出、自然时长超过86400000000ms（显式durationMs不能掩盖）、profile不合法、未知库id、互斥选项、replay.fallback='error'且没有相近轨迹。
 * @throws {Error} 未给seed且平台缺crypto.getRandomValues。
 */
export function generatePath(from, to, options = {}) {
  const a = point(from, 'from'), d = point(to, 'to');
  object(options, ['seed', 'spreadOverride', 'moveSpeed', 'durationMs', 'targetWidth', 'profile', 'replay'], 'options');
  const seed = Object.hasOwn(options, 'seed') ? options.seed : undefined;
  const spreadOverride = Object.hasOwn(options, 'spreadOverride') ? options.spreadOverride : undefined;
  const moveSpeed = Object.hasOwn(options, 'moveSpeed') ? options.moveSpeed : undefined;
  const durationMs = Object.hasOwn(options, 'durationMs') ? options.durationMs : undefined;
  if (seed !== undefined && (!Number.isInteger(number(seed, 'seed')) || seed < 0 || seed > 0xffffffff)) throw new TypeError('seed must be uint32');
  if (spreadOverride !== undefined && number(spreadOverride, 'spreadOverride') < 0) throw new TypeError('spreadOverride must be nonnegative');
  if (moveSpeed !== undefined && number(moveSpeed, 'moveSpeed') <= 0) throw new TypeError('moveSpeed must be positive');
  if (durationMs !== undefined && (number(durationMs, 'durationMs') < 0 || durationMs > MAX_TIME)) throw new TypeError('durationMs exceeds the time budget');
  const targetWidth = Object.hasOwn(options, 'targetWidth') ? options.targetWidth : undefined;
  if (targetWidth !== undefined && (number(targetWidth, 'targetWidth') <= 0 || targetWidth > 10000)) throw new TypeError('targetWidth must be within (0, 10000]');
  const profile = Object.hasOwn(options, 'profile') && options.profile !== undefined ? checkProfile(options.profile) : undefined;
  const replay = Object.hasOwn(options, 'replay') && options.replay !== undefined ? checkReplay(options.replay) : undefined;
  if (profile && spreadOverride !== undefined) throw new TypeError('profile and spreadOverride are mutually exclusive');
  if (replay && (spreadOverride !== undefined || moveSpeed !== undefined)) throw new TypeError('replay cannot be combined with spreadOverride or moveSpeed');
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
  if (replay) {
    const replayed = replayPath(a, d, distance, replay.library, profile, targetWidth, durationMs, random);
    if (replayed) return replayed;
    if (replay.fallback === 'error') throw new TypeError('No trace in the library is close to this movement');
  }
  if (profile) return profilePath(a, d, distance, profile, targetWidth, moveSpeed, durationMs, random);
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
