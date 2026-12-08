/** 宿主回调及生命周期示例；从仓库根运行，--rounds=N为1..30，依赖quick DLL/Node addon；失败退出非零，finally关闭页面、Browser及本地HTTP。 */
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {startFixture} from './fixture.mjs';

const {createBrowser}=createRequire(import.meta.url)('../../../bindings/node');
const fixture=await startFixture();
const template=fixture.source.split('}).apply(null,')[0];
const hash=value=>createHash('sha256').update(value).digest('hex');
const rounds=Number(process.argv.find(value=>value.startsWith('--rounds='))?.slice(9)??3);
assert(Number.isInteger(rounds)&&rounds>=1&&rounds<=30);
const libraryPath=resolve(process.env.MOLI_EMBED_LIBRARY??'target/quick-dev/huaibao.dll');
const results=[];
let browser;
let stage='setup';

/** 生成合法或未知宽度源；参数决定END、TARGET和模板，返回旧格式源码，无执行/错误；整数计时值故意用于验证native识别。 */
function source(end=32,target=hash('prefix103'),width='000',level=2) {return `${template}}).apply(null,[999,${end},255,"${width}",${level},1,"prefix",1,"${target}"]);`;}
/** 创建可由回调完成的Promise；无参数，返回promise/resolve/reject，不执行原生操作，无业务错误。 */
function deferred() {let resolve,reject;const promise=new Promise((yes,no)=>{resolve=yes;reject=no;});promise.catch(()=>{});return {promise,resolve,reject};}
/** 限定宿主真实等待；promise/label为任务，返回原结果，4秒未完成抛错；清除自身timer，不推进页面时钟。 */
async function bounded(promise,label) {let timer;try{return await Promise.race([promise,new Promise((_,reject)=>{timer=setTimeout(()=>reject(new Error(label+' timed out')),4000);})]);}finally{clearTimeout(timer);}}
/** 在页面启动数组中的Worker并返回第一条消息；参数是Page/源数组，返回真实消息记录，错误拒绝，不替换浏览器API。 */
function start(page,sources) {return page.evaluate(`new Promise((resolve,reject)=>{
  globalThis.messages=[];globalThis.errors=[];globalThis.workers=[];
  ${JSON.stringify(sources)}.forEach((source,index)=>{const w=new Worker(URL.createObjectURL(new Blob([source],{type:'application/javascript'})));workers.push(w);
    w.onmessage=e=>{messages.push({index,data:e.data});huaibao.network.startTiming();resolve(messages);};
    w.onerror=e=>{e.preventDefault();errors.push(e.message);reject(new Error(e.message));};});
})`);}

