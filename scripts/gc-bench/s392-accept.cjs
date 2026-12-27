// 用法：node s392-accept.cjs <SDK目录>；S392 各项修复的黑盒验收，任一不符时退出码为 1
const http=require('http');const S=require(process.argv[2]);const reqs={};
(async()=>{const srv=http.createServer((q,r)=>{const [p,qs]=q.url.split('?');(reqs[p]=reqs[p]||[]).push(q.headers);
 const html=(b,h={})=>{r.setHeader('content-type','text/html');for(const k in h)r.setHeader(k,h[k]);r.end(b)};
 if(p==='/csp')return html('<body>',{'content-security-policy':decodeURIComponent(qs||'')});
 if(p==='/ro')return html('<body>',{'content-security-policy-report-only':"worker-src 'none'"});
 if(p==='/w.js'){r.setHeader('content-type','text/javascript');return r.end('postMessage(1)')}
 if(p==='/slow')return setTimeout(()=>html('<title>slow</title>'),700);
 if(p==='/204'){r.statusCode=204;return r.end()}
 if(p==='/css/a.css'){r.setHeader('content-type','text/css');return r.end('@import "sub/b.css";@font-face{font-family:Z;src:url(/z.woff2)} body{font-family:Z,Y}')}
 if(p==='/css/sub/b.css'){r.setHeader('content-type','text/css');return r.end('@font-face{font-family:Y;src:url(/y.woff2)}')}
 if(/woff2|mp4|mp3/.test(p)){r.statusCode=404;return r.end()}
 html('<title>t</title><body><p id=a>x</p><iframe srcdoc="<b>1</b>"></iframe>')}).listen(0,'127.0.0.1');
await new Promise(r=>srv.once('listening',r));const u='http://localhost:'+srv.address().port;const b=await S.createBrowser();let bad=0;
const ck=(k,got,want)=>{const ok=JSON.stringify(got)===JSON.stringify(want);if(!ok)bad++;console.log(ok?'通过':'失败',k,ok?'':JSON.stringify(got)+' 期望 '+JSON.stringify(want))};
const W=`new Promise(r=>{const v=[];addEventListener('securitypolicyviolation',e=>v.push(e.effectiveDirective+'/'+e.disposition));let s='构造成功';try{const w=new Worker('/w.js');w.onmessage=()=>setTimeout(()=>r(['运行',v.join()]),50);w.onerror=e=>setTimeout(()=>r(['error',v.join()]),50)}catch(e){r(['抛错 '+e.name])}setTimeout(()=>r(['无结果',v.join()]),3000)})`;
for(const [n,path,want] of [['worker-src none','/csp?'+encodeURIComponent("worker-src 'none'"),['error','worker-src/enforce']],['worker-src self','/csp?'+encodeURIComponent("worker-src 'self'"),['运行','']],['script-src 回退 none','/csp?'+encodeURIComponent("script-src 'none'"),['error','worker-src/enforce']],['strict-dynamic','/csp?'+encodeURIComponent("script-src 'nonce-x' 'strict-dynamic'"),['运行','']],['default-src self','/csp?'+encodeURIComponent("default-src 'self'"),['运行','']],['仅报告','/ro',['运行','worker-src/report']],['无策略','/',['运行','']]]){const p=await b.newPage();try{await p.goto(u+path);ck('CSP '+n,await p.evaluate(W),want)}catch(e){bad++;console.log('失败 CSP',n,e.message)}await p.close()}
const p=await b.newPage();await p.goto(u+'/');
ck('document.all 实时与身份',await p.evaluate(`(()=>{const a=document.all,n=a.length,d=document.createElement('i');d.id='zz';document.body.append(d);const r=[a===document.all,a.length-n,a.zz===d,a('zz')===d,a.namedItem('zz')===d,a[a.length-1]===d,typeof a,a==null];d.remove();r.push(a.length-n,a.zz===undefined,document.implementation.createHTMLDocument('').all===a);return r})()`),[true,1,true,true,true,true,'undefined',true,0,true,false]);
ck('atob',await p.evaluate(`['YQ==','YQ','Y Q = =','YQ=','YQ===','Y','YWI=','YWJj='].map(s=>{try{return atob(s)}catch(e){return e.name}})`),['a','a','a','InvalidCharacterError','InvalidCharacterError','InvalidCharacterError','ab','InvalidCharacterError']);
ck('supportedEntryTypes',await p.evaluate(`(()=>{const a=PerformanceObserver.supportedEntryTypes;return [Array.isArray(a),Object.isFrozen(a),a===PerformanceObserver.supportedEntryTypes,a.includes('navigation')]})()`),[true,true,true,true]);
await p.evaluate(`new Promise(r=>{for(const [t,s] of [['video','/v.mp4'],['audio','/s.mp3']]){const v=document.createElement(t);v.src=s;document.body.append(v)}const l=document.createElement('link');l.rel='stylesheet';l.href='/css/a.css';document.head.append(l);setTimeout(r,1500)})`);
for(const m of ['/v.mp4','/s.mp3'])ck('媒体请求 '+m,[reqs[m]?.[0].range,reqs[m]?.[0]['accept-encoding']],['bytes=0-','identity']);
ck('字体 Referer',['/z.woff2','/y.woff2'].map(f=>(reqs[f]?.[0]?.referer||'无').replace(u,'')),['/css/a.css','/css/sub/b.css']);
const n0=await p.evaluate('history.length');
ck('赋值后仍是旧地址',await p.evaluate(`new Promise(r=>setTimeout(()=>{location.href='/slow';const x=location.pathname;history.pushState(null,'','/added');r([x,location.pathname,document.URL.endsWith('/added')])},20))`),['/','/added',true]);
for(let i=0;i<30&&await p.evaluate('document.title').catch(()=>'')!=='slow';i++)await new Promise(r=>setTimeout(r,100));
ck('提交后地址与历史',[await p.evaluate('location.pathname'),await p.evaluate('history.length')-n0],['/slow',2]);
await p.evaluate(`setTimeout(()=>{location.href='/204'},0);0`);await new Promise(r=>setTimeout(r,600));ck('204 不改地址',await p.evaluate('location.pathname'),'/slow');
await b.close();srv.close();console.log(bad?'未通过 '+bad:'全部通过');process.exit(bad?1:0)})().catch(e=>{console.error(e);process.exit(2)});
