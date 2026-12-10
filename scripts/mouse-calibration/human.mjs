/**
 * 按个人 profile/session 生成点击时序、滚轮步骤并串联执行页面动作的 JS 工具（S363/S367）。
 *
 * - sampleClick(profile, rect, options)：纯计算，返回落点、到达后停顿、按住时长。
 * - wheelSteps(profile, totalDeltaY, options)：纯计算，返回可直接传给 huaibao.input.wheel(steps) 的步骤，按你的滚动习惯分段、带停顿和偶尔回滚。
 * - perform(page, actions, options)：Node SDK 执行器，把“点某元素 / 滚动 / 停顿 / 移动”串成连贯的操作：
 *   停顿（可带静止漂移）→ 必要时滚动 → 移动（profile 合成或回放，长距离偶尔中途停一下）→ 到达后停顿 → 按下 → 按住 → 抬起。
 *   只调用已有原生入口（mouseMove/mouseMoveTo/wheel/pointerDown/pointerUp/clock.advance），全程走 Page 虚拟时钟，不真实等待、不注入页面脚本模拟事件。
 *
 * 随机源：给 seed 时可复现（局部 LCG + fmix32）；缺省取一次 crypto.getRandomValues。
 */
import { DEFAULT_PROFILE, DEFAULT_SESSION } from './fit.mjs';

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

/**
 * 按个人节奏执行一串页面动作（Node SDK Page）。
 *
 * 每个 click 步骤：目标在其滚动容器（最近的可滚动祖先，没有则为视口）的可视区内时先停顿 thinkMs（按 session.idle 概率带 1–3 个小幅漂移点）；
 * 不在时停顿 scroll.leadMs →（鼠标不在该容器上时先移进容器）→ 按 wheelSteps 滚动 → 停顿 scroll.settleMs → 重新读矩形（最多滚 4 轮）。
 * 不需要滚动时，按 session.preMove 概率先往拟合出的方向挪开一段（落点夹在视口内），停 preMove.pauseMs 后再瞄准。然后用 sampleClick 取落点与时序，mouseMoveTo 移过去（>200px 时按 session.midPause 概率先移到 55–80% 处停一下），
 * 停 dwellMs → pointerDown(选择器) → 停 pressMs → pointerUp(选择器)。光标已在目标上，原生按下/抬起原地执行，不再瞬移。
 *
 * @param {object} page Node SDK 的 Page（用到 page.evaluate、page.huaibao.input.*、page.huaibao.clock.advance/resume）
 * @param {Array<{click:string}|{scroll:number}|{wait:number}|{move:{x:number,y:number}}>} actions 依次执行：
 *   click 为 CSS 选择器；scroll 为纵向滚动量（px，正数向下，在当前鼠标位置滚，目标在内部滚动容器里时先 move 到容器内）；
 *   wait 为额外停顿（ms，只推进虚拟时钟）；move 为根视口坐标（只移动不点击，按 thinkMs 停顿后移动）。
 * @param {object} [options]
 * @param {object} [options.profile] 鼠标 profile，缺省 DEFAULT_PROFILE
 * @param {object} [options.session] 动作节奏，缺省 DEFAULT_SESSION（fit.mjs 生成的 session.json）
 * @param {{library:string, fallback?:'synthetic'|'error'}} [options.replay] 给出时移动用回放（profile 用于时间缩放与兜底）
 * @param {number} [options.seed] uint32；给出时整串可复现（各步 seed 由它派生）
 * @param {{x:number,y:number}} [options.from] 当前鼠标位置，缺省 {x:0,y:0}；连续调用时传上一次返回的 position
 * @param {boolean} [options.resume] 缺省 true：结束（含失败）后调用 clock.resume() 恢复真实速率；false 时保持冻结
 * @returns {Promise<{position:{x:number,y:number}, virtualMs:number, log:object[]}>} 结束时鼠标位置、推进的虚拟时间合计、逐步记录
 * @throws {TypeError} actions 不是数组或某步格式不对（同步检查，未派发任何事件）；选择器找不到元素、原生输入或时钟推进失败时 Promise 拒绝，已派发的事件不回滚
 */
