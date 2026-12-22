/**
 * S373 第一批上游移植的黑盒验收：经 Node SDK 打开真实页面，只断言页面可见结果。
 * - A1 user activation 最小版：鼠标移动不激活；huaibao.input.click 后 isActive/hasBeenActive 为 true；5 秒后瞬时激活过期、sticky 保留；getter 归属与非法 receiver。
 * - A2 定时器：Window/Worker 嵌套 setTimeout(0) 第 7 层起至少 4ms；setInterval(0) 同样钳制；setInterval(10) 回调耗时 3ms 时节拍不漂移。
 * - A3 Canvas/WebGL 上下文构造器：new 与直接调用都抛 TypeError: Illegal constructor（直接调用 WEBGL_debug_renderer_info 曾使进程崩溃）；工厂实例原型、方法与常量正常。
 * 用法：node s373-accept.cjs <SDK目录>。全部通过时退出码为 0，任一失败为 1，并打印每项实际值。
 */
const {resolve} = require('node:path');
const html = `<!doctype html><body style="margin:0"><button id="b" style="position:absolute;left:100px;top:100px;width:120px;height:40px">b</button>
<script>b.addEventListener('click', () => { window.inClick = {active: navigator.userActivation.isActive, been: navigator.userActivation.hasBeenActive}; });</script></body>`;
const nestedSource = `new Promise(done => { const gaps = []; let n = 0, last = performance.now(); const t0 = last;
  const step = () => { const now = performance.now(); gaps.push(now - last); last = now; if (++n < 100) setTimeout(step, 0); else done({total: last - t0, early: Math.max(...gaps.slice(0, 6)), late: Math.min(...gaps.slice(7))}); };
  setTimeout(step, 0); })`;
const workerSource = `const nested = ${nestedSource}; nested.then(r => postMessage(r));`;

const results = [];
/** 记录一项断言；name 为检查项，ok 为是否通过，actual 为实际值（失败时便于定位）。 */
const check = (name, ok, actual) => results.push({name, ok: !!ok, actual});
const sleep = ms => new Promise(r => setTimeout(r, ms));

