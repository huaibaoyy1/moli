import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { generatePath, loadTraceLibrary } from './ghost-cursor.mjs';
import { DEFAULT_PROFILE } from './mouse-calibration/fit.mjs';
import { startMoli } from './input-events-wpt-driver.mjs';

const libraryPath = resolve(process.argv[2] ?? 'target/quick-dev/huaibao.dll');
const exe = resolve(process.argv[3] ?? 'target/quick-dev/moli.exe');
const output = resolve(process.argv[4] ?? 'doc/evidence/GHOST_PATH_20261017_CORE.json');
const { createBrowser } = createRequire(import.meta.url)(resolve('bindings/node/index.js'));
const moduleSource = await readFile(resolve('scripts/ghost-cursor.mjs'));
const cases = [];
const html = '<!doctype html><style>body{margin:0}div{position:absolute;top:0;width:100px;height:90px}#a{left:0}#b{left:100px}#c{left:200px}</style><div id=a></div><div id=b></div><div id=c></div><script type=module src="/probe.mjs"></script>';
const fixture = createServer((request, response) => {
  response.setHeader('content-type', request.url.endsWith('.mjs') ? 'text/javascript' : 'text/html');
  response.end(request.url === '/ghost-cursor.mjs' ? moduleSource : request.url === '/probe.mjs' ? `import {generatePath} from '/ghost-cursor.mjs';globalThis.modulePathResult=generatePath({x:20,y:30},{x:280,y:30},{seed:17,durationMs:500,spreadOverride:0});` : html);
});
await new Promise((done, fail) => { fixture.once('error', fail); fixture.listen(0, '127.0.0.1', done); });
const url = `http://127.0.0.1:${fixture.address().port}/`;
let browser;
let page;
let sut;

/** 保存每类真实结果；参数为名称和异步检查，返回完成Promise；失败保留原因并继续，最终统一非零退出。 */
async function test(name, run) {
  const row = { name, value: null, error: null };
  cases.push(row);
  try { await run(row); } catch (error) { row.error = { message: error.message, stack: error.stack }; }
}

/** 比较跨语言纯数值轨迹；参数为实际/期望点列，返回最大绝对误差；长度/键/有限值/单调或1e-8误差不符抛断言。 */
function compare(actual, expected) {
  assert.equal(actual.length, expected.length);
  let error = 0;
  let previous = 0;
  for (let i = 0; i < actual.length; i++) {
    assert.deepEqual(Object.keys(actual[i]).sort(), ['timeOffsetMs', 'x', 'y']);
    for (const key of ['x', 'y', 'timeOffsetMs']) { assert(Number.isFinite(actual[i][key])); error = Math.max(error, Math.abs(actual[i][key] - expected[i][key])); }
    assert(actual[i].timeOffsetMs >= previous);
    previous = actual[i].timeOffsetMs;
  }
  assert(error <= 1e-8, `numeric error ${error}`);
  return error;
}

/** 安装输入边界观察的脚本文本；无宿主参数或返回操作，异常由测试记录；事件只由原生mouseMoveTo产生。 */
const listen = `globalThis.ghostEvents=[];for(const type of ['mousemove','pointermove','mouseenter','mouseleave','click'])document.addEventListener(type,e=>ghostEvents.push({type,x:e.clientX,y:e.clientY,target:e.target.id,trusted:e.isTrusted,view:e.view===window,keys:Object.keys(e),stamp:e.timeStamp,now:performance.now()}),true);`;

