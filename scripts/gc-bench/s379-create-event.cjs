/** 列出所有 *Event 接口在 createEvent（含小写、复数别名）与 new 下的结果。用法：node ce-probe.cjs <chromium|moli> <目录> */
const {resolve} = require('node:path');
const [kind, dir] = process.argv.slice(2);
const src = `(() => {
  const names = Object.getOwnPropertyNames(window).filter(n => /Events?$/.test(n) && typeof window[n] === 'function').sort();
  const extra = ['Events', 'HTMLEvents', 'UIEvents', 'MouseEvents', 'KeyEvents', 'SVGEvents', 'SVGZoomEvents', 'MutationEvents', 'MutationEvent', 'TouchEvent', 'OrientationEvent', 'beforeunloadevent'];
  const out = {};
  for (const n of [...names, ...extra]) {
    let ce; try { const e = document.createEvent(n); ce = Object.getPrototypeOf(e).constructor.name + (e.cancelable || e.bubbles ? ':init' : ''); } catch (e) { ce = e.name; }
    let nw = 'n/a'; if (typeof window[n] === 'function') { try { new window[n]('x'); nw = 'ok'; } catch (e) { nw = e.name; } }
    out[n] = ce + ' | new=' + nw;
  }
  return out;
})()`;
(async () => {
  let r;
  if (kind === 'chromium') {
    const b = await require(dir).chromium.launch(); const p = await b.newPage(); await p.setContent('<body></body>');
    r = await p.evaluate(src); await b.close();
  } else {
    const b = await require(resolve(dir)).createBrowser(); const p = await b.newPage(); await p.goto('about:blank');
    r = JSON.parse(await p.evaluate(`JSON.stringify(${src})`)); await b.close();
  }
  console.log(JSON.stringify(r, null, 1));
})().catch(e => { console.error(e); process.exit(1); });
