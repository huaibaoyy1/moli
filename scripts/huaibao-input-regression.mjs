import assert from 'node:assert/strict';
import { readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { startFixture } from './api-ownership-fixture.mjs';

const release = process.argv.includes('--release');
const label = release ? 'RELEASE' : 'QUICK';
const libraryPath = resolve(`target/${release ? 'release' : 'quick-dev'}/huaibao.dll`);
const hash = createHash('sha256'); for await (const chunk of createReadStream(libraryPath)) hash.update(chunk);
const librarySha256 = hash.digest('hex');
const { createBrowser } = createRequire(import.meta.url)(resolve(release ? 'bindings/node/release/index.js' : 'bindings/node/index.js'));
const fixture = await startFixture();
let browser;
let result;
try {
  browser = await createBrowser({ libraryPath });
  const page = await browser.newPage();
  await page.goto(fixture.url);
  const started = performance.now();
  result = await page.evaluate(`(async()=>{
    const failures=[],events=[],timer=[];
    const check=(name,value)=>{if(!value)failures.push(name)};
    const capabilities=new InputDeviceCapabilities(),touchCapabilities=new InputDeviceCapabilities({firesTouchEvents:1});
    class DerivedCapabilities extends InputDeviceCapabilities{};
    const capabilitiesGetter=Object.getOwnPropertyDescriptor(InputDeviceCapabilities.prototype,'firesTouchEvents');let illegalCapability=false,conversion=false;
    try{capabilitiesGetter.get.call({})}catch(e){illegalCapability=e instanceof TypeError}
    try{new InputDeviceCapabilities({get firesTouchEvents(){throw 37}})}catch(e){conversion=e===37}
    check('capabilities native constructor/getter',capabilities.firesTouchEvents===false&&touchCapabilities.firesTouchEvents===true&&Reflect.ownKeys(capabilities).length===0&&new DerivedCapabilities({firesTouchEvents:true}).firesTouchEvents===true&&illegalCapability&&conversion&&capabilitiesGetter.get.name==='get firesTouchEvents'&&capabilitiesGetter.get.length===0&&capabilitiesGetter.enumerable&&capabilitiesGetter.configurable);
    document.body.innerHTML='<div id="motion" style="position:absolute;left:0px;top:0px;width:600px;height:600px"></div>';
    const target=document.getElementById('motion');
    huaibao.clock.freeze();
    const start=Date.now();
    const origin=performance.timeOrigin;
    for(const type of ['mousemove','pointermove']) target.addEventListener(type,e=>events.push({type,x:e.clientX,y:e.clientY,screen:[e.screenX,e.screenY],delta:[e.movementX,e.movementY],now:Date.now()-start,perf:performance.now(),stamp:e.timeStamp,view:e.view===window,trusted:e.isTrusted,keys:Object.keys(e),source:e.sourceCapabilities?{tag:Object.prototype.toString.call(e.sourceCapabilities),touch:e.sourceCapabilities.firesTouchEvents}:null}));
    const interval=setInterval(()=>timer.push(Date.now()-start),100);
    const rawStart=performance.now();
    const points=Array.from({length:300},(_,i)=>({x:20+i%30,y:5+Math.floor(i/30),timeOffsetMs:i*5000/299,screenX:120+i%30,screenY:205+Math.floor(i/30)}));
    check('fixture uses existing Mock hit geometry',points.every(p=>document.elementFromPoint(p.x,p.y)===target));
    const output=await huaibao.input.mouseMove(points);
    clearInterval(interval);
    const mouse=events.filter(e=>e.type==='mousemove'),pointer=events.filter(e=>e.type==='pointermove');
    check('300 mouse events',mouse.length===300);
    check('300 pointer events',pointer.length===300);
    check('timer deadlines during trajectory',timer.length===50&&timer.every((value,index)=>Math.abs(value-(index+1)*100)<1));
    check('five virtual seconds',Date.now()-start===5000&&Math.abs(performance.now()-rawStart-5000)<1);
    const quantum=crossOriginIsolated?0.005:0.1;
    /** Date整数截断与两次原生收敛都有误差；参数来自实际事件，断言同时检查更严格的同刻performance.now。 */
    check('events logical timestamps',mouse.every((e,index)=>Math.abs(e.now-points[index].timeOffsetMs)<=1&&Math.abs(e.stamp+origin-(start+e.now))<=1+2*quantum+0.000001));
    check('native event clock equals performance.now',events.every(e=>e.stamp===e.perf));
    check('native timestamps follow virtual offsets',mouse.every((e,index)=>Math.abs(e.stamp-rawStart-points[index].timeOffsetMs)<=2*quantum+0.000001));
    check('view/trust/prototype shape',events.every(e=>e.view&&e.trusted&&JSON.stringify(e.keys)==='["isTrusted"]'));
    check('screen coordinate replay',mouse.every((e,index)=>e.screen[0]===points[index].screenX&&e.screen[1]===points[index].screenY));
    check('movement uses previous input point',mouse.slice(1).every((e,index)=>e.delta[0]===points[index+1].x-points[index].x&&e.delta[1]===points[index+1].y-points[index].y));
    check('mouse capabilities native',mouse.every(e=>e.source?.tag==='[object InputDeviceCapabilities]'&&e.source.touch===false));
    check('pointer capabilities null',pointer.every(e=>e.source===null));
    const original=window.MouseEvent;
    try{window.MouseEvent=function(){throw new Error('page constructor must not run')};await huaibao.input.mouseMove([{x:40,y:10,timeOffsetMs:1}]);check('native intrinsic factory',mouse.length===300&&events.filter(e=>e.type==='mousemove').length===301)}finally{window.MouseEvent=original}
    for(const invalid of [[],[{x:1,y:1,timeOffsetMs:-1}],[{x:1,y:1,timeOffsetMs:2},{x:2,y:2,timeOffsetMs:1}],[{x:1,y:1,timeOffsetMs:0,screenX:1}]]){let rejected=false;try{await huaibao.input.mouseMove(invalid)}catch(e){rejected=e instanceof TypeError}check('invalid points reject',rejected)}
    const ordinary=new MouseEvent('mousemove');check('ordinary constructor unchanged',ordinary.isTrusted===false&&ordinary.view===null&&ordinary.movementX===0);
    huaibao.clock.resume();
    return {failures,output,clock:{start,origin,rawStart,now:performance.now(),maxEventClockError:Math.max(...mouse.map(e=>Math.abs(e.stamp-e.perf))),maxEpochError:Math.max(...mouse.map(e=>Math.abs(e.stamp+origin-(start+e.now))))},mouseCount:mouse.length,pointerCount:pointer.length,timer,first:mouse[0],last:mouse.at(-1)};
  })()`);
  result.wallMs = performance.now() - started;
} finally { try { await browser?.close(); } finally { await fixture.close(); } }
await writeFile(process.argv.find(arg => arg.startsWith('--output='))?.slice(9) ?? `doc/evidence/HUAIBAO_INPUT_20261016_${label}.json`, JSON.stringify({ collectedAt: new Date().toISOString(), libraryPath, librarySha256, result }));
console.log(JSON.stringify({ label, ...result }));
assert.deepEqual(result.failures, []);