try {
  browser=await createBrowser({libraryPath});
  for(let round=0;round<rounds;round++) {
    stage=`round ${round} global range`;
    const page=await browser.newPage({workerBackends:{fileChecksum:'native'}});
    try {
      const found=deferred(),unsupported=[];
      const stopFound=page.huaibao.workers.fileChecksum.onFound(async info=>{
        try {assert.equal((await page.huaibao.network.getTimings()).enabled,true);found.resolve(info);}catch(error){found.reject(error);throw error;}
      });
      const stopUnsupported=page.huaibao.workers.fileChecksum.onUnsupportedWidth(info=>{unsupported.push(info);});
      await page.goto(fixture.url);
      const baseline=await browser.runtimeStats();
      const target=hash('prefix9d40');
      const messages=await bounded(start(page,[source(50000,target,'0000000'),source(10000,target),source(50000,target)]),'global range message');
      const info=await bounded(found.promise,'found details');
      await delay(30);
      assert.deepEqual(messages,[{index:1,data:'prefix9d40'}]);
      assert.deepEqual(await page.evaluate('messages'),messages);
      assert.deepEqual(await page.evaluate('errors'),[]);
      assert.deepEqual(unsupported,[{target,hexWidth:'0000000'}]);
      assert.equal(info.candidate,messages[0].data);assert.equal(info.target,target);assert.equal(info.hexWidth,'000');
      assert.equal(info.z,40000);assert.equal(info.start,0);assert.equal(info.end,50000);assert(info.candidatesSearched>0);assert(info.durationMs>=0);
      assert.equal((await browser.runtimeStats()).registeredIsolates,baseline.registeredIsolates);
      const networkMessage=await bounded(page.evaluate(`new Promise((resolve,reject)=>{const w=new Worker(${JSON.stringify(fixture.url+'/file-checksum-worker.js')});globalThis.networkWorker=w;w.onmessage=e=>resolve(e.data);w.onerror=e=>{e.preventDefault();reject(new Error(e.message));};})`),'network native source');
      assert.equal(networkMessage,'prefix1003');
      assert.equal((await browser.runtimeStats()).registeredIsolates,baseline.registeredIsolates);
      await stopFound();await stopFound();await stopUnsupported();
      results.push({round,name:'global-range-unknown-not-registered-and-order',z:info.z,end:info.end,durationMs:info.durationMs});
    } finally {await page.close();}

    for(const kind of ['found','unsupportedWidth']) {
      stage=`round ${round} ${kind} close`;
      const closing=await browser.newPage({workerBackends:{fileChecksum:'native'}});
      try {
        await closing.goto(fixture.url);
        const completed=deferred();
        const handler=async info=>{
          try {
            if(kind==='found') {assert.equal(info.candidate,'prefix103');assert.equal((await closing.huaibao.network.getTimings()).enabled,true);}
            else assert.equal(info.hexWidth,'0000000');
            await closing.close();completed.resolve(true);
          }catch(error){completed.reject(error);throw error;}
        };
        const controls=closing.huaibao.workers.fileChecksum;
        if(kind==='found') controls.onFound(handler);else controls.onUnsupportedWidth(handler);
        const script=source(32,hash('prefix103'),kind==='found'?'000':'0000000');
        // 此Promise故意不完成；回调close必须通过独立控制唤醒原生取消，不能排队互等。
        const pending=closing.evaluate(`(()=>{const w=new Worker(URL.createObjectURL(new Blob([${JSON.stringify(script)}],{type:'application/javascript'})));globalThis.worker=w;w.onmessage=e=>{huaibao.network.startTiming();};return new Promise(()=>{});})()`);
        const settled=pending.then(()=>true,error=>String(error.message));
        await bounded(completed.promise,kind+' callback close');
        assert.match(String(await bounded(settled,'cancel pending evaluate')),/closed|cancel/i);
        results.push({round,name:kind+'-callback-can-close-pending-evaluate'});
      } finally {await closing.close();}
    }

    const reused=await browser.newPage({workerBackends:{fileChecksum:'native'}});
    stage=`round ${round} reset and stop`;
    try {
      await reused.goto(fixture.url);
      let calls=0;const stop=reused.huaibao.workers.fileChecksum.onFound(()=>{calls++;});
      await stop();await start(reused,[source()]);await delay(20);assert.equal(calls,0);
      const late=reused.huaibao.workers.fileChecksum.onFound(()=>{calls++;});
      await delay(20);assert.equal(calls,0);
      await reused.reset();await late();await reused.goto(fixture.url);
      await start(reused,[source()]);await delay(20);assert.equal(calls,0);
      const navigations=[];let arrived=deferred();
      const stopNavigation=reused.huaibao.workers.fileChecksum.onFound(info=>{navigations.push(info.candidate);arrived.resolve();});
      await reused.goto(fixture.url+'/next');await start(reused,[source(32,hash('prefix104'))]);await bounded(arrived.promise,'listener across navigation');
      arrived=deferred();await reused.goto(fixture.url+'/again');await start(reused,[source(32,hash('prefix105'))]);await bounded(arrived.promise,'listener across second navigation');
      assert.deepEqual(navigations,['prefix104','prefix105']);await stopNavigation();
      let once=0;const finished=deferred();
      const stopFalse=reused.huaibao.workers.fileChecksum.onFound(()=>{once++;finished.resolve();return false;});
      await start(reused,[source(32,hash('prefix106'))]);await bounded(finished.promise,'false listener');await delay(20);
      await start(reused,[source(32,hash('prefix107'))]);await delay(20);assert.equal(once,1);await stopFalse();
      const failing=reused.huaibao.workers.fileChecksum;
      failing.onFound(()=>{throw new Error('host callback only');});
      const messages=await start(reused,[source(32,hash('prefix108'))]);
      await delay(30);assert.equal(messages[0].data,'prefix108');assert.deepEqual(await reused.evaluate('errors'),[]);assert.match(failing.lastError?.message??'',/host callback only/);
      results.push({round,name:'stop-no-history-reset-and-handler-failure-isolated'});
    } finally {await reused.close();}

    const microtask=await browser.newPage({workerBackends:{fileChecksum:'native'}});
    try {
      await microtask.goto(fixture.url);
      const target=hash('prefix9d40');
      const first=source(10000,target),second=source(50000,target);
      const value=await bounded(microtask.evaluate(`new Promise((resolve,reject)=>{const create=source=>{const w=new Worker(URL.createObjectURL(new Blob([source],{type:'application/javascript'})));w.onmessage=e=>resolve(e.data);w.onerror=e=>{e.preventDefault();reject(new Error(e.message));};};create(${JSON.stringify(first)});Promise.resolve().then(()=>create(${JSON.stringify(second)}));})`),'microtask global END');
      assert.equal(value,'prefix9d40');
      results.push({round,name:'microtask-end-included'});
    } finally {await microtask.close();}
  }
  stage='notification overflow';
  const overflow=await browser.newPage({workerBackends:{fileChecksum:'native'}});
  try {
    await overflow.goto(fixture.url);
    const gate=deferred();const controls=overflow.huaibao.workers.fileChecksum;
    controls.onUnsupportedWidth(async()=>{await gate.promise;});
    await overflow.evaluate(`(()=>{const source=${JSON.stringify(source(32,hash('prefix103'),'0000000'))};for(let i=0;i<300;i++)new Worker(URL.createObjectURL(new Blob([source],{type:'application/javascript'})));})()`);
    gate.resolve();await delay(50);
    assert.match(controls.lastError?.message??'',/overflow/);
    assert.equal(await overflow.evaluate('6*7'),42);
    results.push({name:'overflow-reported-without-stopping-page'});
  } finally {await overflow.close();}
  console.log(JSON.stringify({passed:true,libraryPath,rounds,results}));
} catch(error) {throw new Error(`${stage}: ${error.message}`,{cause:error});}
finally {await browser?.close();await fixture.close();}
