import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { startMoli } from './input-events-wpt-driver.mjs';

const exe = resolve(process.argv[2] ?? 'target/quick-dev/moli.exe');
const output = resolve(process.argv[3] ?? 'doc/evidence/INPUT_EVENTS_20261016_GEOMETRY.json');
const cases = [];
const fixture = createServer((request, response) => {
  response.setHeader('content-type', 'text/html');
  if (request.url.startsWith('/empty')) response.end('<!doctype html><style>html,body{margin:0}</style><body><script>addEventListener("mousedown",e=>parent.postMessage({kind:"empty",type:e.type,target:e.target.localName,view:e.view===window,trusted:e.isTrusted},"*"))</script>');
  else if (request.url.startsWith('/child')) response.end(`<!doctype html><style>body{margin:0}button{position:absolute;left:10px;top:10px;width:100px;height:50px}</style><button id="inside">child</button><script>document.getElementById('inside').onclick=e=>parent.postMessage({kind:${JSON.stringify(request.url)},type:e.type,ctor:e.constructor.name,realm:e.constructor===PointerEvent&&e instanceof PointerEvent,view:e.view===window,trusted:e.isTrusted},'*')</script>`);
  else response.end('<!doctype html><style>body{margin:0;height:1200px}#stable{position:absolute;left:80px;top:80px;width:120px;height:60px}</style><button id="stable">stable</button><script>globalThis.childEvents=[];addEventListener("message",e=>childEvents.push(e.data))</script>');
});
await new Promise((done, fail) => { fixture.once('error', fail); fixture.listen(0, '127.0.0.1', done); });
const url = `http://127.0.0.1:${fixture.address().port}`;
const previous = { profile: process.env.MOLI_CPU_PROFILE, log: process.env.RUST_LOG };
process.env.MOLI_CPU_PROFILE = '1';
process.env.RUST_LOG = 'info';
let sut;

/** 等待日志管道交付，不推进页面时钟；无参数，返回Promise，无错误，不作为速度测量。 */
async function settle() { await new Promise(done => setTimeout(done, 40)); }

/** 统计真实原生日志；无参数，返回layout_pass数量，无错误，不读取占位CDP Performance.LayoutCount。 */
function layouts() { return (sut.metadata.logs.join('').match(/stage="?layout_pass"?(?:\s|$)/g) ?? []).length; }

/** 独立记录几何合同；参数为名称和异步执行器，返回Promise，失败保留实际结果并继续后续类。 */
async function test(name, run) {
  const row = { name, value: null, error: null };
  cases.push(row);
  try { await run(row); } catch (error) { row.error = { message: error.message, stack: error.stack }; }
}

/** 交付真实鼠标输入；参数为坐标及是否点击，返回原生完成Promise，失败拒绝；不调用截图或JS事件。 */
async function input(x, y, click = false) {
  await sut.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, button: 'none', buttons: 0 });
  if (click) {
    await sut.send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
    await sut.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', buttons: 0, clickCount: 1 });
  }
}

/** 从原生frame和元素几何求根视口坐标；无参数，返回x/y/本地rect，异常拒绝；不替换几何方法。 */
async function childPoint() {
  return sut.evaluate(`(()=>{const f=document.getElementById('frame'),b=f.contentDocument.getElementById('inside');const a=f.getBoundingClientRect(),r=b.getBoundingClientRect();return {x:a.left+f.clientLeft+r.left+15,y:a.top+f.clientTop+r.top+15,rect:[a.left,a.top,r.left,r.top]}})()`);
}

