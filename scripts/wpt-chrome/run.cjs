// 改了哪个功能，就跑那个功能的 WPT，和 Chrome 比；只统计 Chrome 通过的子项。不做全量跑。
// node run.cjs <SDK目录> <工作目录> --only <用例地址正则> [--base 改前结果.json] [--out 结果.json] [--jobs 3]
//   先用改前的包跑一次存 --out，改完用新包加 --base 再跑，有退步时退出码为 1。
//   --list 只列出命中的用例，用来确认范围没漏。首次运行会在工作目录下载 WPT（约 1.5 GB）。
const fs=require('fs'),path=require('path'),{spawn,execFileSync}=require('child_process');
const A=process.argv.slice(2),opt=n=>{const i=A.indexOf('--'+n);return i<0?null:A[i+1]},S=require('./scope.json');
const base=opt('base')?JSON.parse(fs.readFileSync(opt('base'))).now:{};
const B=`https://storage.googleapis.com/wptd/${S.wpt}/${S.chrome}`;
const get=async u=>{for(let i=0;;i++)try{const r=await fetch(u,{signal:AbortSignal.timeout(20000)});if(!r.ok)throw Error(r.status);return await r.json()}catch(e){if(i>3)throw e;await new Promise(r=>setTimeout(r,500*(i+1)))}};

/** 下载固定版本的 WPT；已有则只核对版本。 */
function prepare(src){
  const git=(...a)=>execFileSync('git',['-C',src,...a],{stdio:['ignore','pipe','inherit']}).toString().trim();
  if(!fs.existsSync(path.join(src,'.git'))){fs.mkdirSync(src,{recursive:true});git('init','-q');git('remote','add','origin','https://github.com/web-platform-tests/wpt.git')}
  let head='';try{head=git('rev-parse','HEAD')}catch{}
  if(head!==S.wpt){git('fetch','-q','--depth','1','origin',S.wpt);git('checkout','-q','-f','FETCH_HEAD')}
  // 精简检出会缺文件，用例取不到就失败，容易误当成 Moli 的问题。
  try{if(git('config','--get','core.sparseCheckout')==='true')console.log('注意：本地 WPT 是精简检出，只有这些目录：'+git('sparse-checkout','list').split('\n').join(' '))}catch{}
  fs.copyFileSync(path.join(__dirname,'report.js'),path.join(src,'resources/testharnessreport.js'));
}
/** 从 Chrome 结果汇总得到用例清单，按 scope.json 分出要测与不测的。 */
async function scope(only){
  const sf=path.join(path.resolve(A[1]),'sum.json');if(!fs.existsSync(sf)){fs.mkdirSync(path.dirname(sf),{recursive:true});fs.writeFileSync(sf,JSON.stringify(await get(B+'-summary_v2.json.gz')))}
  const sum=JSON.parse(fs.readFileSync(sf)),keep=new RegExp(S.keep),ex=S.exclude.map(([r,w])=>[new RegExp(r),w]),list=[],out={};
  for(const k of Object.keys(sum).sort()){if(!/[OTEC]/.test(sum[k].s)||!sum[k].c[0]||!only.test(k))continue;const e=ex.find(([r])=>r.test(k));if(e&&!(keep.test(k)&&!/^\/third_party|\.h2\./.test(k)))out[e[1]]=(out[e[1]]||0)+1;else list.push(k)}
  return{list,out};
}
function servers(W,src){
  const log=path.join(W,'serve.log'),fd=fs.openSync(log,'w'),o={detached:true,stdio:['ignore',fd,fd]},cfg=path.join(W,'cfg.json');
  fs.writeFileSync(cfg,JSON.stringify({server_host:'127.0.0.1',bind_address:true,check_subdomains:false,ports:{http:[28000,28001],'http-local':[28002],'http-public':[28003],https:[28443,28444],'https-local':[28445],'https-public':[28446],ws:[28447],wss:[28448],h2:[28449]}}));
  const p=[spawn('python3',['wpt','serve','--config',cfg,'--no-h2'],{...o,cwd:src}),spawn(process.execPath,[path.join(__dirname,'proxy.cjs')],o)];
  const stop=()=>{for(const x of p)try{process.kill(-x.pid,'SIGTERM')}catch{}};
  for(const g of['SIGINT','SIGTERM'])process.once(g,()=>{stop();process.exit(130)});
  const up=port=>new Promise(r=>{const c=require('net').connect(port,'127.0.0.1',()=>{c.destroy();r(true)}).on('error',()=>r(false))});
  return{stop,ready:async()=>{for(let i=0;i<80;i++){if((await Promise.all([28000,28001,28443,28444,28080].map(up))).every(Boolean))return;await new Promise(r=>setTimeout(r,500))}throw Error('WPT 服务器没有启动，见 '+log)}};
}
/** 每个子进程逐个跑用例；崩溃或卡死只记当前用例，不影响其余。 */
function run(list,cap,n,sdk,src){return new Promise(done=>{const q=[...list],res={};let live=Math.min(n,q.length),cnt=0;if(!live)return done(res);
  const url=k=>(/\.https\.|\.serviceworker/.test(k)?'https://web-platform.test:28443':'http://web-platform.test:28000')+k;
  const w=()=>{let cur=null,tm,buf='';const c=spawn(process.execPath,[path.join(__dirname,'worker.cjs')],{env:{...process.env,SDK:sdk,CAP:cap,SSL_CERT_FILE:path.join(src,'tools/certs/cacert.pem')},stdio:['pipe','pipe','ignore']});c.stdin.on('error',()=>{});
    c.stdout.on('data',d=>{buf+=d;let i;while((i=buf.indexOf('\n'))>=0){const l=buf.slice(0,i);buf=buf.slice(i+1);if(!l.startsWith('@@'))continue;
      if(l!=='@@next'){res[cur]=JSON.parse(l.slice(2));clearTimeout(tm);if(++cnt%250===0)console.log('已跑',cnt,'/',list.length);continue}
      cur=q.shift();if(!cur)return c.kill();c.stdin.write(url(cur)+'\n');const k=cur;tm=setTimeout(()=>{res[k]??={hang:1};c.kill('SIGKILL')},cap+5000)}});
    c.on('exit',(code,sig)=>{clearTimeout(tm);if(cur&&!res[cur])res[cur]={crash:String(sig||code)};if(q.length)w();else if(!--live)done(res)})};
  for(let i=live;i>0;i--)w()})}

