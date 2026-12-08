import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';

const libraryPath = resolve(process.argv[2] ?? 'target/quick-dev/huaibao.dll');
const output = resolve(process.argv[3] ?? 'doc/evidence/PERFORMANCE_CLOCK_20261016_CORE.json');
const { createBrowser } = createRequire(import.meta.url)(resolve('bindings/node/index.js'));
const checks = [];
const samples = {};
const server = createServer((req, res) => {
  res.setHeader('Content-Type', 'text/html');
  if (req.url === '/isolated') { res.setHeader('Cross-Origin-Opener-Policy', 'same-origin'); res.setHeader('Cross-Origin-Embedder-Policy', 'require-corp'); }
  res.end('<!doctype html><title>performance clock</title><body>clock fixture</body>');
});
let browser;
let failure;
/** 断言实际结果；参数为条件与标签，无返回值；失败抛错，不以浮点尾数多少代替计时分辨率。 */
function check(value, label) { assert(value, label); checks.push(label); }
/** 比较逻辑毫秒；参数为实际/期望/标签及允许的收敛误差，无返回值，超差抛错；不要求时间戳具有固定字符串格式。 */
function near(actual, expected, label, tolerance = 0.21) { check(Number.isFinite(actual) && Math.abs(actual - expected) <= tolerance, `${label}: ${actual} ~ ${expected}`); }
/** 限制测试宿主等待；参数为Promise与标签，返回结果，超时抛错；不宣称Core已取消。 */
async function bounded(operation, label) {
  let timer;
  try { return await Promise.race([operation, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error(`performance clock timeout: ${label}`)), 15000); })]); }
  finally { clearTimeout(timer); }
}
const sampling = `(()=>{const values=[];let backward=0,longTail=0,changed=0,minStep=Infinity,offGrid=0;const isolated=crossOriginIsolated;const quantum=isolated?0.005:0.1;let last=performance.now();for(let i=0;i<20000;i++){const now=performance.now();if(i<12)values.push(now);if(now<last)backward++;if(now!==Math.round(now*10)/10)longTail++;const delta=now-last;if(delta>0){changed++;minStep=Math.min(minStep,delta);if(Math.abs(delta/quantum-Math.round(delta/quantum))>0.0001)offGrid++;}last=now;}let illegal=false,construct=false;try{performance.now.call({})}catch(error){illegal=error instanceof TypeError}try{new performance.now()}catch(error){construct=error instanceof TypeError}const d=Object.getOwnPropertyDescriptor(Performance.prototype,'now');return {isolated,quantum,values,backward,longTail,changed,minStep:Number.isFinite(minStep)?minStep:null,offGrid,illegal,construct,keys:Reflect.ownKeys(performance).map(String),descriptor:{name:d.value.name,length:d.value.length,enumerable:d.enumerable,writable:d.writable,configurable:d.configurable,native:d.value.toString().includes('[native code]')},epochError:Date.now()-(performance.timeOrigin+performance.now())}})()`;

