// 子进程：逐个跑用例。stdin 每行一个地址，stdout 每行一个结果
const {createBrowser}=require(process.env.SDK);const W=ms=>new Promise(r=>setTimeout(r,ms));const CAP=+process.env.CAP||13000;
(async()=>{let b=await createBrowser();const out=o=>process.stdout.write('@@'+JSON.stringify(o)+'\n');
require('readline').createInterface({input:process.stdin}).on('line',async u=>{const t0=Date.now();let p,r=null,err='';try{p=await b.newPage({proxy:'http://127.0.0.1:28080'});p.goto(u).catch(e=>{err=String(e.message).slice(0,200)});while(Date.now()-t0<CAP){await W(60);let v=null;try{v=await p.evaluate('self.__wpt||null')}catch{}if(v){r=JSON.parse(v);break}}}catch(e){err=String(e.message).slice(0,200)}
out({u,ms:Date.now()-t0,r,err});try{await Promise.race([p&&p.close(),W(1500)])}catch{}process.stdout.write('@@next\n')});process.stdout.write('@@next\n')})();