(async () => {
  const {createBrowser} = require(resolve(process.argv[2]));
  const browser = await createBrowser();
  try {
    const page = await browser.newPage({resources: {local: [
      {url: 'https://s373.test/', contentType: 'text/html', body: html},
      {url: 'https://s373.test/w.js', contentType: 'text/javascript', body: workerSource},
    ]}});
    await page.goto('https://s373.test/');
    const evalJson = async source => JSON.parse(await page.evaluate(`(async () => JSON.stringify(await (${source})))()`));
    const activation = () => evalJson('({active: navigator.userActivation.isActive, been: navigator.userActivation.hasBeenActive})');

    // A1
    const before = await activation();
    check('A1 初始未激活', !before.active && !before.been, before);
    await page.huaibao.input.mouseMove([{x: 10, y: 10, timeOffsetMs: 0}, {x: 60, y: 60, timeOffsetMs: 16}]);
    await page.huaibao.clock.resume();
    const afterMove = await activation();
    check('A1 鼠标移动不激活', !afterMove.active && !afterMove.been, afterMove);
    const synthetic = await evalJson(`(() => { b.dispatchEvent(new MouseEvent('mousedown', {bubbles: true})); b.click(); return {active: navigator.userActivation.isActive, been: navigator.userActivation.hasBeenActive}; })()`);
    check('A1 脚本事件不激活', !synthetic.active && !synthetic.been, synthetic);
    await page.huaibao.input.click('#b');
    await page.huaibao.clock.resume();
    const inClick = await evalJson('window.inClick');
    check('A1 原生点击回调内已激活', inClick && inClick.active && inClick.been, inClick);
    const afterClick = await activation();
    check('A1 点击后 5 秒内 isActive', afterClick.active && afterClick.been, afterClick);
    const surface = await evalJson(`(() => { const p = UserActivation.prototype; const d = Object.getOwnPropertyDescriptor(p, 'isActive'); let error = null; try { d.get.call({}); } catch (e) { error = e.name + ': ' + e.message; }
      return {own: Object.getOwnPropertyNames(navigator.userActivation), getter: typeof d.get, setter: d.set === undefined, enumerable: d.enumerable, been: typeof Object.getOwnPropertyDescriptor(p, 'hasBeenActive').get, error}; })()`);
    check('A1 getter 在原型且非法 receiver 报错', surface.own.length === 0 && surface.getter === 'function' && surface.setter && surface.been === 'function' && surface.error === 'TypeError: Illegal invocation', surface);

    // A3
    const ctors = await evalJson(`(() => Object.fromEntries(['CanvasRenderingContext2D', 'OffscreenCanvasRenderingContext2D', 'WebGLRenderingContext', 'WEBGL_debug_renderer_info', 'WEBGL_lose_context'].map(n => {
      const C = self[n]; const run = f => { try { f(); return 'ok'; } catch (e) { return e.name + ': ' + e.message; } };
      return [n, C ? {new: run(() => new C()), call: run(() => C())} : 'missing']; })))()`);
    // Chrome 不在全局公开 WebGL 扩展接口，只应能从扩展对象取得。
    check('A3 三个上下文接口不可构造，扩展接口不公开', Object.entries(ctors).every(([name, v]) => name.startsWith('WEBGL_') ? v === 'missing' : /^TypeError: .*Illegal constructor/.test(v.new) && /^TypeError: /.test(v.call)), ctors);
    const factory = await evalJson(`(() => { const x = document.createElement('canvas').getContext('2d'); const g = document.createElement('canvas').getContext('webgl'); const o = new OffscreenCanvas(8, 8).getContext('2d');
      const dbg = g && g.getExtension('WEBGL_debug_renderer_info'); const lose = g && g.getExtension('WEBGL_lose_context'); const grad = x.createLinearGradient(0, 0, 1, 1); grad.addColorStop(0, 'red'); x.fillStyle = grad; x.fillRect(0, 0, 1, 1);
      return { ctx2d: Object.getPrototypeOf(x) === CanvasRenderingContext2D.prototype, off: o instanceof OffscreenCanvasRenderingContext2D && typeof o.fillRect === 'function', gl: g ? g instanceof WebGLRenderingContext && typeof g.getParameter(g.VERSION) === 'string' : 'no-webgl',
        dbg: dbg ? Object.prototype.toString.call(dbg) === '[object WebGLDebugRendererInfo]' && dbg.UNMASKED_VENDOR_WEBGL === 0x9245 && dbg.UNMASKED_RENDERER_WEBGL === 0x9246 && !Object.prototype.hasOwnProperty.call(dbg, 'constructor') : 'no-ext',
        lose: lose ? Object.prototype.toString.call(lose) === '[object WebGLLoseContext]' && typeof lose.loseContext === 'function' : 'no-ext' }; })()`);
    check('A3 工厂实例原型/方法/常量正常', Object.values(factory).every(v => v === true), factory);

    // A2
    const nested = await evalJson(nestedSource);
    check('A2 Window 嵌套第 1–6 层不钳制、第 8 层起 ≥4ms', nested.early < 4 && nested.late >= 3.9 && nested.total >= 350, nested);
    const interval = await evalJson(`new Promise(done => { const t0 = performance.now(); let k = 0; const id = setInterval(() => { if (++k === 100) { clearInterval(id); done({total: performance.now() - t0}); } }, 0); })`);
    check('A2 setInterval(0) 100 次 ≥ 350ms', interval.total >= 350, interval);
    const cadence = await evalJson(`new Promise(done => { const t0 = performance.now(); let k = 0; const id = setInterval(() => { const s = performance.now(); while (performance.now() - s < 3) {} if (++k === 20) { clearInterval(id); done({total: performance.now() - t0}); } }, 10); })`);
    check('A2 setInterval(10) 回调 3ms 时 20 次约 200ms（不漂移到 ~260ms）', cadence.total >= 190 && cadence.total < 235, cadence);
    const worker = await evalJson(`new Promise(r => { const w = new Worker('/w.js'); w.onmessage = e => { w.terminate(); r(e.data); }; w.onerror = e => r({error: e.message}); setTimeout(() => r({error: 'timeout'}), 8000); })`);
    check('A2 Worker 嵌套同样钳制', !worker.error && worker.early < 4 && worker.late >= 3.9 && worker.total >= 350, worker);

    // A1 过期：最后一次可信输入后等待 5 秒以上
    await sleep(5300);
    const expired = await activation();
    check('A1 5 秒后瞬时激活过期、sticky 保留', !expired.active && expired.been, expired);
    await page.close();
  } finally { await browser.close(); }
  for (const r of results) console.log(`${r.ok ? 'PASS' : 'FAIL'} ${r.name} ${JSON.stringify(r.actual)}`);
  const failed = results.filter(r => !r.ok).length;
  console.log(`${results.length - failed}/${results.length} 通过`);
  process.exit(failed ? 1 : 0);
})().catch(e => { console.error(e); process.exit(1); });
