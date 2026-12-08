import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { Cdp, applyPageOptions } from "./quick-page.mjs";

const endpoint = process.argv[2] ?? "http://127.0.0.1:9341";
const path = process.argv[3] ?? "D:/Chrome_forAI/script/Finerprints/_main153.json";

/** 执行 Moli 返回值回归；参数为已启动 Moli endpoint 和真实 profile 文件，输出断言数量；失败抛错，仅用于验证，不向页面注入修复脚本。 */
async function run() {
  const source = JSON.parse(await readFile(path, "utf8"));
  const identity = { userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36", userAgentData: { brands: [{brand:"Chromium",version:"155"}], mobile:false, platform:"Windows", architecture:"x86", platformVersion:"19.0.0", model:"", bitness:"64", uaFullVersion:"155.0.0.0" } };
  const version = await (await fetch(new URL("/json/version", endpoint), { signal: AbortSignal.timeout(10000) })).json();
  assert.equal(new URL(version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser");
  const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 10000);
  const requests = [];
  const fixture = createServer((req, res) => { requests.push(req.headers); res.setHeader("Content-Type", "text/html; charset=utf-8"); res.end("<!doctype html><title>profile fixture</title><body>fixture</body>"); });
  await new Promise(done => fixture.listen(0, "127.0.0.1", done));
  const url = "http://127.0.0.1:" + fixture.address().port + "/";
  let assertions = 0;
  const contexts = [];
  const eq = (actual, expected, label) => { assert.deepEqual(actual, expected, label); assertions++; };
  const evaluate = async (session, expression) => {
    const result = await cdp.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, session);
    assert.ok(!result.exceptionDetails, JSON.stringify(result.exceptionDetails));
    return result.result.value;
  };
  const page = async (profile, cap = "shape") => {
    const { browserContextId } = await cdp.send("Target.createBrowserContext", { proxyServer: "", disposeOnDetach: true });
    contexts.push(browserContextId);
    const { targetId } = await cdp.send("Target.createTarget", { browserContextId, url: "about:blank" });
    const { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
    await applyPageOptions((method,params)=>cdp.send(method,params,sessionId),browserContextId,{...identity,fingerprint:{mode:"full",name:"regression",cap}},profile);
    await cdp.send("Page.enable", {}, sessionId);
    const navigation = await cdp.send("Page.navigate", { url }, sessionId);
    assert.ok(!navigation.errorText, navigation.errorText);
    return sessionId;
  };
  try {
    const session = await page(source);
    eq(requests[0]["user-agent"],identity.userAgent,"top-level UA reaches HTTP request");
    const lists = await evaluate(session, "({features:document.featurePolicy.features(),allowed:document.featurePolicy.allowedFeatures(),wild:document.featurePolicy.getAllowlistForFeature('storage-access'),origin:document.featurePolicy.getAllowlistForFeature('geolocation'),allows:document.featurePolicy.allowsFeature('geolocation')})");
    eq(lists.features, source.featurePolicy.features.split(","), "FeaturePolicy.features actual CSV");
    eq(lists.allowed, source.featurePolicy.allowedFeatures.split(","), "FeaturePolicy.allowedFeatures actual CSV");
    eq(lists.wild, ["*"], "FeaturePolicy wildcard");
    eq(lists.origin, [new URL(url).origin], "FeaturePolicy own document origin");
    eq(lists.allows, true, "FeaturePolicy.allowsFeature boolean");
    const nav = await evaluate(session, "({ua:navigator.userAgent,platform:navigator.platform,languages:navigator.languages,dm:navigator.deviceMemory,hc:navigator.hardwareConcurrency,dnt:navigator.doNotTrack,touch:navigator.maxTouchPoints,screen:[screen.width,screen.height,screen.availWidth,screen.availHeight],outer:[outerWidth,outerHeight]})");
    eq(nav.ua, identity.userAgent, "top-level native UA ignores conflicting profile UA");
    eq(nav.languages, source.navigator.languages, "languages");
    eq(nav.dm, source.navigator.deviceMemory, "deviceMemory");
    eq(nav.hc, source.navigator.hardwareConcurrency, "hardwareConcurrency");
    eq(nav.touch,source.navigator.maxTouchPoints,"maxTouchPoints host getter");
    eq(nav.dnt, source.navigator.doNotTrack, "doNotTrack preserves null/string");
    eq(nav.screen, [source.screen.width, source.screen.height, source.screen.availWidth, source.screen.availHeight], "screen incl availHeight");
    eq(nav.outer, [source.screen.outerWidth, source.screen.outerHeight], "outer dimensions");
    const mmKeys = Object.keys(source.matchMedia);
    const mm = await evaluate(session, JSON.stringify(mmKeys) + ".map(key=>matchMedia(key).matches)");
    eq(mm, mmKeys.map(key => source.matchMedia[key]), "every configured matchMedia entry");
    const gl = await evaluate(session, "(()=>{const c=document.createElement('canvas'),g=c.getContext('webgl2');return {params:[3386,33901,33902].map(n=>{const v=g.getParameter(n);return {ctor:v.constructor.name,values:Array.from(v),bytes:v.byteLength}}),ext:g.getSupportedExtensions(),debug:g.getExtension('WEBGL_debug_renderer_info')?.UNMASKED_VENDOR_WEBGL}})()");
    for (let i = 0; i < 3; i++) {
      const pname = [3386, 33901, 33902][i];
      eq(gl.params[i].ctor, i === 0 ? "Int32Array" : "Float32Array", "typed array " + pname);
      eq(gl.params[i].values, Object.values(source.canvas.webgl2params[pname]), "parameter values " + pname);
      eq(gl.params[i].bytes, 8, "two elements 8 bytes " + pname);
    }
    eq(gl.ext, source.canvas.webgl2Extensions, "WebGL2 independent extension list");
    eq(gl.debug, 0x9245, "debug renderer info constants preserved");
    const mimeKeys = Object.keys(source.video.canPlay.shape);
    const video = await evaluate(session, "(()=>{const v=document.createElement('video');return " + JSON.stringify(mimeKeys) + ".map(key=>v.canPlayType(key))})()");
    eq(video, mimeKeys.map(key => source.video.canPlay.shape[key]), "every video MIME including empty");
    const dataurl = await evaluate(session, "(()=>{const c=document.createElement('canvas');c.width=c.height=5;return c.toDataURL()})()");
    eq(dataurl, source.canvas.dataurl.shape["5"], "dataurl width key exact bytes");
    const textKey = "50pxsans-serif0-_%7Bw.";
    const metrics = await evaluate(session, "(()=>{const c=document.createElement('canvas'),x=c.getContext('2d');x.font='50px sans-serif';const m=x.measureText('0-_{w.');return {width:m.width,abba:m.actualBoundingBoxAscent,abbd:m.actualBoundingBoxDescent,abbl:m.actualBoundingBoxLeft,abbr:m.actualBoundingBoxRight,fbba:m.fontBoundingBoxAscent,fbbd:m.fontBoundingBoxDescent}})()");
    eq(metrics, source.canvas.canvasText.shape[textKey], "TextMetrics full record");
    const expectedPixels = source.canvas.ImageData.shape["6%EF%B8%8F%E2%83%A338,77,1,1"];
    const image = await evaluate(session, "(()=>{const c=document.createElement('canvas'),x=c.getContext('2d');x.fillText('6️⃣',0,0);return Array.from(x.getImageData(38,77,1,1).data)})()");
    eq(image, expectedPixels.split(",").map(Number), "ImageData selected key");
    const audio = await evaluate(session, "(async()=>{const a=new OfflineAudioContext(1,5000,44100);const b=await a.startRendering();const d=b.getChannelData(0);return {ctor:d.constructor.name,values:Array.from(d.slice(0,9),v=>Number.isNaN(v)?'NaN':v)}})()");
    eq(audio.ctor, "Float32Array", "AudioBuffer typed samples");
    eq(audio.values, source.canvas.Audioredings.shape.split(",").map(v => v === "NaN" ? v : Math.fround(Number(v))), "Audio configured readings incl NaN");

    /** 仅执行回归断言：参数为实例、方法或原型 getter 和合法参数；返回四种接收者结果及错误详情，不修补页面 API。 */
    const brands = await evaluate(session, `(()=>{
      const out=[], t=(name,obj,method,argv=[])=>{
        const p=Object.getPrototypeOf(obj),fn=typeof method==='function'?method:obj[method],errors=[];
        const call=receiver=>{try{fn.apply(receiver,argv);return true}catch(e){errors.push([e.name,e.message]);return false}};
        const valid=call(obj),proto=!call(p)&&errors.at(-1)[0]==='TypeError',fake=!call(Object.create(p))&&errors.at(-1)[0]==='TypeError';
        Object.setPrototypeOf(obj,null); const moved=call(obj); out.push({name,valid,proto,fake,moved,errors});
      };
      const c=document.createElement('canvas'),x=c.getContext('2d');
      t('linear-gradient',x.createLinearGradient(0,0,1,1),'addColorStop',[0,'red']);
      t('radial-gradient',x.createRadialGradient(0,0,0,0,-1,1),'addColorStop',[0,'red']);
      t('conic-gradient',x.createConicGradient(0,0,0),'addColorStop',[0,'red']);
      t('FeaturePolicy',document.featurePolicy,'features');
      t('FormData Iterator',new FormData().entries(),'next');
      t('URLSearchParams Iterator',new URLSearchParams('a=1').entries(),'next');
      t('StyleSheetList',document.styleSheets,'item',[0]);
      t('TextMetrics',x.measureText('x'),Object.getOwnPropertyDescriptor(TextMetrics.prototype,'width').get);
      t('ImageData',x.createImageData(1,1),Object.getOwnPropertyDescriptor(ImageData.prototype,'data').get);
      t('DocumentTimeline',document.timeline,Object.getOwnPropertyDescriptor(AnimationTimeline.prototype,'currentTime').get);
      t('WebGL2',document.createElement('canvas').getContext('webgl2'),'getError');
      const a=new OfflineAudioContext(1,5000,44100),gain=a.createGain(),an=a.createAnalyser();
      t('AudioParam',gain.gain,'cancelScheduledValues',[0]);
      t('GainNode',gain,'disconnect');
      t('AnalyserNode',an,'getFloatFrequencyData',[new Float32Array(an.frequencyBinCount)]);
      t('AudioBuffer',a.createBuffer(1,8,44100),'getChannelData',[0]);
      const sheet=new CSSStyleSheet();sheet.replaceSync('@media screen {body{color:red}}');
      t('MediaList',sheet.cssRules[0].media,'item',[0]);
      t('CSSRuleList',sheet.cssRules,'item',[0]);
      t('CSSStyleSheet',sheet,'insertRule',['div{}',0]);
      t('CSSStyleDeclaration',document.createElement('div').style,'getPropertyValue',['color']);
      t('DOMTokenList',document.createElement('div').classList,'contains',['x']);
      t('DOMImplementation',document.implementation,'hasFeature',['','']);
      t('Range',document.createRange(),'cloneRange');
      t('Range constructor',new Range(),'cloneRange');
      t('Range clone',document.createRange().cloneRange(),'cloneRange');
      t('StaticRange',new StaticRange({startContainer:document.body,startOffset:0,endContainer:document.body,endOffset:0}),Object.getOwnPropertyDescriptor(AbstractRange.prototype,'collapsed').get);
      t('PerformanceMark',performance.mark('brand-check'),'toJSON');
      t('File',new File(['x'],'x'),'slice',[0,1]);
      t('Storage',localStorage,'getItem',['brand-check']);
      t('IDBKeyRange',IDBKeyRange.only(1),'includes',[1]);
      t('DOMMatrix',new DOMMatrix(),'translateSelf',[1,1]);
      t('Event',new Event('x'),'preventDefault');
      t('MouseEvent',new MouseEvent('x'),'preventDefault');
      t('OffscreenCanvas',new OffscreenCanvas(1,1),'getContext',['2d']);
      t('ReadableStream',new ReadableStream(),Object.getOwnPropertyDescriptor(ReadableStream.prototype,'locked').get);
      t('WritableStream',new WritableStream(),Object.getOwnPropertyDescriptor(WritableStream.prototype,'locked').get);
      t('TransformStream',new TransformStream(),Object.getOwnPropertyDescriptor(TransformStream.prototype,'readable').get);
      t('FontFaceSet Iterator',document.fonts.entries(),'next');
      t('EventCounts Iterator',performance.eventCounts.entries(),'next');
      t('StylePropertyMapReadOnly Iterator',document.body.computedStyleMap().entries(),'next');
      return out;
    })()`);
    console.log(JSON.stringify({brands}));
    for (const row of brands) eq([row.valid, row.proto, row.fake, row.moved], [true, true, true, true], "native factory " + row.name);
    const idb = await evaluate(session, `(async()=>{
      const out=[],t=(name,obj,proto,key)=>{
        const fn=Object.getOwnPropertyDescriptor(proto,key).get,p=Object.getPrototypeOf(obj);
        const call=receiver=>{try{return {ok:true,value:fn.call(receiver)}}catch(e){return {ok:false,error:e.name,message:e.message}}};
        const valid=call(obj),invalid=call(p),fake=call(Object.create(p));Object.setPrototypeOf(obj,null);const moved=call(obj);
        out.push({name,valid:valid.ok,proto:!invalid.ok&&invalid.error==='TypeError',fake:!fake.ok&&fake.error==='TypeError',moved:moved.ok});
      };
      const request=indexedDB.open('brand-regression',1);
      await new Promise((resolve,reject)=>{request.onupgradeneeded=()=>{const store=request.result.createObjectStore('records');store.createIndex('byValue','value');store.put({value:1},1)};request.onsuccess=resolve;request.onerror=()=>reject(request.error)});
      const db=request.result,close=db.close;
      const tx=db.transaction('records'),store=tx.objectStore('records'),index=store.index('byValue'),cursorRequest=store.openCursor();
      const cursor=await new Promise((resolve,reject)=>{cursorRequest.onsuccess=()=>resolve(cursorRequest.result);cursorRequest.onerror=()=>reject(cursorRequest.error)});
      t('IDBOpenDBRequest',request,IDBRequest.prototype,'readyState');
      t('IDBRequest',cursorRequest,IDBRequest.prototype,'readyState');
      t('IDBCursorWithValue',cursor,IDBCursorWithValue.prototype,'value');
      t('IDBIndex',index,IDBIndex.prototype,'name');
      t('IDBObjectStore',store,IDBObjectStore.prototype,'name');
      t('IDBTransaction',tx,IDBTransaction.prototype,'mode');
      t('IDBDatabase',db,IDBDatabase.prototype,'version');close.call(db);return out;
    })()`);
    console.log(JSON.stringify({idb}));
    for (const row of idb) eq([row.valid,row.proto,row.fake,row.moved],[true,true,true,true],"native IDB factory " + row.name);

    const explicit = { canvas: { webglparams: {"3386":{"0":12,"1":13}, "33901":{"0":2,"1":4}}, webgl2params: {"3386":{"0":22,"1":23}}, webglExtensions:[], webgl2Extensions:[] }, video: {canPlay:{shape:{"application/x-fp":"probably","video/mp4":""},perimeterx:{"application/x-fp":"maybe"}}}, navigator:{doNotTrack:null} };
    const second = await page(explicit);
    eq(await evaluate(second, "({dnt:navigator.doNotTrack,video:document.createElement('video').canPlayType('application/x-fp'),empty:document.createElement('video').canPlayType('video/mp4')})"), {dnt:null,video:"probably",empty:""}, "partial profile absence/null/empty");
    eq(await evaluate(second, "(()=>{const g=document.createElement('canvas').getContext('webgl');return {default:g.getParameter(3379),ext:g.getSupportedExtensions(),unsupported:g.getExtension('WEBGL_debug_renderer_info')}})()"), {default:4096,ext:[],unsupported:null}, "missing param fallback and explicit empty extensions");
    const third = await page(explicit, "perimeterx");
    eq(await evaluate(third, "document.createElement('video').canPlayType('application/x-fp')"), "maybe", "perimeterx separate branch");
    eq(await evaluate(session, "navigator.deviceMemory"), source.navigator.deviceMemory, "another BrowserContext does not contaminate first profile");

    const summary = {passed:assertions,failed:0,profile:path,realm:"Moli SUT main Document",collectedAt:new Date().toISOString(),browserOracle:"not used"};
    console.log(JSON.stringify(summary,null,2));
  } finally {
    for (const browserContextId of contexts.reverse()) await cdp.send("Target.disposeBrowserContext",{browserContextId}).catch(() => {});
    cdp.socket.close();
    fixture.closeAllConnections();
    await new Promise(done => fixture.close(done));
  }
}

run().then(()=>process.exit(0),error=>{console.error(error.stack);process.exit(1)});

