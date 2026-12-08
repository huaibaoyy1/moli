import assert from "node:assert/strict";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { Cdp, applyEmulation, applyPageOptions } from "./quick-page.mjs";

const endpoint = process.argv[2] ?? "http://127.0.0.1:9341";
const external = process.argv[3];

/** 测试Moli资源暂停路径；参数为Moli endpoint和可选站点，返回各组计数及耗时，失败抛错；仅使用被测Moli，不启动浏览器oracle，不修改页面API。 */
async function run() {
  const profile = JSON.parse(await readFile("D:/Chrome_forAI/script/Finerprints/43c829.json", "utf8"));
  const fixture = createServer((req,res) => {
    const url = new URL(req.url,"http://fixture");
    if (url.pathname === "/") {
      const count = Number(url.searchParams.get("count")) || 32;
      res.setHeader("Content-Type","text/html");
      const attribute = url.searchParams.get("kind") === "blocking" ? "" : "defer";
      const body = "<!doctype html><title>resource fixture</title><body>fixture</body>" + Array.from({length:count},(_,i)=>`<link rel="stylesheet" href="/style-${i}.css"><script ${attribute} src="/script-${i}.js"></script>`).join("") + (url.searchParams.has("large") ? "<!--" + "x".repeat(2*1024*1024) + "-->" : "");
      if(url.searchParams.has("slow"))setTimeout(()=>res.end(body),1500);
      else res.end(body);
    } else if (url.pathname.endsWith(".css")) { res.setHeader("Content-Type","text/css"); res.end("body{color:rgb(0,0,0)}"); }
    else { res.setHeader("Content-Type","application/javascript"); res.end("globalThis.loadedResources=(globalThis.loadedResources||0)+1;"); }
  });
  await new Promise(done=>fixture.listen(0,"127.0.0.1",done));
  const origin = "http://127.0.0.1:" + fixture.address().port;
  const version = await (await fetch(endpoint+"/json/version",{signal:AbortSignal.timeout(3000)})).json();
  assert.equal(new URL(version.webSocketDebuggerUrl).pathname,"/devtools/browser/moli-browser");
  const cdp = await Cdp.connect(version.webSocketDebuggerUrl,10000);
  const cases = external ? [{name:"external-all",url:external,patterns:[{urlPattern:"*",requestStage:"Request"}],profile:true}] : [32,256].flatMap(count=>["defer","blocking"].flatMap(kind=>["none","document","all"].map(mode=>({name:`${count}-${kind}-${mode}`,count,url:origin+"/?count="+count+"&kind="+kind,patterns:mode==="none"?null:[{urlPattern:"*",requestStage:"Request",...(mode==="document"?{resourceType:"Document"}:{})}],profile:mode==="all"})))).concat([{name:"large-blocking-all",count:32,url:origin+"/?count=32&kind=blocking&large=1",patterns:[{urlPattern:"*",requestStage:"Request"}],profile:true}]);
  if(!external)cases.push({name:"slow-blocking-all",count:1,url:origin+"/?count=1&kind=blocking&slow=1",patterns:[{urlPattern:"*",requestStage:"Request"}],profile:true,slow:true});
  try {
    for (const test of cases) {
      let paused=0,continued=0,responses=0,lastPause=null,handlerError=null;
      const started=Date.now();
      const {browserContextId}=await cdp.send("Target.createBrowserContext",{proxyServer:"",disposeOnDetach:true});
      const {targetId}=await cdp.send("Target.createTarget",{url:"about:blank",browserContextId});
      const {sessionId}=await cdp.send("Target.attachToTarget",{targetId,flatten:true});
      await cdp.send("Page.enable",{},sessionId);
      await cdp.send("Network.enable",{},sessionId);
      if(test.profile) { await applyEmulation((method,params)=>cdp.send(method,params,sessionId),profile); await applyPageOptions((method,params)=>cdp.send(method,params,sessionId),browserContextId,{fingerprint:{mode:"full",name:"resource-regression",cap:"shape"}},profile); }
      const onPause=(event,session)=>{
        if(session!==sessionId)return;
        paused++;lastPause={id:event.requestId,type:event.resourceType,url:event.request.url};
        cdp.send("Fetch.continueRequest",{requestId:event.requestId},sessionId).then(()=>continued++,error=>handlerError=error.message);
      };
      const onResponse=(_,session)=>{if(session===sessionId)responses++};
      cdp.on("Fetch.requestPaused",onPause);cdp.on("Network.responseReceived",onResponse);
      if(test.patterns)await cdp.send("Fetch.enable",{patterns:test.patterns},sessionId);
      let navigation,error,health,pageState,inFlightHealth;
      try {
        const pendingNavigation=cdp.send("Page.navigate",{url:test.url},sessionId);
        pendingNavigation.catch(()=>{});
        if(test.slow) {
          await new Promise(done=>setTimeout(done,200));
          const before=Date.now(),result=await fetch(endpoint+"/json/list",{signal:AbortSignal.timeout(1000)});
          inFlightHealth={status:result.status,ms:Date.now()-before};await result.text();
          assert.equal(result.status,200,"慢网络期间CDP目标查询不得被导航阻塞");
        }
        navigation=await pendingNavigation;
        /** 按30秒真实期限等待加载，100ms采样避免轮询抢占暂停资源调度；编译并发或trace I/O变慢不应被固定轮询次数误判成死锁。 */
        const deadline=Date.now()+30000;
        while(Date.now()<deadline) {
          const state=await cdp.send("Runtime.evaluate",{expression:"({ready:document.readyState,loaded:globalThis.loadedResources||0})",returnByValue:true},sessionId);
          pageState=state.result.value;
          if(pageState?.ready==="complete"&&(!test.count||pageState.loaded===test.count))break;
          await new Promise(done=>setTimeout(done,100));
        }
      } catch(reason) { error=reason.message; }
      try { const before=Date.now();const result=await fetch(endpoint+"/json/list",{signal:AbortSignal.timeout(2000)});health={status:result.status,ms:Date.now()-before};await result.text(); }
      catch(reason) { health={error:reason.name}; }
      const row={name:test.name,ms:Date.now()-started,paused,continued,responses,lastPause,handlerError,navigation,error,pageState,inFlightHealth,health};
      console.log(JSON.stringify(row));
      cdp.off("Fetch.requestPaused",onPause);cdp.off("Network.responseReceived",onResponse);
      if(error||health.error)throw new Error("资源组失败: "+test.name);
      assert.equal(pageState?.ready,"complete","文档必须完成加载");
      if(test.count)assert.equal(pageState.loaded,test.count,"所有脚本必须真实执行");
      if(test.patterns)assert.equal(paused,continued,"暂停请求必须全部收到续传回复");
      if(test.name.endsWith("-document"))assert.equal(paused,1,"Document-only不应暂停脚本");
      await cdp.send("Target.disposeBrowserContext",{browserContextId});
    }
  } finally {
    cdp.socket.close();fixture.closeAllConnections();await new Promise(done=>fixture.close(done));
  }
}

run().then(()=>process.exit(0),error=>{console.error(error.stack);process.exit(1)});
