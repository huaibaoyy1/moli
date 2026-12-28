// 用法：node s393-v8-158.cjs <SDK目录>；S393 升级 V8 158 与 Temporal 精度的黑盒验收，任一不符时退出码为 1
const http=require('http');const S=require(process.argv[2]);
const wasm=Buffer.from('0061736d0100000001070160027f7f017f030201000707010361646400000a09010700200020016a0b','hex');
const files={'/d.json':['application/json','{"a":[1,2]}'],'/s.css':['text/css','p{color:rgb(1,2,3)}'],'/add.wasm':['application/wasm',wasm],
 '/leaf.js':['text/javascript','export const n=7;export default ()=>n'],
 '/mod.js':['text/javascript','import d from "/d.json" with {type:"json"};import f,{n} from "/leaf.js";export const r=[d.a[1],f(),n];await 0;export const late=1'],
 '/tla.js':['text/javascript','await 0;throw new RangeError("tla")'],
 '/mw.js':['text/javascript','import {r} from "/mod.js";const j=await import("/d.json",{with:{type:"json"}});let w;try{w=(await import("/add.wasm")).add(2,3)}catch(e){w=e.name}postMessage([r,j.default.a[0],w])'],
 '/tw.js':['text/javascript','const a=[];for(let i=0;i<300;i++)a.push(String(Temporal.Now.instant().epochNanoseconds%100000n));postMessage([[...new Set(a)],Math.abs(Date.now()-Temporal.Now.instant().epochMilliseconds)<50])'],
 '/iso':['text/html','<title>iso</title>'],'/child':['text/html','<title>child</title><script>window.v={k:1};window.jn=JSON.stringify([1])</script>'],'/':['text/html','<title>t</title><body><p>x</p><iframe src="/child"></iframe>']};
