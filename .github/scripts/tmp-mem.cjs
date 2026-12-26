// 用法：node mem.cjs <SDK目录>；测空闲与 20 页各持有 JS 对象时的常驻内存、脚本用时
const path=require('path'),http=require('http');const S=require(path.resolve(process.argv[2]));const rss=()=>Math.round(process.memoryUsage().rss/1048576);
(async()=>{const s=http.createServer((q,r)=>{r.setHeader('content-type','text/html');r.end('<body>'+'<div class=a><p>x</p></div>'.repeat(500))}).listen(0,'127.0.0.1');await new Promise(r=>s.once('listening',r));
const b=await S.createBrowser(),o=new Proxy({},{set(t,k,v){t[k]=v;require('fs').writeSync(1,'STEP '+k+'='+v+'\n');return true}});o.start=rss();const ps=[];let t=performance.now();for(let i=0;i<20;i++){const p=await b.newPage();await p.goto(`http://127.0.0.1:${s.address().port}/`);ps.push(p)}o.open20ms=Math.round(performance.now()-t);await new Promise(r=>setTimeout(r,1500));o.pages20=rss();
for(const p of ps)await p.evaluate('self.keep=Array.from({length:1e5},(_, i)=>({a:i,b:{c:i},d:[i,i+1]}));0');await new Promise(r=>setTimeout(r,1500));o.pages20objs=rss();
t=performance.now();await ps[0].evaluate('let m={},n=0;for(let i=0;i<3e6;i++){const k=i%5000;m[k]=(m[k]||0)+i;n+=m[k]%7}n');o.cpuMs=Math.round(performance.now()-t);
for(const p of ps)await p.close();await new Promise(r=>setTimeout(r,2000));o.closed=rss();console.log('MEM '+JSON.stringify(o));await b.close();s.close()})().catch(e=>{console.error(e);process.exit(1)})
