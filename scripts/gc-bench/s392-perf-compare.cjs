// 用法：node s392-perf-compare.cjs <SDK目录>；单进程测一轮并输出 JSON，新旧包应交替多轮取中位数
const path=require('path'),http=require('http');const S=require(path.resolve(process.argv[2]));const now=()=>performance.now();const med=a=>a.sort((x,y)=>x-y)[a.length>>1];const rss=()=>process.memoryUsage().rss/1048576;
const PAGE='<!doctype html><title>t</title><style>'+Array.from({length:30},(_,i)=>`.c${i}{color:rgb(${i},0,0)}`).join('')+'</style><body>'+Array.from({length:2000},(_,i)=>`<div class=c${i%30} id=d${i}><a name=n${i%50}>x</a></div>`).join('');
(async()=>{const srv=http.createServer((q,r)=>{if(q.url==='/w.js'){r.setHeader('content-type','text/javascript');return r.end('postMessage(1)')}r.setHeader('content-type','text/html');r.end(q.url==='/s'?'<title>s</title><body>x':PAGE)}).listen(0,'127.0.0.1');await new Promise(r=>srv.once('listening',r));const u='http://localhost:'+srv.address().port;
const o={};let t=now();const b=await S.createBrowser();const p0=await b.newPage();await p0.goto(u+'/s');o['首次启动到打开网页']=now()-t;
let a=[],g=[],c=[];for(let i=0;i<25;i++){t=now();const p=await b.newPage();a.push(now()-t);t=now();await p.goto(u+'/s');g.push(now()-t);t=now();await p.close();c.push(now()-t)}o['新建页面']=med(a);o['打开小网页']=med(g);o['关闭页面']=med(c);
const p=await b.newPage();a=[];for(let i=0;i<12;i++){t=now();await p.goto(u+'/?'+i);a.push(now()-t)}o['打开 4000 节点网页']=med(a);
a=[];for(let i=0;i<400;i++){t=now();await p.evaluate('1');a.push(now()-t)}o['evaluate 往返']=med(a);
t=now();await p.evaluate('let m={},n=0;for(let i=0;i<3e6;i++){const k=i%5000;m[k]=(m[k]||0)+i;n+=m[k]%7}n');o['纯 JS 运算']=now()-t;
// 每项至少跑 150ms，返回单次微秒
const us=(body,setup='')=>p.evaluate(`(()=>{${setup};let n=0,x;const s=performance.now();let e;do{for(let i=0;i<4;i++){${body};n++}e=performance.now()-s}while(e<150);return e*1000/n})()`);
o['读 document.all.length']=await us('x=document.all.length');
o['改 DOM 后读 document.all.length']=await us('d.id="q"+n;q.append(d);x=document.all.length;d.remove()','const d=document.createElement("i"),q=document.body');
o['document.all 按 id 取']=await us('x=document.all["d1500"]');
o['supportedEntryTypes']=await us('x=PerformanceObserver.supportedEntryTypes');
o['atob']=await us('x=atob("aGVsbG8gd29ybGQ=")');
o['读 location.href']=await us('x=location.href');
o['getElementsByTagName 遍历']=await us('const l=document.getElementsByTagName("a");x=0;for(let k=0;k<200;k++)x+=l[k].name.length');
a=await p.evaluate(`(async()=>{const a=[];for(let i=0;i<20;i++){const s=performance.now();const w=new Worker('/w.js');await new Promise(r=>w.onmessage=r);a.push(performance.now()-s);w.terminate()}return a})()`);o['启动 Worker']=med(a);
await p.close();const ps=[];for(let i=0;i<20;i++){const q=await b.newPage();await q.goto(u+'/');ps.push(q)}await new Promise(r=>setTimeout(r,1200));o['20 个网页常驻内存 MB']=rss();for(const q of ps)await q.close();
console.log(JSON.stringify(o));process.exit(0)})().catch(e=>{console.error(e);process.exit(1)});
