// trustedTypes.createPolicy('default') 与 eval：页面策略 × default 写法 × 执行方式 × 载体，连同报错文字
const http=require('http');const [,,eng,bin]=process.argv;const L=require('../../../../scripts/chrome-diff/launch.cjs');
const TT="require-trusted-types-for 'script'";
const CSP={'无':'','TT':TT,'TT+禁止建策略':TT+"; trusted-types 'none'",'TT+只许default':TT+"; trusted-types default",'TT+只许别名':TT+"; trusted-types abc",'只限名单无TT':"trusted-types abc",'禁eval':"script-src 'unsafe-inline'",'TT+禁eval':TT+"; script-src 'unsafe-inline'",'TT+许eval':TT+"; script-src 'unsafe-inline' 'unsafe-eval'",'TT+tt-eval':TT+"; script-src 'unsafe-inline' 'trusted-types-eval'",'仅tt-eval':"script-src 'unsafe-inline' 'trusted-types-eval'",'仅报告TT':'R:'+TT,
 '先TT后禁':[TT,"script-src 'unsafe-inline'"],'先禁后TT':["script-src 'unsafe-inline'",TT],'TT+报告禁':[TT,"R:script-src 'unsafe-inline'"],'仅报告禁eval':"R:script-src 'unsafe-inline'",'报告TT+禁':['R:'+TT,"script-src 'unsafe-inline'"],'default-src禁+TT':["default-src 'self' 'unsafe-inline'",TT]};