try {
  browser = await createBrowser({ libraryPath });
  page = await browser.newPage();
  await page.goto(url);
  await test('native-and-SDK-entrypoints', async row => {
    row.value = await page.evaluate(`({path:typeof huaibao.input.generatePath,move:typeof huaibao.input.mouseMoveTo,pathLength:huaibao.input.generatePath.length,moveLength:huaibao.input.mouseMoveTo.length,old:typeof huaibao.input.mouseMove})`);
    assert.deepEqual(row.value, { path: 'function', move: 'function', pathLength: 2, moveLength: 2, old: 'function' });
    assert.equal(typeof page.huaibao.input.generatePath, 'function');
    assert.equal(typeof page.huaibao.input.mouseMoveTo, 'function');
  });
  await test('fixed-seed-numeric-parity', async row => {
    const vectors = [
      [{ x: 20, y: 30 }, { x: 280, y: 160 }, { seed: 1 }],
      [{ x: 20, y: 30 }, { x: 280, y: 180 }, { seed: 17, durationMs: 1200 }],
      [{ x: 700, y: 500 }, { x: 10, y: 20 }, { seed: 0 }],
      [{ x: 10, y: 500 }, { x: 10, y: 20 }, { seed: 4294967295 }],
      [{ x: -200, y: -50 }, { x: -20, y: 60 }, { seed: 17 }],
      [{ x: 5, y: 5 }, { x: 5, y: 5 }, { seed: 2 }],
      [{ x: 5, y: 5 }, { x: 5, y: 5 }, { seed: 2, durationMs: 800 }],
      [{ x: 20, y: 30 }, { x: 280, y: 30 }, { seed: 17, spreadOverride: 0, durationMs: 500 }],
      [{ x: 0, y: 0 }, { x: 1000, y: 500 }, { seed: 8, durationMs: 0 }],
      [{ x: 0, y: 0 }, { x: 1000, y: 500 }, { seed: 18, durationMs: 5000, spreadOverride: 300 }],
      [{ x: 1e6, y: 1e6 }, { x: 1e6 + 5, y: 1e6 + 3 }, { seed: 19, moveSpeed: 30 }],
      [{ x: 0, y: 0 }, { x: 1, y: 1 }, { seed: 20, moveSpeed: 0.5 }],
    ];
    row.value = [];
    for (const [from, to, options] of vectors) {
      const expected = generatePath(from, to, options);
      const actual = await page.huaibao.input.generatePath(from, to, options);
      row.value.push({ from, to, options, points: actual.length, maxError: compare(actual, expected), last: actual.at(-1) });
      assert.equal(actual[0].x, from.x); assert.equal(actual[0].y, from.y);
      assert.equal(actual.at(-1).x, to.x); assert.equal(actual.at(-1).y, to.y);
      if (options.durationMs !== undefined) assert.equal(actual.at(-1).timeOffsetMs, options.durationMs);
    }
  });
  await test('profile-and-replay-numeric-parity', async row => {
    // S363/S364：同一 profile 与回放库，原生与独立 JS 逐点 1e-8；回放库分别在两侧注册，id 各自独立。
    const profile = JSON.parse(JSON.stringify(DEFAULT_PROFILE));
    const library = { schemaVersion: 1, traces: [{ points: [[0, 0, 0], [16, 20, -2], [33, 70, -6], [50, 150, -8], [66, 210, -5], [83, 240, -1], [100, 250, 0]] }, { points: [[0, 0, 0], [17, 10, 3], [34, 60, 9], [51, 120, 10], [68, 170, 6], [85, 195, 2], [110, 200, 0]] }] };
    const jsId = loadTraceLibrary(library), nativeId = await page.huaibao.input.loadTraceLibrary(library);
    assert.match(nativeId, /^trace-library-\d+$/);
    const vectors = [
      [{ x: 100, y: 100 }, { x: 700, y: 400 }, { seed: 3, profile }],
      [{ x: 100, y: 100 }, { x: 700, y: 400 }, { seed: 8, profile, durationMs: 900, targetWidth: 12 }],
      [{ x: 900, y: 50 }, { x: 40, y: 600 }, { seed: 21, profile, moveSpeed: 1.5 }],
      [{ x: 20, y: 30 }, { x: 250, y: 40 }, { seed: 5 }, true],
      [{ x: 20, y: 30 }, { x: 250, y: 40 }, { seed: 6, profile, durationMs: 400 }, true],
      [{ x: 20, y: 30 }, { x: 20, y: 330 }, { seed: 5 }, true],
    ];
    row.value = [];
    for (const [from, to, base, useReplay] of vectors) {
      const expected = generatePath(from, to, useReplay ? { ...base, replay: { library: jsId } } : base);
      const actual = await page.huaibao.input.generatePath(from, to, useReplay ? { ...base, replay: { library: nativeId } } : base);
      row.value.push({ from, to, replay: Boolean(useReplay), points: actual.length, maxError: compare(actual, expected) });
    }
    const errors = await page.evaluate(`(()=>{const out=[];const bad=[{profile:null},{profile:{schemaVersion:1}},{replay:{library:'trace-library-999999'}},{replay:{library:${JSON.stringify(nativeId)},fallback:'x'}},{targetWidth:0}];for(const options of bad){try{huaibao.input.generatePath({x:0,y:0},{x:10,y:0},options);out.push('none')}catch(error){out.push(error.constructor.name)}}return out})()`);
    assert.deepEqual(errors, Array(5).fill('TypeError'));
  });
  await test('new-method-call-and-construction-contract', async row => {
    row.value = await page.evaluate(`(()=>{const from={x:1,y:2},to={x:20,y:30},options={seed:1};const fn=huaibao.input.generatePath;const direct=fn(from,to,options),borrowed=fn.call({},from,to,options);const errors=[];for(const method of ['generatePath','mouseMoveTo']){try{new huaibao.input[method](from,to,options);errors.push('accepted')}catch(e){errors.push(e.name)}}return {same:JSON.stringify(direct)===JSON.stringify(borrowed),errors}})()`);
    assert.deepEqual(row.value, { same: true, errors: ['TypeError', 'TypeError'] });
  });
  await test('Page-seed-isolation-and-getter-exception', async row => {
    const other = await browser.newPage();
    const from = { x: 20, y: 30 }, to = { x: 280, y: 180 };
    try {
      const [first, second] = await Promise.all([page.huaibao.input.generatePath(from, to, { seed: 42 }), other.huaibao.input.generatePath(from, to, { seed: 43 })]);
      row.value = { firstError: compare(first, generatePath(from, to, { seed: 42 })), secondError: compare(second, generatePath(from, to, { seed: 43 })), replayError: compare(await page.huaibao.input.generatePath(from, to, { seed: 42 }), first), getter: await page.evaluate(`(()=>{try{huaibao.input.generatePath({get x(){throw 37},y:1},{x:10,y:20},{seed:1});return false}catch(error){return error===37}})()`) };
      assert.equal(row.value.getter, true);
    } finally { await other.close(); }
  });
  await test('native-rejects-invalid-values-before-moving', async row => {
    row.value = await page.evaluate(`(()=>{const a={x:1,y:2},b={x:10,y:20};const bad=[()=>huaibao.input.generatePath(),()=>huaibao.input.generatePath(null,b),()=>huaibao.input.generatePath([1,2],b),()=>huaibao.input.generatePath({x:'1',y:2},b),()=>huaibao.input.generatePath({x:NaN,y:2},b),()=>huaibao.input.generatePath({...a,extra:1},b),()=>huaibao.input.generatePath(a,b,null),...([{seed:null},{seed:-1},{seed:0.5},{seed:4294967296},{spreadOverride:-1},{spreadOverride:Infinity},{moveSpeed:0},{moveSpeed:1e-9},{durationMs:-1},{durationMs:86400000001},{durationMs:NaN},{unknown:undefined}].map(o=>()=>huaibao.input.generatePath(a,b,o))),()=>huaibao.input.generatePath(Object.defineProperty({...a},'hidden',{value:1}),b),()=>huaibao.input.generatePath(a,b,{[Symbol('x')]:1})];return bad.map(fn=>{try{fn();return 'accepted'}catch(e){return e.name}})})()`);
    assert(row.value.length >= 20);
    assert(row.value.every(value => value === 'TypeError'), JSON.stringify(row.value));
  });
  await test('known-undefined-null-prototype-and-local-randomness', async row => {
    row.value = await page.evaluate(`(()=>{const a=Object.assign(Object.create(null),{x:1,y:2}),b={x:30,y:40};const plain=huaibao.input.generatePath(a,b,{seed:2}),optional=huaibao.input.generatePath(a,b,{seed:2,durationMs:undefined});const old=Math.random;try{Math.random=()=>{throw new Error('global RNG must not run')};const random=huaibao.input.generatePath(a,b);return {same:JSON.stringify(plain)===JSON.stringify(optional),random:random.length>=2,finite:random.every(p=>Number.isFinite(p.x)&&Number.isFinite(p.timeOffsetMs))}}finally{Math.random=old}})()`);
    assert.deepEqual(row.value, { same: true, random: true, finite: true });
  });
  await test('generation-does-not-advance-clock-or-dispatch', async row => {
    row.value = await page.evaluate(`(()=>{huaibao.clock.freeze();let count=0;const fn=()=>count++;document.addEventListener('mousemove',fn);const before=huaibao.clock.state();huaibao.input.generatePath({x:20,y:30},{x:280,y:30},{seed:17,durationMs:5000});const after=huaibao.clock.state();document.removeEventListener('mousemove',fn);return {before,after,count}})()`);
    assert.deepEqual(row.value.before, row.value.after);
    assert.equal(row.value.count, 0);
  });
  await test('SDK-internal-move-timer-and-standard-event-contract', async row => {
    await page.evaluate(`${listen}globalThis.ticks=0;globalThis.ghostInterval=setInterval(()=>ticks++,100);globalThis.ghostStart=performance.now();`);
    const expected = generatePath({ x: 20, y: 30 }, { x: 280, y: 30 }, { seed: 17, durationMs: 500, spreadOverride: 0 });
    const result = await page.huaibao.input.mouseMoveTo({ x: 20, y: 30 }, { x: 280, y: 30 }, { seed: 17, durationMs: 500, spreadOverride: 0 });
    row.value = await page.evaluate(`(()=>{clearInterval(ghostInterval);const e=new MouseEvent('mousemove');let ordinary;document.addEventListener('mousemove',v=>ordinary=v.isTrusted,{once:true});document.dispatchEvent(e);return {events:ghostEvents.slice(0,-1),ticks,ordinary,tag:e.constructor.name,own:Object.keys(e),state:huaibao.clock.state(),start:ghostStart,quantum:crossOriginIsolated?0.005:0.1}})()`);
    const moves = row.value.events.filter(value => value.type === 'mousemove');
    assert.equal(moves.length, expected.length);
    assert.equal(row.value.events.filter(value => value.type === 'pointermove').length, expected.length);
    assert(moves.every(value => value.trusted && value.view && value.keys.join() === 'isTrusted'));
    // 内部LayoutPoint仍用f32，MouseEvent公开getter另按Chromium floor；Pointer保留内部小数，不能把两种事件统一取整。
    const pointers = row.value.events.filter(value => value.type === 'pointermove');
    for (let i = 0; i < moves.length; i++) { assert.equal(moves[i].x, Math.floor(Math.fround(expected[i].x)), 'MouseEvent input x projection'); assert.equal(moves[i].y, Math.floor(Math.fround(expected[i].y)), 'MouseEvent input y projection'); assert(Math.abs(pointers[i].x - Math.fround(expected[i].x)) < 1e-8, 'PointerEvent keeps input x fraction'); assert(Math.abs(pointers[i].y - Math.fround(expected[i].y)) < 1e-8, 'PointerEvent keeps input y fraction'); assert.equal(moves[i].stamp, moves[i].now, 'event and performance share the exact instant'); assert(Math.abs(moves[i].stamp - (row.value.start + expected[i].timeOffsetMs)) <= 2 * row.value.quantum + 0.000001, 'two independently coarsened times'); }
    assert.equal(row.value.ticks, 5);
    assert.equal(row.value.ordinary, false);
    assert.equal(row.value.tag, 'MouseEvent');
    assert.deepEqual(row.value.own, ['isTrusted']);
    assert.equal(result.advancedMs, 500); assert.equal(result.frozen, true);
    assert.equal(row.value.events.filter(value => value.type === 'click').length, 0);
  });
  await test('internal-generation-does-not-call-public-JS-generator-or-constructor', async row => {
    row.value = await page.evaluate(`(async()=>{const original=huaibao.input.generatePath,ctor=MouseEvent;let count=0;const onmove=()=>count++;document.addEventListener('mousemove',onmove);try{huaibao.input.generatePath=()=>{throw new Error('public generator must not run')};globalThis.MouseEvent=function(){throw new Error('public constructor must not run')};const result=await huaibao.input.mouseMoveTo({x:30,y:30},{x:80,y:30},{seed:7,durationMs:20,spreadOverride:0});return {count,result}}finally{huaibao.input.generatePath=original;globalThis.MouseEvent=ctor;document.removeEventListener('mousemove',onmove)}})()`);
    assert(row.value.count >= 2); assert.equal(row.value.result.advancedMs, 20);
  });
  await test('browser-module-import-on-Moli-SUT', async row => {
    row.value = await page.evaluate('globalThis.modulePathResult');
    compare(row.value, generatePath({ x: 20, y: 30 }, { x: 280, y: 30 }, { seed: 17, durationMs: 500, spreadOverride: 0 }));
  });
  await page.close(); page = null;
  sut = await startMoli({ exe, layout: true, proxy: null, timeoutMs: 10000 });
  await sut.navigate(url);
  await test('real-layout-native-path-target-boundary-order', async row => {
    await sut.evaluate(`${listen}huaibao.clock.freeze();`);
    const result = await sut.evaluate(`huaibao.input.mouseMoveTo({x:20,y:30},{x:280,y:30},{seed:17,durationMs:500,spreadOverride:0})`);
    row.value = { result, events: await sut.evaluate('ghostEvents.slice()') };
    const moves = row.value.events.filter(value => value.type === 'mousemove');
    assert.equal(moves[0].target, 'a'); assert.equal(moves.at(-1).target, 'c');
    assert.deepEqual([...new Set(moves.map(value => value.target))], ['a', 'b', 'c']);
    assert(moves.every(value => value.trusted && value.view));
    for (const id of ['b', 'c']) { const enter = row.value.events.findIndex(value => value.type === 'mouseenter' && value.target === id); const move = row.value.events.findIndex(value => value.type === 'mousemove' && value.target === id); assert(enter >= 0 && enter < move); }
    assert.equal(row.value.events.filter(value => value.type === 'click').length, 0);
  });
} finally {
  try { await page?.close(); await browser?.close(); await sut?.close(); }
  finally { fixture.closeAllConnections(); await new Promise(done => fixture.close(done)); }
}
const result = { collectedAt: new Date().toISOString(), sut: { libraryPath, librarySha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex'), exe, exeSha256: createHash('sha256').update(await readFile(exe)).digest('hex'), layout: sut?.metadata }, oracle: { status: 'blocked', reason: 'Codex实时浏览器采集入口不可用；Moli模块导入和Node不等于浏览器oracle' }, passed: cases.filter(row => !row.error).length, failed: cases.filter(row => row.error).length, tests: cases };
await writeFile(output, JSON.stringify(result, null, 2));
console.log(JSON.stringify({ passed: result.passed, failed: result.failed, failures: cases.filter(row => row.error).map(row => ({ name: row.name, error: row.error.message })) }));
assert.equal(result.failed, 0, 'native and standalone ghost path contracts');
