import assert from 'node:assert/strict';
import { readFile, writeFile, readdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';
import path from 'node:path';
const require = createRequire(import.meta.url), fs = require('node:fs'), { createBrowser } = require('../bindings/node');
const {buildPageInitScript} = require('../starbucks/page-init.cjs'), file = 'doc/evidence/PAGE_INIT_STARBUCKS_20261020.json';
const baseline = process.argv.includes('--baseline'), cdpMode = process.argv.includes('--cdp');
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const probe = `(()=>{const names=Object.getOwnPropertyNames(globalThis),ds=names.map(n=>Object.getOwnPropertyDescriptor(globalThis,n)),h=ds.filter(d=>!d.enumerable&&d.get===undefined);return {properties:names.length,nativeMethods:ds.filter(d=>typeof d.value==='function'&&/\\{\\s*\\[\\s*native\\s+code\\s*]\\s*}\\s*$/.test(Function.prototype.toString.call(d.value))).length,hiddenNativeMethods:h.filter(d=>typeof d.value==='function'&&/\\{\\s*\\[\\s*native\\s+code\\s*]\\s*}\\s*$/.test(Function.prototype.toString.call(d.value))).length,hiddenProperties:h.length,hiddenMethods:h.filter(d=>typeof d.value==='function').length,hiddenData:h.filter(d=>typeof d.value!=='function').length,mathOrder:Object.getOwnPropertyNames(Math)}})()`;

/** 读取原测试的同一份PageOptions；无参数，返回配置，AST定位/执行失败抛错；不运行moli-st主入口、不改用户profile/seed。 */
async function options() {
  const installed = createRequire('D:/Chrome_forAI/package.json'), {parse} = installed('@babel/parser'), traverse = installed('@babel/traverse').default, generate = installed('@babel/generator').default, t = installed('@babel/types');
  const ast = parse(await readFile('starbucks/moli-st.js', 'utf8')), context = {path, __dirname: path.resolve('starbucks')}; let result;
  for (const node of ast.program.body) if (t.isVariableDeclaration(node)) for (const d of node.declarations) if (t.isIdentifier(d.id) && (d.id.name.startsWith('DEFAULT_') || d.id.name === 'TRANSPORT_PROFILE')) context[d.id.name] = Function(...Object.keys(context), 'return (' + generate(d.init).code + ')')(...Object.values(context));
  traverse(ast, {CallExpression(p) { if (t.isIdentifier(p.node.callee, {name:'createConfiguredPage'})) { assert.equal(result, undefined); result = Function(...Object.keys(context), 'return (' + generate(p.node.arguments[1]).code + ')')(...Object.values(context)); } }});
  assert.ok(result?.resources?.local?.length); return {...result, canvasBackend:'original'};
}

const config = await options(), initOptions = JSON.parse(await readFile('starbucks/page-init-options.json', 'utf8'));
const source = baseline ? null : buildPageInitScript(initOptions) + (process.argv.includes('--init-probe') ? `console.info('__pageInitProbe',JSON.stringify({main:self===top,url:location.href,counts:${probe}}));` : '');
const seed = (await readdir('starbucks')).find(name => name.startsWith('seed=')), seedSha256 = hash(await readFile(path.resolve('starbucks',seed)));
assert.equal(seedSha256, '019a8a625568f2a92b0ce8ef7168cf955e3dc50d4800fdfdeeee4d79c486bcd9');
const target = JSON.parse(await readFile('doc/evidence/STARBUCKS_LOG_DIFF_20261018.json','utf8')).chrome.last.slots;
const result = {at:new Date().toISOString(),mode:cdpMode?'CDP':'DLL',baseline,sourceSha256:source?hash(source):null,initOptions:baseline?null:initOptions,seedSha256,profile:{file:config.fingerprint.file,sha256:hash(await readFile(config.fingerprint.file))},complete:false};
let browser, cdp, page, evaluate, goto;
try {
  if (cdpMode) {
    const endpoint=process.env.MOLI_ENDPOINT; assert.ok(endpoint, 'MOLI_ENDPOINT must identify own Moli SUT'); const version=await (await fetch(new URL('/json/version',endpoint))).json();assert.equal(new URL(version.webSocketDebuggerUrl).pathname,'/devtools/browser/moli-browser');
    const {Cdp}=await import('./quick-page.mjs');cdp=await Cdp.connect(version.webSocketDebuggerUrl,60000);page=await require('../starbucks/moli-page.cjs').createConfiguredPage(cdp,config);
    if (process.argv.includes('--init-probe')) { result.initProbe=[]; cdp.on('Runtime.consoleAPICalled',(params,session)=>{if(session===page.sessionId&&params.args?.[0]?.value==='__pageInitProbe')result.initProbe.push(JSON.parse(params.args[1].value));});await page.send('Runtime.enable'); }
    result.exceptions=[];cdp.on('Runtime.exceptionThrown',(params,session)=>{if(session===page.sessionId)result.exceptions.push(params.exceptionDetails);});await page.send('Runtime.enable');
    evaluate=async expression=>{const r=await page.send('Runtime.evaluate',{expression,awaitPromise:true,returnByValue:true});if(r.exceptionDetails)throw Error(JSON.stringify(r.exceptionDetails));return r.result.value;};
    goto=async url=>{const r=await page.send('Page.navigate',{url});if(r.errorText)throw Error(r.errorText);};result.version=version;
  } else { const sdkDefault=process.argv.includes('--sdk-default'),library=path.resolve(sdkDefault?'bindings/node/build/huaibao.dll':'target/quick-dev/huaibao.dll');result.library={path:library,sha256:hash(await readFile(library)),sdkDefault};browser=await createBrowser(sdkDefault?{}:{libraryPath:library});page=await browser.newPage(config);evaluate=page.evaluate.bind(page);goto=page.goto.bind(page); }
  result.before=await evaluate(probe);if(source)await page.addInitScript(source);result.afterInit=await evaluate(probe);
  await goto('https://www.starbucks.com/gift');let slots;
  for(let i=0;i<30;i++){slots=await evaluate(`(()=>{const row=globalThis.lopsarr?.findLast(r=>Array.isArray(r.value)&&r.value.length===77&&Array.isArray(r.value[0]));return row?.value.map(v=>Array.isArray(v?.[1])?Array.from(v[1]):null)})()`);if(i>=5&&slots?.length===77)break;await new Promise(done=>setTimeout(done,500));}
  assert.equal(slots?.length,77,'original 77 collection missing');
  result.slots=slots.map((bytes,slot)=>({slot,length:bytes?.length??null,sha256:bytes?hash(Buffer.from(bytes)):null}));
  result.matchesChrome=result.slots.filter((s,i)=>s.sha256===(target[i].sha256??null)).map(s=>s.slot);result.differences=result.slots.filter((s,i)=>s.sha256!==(target[i].sha256??null)).map(s=>s.slot);
  result.windowNameSnapshots=await evaluate("globalThis.lopsarr.filter(r=>Array.isArray(r.value)&&r.value.length>1100&&r.value.every(v=>typeof v==='string')&&r.value.includes('Object')&&r.value.includes('Math')).slice(0,6).map(r=>({index:r.index,length:r.value.length,first:r.value.slice(0,5),last:r.value.slice(-5)}))");
  if(process.argv.includes('--verify')){assert.ok([20,43,59,61].every(slot=>result.matchesChrome.includes(slot)),'four target slots must match Chrome');assert.ok(result.differences.every(slot=>[17,55,74].includes(slot)),'unexpected stable slot regression');result.verified=true;}
  result.afterSite=await evaluate(probe);
  if(process.argv.includes('--init-probe')) result.iframeProbe=await evaluate(`(()=>{const f=document.createElement('iframe');document.body.appendChild(f);const w=f.contentWindow;const result=${probe.replaceAll('globalThis','w').replace('(Math)','(w.Math)')};f.remove();return result;})()`);
  result.complete=true;
}catch(error){result.error=error.stack;process.exitCode=1;if(evaluate)try{result.failureState=await evaluate("({url:location.href,ready:document.readyState,log:globalThis.lopsarr?.length,detail:globalThis.lopsarr1?.length,css:typeof CSS,wasm:typeof WebAssembly})");}catch(failure){result.failureReadError=failure.message;}}
finally{if(page)await page.close().catch(error=>{result.cleanupError=error.message;});if(browser)await browser.close();if(cdp)cdp.socket.close();const old=fs.existsSync(file)?JSON.parse(await readFile(file,'utf8')):{role:'Moli SUT original seed; historical user Chrome payload targets',runs:[]};old.runs.push(result);await writeFile(file,JSON.stringify(old,null,2)+'\n');}
console.log(JSON.stringify({at:result.at,mode:result.mode,baseline,complete:result.complete,before:result.before,afterInit:result.afterInit,afterSite:result.afterSite,differences:result.differences,error:result.error}));