try {
  await new Promise((done, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', done); });
  const url = `http://127.0.0.1:${server.address().port}`;
  browser = await createBrowser({ libraryPath });
  const page = await browser.newPage();
  await page.goto(url);
  for (const [path, label] of [['/', 'ordinary'], ['/isolated', 'isolated']]) {
    await page.goto(`${url}${path}`);
    const sampleStarted = performance.now();
    const sample = samples[label] = await bounded(page.evaluate(sampling), label);
    sample.hostWallMs = performance.now() - sampleStarted;
    check(sample.backward === 0, `${label}: monotonic reads`);
    check(sample.changed > 0 && sample.minStep >= sample.quantum - 0.000001, `${label}: resolution lower bound`);
    check(sample.offGrid === 0, `${label}: deltas stay on resolution grid`);
    check(sample.illegal && sample.construct, `${label}: receiver and construction`);
    check(JSON.stringify(sample.keys) === '[]', `${label}: private state has no public own keys`);
    check(JSON.stringify(sample.descriptor) === JSON.stringify({ name: 'now', length: 0, enumerable: true, writable: true, configurable: true, native: true }), `${label}: native prototype descriptor`);
    near(sample.epochError, 0, `${label}: epoch relation`, 2);
    samples[`${label}Stepping`] = await page.evaluate(`(async()=>{huaibao.clock.freeze();const values=[performance.now()];for(let i=0;i<64;i++){await huaibao.clock.advance(0.005);values.push(performance.now())}huaibao.clock.resume();const steps=values.slice(1).map((value,i)=>value-values[i]).filter(value=>value>0);return {values,distinct:new Set(values).size,minStep:Math.min(...steps),delta:values.at(-1)-values[0]}})()`);
    const stepping = samples[`${label}Stepping`];
    if (sample.isolated) {
      check(stepping.distinct > 20, 'isolated native clock resolves 5us virtual steps');
      near(stepping.minStep, 0.005, 'isolated minimum logical step', 0.000001);
    } else {
      check(stepping.distinct <= 5, 'ordinary native clock remains coarsened to 100us');
      near(stepping.minStep, 0.1, 'ordinary minimum logical step', 0.000001);
    }
  }
  check(samples.ordinary.isolated === false, 'ordinary fixture is not isolated');
  check(samples.isolated.isolated === true, 'COOP/COEP fixture selects isolated capability');
  samples.virtual = await bounded(page.evaluate(`(async()=>{huaibao.clock.freeze();const before=performance.now(),date=Date.now(),origin=performance.timeOrigin;const stable=Array.from({length:100},()=>performance.now());const events=[];let count=0;const timer=setInterval(()=>{count++;events.push({now:performance.now(),stamp:new Event('tick').timeStamp,state:huaibao.clock.state().performanceNow})},100);const result=await huaibao.clock.advance(10000);clearInterval(timer);return {before,stable,count,events,delta:performance.now()-before,date:Date.now()-date,originStable:origin===performance.timeOrigin,after:performance.now(),state:huaibao.clock.state().performanceNow,result}})()`), 'virtual advance');
  check(samples.virtual.stable.every(value => value === samples.virtual.before), 'freeze gives stable native now');
  check(samples.virtual.count === 100 && samples.virtual.date === 10000, 'ten seconds executes 100 intervals without changing Date advance');
  near(samples.virtual.delta, 10000, 'native now advances ten virtual seconds');
  check(samples.virtual.originStable, 'advance does not rewrite Realm origin');
  near(samples.virtual.after, samples.virtual.state, 'clock.state shares performance timeline', 0.000001);
  check(samples.virtual.events.every(event => Math.abs(event.now - event.stamp) < 0.000001 && Math.abs(event.now - event.state) < 0.000001), 'timer events and state use same frozen instant');
  samples.pause = await page.evaluate(`(async()=>{let count=0;const id=setInterval(()=>count++,100);await huaibao.clock.advance(70);huaibao.timers.pause(id);await huaibao.clock.advance(4000);const paused=count;huaibao.timers.resume(id);await huaibao.clock.advance(29);const before=count;await huaibao.clock.advance(1);const first=count;await huaibao.clock.advance(300);clearInterval(id);return {paused,before,first,count}})()`);
  check(JSON.stringify(samples.pause) === JSON.stringify({ paused: 0, before: 0, first: 1, count: 4 }), 'pause preserves 30ms and never catches up four paused seconds');
  samples.frame = await page.evaluate(`(async()=>{const frame=document.createElement('iframe');document.body.appendChild(frame);const child=frame.contentWindow;try{const before=[performance.now(),child.performance.now()],origins=[performance.timeOrigin,child.performance.timeOrigin];await huaibao.clock.advance(1234.5);return {deltas:[performance.now()-before[0],child.performance.now()-before[1]],origins,stable:origins[0]===performance.timeOrigin&&origins[1]===child.performance.timeOrigin,borrowed:Performance.prototype.now.call(child.performance),own:child.performance.now()}}finally{frame.remove()}})()`);
  samples.frame.deltas.forEach((value, i) => near(value, 1234.5, `Realm ${i} advances on shared clock`));
  near(samples.frame.borrowed, samples.frame.own, 'borrowed now uses receiver origin', 0.000001);
  check(samples.frame.stable, 'iframe and parent origins remain stable');
  await page.evaluate('huaibao.clock.resume()');
  samples.worker = await bounded(page.evaluate(`(async()=>{const code=${JSON.stringify(`let initial;let count=0;onmessage=e=>{if(e.data==='start'){initial={now:performance.now(),origin:performance.timeOrigin,date:Date.now()};setInterval(()=>count++,100);postMessage({ready:true})}else postMessage({count,delta:performance.now()-initial.now,date:Date.now()-initial.date,originStable:initial.origin===performance.timeOrigin,stamp:new Event('tick').timeStamp,now:performance.now()})}`)};const u=URL.createObjectURL(new Blob([code],{type:'text/javascript'}));const w=new Worker(u);try{await new Promise((resolve,reject)=>{w.onmessage=()=>resolve();w.onerror=e=>reject(new Error(e.message));w.postMessage('start')});huaibao.clock.freeze();const base=Date.now();await huaibao.clock.advance(1000);return await new Promise(resolve=>{w.onmessage=e=>resolve({...e.data,pageDelta:Date.now()-base});w.postMessage('read')})}finally{w.terminate();URL.revokeObjectURL(u)}})()`), 'Worker shared advance');
  check(samples.worker.pageDelta === 1000 && samples.worker.count === 10, 'Worker interval deadlines follow shared Page advance');
  near(samples.worker.delta, 1000, 'Worker native now follows advance', 20);
  check(samples.worker.originStable, 'Worker keeps its own time origin');
  near(samples.worker.stamp, samples.worker.now, 'Worker event and now share same frozen instant', 0.000001);
  const other = await browser.newPage();
  await other.goto(url);
  await other.evaluate('huaibao.clock.freeze()');
  const otherBefore = await other.evaluate('[Date.now(),performance.now()]');
  await page.evaluate('huaibao.clock.advance(5000)');
  check(JSON.stringify(await other.evaluate('[Date.now(),performance.now()]')) === JSON.stringify(otherBefore), 'another Page clock remains independent');
} catch (error) { failure = error; }
finally { try { await browser?.close(); } finally { server.closeAllConnections(); await new Promise(done => server.close(done)); } }
const report = { collectedAt: new Date().toISOString(), sut: { libraryPath, sha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex') }, oracle: '未采集：此处为Moli原生合同证据，浏览器算法依据官方源码', checks, samples, failure: failure?.stack ?? null };
await writeFile(output, JSON.stringify(report, null, 2));
console.log(JSON.stringify({ assertions: checks.length, failure: report.failure, output }));
if (failure) throw failure;
