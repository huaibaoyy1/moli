import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';
import { readFile, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { resolve } from 'node:path';
import { startMoli } from './input-events-wpt-driver.mjs';

const libraryPath = resolve(process.argv[2] ?? 'target/quick-dev/huaibao.dll');
const exe = resolve(process.argv[3] ?? 'target/quick-dev/moli.exe');
const output = resolve(process.argv[4] ?? 'doc/evidence/MOUSE_COORDINATES_20261017_CORE.json');
const { createBrowser } = createRequire(import.meta.url)(resolve('bindings/node/index.js'));
const tests = [];
const fixture = createServer((request, response) => { response.setHeader('content-type', 'text/html'); response.end('<!doctype html><style>body{margin:0;height:3000px}#target{position:absolute;left:3.75px;top:5.25px;width:400px;height:300px}</style><div id=target></div>'); });
await new Promise(done => fixture.listen(0, '127.0.0.1', done));
const url = `http://127.0.0.1:${fixture.address().port}/`;
let browser;
let page;
let sut;

/** 独立记录真实原生断言；参数为名称/异步检查，返回完成Promise；失败保留实际数据并继续，最终统一非零退出。 */
async function test(name, run) { const row = { name, value: null, error: null }; tests.push(row); try { await run(row); } catch (error) { row.error = { message: error.message, stack: error.stack }; } }
/** 读取标准公开值；参数为事件，返回坐标与自身形状快照；不改原型/字段，不访问原生私有状态。 */
const sample = `(e)=>({type:e.type,kind:e.constructor.name,screen:[e.screenX,e.screenY],client:[e.clientX,e.clientY],page:[e.pageX,e.pageY],alias:[e.x,e.y],offset:[e.offsetX,e.offsetY],keys:Object.keys(e),trusted:e.isTrusted})`;

try {
  browser = await createBrowser({ libraryPath });
  page = await browser.newPage();
  await page.goto(url);
  await test('MouseEvent-floor-positive-negative-and-alias', async row => {
    row.value = await page.evaluate(`(${sample})(new MouseEvent('mousemove',{screenX:21.9,screenY:-2.3,clientX:7.9,clientY:-1.2}))`);
    assert.deepEqual(row.value.screen, [21, -3]); assert.deepEqual(row.value.client, [7, -2]); assert.deepEqual(row.value.page, [7, -2]); assert.deepEqual(row.value.alias, [7, -2]);
    assert.deepEqual(row.value.keys, ['isTrusted']); assert.equal(row.value.trusted, false);
  });
  await test('Wheel-Drag-and-derived-Mouse-use-Mouse-projection', async row => {
    row.value = await page.evaluate(`(()=>{class Derived extends MouseEvent{};return [new WheelEvent('wheel',{clientX:2.8,clientY:-2.8}),new DragEvent('drag',{clientX:2.8,clientY:-2.8}),new Derived('click',{clientX:2.8,clientY:-2.8})].map(e=>[e.clientX,e.clientY,e.pageX,e.pageY])})()`);
    assert.deepEqual(row.value, [[2, -3, 2, -3], [2, -3, 2, -3], [2, -3, 2, -3]]);
  });
  await test('Pointer-move-keeps-fractional-but-click-family-floors', async row => {
    row.value = await page.evaluate(`['pointermove','mousemove','dblclick','click','auxclick','contextmenu'].map(type=>{const e=new PointerEvent(type,{screenX:21.9,screenY:-2.3,clientX:7.9,clientY:-1.2});return [type,e.screenX,e.screenY,e.clientX,e.clientY,e.pageX,e.pageY]})`);
    for (const entry of row.value) assert.deepEqual(entry.slice(1), ['click', 'auxclick', 'contextmenu'].includes(entry[0]) ? [21, -3, 7, -2, 7, -2] : [21.9, -2.3, 7.9, -1.2, 7.9, -1.2]);
  });
  await test('offset-independent-rounding-and-Pointer-raw', async row => {
    row.value = await page.evaluate(`[new MouseEvent('mousemove',{clientX:1.8,clientY:-1.8}),new PointerEvent('pointermove',{clientX:1.8,clientY:-1.8}),new PointerEvent('click',{clientX:1.8,clientY:-1.8})].map(e=>({client:[e.clientX,e.clientY],page:[e.pageX,e.pageY],offset:[e.offsetX,e.offsetY]}))`);
    assert.deepEqual(row.value, [{ client: [1, -2], page: [1, -2], offset: [2, -2] }, { client: [1.8, -1.8], page: [1.8, -1.8], offset: [1.8, -1.8] }, { client: [1, -2], page: [1, -2], offset: [2, -2] }]);
  });
  await test('legacy-initMouseEvent-converts-long-before-getter', async row => {
    row.value = await page.evaluate(`(()=>{const e=new MouseEvent('x');e.initMouseEvent('mousemove',false,false,window,0,21.9,-2.3,7.9,-1.2,false,false,false,false,0,null);return [e.screenX,e.screenY,e.clientX,e.clientY]})()`);
    assert.deepEqual(row.value, [21, -2, 7, -1]);
  });
  await test('movement-long-conversion-is-distinct-from-coordinate-floor', async row => {
    row.value = await page.evaluate(`[new MouseEvent('mousemove',{movementX:1.8,movementY:-1.8}),new PointerEvent('pointermove',{movementX:1.8,movementY:-1.8}),new WheelEvent('wheel',{movementX:4294967297,movementY:-4294967297})].map(e=>[e.movementX,e.movementY])`);
    assert.deepEqual(row.value, [[1, -1], [1, -1], [1, -1]]);
  });
  await test('native-brand-overrides-public-constructor-type-prototype-shadows', async row => {
    row.value = await page.evaluate(`(()=>{class Derived extends PointerEvent{};const e=new Derived('pointermove',{clientX:1.8});const get=Object.getOwnPropertyDescriptor(MouseEvent.prototype,'clientX').get;Object.defineProperty(e,'type',{value:'click'});Object.defineProperty(e,'constructor',{value:MouseEvent});const before=get.call(e);Object.setPrototypeOf(e,MouseEvent.prototype);return {before,after:get.call(e)}})()`);
    assert.deepEqual(row.value, { before: 1.8, after: 1.8 });
  });
  await test('getters-keep-owner-descriptors-and-invalid-receiver', async row => {
    row.value = await page.evaluate(`(()=>{const d=Object.getOwnPropertyDescriptor(MouseEvent.prototype,'clientX');let invalid=false,construct=false;try{d.get.call({})}catch(e){invalid=e instanceof TypeError}try{new d.get()}catch(e){construct=e instanceof TypeError}return {invalid,construct,enumerable:d.enumerable,configurable:d.configurable,length:d.get.length,own:Object.keys(new MouseEvent('x',{clientX:1.8}))}})()`);
    assert.deepEqual(row.value, { invalid: true, construct: true, enumerable: true, configurable: true, length: 0, own: ['isTrusted'] });
  });
  await test('huaibao-event-factory-keeps-brand-and-shared-projection', async row => {
    row.value = await page.evaluate(`(()=>{const e=huaibao.events.create('MouseEvent','mousemove',{clientX:21.9,clientY:46.9,view:window,bubbles:true});const accepted=huaibao.events.dispatch(document,e);return {client:[e.clientX,e.clientY],trusted:e.isTrusted,brand:e instanceof MouseEvent,keys:Object.keys(e),accepted}})()`);
    assert.deepEqual(row.value, { client: [21, 46], trusted: true, brand: true, keys: ['isTrusted'], accepted: true });
  });
  await test('cross-Realm-legitimate-Mouse-and-Pointer-getter-borrowing', async row => {
    row.value = await page.evaluate(`(()=>{const f=document.createElement('iframe');document.body.appendChild(f);try{const child=f.contentWindow;const get=Object.getOwnPropertyDescriptor(MouseEvent.prototype,'clientX').get;const a=new child.MouseEvent('mousemove',{clientX:-1.2}),b=new child.PointerEvent('pointermove',{clientX:-1.2});return {mouse:get.call(a),pointer:get.call(b),childGet:Object.getOwnPropertyDescriptor(child.MouseEvent.prototype,'clientX').get.call(new MouseEvent('x',{clientX:1.8}))}}finally{f.remove()}})()`);
    assert.deepEqual(row.value, { mouse: -2, pointer: -1.2, childGet: 1 });
  });
  await test('raw-page-adds-actual-scroll-before-final-projection', async row => {
    row.value = await page.evaluate(`(()=>{scrollTo(0,100.75);const scroll=scrollY;const m=new MouseEvent('mousemove',{clientY:-0.3,view:window}),p=new PointerEvent('pointermove',{clientY:-0.3,view:window});const result={scroll,mouse:m.pageY,pointer:p.pageY};scrollTo(0,0);return result})()`);
    assert.equal(row.value.mouse, Math.floor(row.value.scroll - 0.3)); assert(Math.abs(row.value.pointer - (row.value.scroll - 0.3)) < 1e-8, 'Pointer page uses raw client');
  });
  await test('await-moveTo-before-resume-and-time-values-stay-native', async row => {
    row.value = await page.evaluate(`(async()=>{huaibao.clock.freeze();const before=performance.now();let premature='';const promise=huaibao.input.mouseMoveTo({x:20,y:30},{x:280,y:180},{seed:17,durationMs:1200});try{huaibao.clock.resume()}catch(e){premature=e.name}const result=await promise;const after=performance.now(),date=Date.now(),stamp=new Event('x').timeStamp;const frozen=huaibao.clock.state().frozen;huaibao.clock.resume();return {premature,result,before,after,date,stamp,frozen}})()`);
    assert.equal(row.value.premature, 'TypeError'); assert.equal(row.value.result.advancedMs, 1200); assert.equal(row.value.frozen, true); assert(Math.abs(row.value.after - row.value.before - 1200) <= 0.200001, 'two coarsened times'); assert.equal(row.value.stamp, row.value.after); assert(Number.isInteger(row.value.date));
  });
  await page.close(); page = null;
  sut = await startMoli({ exe, layout: true, proxy: null, timeoutMs: 10000 });
  await sut.navigate(url);
  await test('real-layout-fractional-input-keeps-raw-hit-and-distinct-events', async row => {
    await sut.evaluate(`globalThis.coords=[];for(const type of ['pointermove','mousemove'])document.addEventListener(type,e=>coords.push({type,client:[e.clientX,e.clientY],offset:[e.offsetX,e.offsetY],target:e.target.id,trusted:e.isTrusted,view:e.view===window}));`);
    await sut.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 7.4, y: 9.6, buttons: 0, button: 'none' });
    row.value = await sut.evaluate('coords.slice()');
    const mouse = row.value.find(e => e.type === 'mousemove'), pointer = row.value.find(e => e.type === 'pointermove');
    assert.deepEqual(mouse.client, [7, 9]); assert.deepEqual(mouse.offset, [4, 4]); assert.equal(mouse.target, 'target');
    assert(Math.abs(pointer.client[0] - Math.fround(7.4)) < 1e-8 && Math.abs(pointer.client[1] - Math.fround(9.6)) < 1e-8, 'Pointer retains fractional coordinates across JSON transport'); assert(Math.abs(pointer.offset[0] - (Math.fround(7.4) - 3.75)) < 1e-6, 'Pointer offset retains raw target-relative coordinate');
    assert(row.value.every(e => e.trusted && e.view));
  });
  await test('generated-trajectory-exposes-integer-Mouse-and-fractional-Pointer', async row => {
    row.value = await sut.evaluate(`(async()=>{coords=[];const points=huaibao.input.generatePath({x:20,y:30},{x:280,y:180},{seed:17,durationMs:1200});await huaibao.input.mouseMoveTo({x:20,y:30},{x:280,y:180},{seed:17,durationMs:1200});const result={points,events:coords.slice()};huaibao.clock.resume();return result})()`);
    const mouse = row.value.events.filter(e => e.type === 'mousemove'), pointer = row.value.events.filter(e => e.type === 'pointermove');
    assert.equal(mouse.length, row.value.points.length); assert.equal(pointer.length, mouse.length);
    assert(row.value.points.some(p => !Number.isInteger(p.x)), 'mathematical path remains unrounded');
    for (let i = 0; i < mouse.length; i++) { assert.deepEqual(mouse[i].client, [Math.floor(Math.fround(row.value.points[i].x)), Math.floor(Math.fround(row.value.points[i].y))]); assert(Math.abs(pointer[i].client[0] - Math.fround(row.value.points[i].x)) < 1e-8 && Math.abs(pointer[i].client[1] - Math.fround(row.value.points[i].y)) < 1e-8, 'Pointer path retains subpixel data'); }
  });
} finally {
  try { await page?.close(); await browser?.close(); await sut?.close(); }
  finally { fixture.closeAllConnections(); await new Promise(done => fixture.close(done)); }
}
const result = { collectedAt: new Date().toISOString(), sut: { libraryPath, librarySha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex'), exe, exeSha256: createHash('sha256').update(await readFile(exe)).digest('hex'), layout: sut?.metadata }, oracle: { status: 'blocked', reason: '无实时Codex浏览器工具；官方源码/用户截图与被测Moli证据分开记录' }, passed: tests.filter(row => !row.error).length, failed: tests.filter(row => row.error).length, tests };
await writeFile(output, JSON.stringify(result, null, 2));
console.log(JSON.stringify({ passed: result.passed, failed: result.failed, failures: tests.filter(row => row.error).map(row => ({ name: row.name, error: row.error.message })) }));
assert.equal(result.failed, 0, 'MouseEvent and PointerEvent projection contracts');
