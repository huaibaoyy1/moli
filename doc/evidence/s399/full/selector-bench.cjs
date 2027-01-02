// node selector-bench.cjs <chrome|moli> <目标> <输出>：复杂页面上深层查询耗时（微秒，取中位数）
const http=require('http'),fs=require('fs');const {launch}=require('../../../../scripts/chrome-diff/launch.cjs');
const [eng,target,out]=process.argv.slice(2);
// 一棵仿真实站点的树：卡片列表，每 11 个节点一张卡
const cards=(n,tag)=>{let s='';for(let i=0;i<n/11;i++)s+=`<div class="card c${i%7}" data-i="${i}"><h3 class="title"><a href="#${i}">t${i}</a></h3><p>text <b>${i}</b> <i>x</i></p><ul><li class="a">1</li><li class="b">2</li></ul><button class="btn ${tag}">go</button></div>`;return s};
const SC={ // 主文档节点数、iframe 数、每个 iframe 节点数、嵌套层数、shadow 数、其中跨源 iframe 数
 '小页面':{n:500,f:2,fn:100,d:1,s:5,x:0},'普通站点':{n:3000,f:5,fn:500,d:2,s:50,x:2},'大主文档':{n:40000,f:1,fn:100,d:1,s:0,x:0},'很多 iframe':{n:2000,f:60,fn:300,d:1,s:0,x:20},'深嵌套':{n:1000,f:1,fn:500,d:12,s:0,x:0},'大量 shadow':{n:3000,f:2,fn:500,d:1,s:3000,x:0},'混合重型':{n:20000,f:30,fn:1500,d:2,s:1000,x:10}};
const pageJs=(sc)=>`<script>for(const h of document.querySelectorAll('.sh')){const r=h.attachShadow({mode:'open'});r.innerHTML='<div class="in"><span class="btn deep">s</span><slot></slot></div>'}</script>`;
const H=(q,B)=>{const u=new URL(q.url,'http://x'),sc=SC[u.searchParams.get('k')],lv=+u.searchParams.get('l')||0,k=encodeURIComponent(u.searchParams.get('k'));
 if(lv===0){let f='';for(let i=0;i<sc.f;i++)f+=`<iframe src="${i<sc.x?B:''}/p?k=${k}&l=1&i=${i}"></iframe>`;let sh='';for(let i=0;i<sc.s;i++)sh+=`<div class="sh">l</div>`;return cards(sc.n,'main')+sh+f+`<div id="only">o</div>`+pageJs()}
 return cards(sc.fn,'frame')+(lv<sc.d?`<iframe src="/p?k=${k}&l=${lv+1}&i=0"></iframe>`:'')+`<button id="inframe" class="target">t</button>`};
const SEL=['.target','#only','button.btn','.card > h3 a','[data-i="3"]','.none-such','*'];
// 对照：标准接口手写递归（进不去跨源与 closed）
const NATIVE=`(sel)=>{const res=[],roots=[document];while(roots.length){const r=roots.shift();res.push(...r.querySelectorAll(sel));for(const e of r.querySelectorAll('*')){if(e.shadowRoot)roots.push(e.shadowRoot);if(e.localName==='iframe'){let d;try{d=e.contentDocument}catch{}if(d)roots.push(d)}}}return res}`;
// 下限：只对每个已知的树各查一次
const FLOOR=`(sel)=>{let n=0;for(const r of self.ROOTS)n+=r.querySelectorAll(sel).length;return{length:n}}`;
const BENCH=`(()=>{const med=(f)=>{let t=performance.now(),n=0,a=[];f();while((performance.now()-t<250||a.length<3)&&a.length<4000){const s=performance.now();n=f().length;a.push(performance.now()-s)}a.sort((x,y)=>x-y);
 return[n,Math.round(a[a.length>>1]*1000)]};const native=${NATIVE},floor=${FLOOR};self.ROOTS=[];(function w(r){ROOTS.push(r);for(const e of r.querySelectorAll('*')){if(e.shadowRoot)w(e.shadowRoot);if(e.localName==='iframe'){let d;try{d=e.contentDocument}catch{}if(d)w(d)}}})(document);
 const batch=(f)=>{const g=()=>{let r;for(let i=0;i<10;i++)r=f();return r};const[x,y]=med(g);return[x,y/10]};
 const out={};for(const s of ${JSON.stringify(SEL)}){const o=out[s]={};if(self.huaibao)o.deep=batch(()=>huaibao.dom.queryAll(s));if(self.huaibao?.dom.query)o.one=batch(()=>{const e=huaibao.dom.query(s);return{length:e?1:0}});o.native=med(()=>native(s));o.floor=batch(()=>floor(s))}return out})()`;
(async()=>{let B;const h=(q,s)=>{if(q.url.startsWith('/r')){let b='';q.on('data',c=>b+=c).on('end',()=>{done(JSON.parse(b));s.end()});return}s.setHeader('content-type','text/html');s.end('<!doctype html><body>'+(q.url.startsWith('/p')?H(q,B):'')+(eng==='chrome'&&!q.url.includes('&l=')?`<script>onload=()=>setTimeout(()=>fetch('/r',{method:'POST',body:JSON.stringify(${BENCH})}),300)</script>`:''))};let done;
const a=http.createServer(h),b=http.createServer(h);await new Promise(r=>a.listen(0,'127.0.0.1',r));await new Promise(r=>b.listen(0,'127.0.0.1',r));B='http://127.0.0.1:'+b.address().port;const A='http://127.0.0.1:'+a.address().port,res={};
for(const k of (process.env.K?process.env.K.split('|'):Object.keys(SC))){if(eng==='chrome'){const side=await launch('chrome',target);process.once('SIGTERM',()=>side.close().then(()=>process.exit(1)));const p=new Promise(r=>done=r);await side.open(A+'/p?k='+encodeURIComponent(k));res[k]=await Promise.race([p,new Promise(r=>setTimeout(r,40000,null))]);await side.close();process.removeAllListeners('SIGTERM')}
 else{const {createBrowser}=require(require('path').resolve(target));const br=await createBrowser(),p=await br.newPage();await p.goto(A+'/p?k='+encodeURIComponent(k));await new Promise(r=>setTimeout(r,500));res[k]=await p.evaluate(BENCH);await p.close();await br.close()}
 console.log(k);for(const s in res[k]??{})console.log('   ',s.padEnd(14),JSON.stringify(res[k][s]))}
fs.writeFileSync(out,JSON.stringify(res));process.exit()})();
