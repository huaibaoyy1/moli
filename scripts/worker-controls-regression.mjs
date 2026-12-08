import assert from "node:assert/strict";
import { createServer } from "node:http";
import { writeFile } from "node:fs/promises";
import { Cdp } from "./quick-page.mjs";

const endpoint = process.argv[2] ?? "http://127.0.0.1:9352", output = process.argv[3] ?? "doc/evidence/WORKER_PRIVATE_CONTROLS_20261019.json";
const results = [], contexts = [];
const source = "let count=0;const a=setInterval(()=>count++,100),b=setInterval(()=>{},200);postMessage({ids:[a,b],type:typeof huaibao,present:'huaibao' in self});onmessage=()=>postMessage({count,type:typeof huaibao});";
const server = createServer((request, response) => {
  response.setHeader("Content-Type", request.url.endsWith(".js") ? "application/javascript" : "text/html");
  response.setHeader("Cache-Control", "no-store");
  if (request.url === "/service.js") { response.end("self.addEventListener('install',e=>e.waitUntil(self.skipWaiting()));self.addEventListener('activate',e=>e.waitUntil(self.clients.claim()));"); return; }
  response.end(request.url === "/worker.js" ? source : "<!doctype html><body>Worker control fixture</body>");
});

/** 执行原生控制回归；无参数，成功写证据，失败保存现场；只创建/清理本次Context与本地HTTP，不连接浏览器oracle。 */
async function run() {
  await new Promise(done => server.listen(0, "127.0.0.1", done));
  const url = `http://127.0.0.1:${server.address().port}/`;
  const version = await (await fetch(endpoint + "/json/version")).json();
  assert.equal(new URL(version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser");
  const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 15000);
  let failure;
  const evaluate = async (session, expression) => {
    const result = await cdp.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true }, session);
    assert.ok(!result.exceptionDetails, JSON.stringify(result.exceptionDetails));
    return result.result.value;
  };
  const page = async () => {
    const { browserContextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true });
    contexts.push(browserContextId);
    const { targetId } = await cdp.send("Target.createTarget", { browserContextId, url: "about:blank" });
    const { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
    await cdp.send("Page.enable", {}, sessionId);
    await cdp.send("Page.navigate", { url }, sessionId);
    return sessionId;
  };
  const test = async (name, session, expression, verify) => {
    const started = performance.now();
    const value = await evaluate(session, expression), wallMs = performance.now() - started;
    verify(value, wallMs);
    results.push({ name, wallMs, value });
  };
  try {
    const session = await page();
    await test("loading-worker-rejects", session, `(async()=>{const worker=new Worker('/worker.js');try{await huaibao.workers.controlTimers(worker,'list');return 'none'}catch(error){return error.message}finally{worker.terminate()}})()`, value => assert.match(value, /still loading/));
    await test("main-controls-worker-timers", session, `(async()=>{huaibao.clock.freeze();globalThis.w=new Worker('/worker.js');const ready=await new Promise(r=>w.onmessage=e=>r(e.data));const control=(action,id)=>huaibao.workers.controlTimers(w,action,id);const before=await control('list');const pause=await control('pause',ready.ids[0]);const paused=await control('list');const pauseAll=await control('pauseAll');const resume=await control('resume',ready.ids[0]);const resumeAll=await control('resumeAll');const clear=await control('clear',ready.ids[0]);const clearAgain=await control('clear',ready.ids[0]);const clearAll=await control('clearAll');return {ready,before,paused,pause,pauseAll,resume,resumeAll,clear,clearAgain,clearAll,after:await control('list'),mainTimers:huaibao.timers.list(),native:/\\[native code\\]/.test(Function.prototype.toString.call(huaibao.workers.controlTimers)),length:huaibao.workers.controlTimers.length};})()`, value => {
      assert.equal(value.ready.type, "undefined"); assert.equal(value.ready.present, false);
      assert.equal(value.before.length, 2); assert.equal(value.paused[0].paused, true);
      assert.deepEqual([value.pause, value.pauseAll, value.resume, value.resumeAll, value.clear, value.clearAgain, value.clearAll], [true, 1, true, 1, true, false, 1]);
      assert.deepEqual(value.after, []); assert.deepEqual(value.mainTimers, []); assert.equal(value.native, true); assert.equal(value.length, 2);
    });
    await test("invalid-arguments", session, `(async()=>{const cases=[()=>huaibao.workers.controlTimers({},'list'),()=>huaibao.workers.controlTimers(Object.create(Worker.prototype),'list'),()=>huaibao.workers.controlTimers(w,'unknown'),()=>huaibao.workers.controlTimers(w,'pause',0),()=>huaibao.workers.controlTimers(w,'pause',Infinity),()=>huaibao.workers.controlTimers(w,'pause',1.5),()=>huaibao.workers.controlTimers(w,'pause',1n),()=>huaibao.workers.controlTimers(w,'list',1),()=>new huaibao.workers.controlTimers(w,'list')];const result=[];for(const action of cases){try{await action();result.push('none')}catch(error){result.push(error.name)}}return result;})()`, value => assert.deepEqual(value, Array(9).fill("TypeError")));
    await test("terminated-worker-rejects", session, `(async()=>{w.terminate();try{await huaibao.workers.controlTimers(w,'list');return 'none'}catch(error){return error.name+':'+error.message}})()`, value => assert.match(value, /TypeError:.*Worker/));
    await test("same-page-child-worker", session, `(async()=>{const frame=document.createElement('iframe');document.body.append(frame);const worker=new frame.contentWindow.Worker('/worker.js');await new Promise(r=>worker.onmessage=r);const before=await huaibao.workers.controlTimers(worker,'list');frame.remove();let error='';try{await huaibao.workers.controlTimers(worker,'list')}catch(e){error=e.name}return {before:before.length,error};})()`, value => assert.deepEqual(value, { before: 2, error: "TypeError" }));
    await test("terminate-in-flight-settles", session, `(async()=>{huaibao.clock.resume();const worker=new Worker(URL.createObjectURL(new Blob(["postMessage('ready');onmessage=()=>{while(true){}}"],{type:'application/javascript'})));await new Promise(r=>worker.onmessage=r);worker.postMessage('block');const pending=huaibao.workers.controlTimers(worker,'list');worker.terminate();try{await pending;return 'completed'}catch(error){return error.name}})()`, (value, wallMs) => { assert.ok(["TypeError", "completed"].includes(value)); assert.ok(wallMs < 1500); });
    await test("real-timeout-does-not-block-window-or-apply-late", session, `(async()=>{const worker=new Worker(URL.createObjectURL(new Blob(["setInterval(()=>{},100);postMessage('ready');onmessage=()=>{const end=Date.now()+5500;while(Date.now()<end){};postMessage('unblocked')}"],{type:'application/javascript'})));await new Promise(r=>worker.onmessage=r);const ended=new Promise(r=>worker.onmessage=r);worker.postMessage('block');let count=0;const timer=setInterval(()=>count++,25);let error='',timers;try{try{await huaibao.workers.controlTimers(worker,'pauseAll')}catch(e){error=e.message}await ended;timers=await huaibao.workers.controlTimers(worker,'list')}finally{worker.terminate();clearInterval(timer)}return {count,error,timers};})()`, (value, wallMs) => { assert.match(value.error, /real timeout/); assert.ok(value.count > 10); assert.equal(value.timers.length, 1); assert.equal(value.timers[0].paused, false); assert.ok(wallMs >= 4900 && wallMs < 7500); });
    const service = await page();
    await evaluate(service, "navigator.serviceWorker.register('/service.js').then(()=>true)");
    const targets = await cdp.send("Target.getTargets");
    const target = targets.targetInfos.find(info => info.type === "service_worker" && info.url === url + "service.js");
    assert.ok(target, "本次ServiceWorker target缺失");
    const { sessionId } = await cdp.send("Target.attachToTarget", { targetId: target.targetId, flatten: true });
    const hidden = await evaluate(sessionId, "({type:typeof huaibao,present:'huaibao' in globalThis})");
    assert.deepEqual(hidden, { type: "undefined", present: false });
    results.push({ name: "service-worker-no-public-huaibao", value: hidden });
  } catch (error) { failure = error; }
  finally {
    for (const browserContextId of contexts.reverse()) await cdp.send("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
    cdp.socket.close(); server.closeAllConnections(); await new Promise(done => server.close(done));
    await writeFile(output, JSON.stringify({ at: new Date().toISOString(), role: "Moli SUT; native controls", version, passed: results.length, error: failure?.stack, results }, null, 2));
  }
  if (failure) throw failure;
  console.log(`PASS: ${results.length} Worker control cases; ${output}`);
}

run().catch(error => { console.error(error.stack); process.exitCode = 1; });
