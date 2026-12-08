import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { createReadStream } from 'node:fs';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runInNewContext } from 'node:vm';
const release = process.argv.includes('--release');
const packageDir = fileURLToPath(new URL(release ? '../bindings/node/release/' : '../bindings/node/', import.meta.url));
const wrapperPath = createRequire(import.meta.url).resolve(packageDir);
const { createBrowser } = createRequire(import.meta.url)(wrapperPath);
const libraryFile = process.platform === 'win32' ? 'huaibao.dll' : process.platform === 'darwin' ? 'libhuaibao.dylib' : 'libhuaibao.so';
const libraryPath = resolve(release ? resolve(packageDir, 'build', libraryFile) : process.env.MOLI_EMBED_LIBRARY ?? resolve(packageDir, 'build', libraryFile));

/** 仅检验独立Rust控制通道；无参数，完成时输出断言场景，失败拒绝；不启动Chrome或通过JS改写fetch。 */
async function run() {
  const hash = createHash('sha256');for await(const chunk of createReadStream(libraryPath))hash.update(chunk);const library = {path:libraryPath,sha256:hash.digest('hex')};
  console.log(JSON.stringify({event:'network-regression-start',wrapper:{mode:release?'release':'dev',path:wrapperPath},library}));
  const hits = new Map();
  const server = createServer(async (req,res) => {
    hits.set(req.url, (hits.get(req.url)||0)+1);
    if(req.url==='/') {res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>network-broker</title>');return;}
    if(req.url==='/navigation') {res.setHeader('Content-Type','text/html');res.end('<!doctype html><title>controlled-navigation</title>');return;}
    if(req.url==='/api/redirect') {res.writeHead(302,{Location:'/api/final'});res.end();return;}
    const parts=[];for await(const part of req)parts.push(part);
    res.setHeader('Content-Type','application/octet-stream');res.end(parts.length?Buffer.concat(parts):Buffer.from('network'));
  });
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const origin=`http://127.0.0.1:${server.address().port}`;
  let browser;let page;let failure;let report;
  try {
    browser=await createBrowser({libraryPath});console.log(JSON.stringify({event:'network-case',name:'browser-created'}));
    page=await browser.newPage();console.log(JSON.stringify({event:'network-case',name:'page-created'}));await page.goto(origin+'/');console.log(JSON.stringify({event:'network-case',name:'initial-document-ready'}));const net=page.huaibao.network;
    await net.enable({mode:'pause',urls:[origin+'/api/*'],timeoutMs:3000});
    for(const invalidTimeout of [null,1.5,'10',0,-1])await assert.rejects(net.nextRequest(invalidTimeout),/nextRequest timeout(?:Ms must be an integer| must be in)/);
    for(const safeId of [2**32,Number.MAX_SAFE_INTEGER])await assert.rejects(net.continue(safeId),/closed, expired, or already settled/);
    for(const invalidId of [0,-1,1.5,Number.MAX_SAFE_INTEGER+1])await assert.rejects(net.continue(invalidId),/positive safe integer/);
    const pageIdErrors=await page.evaluate(`[2**32,Number.MAX_SAFE_INTEGER,Number.MAX_SAFE_INTEGER+1].map(id=>{try{huaibao.network.continue(id);return 'unexpected-success';}catch(error){return error.message;}})`);assert.match(pageIdErrors[0],/closed, expired, or already settled/);assert.match(pageIdErrors[1],/closed, expired, or already settled/);assert.match(pageIdErrors[2],/positive safe integer/);
    console.log(JSON.stringify({event:'network-case',name:'input-validation-complete'}));
    const stalePoll=net.nextRequest(1000);const stopped=net.disable();const resumed=net.enable({mode:'pause',urls:[origin+'/api/*'],timeoutMs:3000});await Promise.all([assert.rejects(stalePoll,/disabled or closed/),stopped,resumed]);
    console.log(JSON.stringify({event:'network-case',name:'control-generation-retirement-complete'}));
    const result=page.evaluate(`fetch('/api/binary',{method:'POST',body:new Uint8Array([0,255,128,1])}).then(r=>r.arrayBuffer()).then(b=>Array.from(new Uint8Array(b)))`);
    const request=await net.nextRequest();assert.equal(request.method,'POST');assert.deepEqual([...request.body],[0,255,128,1]);assert.equal(hits.get('/api/binary')||0,0);
    console.log(JSON.stringify({event:'network-case',name:'binary-snapshot-delivered',id:request.id}));
    assert.ok(request.headers.some(([name,value])=>name.toLowerCase()==='content-length'&&value==='4'));
    await assert.rejects(request.fulfill({status:99,body:Buffer.from('invalid-status')}));
    await request.fulfill({status:200,headers:[['Content-Type','application/octet-stream'],['Set-Cookie','a=1; Path=/'],['Set-Cookie','b=2; Path=/']],body:runInNewContext('new Uint8Array([255,0,129])')});
    console.log(JSON.stringify({event:'network-case',name:'binary-fulfill-acknowledged'}));
    assert.deepEqual(await result,[255,0,129]);await assert.rejects(request.fulfill({status:200,body:Buffer.from('late')}));
    console.log(JSON.stringify({event:'network-case',name:'binary-page-promise-complete'}));
    const cookies=await page.evaluate(`document.cookie.split(';').map(value=>value.trim())`);assert.ok(cookies.includes('a=1'));assert.ok(cookies.includes('b=2'));
    console.log(JSON.stringify({event:'network-case',name:'cookies-complete'}));
    const decoded=page.evaluate(`fetch('/api/decoded').then(async r=>({body:await r.text(),encoding:r.headers.get('content-encoding'),length:r.headers.get('content-length'),repeat:r.headers.get('x-repeat')}))`);await(await net.nextRequest()).fulfill({status:200,headers:[['Content-Encoding','gzip'],['Content-Length','999'],['X-Repeat','first'],['X-Repeat','second']],body:Buffer.from('decoded-application-body')});const decodedResult=await decoded;assert.equal(decodedResult.body,'decoded-application-body');assert.equal(decodedResult.encoding,'gzip');assert.equal(decodedResult.length,'999');assert.deepEqual(decodedResult.repeat.split(',').map(value=>value.trim()),['first','second']);assert.equal(hits.get('/api/decoded')||0,0);
    console.log(JSON.stringify({event:'network-case',name:'decoded-complete'}));
    const xhr=page.evaluate(`new Promise((resolve,reject)=>{const x=new XMLHttpRequest();x.open('POST','/api/xhr');x.responseType='arraybuffer';x.onload=()=>resolve(Array.from(new Uint8Array(x.response)));x.onerror=()=>reject(new Error('xhr failed'));x.send(new Uint8Array([128,0,255]));})`);
    const xhrRequest=await net.nextRequest();assert.deepEqual([...xhrRequest.body],[128,0,255]);await xhrRequest.fulfill({status:200,body:Buffer.from([0,129,255])});assert.deepEqual(await xhr,[0,129,255]);assert.equal(hits.get('/api/xhr')||0,0);
    console.log(JSON.stringify({event:'network-case',name:'xhr-complete'}));
    const workerResult=page.evaluate(`new Promise((resolve,reject)=>{const worker=new Worker('/api/worker.js');worker.onmessage=e=>{worker.terminate();resolve(e.data);};worker.onerror=()=>{worker.terminate();reject(new Error('worker failed'));};})`);const workerScript=await net.nextRequest();assert.equal(new URL(workerScript.url).pathname,'/api/worker.js');await workerScript.fulfill({status:200,headers:[['Content-Type','text/javascript']],body:Buffer.from("fetch('/api/worker-fetch').then(r=>r.text()).then(value=>postMessage(value));")});const workerFetch=await net.nextRequest();assert.equal(new URL(workerFetch.url).pathname,'/api/worker-fetch');await workerFetch.fulfill({status:200,body:Buffer.from('worker-controlled')});assert.equal(await workerResult,'worker-controlled');assert.equal(hits.get('/api/worker.js')||0,0);assert.equal(hits.get('/api/worker-fetch')||0,0);
    console.log(JSON.stringify({event:'network-case',name:'worker-complete'}));
    const normal=page.evaluate(`fetch('/api/continue').then(r=>r.text())`);await(await net.nextRequest()).continue();assert.equal(await normal,'network');assert.equal(hits.get('/api/continue'),1);
    console.log(JSON.stringify({event:'network-case',name:'continue-complete'}));
    const aborted=page.evaluate(`fetch('/api/abort').then(()=>false,()=>true)`);await(await net.nextRequest()).abort();assert.equal(await aborted,true);assert.equal(hits.get('/api/abort')||0,0);
    console.log(JSON.stringify({event:'network-case',name:'abort-complete'}));
    const redirect=page.evaluate(`fetch('/api/redirect').then(r=>r.text())`);await(await net.nextRequest()).continue();const hop=await net.nextRequest();assert.equal(new URL(hop.url).pathname,'/api/final');await hop.fulfill({status:200,body:Buffer.from('redirect-local')});assert.equal(await redirect,'redirect-local');assert.equal(hits.get('/api/final')||0,0);
    console.log(JSON.stringify({event:'network-case',name:'redirect-complete'}));
    await net.disable();await net.enable({mode:'pause',urls:[origin+'/api/*'],timeoutMs:30});
    const expired=page.evaluate(`fetch('/api/timeout').then(()=>false,()=>true)`);const stale=await net.nextRequest();assert.equal(await expired,true);await assert.rejects(stale.continue());
    console.log(JSON.stringify({event:'network-case',name:'timeout-complete'}));
    await net.disable();await net.enable({mode:'pause',urls:[origin+'/api/*']});
    const disabled=page.evaluate(`fetch('/api/disabled').then(()=>false,()=>true)`);await net.nextRequest();await net.disable();assert.equal(await disabled,true);
    console.log(JSON.stringify({event:'network-case',name:'disable-complete'}));
    await net.enable({mode:'capture',urls:[origin+'/api/*']});const captured=page.evaluate(`fetch('/api/capture',{method:'POST',body:new Uint8Array([0,255])}).then(()=>false,()=>true)`);const owned=await net.nextRequest();assert.equal(await captured,true);await page.close();assert.deepEqual([...owned.body],[0,255]);await assert.rejects(owned.continue());
    console.log(JSON.stringify({event:'network-case',name:'capture-close-complete'}));
    page=await browser.newPage({resources:{local:[{url:origin+'/api/local',body:'configured-local'}],blockUrls:[origin+'/api/blocked']}});await page.goto(origin+'/');const controls=page.huaibao.network;
    await controls.enable({urls:[origin+'/navigation']});let navigationDone=false;const navigation=page.goto(origin+'/navigation').then(value=>{navigationDone=true;return value;});const documentRequest=await controls.nextRequest();assert.equal(documentRequest.url,origin+'/navigation');assert.equal(hits.get('/navigation')||0,0);await new Promise(resolve=>setTimeout(resolve,30));assert.equal(navigationDone,false);await documentRequest.continue();await navigation;assert.equal(await page.evaluate('document.title'),'controlled-navigation');await controls.disable();
    console.log(JSON.stringify({event:'network-case',name:'navigation-complete'}));
    await controls.enable({urls:[origin+'/api/*']});
    assert.equal(await page.evaluate(`fetch('/api/local').then(r=>r.text())`),'configured-local');assert.equal(await page.evaluate(`fetch('/api/blocked').then(()=>false,()=>true)`),true);assert.equal(hits.get('/api/local')||0,0);assert.equal(hits.get('/api/blocked')||0,0);await assert.rejects(controls.nextRequest(30));await controls.disable();
    console.log(JSON.stringify({event:'network-case',name:'local-block-complete'}));
    assert.deepEqual(await page.evaluate(`(async()=>{huaibao.network.enable({urls:['${origin}/api/native']});const value=fetch('/api/native').then(r=>r.arrayBuffer()).then(b=>Array.from(new Uint8Array(b)));let request;for(let i=0;i<500;i++){request=huaibao.network.takeRequest();if(request)break;await new Promise(r=>setTimeout(r,5));}if(!request)throw new Error('native request missing');if(!(request.body instanceof Uint8Array))throw new Error('native body type');huaibao.network.fulfill(request.id,{status:200,body:new Uint8Array([255,0])});const result=await value;huaibao.network.disable();return result;})()`),[255,0]);assert.equal(hits.get('/api/native')||0,0);
    console.log(JSON.stringify({event:'network-case',name:'native-api-complete'}));
    let idleDone=false;const idleCpuStart=process.cpuUsage();const idlePromise=page.evaluate(`new Promise(resolve=>setTimeout(()=>resolve('idle-complete'),300))`).then(value=>{idleDone=true;return value;});await new Promise(resolve=>setTimeout(resolve,150));const idleCpu=process.cpuUsage(idleCpuStart);assert.equal(idleDone,false);assert.ok(idleCpu.user+idleCpu.system<100000,`pending RuntimeAwait spun CPU: ${idleCpu.user+idleCpu.system}us`);assert.equal(await idlePromise,'idle-complete');console.log(JSON.stringify({event:'network-case',name:'pending-promise-idle-complete',cpuUs:idleCpu.user+idleCpu.system}));
    let entered=0;let maximum=0;controls.onRequest(async request=>{entered++;maximum=Math.max(maximum,entered);console.log(JSON.stringify({event:'network-case',name:'parallel-handler-entered',id:request.id,url:request.url}));await new Promise(resolve=>setTimeout(resolve,30));await request.fulfill({status:200,body:Buffer.from('parallel')});console.log(JSON.stringify({event:'network-case',name:'parallel-handler-fulfilled',id:request.id}));entered--;});
    await controls.enable({urls:[origin+'/api/*']});
    const parallelWaiting=setTimeout(()=>console.log(JSON.stringify({event:'network-case',name:'parallel-wait-state',entered,maximum,enabled:controls._enabled,pumping:controls._pumping,generation:controls._generation,error:controls.lastError?.message})),1000);
    const parallelStarted=Date.now();try {assert.deepEqual(await page.evaluate(`Promise.all([fetch('/api/p1').then(r=>r.text()),fetch('/api/p2').then(r=>r.text())])`),['parallel','parallel']);assert.equal(maximum,2);assert.ok(Date.now()-parallelStarted<5000,'parallel completion must not depend on the 30s nextRequest retry wake');} finally {clearTimeout(parallelWaiting);}
    console.log(JSON.stringify({event:'network-case',name:'parallel-handlers-complete'}));
    await controls.disable();await controls.enable({urls:[origin+'/api/*']});controls.onRequest(()=>{throw new Error('handler-failure');});
    assert.equal(await page.evaluate(`fetch('/api/handler-error').then(()=>false,()=>true)`),true);assert.equal(controls.lastError?.message,'handler-failure');
    console.log(JSON.stringify({event:'network-case',name:'handler-error-complete'}));
    await controls.disable();const stopHandler=controls.onRequest(()=>{});await stopHandler();await controls.enable({urls:[origin+'/api/*']});
    const waiting=page.evaluate(`fetch('/api/close').then(()=>false,()=>true)`).catch(()=>true);await controls.nextRequest();await page.close();assert.equal(await waiting,true);
    report={passed:true,cases:['control-generation-retirement','bytes','headers','decoded-body-retains-encoding-headers','xhr','worker-script-and-fetch','fulfill-once','continue','abort','redirect-hop','timeout','disable','capture-close','navigation','local-block-precedence','native-takeRequest','pending-promise-idle','parallel-handlers','handler-error','close-wait'],transport:'embedded ABI2 without CDP',wrapper:{mode:release?'release':'dev',path:wrapperPath},library,hits:Object.fromEntries(hits)};
  } catch(error) {failure=error;}
  finally {
    const cleanup=await Promise.allSettled([Promise.resolve().then(()=>page?.close()),Promise.resolve().then(()=>browser?.close())]);
    await new Promise(resolve=>{server.close(resolve);server.closeAllConnections();});
    if(!failure)failure=cleanup.find(result=>result.status==='rejected')?.reason;
  }
  if(failure)throw failure;
  console.log(JSON.stringify(report));
}
run().catch(error=>{console.error(error);process.exitCode=1;});