function body(){
 const T=f=>{try{const v=f();return 'ok '+typeof v+' '+String(v).replace(/\s+/g,' ').slice(0,60)}catch(e){return (e&&e.name)+': '+(e&&e.message)}};
 const P={'不建':null,'原样':{createScript:s=>s},'改写':{createScript:s=>'"改写"'},'返回null':{createScript:()=>null},'返回undefined':{createScript:()=>undefined},'返回空串':{createScript:()=>''},'返回数字':{createScript:()=>7},'抛错':{createScript:()=>{throw new RangeError('自抛')}},'无createScript':{createHTML:s=>s},'空对象':{},'只有createScript':{createScript:s=>s},'记录参数':{createScript:(...a)=>{self.ARGS=JSON.stringify(a);return a[0]}}};
 const R={};const k=self.PK;const ev=[];self.document&&document.addEventListener('securitypolicyviolation',e=>ev.push(e.violatedDirective+'/'+e.disposition+'/'+e.blockedURI+'/'+e.sample));
 if(P[k])R.建=T(()=>trustedTypes.createPolicy('default',P[k])&&trustedTypes.defaultPolicy.name);
 R.再建=k==='原样'?T(()=>trustedTypes.createPolicy('default',P[k])):'';
 R['eval']=T(()=>eval('1+1'));R.间接=T(()=>(0,eval)('1+1'));R['eval语法错']=T(()=>eval('1+'));R['eval非串']=T(()=>eval(5));R['eval对象']=T(()=>eval({toString(){return '1'}}));
 R.Function=T(()=>Function('return 3')());R.newFunction=T(()=>new Function('a','b','return a+b')(1,2));R['Async']=T(()=>(async()=>{}).constructor('return 1'));R['Gen']=T(()=>(function*(){}).constructor('yield 1'));
 let p2;R.别的策略=T(()=>{p2=trustedTypes.createPolicy('abc',{createScript:s=>s});return p2.name});if(p2){R['eval可信']=T(()=>eval(p2.createScript('2+2')));R['间接可信']=T(()=>(0,eval)(p2.createScript('2+2')));R['Function可信']=T(()=>Function(p2.createScript('return 4'))());R['Function混']=T(()=>Function('a',p2.createScript('return 4'))())}
 if(self.document){R.innerHTML=T(()=>{document.createElement('div').innerHTML='<b>'});R.src=T(()=>{document.createElement('script').src='x'});R.text=T(()=>{document.createElement('script').text='1'});R.onclick=T(()=>document.createElement('p').setAttribute('onclick','1'));R.write=T(()=>document.createRange().createContextualFragment('<b>')&&1)}
 R.空定时=T(()=>setTimeout('',0)>0);R.定时=T(()=>setTimeout('self.TM=1',0)>0);R.局部=T(()=>{const x=9;return eval('x')});R.参数=self.ARGS||'';R.后=T(()=>trustedTypes.defaultPolicy&&trustedTypes.defaultPolicy.name);
 return new Promise(r=>setTimeout(()=>{R.定时结果=String(self.TM);R.事件=ev.join(' ; ');r(R)},25));
}
const PK=['不建','原样','改写','返回null','返回undefined','返回空串','返回数字','抛错','无createScript','空对象','只有createScript','记录参数'];
const S=process.argv[5]?+process.argv[5]:-1;
(async()=>{const b=await L.launch(eng,bin);let done;const inl=k=>`self.PK=${JSON.stringify(k)};(${body})()`;
const esc=s=>s.replace(/</g,'\\u003c');
const s=http.createServer((q,r)=>{const u=new URL(q.url,'http://x');if(u.pathname==='/done'){let t='';q.on('data',c=>t+=c).on('end',()=>{r.end();done(JSON.parse(t))});return}
 const c=[CSP[u.searchParams.get('c')]||[]].flat().filter(Boolean),E=c.filter(x=>!x.startsWith('R:')),W=c.filter(x=>x.startsWith('R:')).map(x=>x.slice(2));if(E.length)r.setHeader('content-security-policy',E);if(W.length)r.setHeader('content-security-policy-report-only',W);
 if(u.pathname==='/w.js'){r.setHeader('content-type','text/javascript;charset=utf-8');return r.end(inl(u.searchParams.get('k'))+'.then(r=>postMessage(r),e=>postMessage({错:String(e)}))')}
 r.setHeader('content-type','text/html;charset=utf-8');if(u.pathname==='/f')return r.end(`<!doctype html><script>${inl(u.searchParams.get('k'))}.then(r=>parent.postMessage(r,'*'),e=>parent.postMessage({错:String(e)},'*'))</script>`);
 if(u.pathname!=='/p')return r.end('');
 const at=k=>`<script>${inl(k)}.then(r=>parent.SD[${JSON.stringify(k)}]=r,e=>parent.SD[${JSON.stringify(k)}]={错:String(e)})</script>`.replace(/&/g,'&amp;').replace(/"/g,'&quot;');
 r.end(`<!doctype html><meta charset=utf-8><body><script>self.SD={}</script>${['不建','原样','改写','返回null','抛错','无createScript'].map(k=>`<iframe srcdoc="${at(k)}"></iframe>`).join('')}<script>onload=async()=>{const C=${JSON.stringify(u.searchParams.get('c'))},o={};const pol={createHTML:s=>s,createScriptURL:s=>s};const one=(k,mk)=>new Promise(r=>{const t=setTimeout(r,2500,{超时:1});const f=document.createElement('iframe');onmessage=e=>{clearTimeout(t);f.remove();r(e.data)};mk(f);document.body.append(f)});
 for(const k of ${JSON.stringify(PK)}){o['同源|'+k]=await one(k,f=>f.src='/f?c='+encodeURIComponent(C)+'&k='+encodeURIComponent(k))}
 for(const k of ['不建','原样','返回null','抛错']){const d=document.createElement('iframe');document.body.append(d);d.contentWindow.PK=k;const s=d.contentDocument.createElement('script');const src='('+${esc(JSON.stringify(`${body}`))}+')().then(r=>parent.postMessage(r,"*"),e=>parent.postMessage({错:String(e)},"*"))';o['空白写入|'+k]=await new Promise(r=>{const t=setTimeout(r,300,{超时:1});onmessage=e=>{clearTimeout(t);r(e.data)};try{s.append(src);d.contentDocument.body.append(s)}catch(e){clearTimeout(t);r({写入:e.message})}});d.remove();
 o['worker|'+k]=await new Promise(r=>{const t=setTimeout(r,2500,{超时:1});let w;try{w=new Worker('/w.js?c='+encodeURIComponent(C)+'&k='+encodeURIComponent(k));w.onmessage=e=>{clearTimeout(t);w.terminate();r(e.data)};w.onerror=e=>{clearTimeout(t);r({错:e.message})}}catch(e){clearTimeout(t);r({建:e.message})}})}
 for(const k in SD)o['srcdoc|'+k]=SD[k];fetch('/done',{method:'POST',body:JSON.stringify(o)})}</script>`)});
await new Promise(r=>s.listen(0,'127.0.0.1',r));const out={};let n=-1;for(const c in CSP){if(S>=0&&++n%2!==S)continue;const e=new Promise(r=>done=r);await b.open('http://127.0.0.1:'+s.address().port+'/p?c='+encodeURIComponent(c)).catch(()=>{});out[c]=await Promise.race([e,new Promise(r=>setTimeout(r,30000,{超时:{}}))])}
require('fs').writeFileSync(process.argv[4],JSON.stringify(out,null,1));await b.close();process.exit()})()
