// node selector-same.cjs <sdk> <输出> [种子数]：随机树（open/closed shadow、同源/跨源/嵌套 iframe、离树、移动、改 id、怪异模式）上的深层查询结果，新旧包各跑一次后逐字比对
const http=require('http'),fs=require('fs');const [sdk,out,N=24]=process.argv.slice(2);const {createBrowser}=require(require('path').resolve(sdk));
const GEN=`(seed,B,lv)=>{let x=seed*7919+13;const R=n=>((x=Math.imul(x,1664525)+1013904223>>>0)>>>12)%n;let c=0;
 const tags=['div','p','span','button','section','ul','li'],cls=['a','b','card','Btn'],ids=['x','y','dup','Only'];
 const mk=()=>{const e=document.createElement(tags[R(7)]);e.dataset.n=lv+':'+(c++);if(R(2))e.className=cls[R(4)]+' '+cls[R(4)];if(!R(5))e.id=ids[R(4)];return e};
 const pool=[document.body];const wait=[];
 for(let i=0;i<120;i++){const p=pool[R(pool.length)];const k=R(12);
  if(k===0&&p.attachShadow&&['DIV','P','SPAN','SECTION'].includes(p.tagName)&&!p.__s){const r=p.attachShadow({mode:R(2)?'open':'closed'});p.__s=r;pool.push(r)}
  else if(k===1&&lv<2&&R(3)===0){const f=document.createElement('iframe');f.dataset.n=lv+':f'+(c++);wait.push(new Promise(r=>f.onload=r));f.src=(R(2)?B:'')+'/g?s='+(seed*31+i)+'&l='+(lv+1)+(R(3)?'':'&q=1');p.appendChild(f)}
  else{const e=mk();R(4)?p.appendChild(e):p.insertBefore(e,p.firstChild);pool.push(e)}}
 return Promise.all(wait).then(()=>{ // 载入后再移动、删除、改 id，检验登记表与 id 索引
  for(let i=0;i<12;i++){const e=pool[1+R(pool.length-1)],p=pool[R(pool.length)];if(e.nodeType!==1)continue;try{const k=R(4);if(k===0&&!e.querySelector('iframe')&&!e.__s)p.appendChild(e);else if(k===1)e.id=ids[R(4)];else if(k===2)e.removeAttribute('id');else if(!e.querySelector('iframe'))e.remove()}catch{}}
  document.documentElement.dataset.ok='1'})}`;
const SEL=['*','.a','.btn','.Btn','#x','#dup','#DUP','div#dup.a','#y span','#dup, .b','div > p','.card .a:not(#x)',':host .a','#x:first-child','section ~ *','[data-n]','iframe','#none','li#Only','::before','#x::before',':is(#x,.b)','#y#y'];
(async()=>{let B;const h=(q,s)=>{const u=new URL(q.url,'http://x');s.setHeader('content-type','text/html');s.end((u.searchParams.get('q')?'':'<!doctype html>')+`<body><script>(${GEN})(${+u.searchParams.get('s')},${JSON.stringify(B)},${+u.searchParams.get('l')})</script>`)};
const a=http.createServer(h),b=http.createServer(h);await new Promise(r=>a.listen(0,'127.0.0.1',r));await new Promise(r=>b.listen(0,'127.0.0.1',r));B='http://127.0.0.1:'+b.address().port;const br=await createBrowser(),res=[];let hits=0;
for(let s=1;s<=N;s++){const p=await br.newPage();await p.goto(`http://127.0.0.1:${a.address().port}/g?s=${s}&l=0${s%4?'':'&q=1'}`);for(let i=0;i<40&&!(await p.evaluate('document.documentElement.dataset.ok'));i++)await new Promise(r=>setTimeout(r,50));
 const v=await p.evaluate(`(()=>{const id=e=>e.ownerDocument.URL.replace(/:\\d+/,'').replace(/%3A\\d+/,'')+'|'+(e.dataset?.n??e.localName);const o={};for(const s of ${JSON.stringify(SEL)}){try{const r=huaibao.dom.queryAll(s);o[s]=[r.map(id),new Set(r).size===r.length,r.filter(e=>{let E;try{E=e.ownerDocument.defaultView.Element}catch{return false}return!(e instanceof E)}).map(id),[...document.querySelectorAll(s)].map(id),document.querySelector(s)&&id(document.querySelector(s))]}catch(e){o[s]=String(e)}}return o})()`);hits+=Object.values(v).reduce((n,r)=>n+(r[0]?.length||0),0);res.push(v);await p.close()}
fs.writeFileSync(out,JSON.stringify(res));console.log(N+' 个页面，'+SEL.length+' 种选择器，共命中 '+hits);await br.close();process.exit()})();