export async function perform(page, actions, options = {}) {
  if (!Array.isArray(actions)) throw new TypeError('actions must be an array');
  for (const action of actions) {
    const keys = Object.keys(action ?? {});
    if (keys.length !== 1 || !['click', 'scroll', 'wait', 'move'].includes(keys[0])) throw new TypeError('each action must be one of {click}, {scroll}, {wait}, {move}');
  }
  const profile = options.profile ?? DEFAULT_PROFILE, session = options.session ?? DEFAULT_SESSION, random = randomSource(options.seed);
  const input = page.huaibao.input, clock = page.huaibao.clock, log = [];
  let position = { ...(options.from ?? { x: 0, y: 0 }) }, virtualMs = 0;
  const seed = () => Math.floor(random.next() * 4294967296);
  const advance = async ms => { if (ms > 0) { await clock.advance(ms); virtualMs += ms; } };
  /** 停顿 ms；按概率在停顿中途插入 1–3 个小幅漂移点（真实鼠标手放着不动时多数完全静止）。 */
  const pause = async ms => {
    if (!(random.next() < session.idle.moveProbability)) { await advance(ms); return; }
    const count = 1 + Math.floor(random.next() * 3), radius = random.lognormal(session.idle.driftPx), points = [];
    for (let k = 1; k <= count; k++) { const angle = random.next() * 2 * Math.PI, r = radius * random.next(); points.push({ x: Math.round(position.x + Math.cos(angle) * r), y: Math.round(position.y + Math.sin(angle) * r), timeOffsetMs: ms * k / (count + 1) }); }
    await input.mouseMove(points);
    position = { x: points.at(-1).x, y: points.at(-1).y };
    virtualMs += points.at(-1).timeOffsetMs;
    await advance(ms - points.at(-1).timeOffsetMs);
  };
  /** 移动到 to；width 为目标宽度（Fitts W）；长距离按概率中途停一下。 */
  const moveTo = async (to, width) => {
    const distance = Math.hypot(to.x - position.x, to.y - position.y);
    if (distance < 1) return;
    const base = { ...(options.replay ? { replay: options.replay } : {}), profile, ...(width ? { targetWidth: Math.min(10000, Math.max(1, width)) } : {}) };
    if (distance > 200 && random.next() < session.midPause.probability) {
      const f = 0.55 + 0.25 * random.next(), side = (random.next() - 0.5) * 0.1 * distance, ux = (to.x - position.x) / distance, uy = (to.y - position.y) / distance;
      const mid = { x: Math.round(position.x + ux * distance * f + uy * side), y: Math.round(position.y + uy * distance * f - ux * side) };
      virtualMs += (await input.mouseMoveTo(position, mid, { seed: seed(), ...base })).advancedMs;
      position = mid;
      await advance(random.lognormal(session.midPause.durationMs));
    }
    virtualMs += (await input.mouseMoveTo(position, to, { seed: seed(), ...base })).advancedMs;
    position = { x: to.x, y: to.y };
  };
  /**
   * 读取选择器对应元素的视口矩形，以及它的可视区 view（最近的纵向可滚动祖先的内容区与视口的交集；没有可滚动祖先时为视口）。
   * 只读布局，不改页面状态；找不到元素时拒绝。
   */
  const rectOf = async selector => {
    const text = await page.evaluate(`(() => {
      const el = document.querySelector(${JSON.stringify(selector)}); if (!el) return '';
      const r = el.getBoundingClientRect(); let view = { left: 0, top: 0, right: innerWidth, bottom: innerHeight }, inner = false;
      for (let node = el.parentElement; node && node !== document.body && node !== document.documentElement; node = node.parentElement) {
        if (!/(auto|scroll|overlay)/.test(getComputedStyle(node).overflowY) || node.scrollHeight <= node.clientHeight) continue;
        const c = node.getBoundingClientRect(), top = c.top + node.clientTop, left = c.left + node.clientLeft;
        view = { left: Math.max(0, left), top: Math.max(0, top), right: Math.min(innerWidth, left + node.clientWidth), bottom: Math.min(innerHeight, top + node.clientHeight) }; inner = true; break;
      }
      return JSON.stringify({ left: r.left, top: r.top, width: r.width, height: r.height, view, inner, vw: innerWidth, vh: innerHeight });
    })()`);
    if (!text) throw new Error(`perform: no element matches ${selector}`);
    return JSON.parse(text);
  };
  const visible = ({ left, top, width, height, view }) => top >= view.top && top + height <= view.bottom && left >= view.left && left + width <= view.right;
  /** 按 wheelSteps 在当前鼠标位置滚动 deltaY。 */
  const scroll = async deltaY => { const steps = wheelSteps(profile, deltaY, { seed: seed() }); if (steps.length) virtualMs += (await input.wheel(steps)).advancedMs; return steps.length; };
  try {
    for (const action of actions) {
      const before = virtualMs;
      if ('wait' in action) await advance(action.wait);
      else if ('scroll' in action) { await pause(random.lognormal(session.scroll.leadMs)); await scroll(action.scroll); }
      else if ('move' in action) { await pause(random.lognormal(session.thinkMs)); await moveTo({ x: action.move.x, y: action.move.y }, 0); }
      else {
        let rect = await rectOf(action.click), rounds = 0;
        if (visible(rect)) {
          await pause(random.lognormal(session.thinkMs));
          // 瞄准前先挪开：按方向概率选档，档内 ±22.5° 均匀，幅度对数正态；挪开不点击，宽度不参与时长计算。
          const pre = session.preMove;
          if (pre && random.next() < pre.probability) {
            let pick = random.next(), bin = 0;
            while (bin < 7 && pick >= pre.directionBins[bin]) pick -= pre.directionBins[bin++];
            const angle = (bin * 45 + (random.next() - 0.5) * 45) * Math.PI / 180, amplitude = random.lognormal(pre.amplitudePx);
            const away = { x: Math.round(Math.min(rect.vw - 5, Math.max(5, position.x + Math.cos(angle) * amplitude))), y: Math.round(Math.min(rect.vh - 5, Math.max(5, position.y + Math.sin(angle) * amplitude))) };
            await moveTo(away, 0);
            await advance(random.lognormal(pre.pauseMs));
          }
        }
        // 目标不在可视区内：先停一下再滚，滚完停一下重新读位置；最多 4 轮，仍不可见就交给原生按下时的最小滚动。
        while (!visible(rect) && rounds < 4) {
          await pause(random.lognormal(session.scroll.leadMs));
          const { view } = rect;
          // 滚轮作用于鼠标下方的滚动容器：鼠标不在目标所在容器上时，先移到容器内（靠近目标横坐标、纵向中部随机处）。
          if (rect.inner && !(position.x > view.left && position.x < view.right && position.y > view.top && position.y < view.bottom)) {
            const margin = Math.min(40, (view.right - view.left) / 4), x = Math.min(view.right - margin, Math.max(view.left + margin, rect.left + rect.width / 2 + (random.next() - 0.5) * 120));
            await moveTo({ x: Math.round(x), y: Math.round(view.top + (view.bottom - view.top) * (0.3 + 0.4 * random.next())) }, 0);
          }
          const delta = rect.top + rect.height / 2 - (view.top + (view.bottom - view.top) * (0.3 + 0.3 * random.next()));
          if (!(await scroll(delta))) break;
          await advance(random.lognormal(session.scroll.settleMs));
          rect = await rectOf(action.click);
          rounds++;
        }
        const click = sampleClick(profile, rect, { seed: seed() });
        await moveTo({ x: click.x, y: click.y }, Math.min(rect.width, rect.height));
        await advance(click.dwellMs);
        await input.pointerDown(action.click);
        await advance(click.pressMs);
        await input.pointerUp(action.click);
        log.push({ click: action.click, at: { x: click.x, y: click.y }, scrollRounds: rounds, virtualMs: virtualMs - before });
        continue;
      }
      log.push({ ...action, virtualMs: virtualMs - before });
    }
  } finally {
    if (options.resume !== false) await clock.resume();
  }
  return { position, virtualMs, log };
}
