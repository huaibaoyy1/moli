/**
 * 按个人 profile 生成点击时序与滚轮步骤的纯 JS 工具（S363/S365），供宿主自动化脚本调用；不派发事件、不访问 Moli。
 *
 * - sampleClick(profile, rect, options)：返回落点、停留时间、按住时长，用于“mouseMoveTo 到落点 → 等 dwellMs → pointerDown → 等 pressMs → pointerUp”。
 * - wheelSteps(profile, totalDeltaY, options)：返回可直接传给 huaibao.input.wheel(steps) 的步骤，按你的滚动习惯分段、带停顿和偶尔回滚。
 *
 * 等待时长在虚拟时钟下推进即可（例如 page.huaibao.clock.advance(ms)），不需要真实等待。
 * 随机源：给 seed 时可复现（局部 LCG + fmix32）；缺省取一次 crypto.getRandomValues。
 */
import { DEFAULT_PROFILE } from './fit.mjs';

/** 创建局部随机源；seed 为 uint32 或 undefined。 */
function randomSource(seed) {
  let state = seed === undefined ? globalThis.crypto.getRandomValues(new Uint32Array(1))[0] : seed >>> 0;
  state ^= state >>> 16; state = Math.imul(state, 0x85ebca6b); state ^= state >>> 13; state = Math.imul(state, 0xc2b2ae35); state = (state ^ (state >>> 16)) >>> 0;
  const next = () => { state = (Math.imul(1664525, state) + 1013904223) >>> 0; return state / 4294967296; };
  const normal = () => { const u = 1 - next(), v = next(); return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v); };
  return { next, normal, lognormal: spec => Math.exp(spec.mu + spec.sigma * normal()) };
}

/**
 * 生成一次点击的落点与时序。
 * @param {object} profile fit.mjs 生成的 profile（缺 click 段时用缺省值）
 * @param {{left:number, top:number, width:number, height:number}} rect 目标元素的根视口矩形（getBoundingClientRect）
 * @param {{seed?:number}} [options]
 * @returns {{x:number, y:number, dwellMs:number, pressMs:number}} 落点为整数像素，夹在矩形内缩 2px 的范围内；dwellMs 为到达后到按下的停顿，pressMs 为按住时长
 */
export function sampleClick(profile, rect, options = {}) {
  const click = profile?.click ?? DEFAULT_PROFILE.click, random = randomSource(options.seed);
  const cx = rect.left + rect.width / 2, cy = rect.top + rect.height / 2;
  const x = cx + random.normal() * click.landing.sdRatio * rect.width, y = cy + random.normal() * click.landing.sdRatio * rect.height;
  const inset = (value, low, size) => Math.round(Math.min(low + size - 2, Math.max(low + 2, value)));
  return { x: inset(x, rect.left, rect.width), y: inset(y, rect.top, rect.height), dwellMs: random.lognormal(click.dwellMs), pressMs: random.lognormal(click.pressMs) };
}

/**
 * 生成滚轮步骤：每格 notchDelta，按段（burstNotches 格）连续滚动、段内间隔 intervalMs、段间停顿 pauseMs；按 reverseProbability 多滚一格再回滚一格。
 * @param {object} profile fit.mjs 生成的 profile（缺 wheel 段时用缺省值）
 * @param {number} totalDeltaY 期望纵向滚动总量（px，正数向下，负数向上）
 * @param {{seed?:number}} [options]
 * @returns {{deltaY:number, timeOffsetMs:number}[]} 实际总量是 notchDelta 的整数倍（与期望相差不超过半格）；totalDeltaY 为 0 时返回空数组
 * @throws {TypeError} totalDeltaY 不是有限数
 */
export function wheelSteps(profile, totalDeltaY, options = {}) {
  if (typeof totalDeltaY !== 'number' || !Number.isFinite(totalDeltaY)) throw new TypeError('totalDeltaY must be a finite number');
  const wheel = profile?.wheel ?? DEFAULT_PROFILE.wheel, random = randomSource(options.seed), sign = Math.sign(totalDeltaY) || 1, notch = wheel.notchDelta;
  let remaining = Math.round(Math.abs(totalDeltaY) / notch);
  const steps = [];
  let time = 0;
  while (remaining > 0) {
    const burst = Math.max(1, Math.round(random.lognormal(wheel.burstNotches)));
    for (let k = 0; k < burst && remaining > 0; k++, remaining--) {
      steps.push({ deltaY: sign * notch, timeOffsetMs: time });
      time += random.lognormal(wheel.intervalMs);
    }
    if (remaining > 0) time += random.lognormal(wheel.pauseMs);
  }
  if (steps.length && random.next() < wheel.reverseProbability) {
    steps.push({ deltaY: sign * notch, timeOffsetMs: time });
    time += random.lognormal(wheel.pauseMs);
    steps.push({ deltaY: -sign * notch, timeOffsetMs: time });
  }
  return steps;
}
