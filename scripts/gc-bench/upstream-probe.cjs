/** S372 上游候选探针（只读）：Worker 全局自有属性、userActivation、鼠标事件坐标、CSS 访问器位置、Canvas 渐变、离线音频、异常 stack、unload。用法：node upstream-probe.cjs <SDK目录> */
const {resolve} = require('node:path');
const html = `<!doctype html><body style="margin:0">
<div id="box" style="position:absolute;left:100.5px;top:50.25px;width:200px;height:100px;background:#ccc"></div>
<button id="b" style="position:absolute;left:400px;top:300px;width:100px;height:40px">b</button>
<script>
window.log = [];
for (const t of ['mouseenter','mouseleave','mouseover','mouseout']) box.addEventListener(t, e => log.push([t, e.target.id]));
box.addEventListener('mousemove', e => { if (!window.firstMove) window.firstMove = {clientX: e.clientX, offsetX: e.offsetX, layerX: e.layerX, pageX: e.pageX, screenX: e.screenX}; });
b.addEventListener('click', e => { window.clickInfo = {offsetX: e.offsetX, offsetY: e.offsetY, layerX: e.layerX, detail: e.detail, isTrusted: e.isTrusted, ua: { active: navigator.userActivation && navigator.userActivation.isActive, been: navigator.userActivation && navigator.userActivation.hasBeenActive } }; });
</script></body>`;
const workerSrc = `const own = Object.getOwnPropertyNames(self);
postMessage(JSON.stringify({ ownCount: own.length, ownHas: ['setTimeout','fetch','atob','location','navigator','postMessage','onmessage','self','importScripts','close','crypto'].filter(k => own.includes(k)) }));`;
(async () => {
  const {createBrowser} = require(resolve(process.argv[2]));
  const browser = await createBrowser();
  try {
    const page = await browser.newPage({resources: {local: [{url: 'https://p.test/', contentType: 'text/html', body: html}, {url: 'https://p.test/w.js', contentType: 'text/javascript', body: workerSrc}]}});
    await page.goto('https://p.test/');
    const out = {};
    out.activationBefore = JSON.parse(await page.evaluate('JSON.stringify(navigator.userActivation ? {active: navigator.userActivation.isActive, been: navigator.userActivation.hasBeenActive} : "无 userActivation")'));
    const input = page.huaibao.input;
    await input.mouseMove([{x: 50, y: 60, timeOffsetMs: 0}, {x: 150, y: 80, timeOffsetMs: 16}, {x: 260, y: 120, timeOffsetMs: 33}, {x: 350, y: 220, timeOffsetMs: 50}]);
    await page.huaibao.clock.resume();
    await input.click('#b');
    await page.huaibao.clock.resume();
    out.events = JSON.parse(await page.evaluate('JSON.stringify({log, firstMove: window.firstMove, clickInfo: window.clickInfo, activationAfter: navigator.userActivation ? {active: navigator.userActivation.isActive, been: navigator.userActivation.hasBeenActive} : null})'));
    out.dom = JSON.parse(await page.evaluate(`JSON.stringify({
      styleOwnKeys: Object.getOwnPropertyNames(document.body.style).length,
      colorOwn: Object.prototype.hasOwnProperty.call(document.body.style, 'color'),
      colorOnProto: ['CSSStyleProperties', 'CSS2Properties', 'CSSStyleDeclaration'].filter(n => self[n] && Object.getOwnPropertyDescriptor(self[n].prototype, 'color')),
      canvas: (() => { const c = document.createElement('canvas').getContext('2d'); return { radial: typeof c.createRadialGradient, conic: typeof c.createConicGradient }; })(),
      ctxCtor: (() => { try { new CanvasRenderingContext2D(); return '可构造'; } catch (e) { return e.name; } })(),
      domExStack: (() => { const e = new DOMException('x'); return { hasStack: 'stack' in e, own: Object.prototype.hasOwnProperty.call(e, 'stack') }; })(),
      offline: typeof OfflineAudioContext,
    })`));
    out.audio = await page.evaluate(`(async () => { try { const ctx = new OfflineAudioContext(1, 5000, 44100); const o = ctx.createOscillator(); const c = ctx.createDynamicsCompressor(); o.connect(c); c.connect(ctx.destination); o.start(0); const buf = await ctx.startRendering(); const d = buf.getChannelData(0); let s = 0; for (let i = 4500; i < 5000; i++) s += Math.abs(d[i]); return 'sum=' + s; } catch (e) { return 'error ' + e.name + ': ' + e.message; } })()`);
    out.worker = await page.evaluate(`new Promise(r => { const w = new Worker('/w.js'); w.onmessage = e => r(JSON.parse(e.data)); w.onerror = e => r('error ' + e.message); setTimeout(() => r('timeout'), 5000); })`);
    console.log(JSON.stringify(out, null, 1));
    await page.close();
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exit(1); });
