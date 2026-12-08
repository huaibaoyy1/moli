import assert from "node:assert/strict";
import { createServer } from "node:http";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { Cdp } from "./quick-page.mjs";

const endpoint=process.argv[2]??"http://127.0.0.1:9341";
const base=resolve(".codex_artifacts/20261014_211000/data");

/** 验证Rust规则实际阻止网络：参数为Moli endpoint，返回HTTP计数和断言总数；失败抛错。所有判断仅验收，不给页面注入规则或伪造API。 */
async function run() {
  await mkdir(base+"/local",{recursive:true});
  await writeFile(base+"/local/local-hit.js","globalThis.dirValue='directory';");
  await writeFile(base+"/local/cors.js","directory-cors");
  await writeFile(base+"/fixed.js","globalThis.fixedValue='fixed-file';");
  const hits=new Map();
  let corsOrigin;
  const fixture=createServer((req,res)=>{
    const url=new URL(req.url,"http://fixture");
    const key=req.method==="OPTIONS"?"OPTIONS "+url.pathname:url.pathname;
    hits.set(key,(hits.get(key)??0)+1);
    if(url.pathname==="/page") {
      res.setHeader("Content-Type","text/html");
      res.end(`<!doctype html><title>policy fixture</title><head><link rel="stylesheet" href="/style.css"><script defer src="/app-assets/blocked.js"></script><script defer src="/fixed.js"></script><script defer src="/folder/local-hit.js?v=1"></script><script defer src="/folder/missing.js"></script></head><body><p class="probe">probe</p><img src="/image.png"><audio src="/audio.wav" preload="auto"></audio><video src="/video.webm" preload="auto"></video><script>
      globalThis.api={};fetch('/fetch-data').then(r=>r.text()).then(v=>api.fetch=v,()=>api.fetch='error');
      fetch('${corsOrigin}/cors.js',{headers:{'X-Probe':'1'}}).then(r=>r.text()).then(v=>api.cors=v,()=>api.cors='error');
      fetch('/folder/local-hit.js?v=1').then(r=>r.text()).then(v=>api.dirFetch=v,()=>api.dirFetch='error');
      fetch('/redirect').then(r=>r.text()).then(v=>api.redirect=v,()=>api.redirect='error');
      const x=new XMLHttpRequest();x.open('GET','/xhr-data');x.onload=()=>api.xhr=x.responseText;x.onerror=()=>api.xhr='error';x.send();
      try{new FontFace('Probe',"url('/font.woff')").load().then(()=>api.font='loaded',()=>api.font='error')}catch(e){api.font=e.name}
      try{const w=new Worker('/worker.js');w.onmessage=e=>{api.worker=e.data;w.terminate()};w.onerror=()=>api.worker='error'}catch(e){api.worker=e.name}
      </script></body>`);
    } else if(url.pathname==="/redirect") {res.statusCode=302;res.setHeader("Location","/app-assets/redirected.js");res.end();}
    else if(url.pathname==="/style.css") {res.setHeader("Content-Type","text/css");res.end("@font-face{font-family:Probe;src:url('/font.woff')}.probe{color:red;font-family:Probe}");}
    else if(url.pathname.endsWith(".js")) {
      res.setHeader("Content-Type","application/javascript");
      res.end({"/app-assets/blocked.js":"globalThis.blockedRan=true;","/fixed.js":"globalThis.fixedValue='network-fixed';","/folder/local-hit.js":"globalThis.dirValue='network-dir';","/folder/missing.js":"globalThis.missValue='network-miss';","/worker.js":"fetch('/worker-data').then(r=>r.text()).then(v=>postMessage(v),()=>postMessage('error'));"}[url.pathname]??"");
    } else if(url.pathname==="/image.png") {res.setHeader("Content-Type","image/png");res.end(Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aW8sAAAAASUVORK5CYII=","base64"));}
    else if(url.pathname==="/font.woff") {res.setHeader("Content-Type","font/woff");res.end("invalid font fixture");}
    else if(url.pathname==="/audio.wav") {res.setHeader("Content-Type","audio/wav");res.end("RIFF0000WAVE");}
    else if(url.pathname==="/video.webm") {res.setHeader("Content-Type","video/webm");res.end("invalid video fixture");}
    else {res.setHeader("Content-Type","text/plain");res.end("network");}
  });
  await new Promise(done=>fixture.listen(0,"127.0.0.1",done));
  const origin="http://127.0.0.1:"+fixture.address().port;
  const cors=createServer((req,res)=>{
    const key=(req.method==="OPTIONS"?"OPTIONS ":"")+new URL(req.url,"http://fixture").pathname;
    hits.set(key,(hits.get(key)??0)+1);
    res.setHeader("Access-Control-Allow-Origin",origin);res.setHeader("Access-Control-Allow-Headers","X-Probe");res.setHeader("Access-Control-Allow-Methods","GET");
    res.end(req.method==="OPTIONS"?"":"network");
  });
  await new Promise(done=>cors.listen(0,"127.0.0.1",done));corsOrigin="http://127.0.0.1:"+cors.address().port;
  const version=await(await fetch(endpoint+"/json/version",{signal:AbortSignal.timeout(3000)})).json();
  assert.equal(new URL(version.webSocketDebuggerUrl).pathname,"/devtools/browser/moli-browser");
  const cdp=await Cdp.connect(version.webSocketDebuggerUrl,10000);
  let assertions=0;
  const eq=(actual,expected,label)=>{assert.deepEqual(actual,expected,label);assertions++;};
  const evaluate=async(session,expression)=>{
    const result=await cdp.send("Runtime.evaluate",{expression,awaitPromise:true,returnByValue:true},session);
    assert.ok(!result.exceptionDetails,JSON.stringify(result.exceptionDetails));return result.result.value;
  };
  const cases=[
    {name:"baseline",resources:{}},
    {name:"url-block",resources:{blockUrls:["*://*/app-assets/*"]}},
    {name:"typed-block",resources:{blockTypes:["Stylesheet","Image","Font","Media"]}},
    {name:"api-block",resources:{blockTypes:["Fetch","XHR"]}},
    {name:"fixed",resources:{local:[{url:"*/fixed.js",file:"fixed.js"}]}},
    {name:"directory",resources:{localDir:"local"}},
    {name:"priority",resources:{localDir:"local",blockTypes:["Script"],local:[{url:"*/local-hit.js*",body:"globalThis.dirValue='fixed-priority';",contentType:"application/javascript"}]}},
    {name:"url-before-local",resources:{localDir:"local",blockUrls:["*/folder/local-hit.js*"],local:[{url:"*/local-hit.js*",body:"globalThis.dirValue='must-not-run';",contentType:"application/javascript"}]}},
    {name:"allow",resources:{allowUrls:["*/fixed.js"],localDir:"local"}},
  ];
  const contexts=[];
  let baseline;
  try {
    /** 各组使用独立Context，累计请求只取本组差值，防止上一页异步事件污染计数；本地文件只用于Core准备，不在Node拦截请求。 */
    for(const test of cases) {
      const before=new Map(hits);
      const {browserContextId}=await cdp.send("Target.createBrowserContext",{proxyServer:"",disposeOnDetach:true});contexts.push(browserContextId);
      const {targetId}=await cdp.send("Target.createTarget",{url:"about:blank",browserContextId});
      const {sessionId}=await cdp.send("Target.attachToTarget",{targetId,flatten:true});
      await cdp.send("Page.enable",{},sessionId);
      await cdp.send("Network.enable",{},sessionId);
      await cdp.send("Network.setPageResourceOptions",{resources:test.resources,baseDir:base},sessionId);
      const navigation=await cdp.send("Page.navigate",{url:origin+"/page?case="+test.name},sessionId);
      assert.ok(!navigation.errorText,navigation.errorText);
      let state;
      const deadline=Date.now()+30000;
      while(Date.now()<deadline) {
        state=await evaluate(sessionId,"({ready:document.readyState,blocked:globalThis.blockedRan??false,fixed:globalThis.fixedValue??null,dir:globalThis.dirValue??null,miss:globalThis.missValue??null,api:globalThis.api})");
        if(state.ready==="complete"&&state.api?.fetch&&state.api?.xhr&&state.api?.worker&&state.api?.cors&&state.api?.dirFetch&&state.api?.redirect!==undefined)break;
        await new Promise(done=>setTimeout(done,100));
      }
      await new Promise(done=>setTimeout(done,250));
      const counts=Object.fromEntries([...hits].map(([path,count])=>[path,count-(before.get(path)??0)]));
      console.log(JSON.stringify({name:test.name,state,counts}));
      eq(state.ready,"complete",test.name+" Document complete");
      if(test.name==="baseline") {baseline=counts;eq(state.dir,"network-dir","baseline directory URL actually requests");eq(state.api.worker,"network","baseline Worker actually requests");eq(counts["OPTIONS /cors.js"],1,"baseline really preflights");}
      if(test.name==="url-block") {eq(counts["/app-assets/blocked.js"]??0,0,"blocked URL never reaches HTTP");eq(state.blocked,false,"blocked defer does not execute");eq(counts["/app-assets/redirected.js"]??0,0,"redirect target blocked before HTTP");eq(state.api.redirect,"error","blocked redirect exposes normal network error");}
      if(test.name==="typed-block") for(const path of ["/style.css","/image.png","/font.woff","/audio.wav","/video.webm"]) {assert.ok(baseline[path]>0,"baseline must actually request "+path);eq(counts[path]??0,0,"typed blocked "+path);}
      if(test.name==="api-block") {for(const path of ["/fetch-data","/xhr-data","/worker-data","/cors.js","OPTIONS /cors.js","/redirect"])eq(counts[path]??0,0,"API blocked before wreq "+path);eq(state.api,{fetch:"error",xhr:"error",cors:"error",dirFetch:"error",redirect:"error",font:state.api.font,worker:"error"},"API errors still complete");}
      if(test.name==="fixed") {eq(state.fixed,"fixed-file","fixed local content");eq(counts["/fixed.js"]??0,0,"fixed no HTTP");}
      if(test.name==="directory") {eq(state.dir,"directory","directory content basename/query");eq(counts["/folder/local-hit.js"]??0,0,"directory no HTTP");eq(counts["/folder/missing.js"],1,"directory miss normal network");eq(state.api.dirFetch,"globalThis.dirValue='directory';","same-origin fetch receives local bytes");eq(state.api.cors,"error","local response preserves CORS checks");eq(counts["OPTIONS /cors.js"]??0,0,"directory no OPTIONS");eq(counts["/cors.js"]??0,0,"directory no actual CORS network");}
      if(test.name==="priority") {eq(state.dir,"fixed-priority","fixed wins directory/type");eq(counts["/folder/local-hit.js"]??0,0,"priority local no HTTP");eq(counts["/folder/missing.js"]??0,0,"directory miss remains Script blocked");eq(counts["/worker.js"]??0,0,"Worker main source obeys Script block");}
      if(test.name==="url-before-local") {eq(state.dir,null,"URL block wins all local");eq(counts["/folder/local-hit.js"]??0,0,"blocked local never HTTP");}
      if(test.name==="allow") {eq(counts["/fixed.js"],1,"allow URL network");eq(state.dir,"directory","directory wins allow miss");eq(counts["/folder/missing.js"]??0,0,"allow miss no HTTP");}
      if(test.name==="directory"||test.name==="url-block") {
        const oldHit=hits.get(test.name==="directory"?"/folder/local-hit.js":"/app-assets/blocked.js")??0;
        await cdp.send("Page.navigate",{url:origin+"/page?again="+test.name},sessionId);
        const until=Date.now()+30000;
        while(Date.now()<until) { const value=await evaluate(sessionId,"document.readyState");if(value==="complete")break;await new Promise(done=>setTimeout(done,100)); }
        eq((hits.get(test.name==="directory"?"/folder/local-hit.js":"/app-assets/blocked.js")??0)-oldHit,0,"rules persist on second navigation "+test.name);
      }
      if(test.name==="baseline") {
        await assert.rejects(cdp.send("Network.setPageResourceOptions",{resources:{local:[{url:"*",file:"does-not-exist.js"}]},baseDir:base},sessionId),/failed to read local resource/);
        assertions++;
        await assert.rejects(cdp.send("Network.setPageResourceOptions",{resources:{blockTypes:["Typo"]},baseDir:base},sessionId),/unsupported resource type/);
        assertions++;
      }
      await cdp.send("Target.disposeBrowserContext",{browserContextId});contexts.pop();
    }
    console.log(JSON.stringify({passed:assertions,failed:0,realm:"Moli SUT main Document + Worker",collectedAt:new Date().toISOString()}));
  } finally {
    for(const browserContextId of contexts)await cdp.send("Target.disposeBrowserContext",{browserContextId}).catch(()=>{});
    cdp.socket.close();fixture.closeAllConnections();await new Promise(done=>fixture.close(done));
    cors.closeAllConnections();await new Promise(done=>cors.close(done));
  }
}

run().then(()=>process.exit(0),error=>{console.error(error.stack);process.exit(1)});