(async()=>{const srv=http.createServer((q,r)=>{const f=files[q.url];if(!f){r.statusCode=404;return r.end()}r.setHeader('content-type',f[0]);if(q.url==='/iso'){r.setHeader('cross-origin-opener-policy','same-origin');r.setHeader('cross-origin-embedder-policy','require-corp')}r.end(f[1])}).listen(0,'127.0.0.1');
await new Promise(r=>srv.once('listening',r));const u='http://localhost:'+srv.address().port;const b=await S.createBrowser();let bad=0;
const ck=(k,got,want)=>{const ok=JSON.stringify(got)===JSON.stringify(want);if(!ok)bad++;console.log(ok?'通过':'失败',k,ok?'':JSON.stringify(got)+' 期望 '+JSON.stringify(want))};
const p=await b.newPage();await p.goto(u+'/');const t=async(k,code,want)=>{let g;try{g=await p.evaluate(code)}catch(e){g='抛错 '+e.message}ck(k,g,want)};
const worker=(url,type)=>`new Promise(r=>{const w=new Worker('${url}',{type:'${type}'});w.onmessage=e=>r(e.data);w.onerror=e=>r('错误 '+e.message);setTimeout(()=>r('超时'),5000)})`;
await t('Temporal 100 微秒档（页面）',`(()=>{const a=new Set();for(let i=0;i<2000;i++)a.add(String(Temporal.Now.instant().epochNanoseconds%100000n));return [...a]})()`,['0']);
await t('Temporal 100 微秒档（Worker）',worker('/tw.js','classic'),[['0'],true]);
await p.goto(u+'/iso');await t('Temporal 5 微秒档（跨源隔离页面）',`(()=>{const a=new Set(),c=new Set();for(let i=0;i<20000;i++){const n=Temporal.Now.instant().epochNanoseconds;a.add(String(n%5000n));c.add(String(n%100000n))}return [crossOriginIsolated,typeof SharedArrayBuffer,[...a],c.size>1]})()`,[true,'function',['0'],true]);await p.goto(u+'/');
await t('Temporal 仍有亚毫秒精度',`(async()=>{const a=new Set();for(let i=0;i<40;i++){a.add(String(Temporal.Now.instant().epochNanoseconds%1000000n));await new Promise(r=>setTimeout(r,2))}return a.size>4})()`,true);
await t('Date 与 Temporal 相差不超过 1 毫秒',`(()=>{let bad=0;for(let i=0;i<20000;i++){const a=Date.now(),b=Temporal.Now.instant().epochMilliseconds,c=Date.now();if(b<a-1||b>c+1)bad++}return [bad,Number.isInteger(Date.now())]})()`,[0,true]);
await t('JSON 与静态模块',`import('/mod.js').then(m=>[m.r,m.late])`,[[2,7,7],1]);
await t('CSS 模块',`import('/s.css',{with:{type:'css'}}).then(m=>[m.default instanceof CSSStyleSheet,m.default.cssRules.length])`,[true,1]);
await t('模块顶层 await 抛错',`import('/tla.js').then(()=>'未抛',e=>e.name+':'+e.message)`,'RangeError:tla');
await t('Worker 内 JSON/Wasm 模块',worker('/mw.js','module'),[[2,7,7],1,5]);
await t('Wasm 模块与编译',`(async()=>{let m;try{m=(await import('/add.wasm')).add(2,3)}catch(e){m=e.name}const i=await WebAssembly.instantiateStreaming(fetch('/add.wasm'));return [m,i.instance.exports.add(40,2)]})()`,[5,42]);
await t('iframe 与弹窗互访',`(async()=>{const f=document.querySelector('iframe').contentWindow;const w=open('/child');await new Promise(r=>{const t=setInterval(()=>{if(w.v){clearInterval(t);r()}},20);setTimeout(r,3000)});const r=[f.v.k,f.Array===Array,w.v?.k,w.jn,w.opener===window];w.close();return r})()`,[1,false,1,'[1]',true]);
await t('JS 特性',`(()=>{const r=[];r.push([1,2,3].values().includes(2),['a','b'].values().join('-'),Iterator.zip([[1,2],[3,4]]).toArray(),Iterator.concat([1],[2]).toArray(),new Map([['a',1]]).getOrInsert('b',2),Math.sumPrecise([0.1,0.2,0.3]),typeof ShadowRealm,typeof ArrayBuffer.prototype.transferToImmutable,typeof SharedArrayBuffer);return r})()`,[true,'a-b',[[1,3],[2,4]],[1,2],2,0.6,'undefined','undefined','undefined']);
await t('可变长缓冲区',`(async()=>{const a=new ArrayBuffer(4,{maxByteLength:8});new Uint8Array(a).set([1,2,3,4]);const c=structuredClone(a);const s=await new Response(new Blob([new Uint8Array([5,6])]).stream()).arrayBuffer();return [[...new Uint8Array(c)],c.resizable,[...new Uint8Array(s)]]})()`,[[1,2,3,4],true,[5,6]]);
await t('BYOB 流',`(async()=>{const s=new ReadableStream({type:'bytes',start(c){c.enqueue(new Uint8Array([1,2,3,4,5]))}});const r=s.getReader({mode:'byob'});const a=await r.read(new Uint8Array(2));const b=await r.read(new Uint16Array(1));return [[...a.value],[...new Uint8Array(b.value.buffer)]]})()`,[[1,2],[3,4]]);
await t('WebIDL 报错前缀',`(()=>{const g=f=>{try{f()}catch(e){return e.name+': '+e.message}};return [g(()=>new URL('x')),g(()=>document.querySelector('[')),g(()=>null.x)]})()`,["TypeError: Failed to construct 'URL': Invalid URL","SyntaxError: Failed to execute 'querySelector' on 'Document': '[' is not a valid selector.","TypeError: Cannot read properties of null (reading 'x')"]);
await b.close();srv.close();console.log(bad?'未通过 '+bad:'全部通过');process.exit(bad?1:0)})().catch(e=>{console.error(e);process.exit(2)});