async function main(){
  const sdk=path.resolve(A[0]),W=path.resolve(A[1]),src=path.join(W,'src'),only=new RegExp(opt('only'));
  const{list,out}=await scope(only),L=list.filter(k=>only.test(k)),cf=path.join(W,'chrome.json'),C=fs.existsSync(cf)?JSON.parse(fs.readFileSync(cf)):{},drv=[],miss=[];
  if(A.includes('--list'))return console.log(L.join('\n')+'\n共 '+L.length+'，排除',out);prepare(src);
  const q=L.filter(k=>!C[k]);await Promise.all([...Array(24)].map(async()=>{let k;while(k=q.pop())try{const j=await get(B+encodeURI(k).replace(/\?/g,'%3F').replace(/#/g,'%23'));C[k]=(j.subtests||[]).filter(x=>x.status==='PASS').map(x=>x.name)}catch{miss.push(k)}}));fs.writeFileSync(cf,JSON.stringify(C));
  const T=L.filter(k=>{if(!C[k]?.length)return false;const s=k.replace(/[?#].*/,'').slice(1);for(const f of[s,s.replace(/\.any\..*$/,'.any.js'),s.replace(/\.html$/,'.js')]){const p=path.join(src,f);if(fs.existsSync(p)){if(/testdriver\.js|test_driver/.test(fs.readFileSync(p,'utf8'))){drv.push(k);return false}break}}return true});
  console.log('本片用例',T.length);const sv=servers(W,src),now={},jobs=+(opt('jobs')||3);
  try{await sv.ready();const bad=(k,v)=>{const m=new Map((v.r?.t||[]).map(x=>[x[0],x]));return C[k].filter(x=>m.get(x)?.[1]!==0).map(x=>[x,String(m.get(x)?.[2]??'').slice(0,200)])};
    const R=await run(T,11000,jobs,sdk,src),again=T.filter(k=>!R[k]?.r||(base[k]&&bad(k,R[k]).some(([x])=>!base[k].f.some(y=>y[0]===x))));console.log('重跑无结果或疑似退步的',again.length);
    const R2=await run(again,20000,jobs,sdk,src);for(const k in R2)if(!R[k]?.r||bad(k,R2[k]).length<bad(k,R[k]).length)R[k]=R2[k];
    for(const k of T){const v=R[k];now[k]={s:v.crash?'崩溃':v.hang?'卡死':v.r?'':'无结果',n:C[k].length,f:bad(k,v)}}
  }finally{sv.stop()}
  fs.writeFileSync(opt('out')||path.join(W,'last.json'),JSON.stringify({now,drv,miss}));process.exitCode=report(now,drv,miss,out)?1:0;
}
/** 汇总各目录通过数，和基线比出新通过与退步。返回退步数。 */
function report(now,drv,miss,out){
  const area={},worse=[];let better=0;for(const k in now){const v=now[k],a=k.split('/').slice(1,k.startsWith('/html/')?3:2).join('/'),x=area[a]??=[0,0,0,0];x[0]++;x[1]+=!v.f.length;x[2]+=v.n;x[3]+=v.n-v.f.length;
    if(base[k]){const f=v.f.map(y=>y[0]),o=base[k].f.map(y=>y[0]),w=f.filter(y=>!o.includes(y));better+=o.filter(y=>!f.includes(y)).length;if(w.length||(v.s&&!base[k].s))worse.push([k,v.s,w])}}
  const t=Object.values(area).reduce((a,b)=>a.map((x,i)=>x+b[i]),[0,0,0,0]),o=[`合计：用例全过 ${t[1]}/${t[0]}，子项 ${t[3]}/${t[2]}`,`比基线新通过子项 ${better}，退步用例 ${worse.length}`,'','| 功能 | 用例全过 | 子项 | 没过的子项 |','| --- | ---: | ---: | ---: |'];
  for(const a of Object.keys(area).sort((a,b)=>(area[b][2]-area[b][3])-(area[a][2]-area[a][3])))o.push(`| ${a} | ${area[a][1]}/${area[a][0]} | ${area[a][3]}/${area[a][2]} | ${area[a][2]-area[a][3]} |`);
  const st=s=>Object.keys(now).filter(k=>now[k].s===s);o.push('','没测的：',`- 需要浏览器驱动模拟操作：${drv.length}`,`- 没取到 Chrome 结果：${miss.length}`);for(const r in out)o.push(`- ${r}：${out[r]}`);
  for(const s of['崩溃','卡死','无结果']){const l=st(s);o.push('',`${s} ${l.length}`,...l.map(k=>'- '+k))}o.push('',...worse.map(([k,s,w])=>`- 退步 ${k} ${s} ${w.slice(0,3).join(' ; ')}`));
  console.log(o.join('\n'));return worse.length;
}
if(A.length<2||!opt('only'))console.log(fs.readFileSync(__filename,'utf8').split('\n').slice(0,4).join('\n')),process.exit(2);
main().catch(e=>{console.error(e);process.exit(3)});