try {
  sut = await startMoli({ exe, layout: true });
  await sut.navigate(url);
  await test('clean-movement-reuses-geometry-without-paint', async row => {
    await sut.evaluate(`document.getElementById('stable').getBoundingClientRect().toJSON()`);
    await input(100, 100); await input(102, 100); await settle();
    const before = layouts();
    for (let i = 0; i < 20; i++) await input(103 + i % 10, 100);
    await settle();
    row.value = { before, after: layouts(), moves: 20 };
    assert(before > 0, 'must observe real native layout diagnostics');
    assert.equal(row.value.after, before, 'clean mouse input must reuse the published geometry');
  });
  await test('cold-iframe-input-needs-no-screen-capture', async row => {
    await sut.evaluate(`(async()=>{const f=document.createElement('iframe');f.id='frame';f.style.cssText='position:absolute;left:300px;top:80px;width:200px;height:120px';const loaded=new Promise(resolve=>f.onload=resolve);f.src='/child';document.body.appendChild(f);await loaded})()`);
    const point = await childPoint();
    await input(point.x, point.y, true); await settle();
    row.value = { point, events: await sut.evaluate('childEvents.slice()'), layouts: layouts() };
    assert.deepEqual(row.value.events.at(-1), { kind: '/child', type: 'click', ctor: 'PointerEvent', realm: true, view: true, trusted: true });
  });
  await test('navigated-iframe-replaces-stale-member-tree', async row => {
    await sut.evaluate(`(async()=>{const f=document.getElementById('frame');const loaded=new Promise(resolve=>f.onload=resolve);f.src='/child?next';await loaded})()`);
    const point = await childPoint();
    await input(point.x, point.y, true); await settle();
    row.value = { point, events: await sut.evaluate('childEvents.slice()'), layouts: layouts() };
    assert.deepEqual(row.value.events.at(-1), { kind: '/child?next', type: 'click', ctor: 'PointerEvent', realm: true, view: true, trusted: true });
  });
  await test('css-mutation-updates-coordinate-hit-target', async row => {
    await sut.evaluate(`document.getElementById('frame').style.left='500px';document.getElementById('frame').style.width='260px'`);
    const point = await childPoint();
    await input(point.x, point.y, true); await settle();
    row.value = { point, events: await sut.evaluate('childEvents.slice()'), layouts: layouts() };
    assert.equal(point.rect[0], 500);
    assert.equal(row.value.events.at(-1).kind, '/child?next');
    assert.equal(row.value.events.length, 3);
  });
  await test('iframe-html-dimensions-match-child-viewport', async row => {
    await sut.evaluate(`(async()=>{const f=document.createElement('iframe');f.id='legacy';f.width='300px';f.height='40px';f.style.cssText='position:absolute;left:10px;top:500px;border:0';const loaded=new Promise(resolve=>f.onload=resolve);f.src='/child?legacy';document.body.appendChild(f);await loaded})()`);
    row.value = await sut.evaluate(`(()=>{const f=document.getElementById('legacy');const r=f.getBoundingClientRect();return {outer:[r.width,r.height],client:[f.clientWidth,f.clientHeight],inner:[f.contentWindow.innerWidth,f.contentWindow.innerHeight],style:[getComputedStyle(f).width,getComputedStyle(f).height]}})()`);
    assert.deepEqual(row.value.outer, [300, 40]);
    assert.deepEqual(row.value.client, [300, 40]);
    assert.deepEqual(row.value.inner, [300, 40]);
    assert.deepEqual(row.value.style, ['300px', '40px']);
  });
  await test('empty-child-viewport-keeps-document-input-owner', async row => {
    await sut.evaluate(`(async()=>{const f=document.getElementById('legacy');const loaded=new Promise(resolve=>f.onload=resolve);f.src='/empty';await loaded})()`);
    const point = await sut.evaluate(`(()=>{const r=document.getElementById('legacy').getBoundingClientRect();return {x:r.left+80,y:r.top+25}})()`);
    await input(point.x, point.y, true); await settle();
    row.value = { point, event: await sut.evaluate('childEvents.at(-1)') };
    assert.deepEqual(row.value.event, { kind: 'empty', type: 'mousedown', target: 'html', view: true, trusted: true });
  });
  await test('explicit-capture-and-release-precede-child-document-routing', async row => {
    await sut.evaluate(`(()=>{const w=document.getElementById('frame').contentWindow,b=w.document.getElementById('inside');globalThis.captureEvents=[];b.addEventListener('pointerdown',e=>b.setPointerCapture(e.pointerId),{once:true});for(const type of ['pointermove','lostpointercapture'])b.addEventListener(type,e=>captureEvents.push({type,target:e.target.id,realm:e.constructor===w.PointerEvent,view:e.view===w}))})()`);
    const point = await childPoint();
    await input(point.x, point.y);
    await sut.evaluate('captureEvents=[]');
    await sut.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: point.x, y: point.y, button: 'left', buttons: 1, clickCount: 1 });
    await sut.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 900, y: 400, button: 'none', buttons: 1 });
    const captured = await sut.evaluate('captureEvents.slice()');
    await sut.evaluate(`document.getElementById('frame').contentDocument.getElementById('inside').releasePointerCapture(1)`);
    await sut.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 900, y: 410, button: 'none', buttons: 1 });
    await sut.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: 900, y: 410, button: 'left', buttons: 0, clickCount: 1 });
    row.value = { captured, events: await sut.evaluate('captureEvents.slice()'), active: await sut.evaluate(`document.getElementById('frame').contentDocument.getElementById('inside').hasPointerCapture(1)`) };
    assert.deepEqual(captured, [{ type: 'pointermove', target: 'inside', realm: true, view: true }]);
    assert.deepEqual(row.value.events, [...captured, { type: 'lostpointercapture', target: 'inside', realm: true, view: true }]);
    assert.equal(row.value.active, false);
  });
  assert(sut.commands.every(row => !['Page.captureScreenshot', 'Page.startScreencast', 'Page.printToPDF'].includes(row.method)), 'geometry validation must never request image output');
} finally {
  await sut?.close();
  fixture.closeAllConnections(); await new Promise(done => fixture.close(done));
  if (previous.profile === undefined) delete process.env.MOLI_CPU_PROFILE; else process.env.MOLI_CPU_PROFILE = previous.profile;
  if (previous.log === undefined) delete process.env.RUST_LOG; else process.env.RUST_LOG = previous.log;
}
const result = { collectedAt: new Date().toISOString(), sut: sut?.metadata, oracle: '未采集：被测Moli geometry-only合同', passed: cases.filter(row => !row.error).length, failed: cases.filter(row => row.error).length, tests: cases, commands: sut?.commands };
await writeFile(output, JSON.stringify(result, null, 2));
console.log(JSON.stringify({ passed: result.passed, failed: result.failed, failures: cases.filter(row => row.error).map(row => ({ name: row.name, error: row.error.message })) }));
assert.equal(result.failed, 0, 'native geometry input regressions');
