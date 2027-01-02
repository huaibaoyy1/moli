// node run.cjs <sdk> <输出> [目录过滤正则] [进程数]：父进程派活，子进程崩溃或卡死只记该用例
const fs=require('fs'),{spawn}=require('child_process');const [,,sdk,out,re='.',N=4]=process.argv;const CAP=+process.env.CAP||13000;
const D=/^\/(html\/browsers\/sandboxing|html\/semantics\/embedded-content\/the-iframe-element|permissions-policy|x-frame-options|content-security-policy\/(sandbox|inheritance|frame-ancestors)|trusted-types)\//;const sum=require('./sum.json');
const list=process.env.LIST?JSON.parse(fs.readFileSync(process.env.LIST)):Object.keys(sum).filter(k=>D.test(k)&&new RegExp(re).test(k)&&/[OTEC]/.test(sum[k].s));const q=[...list],res={};
const url=k=>(/\.https\.|\.h2\.|\.serviceworker/.test(k)?'https://web-platform.test:28443':'http://web-platform.test:28000')+k;
function w(){let cur=null,tm,buf='';const c=spawn(process.execPath,['worker.cjs'],{env:{...process.env,SDK:sdk,CAP,SSL_CERT_FILE:__dirname+'/src/tools/certs/cacert.pem'},stdio:['pipe','pipe','pipe']});let er='';c.stderr.on('data',d=>er=(er+d).slice(-600));
c.stdout.on('data',d=>{buf+=d;let i;while((i=buf.indexOf('\n'))>=0){const l=buf.slice(0,i);buf=buf.slice(i+1);if(!l.startsWith('@@'))continue;if(l==='@@next'){clearTimeout(tm);cur=q.shift();if(!cur){c.stdin.end();c.kill();return}c.stdin.write(url(cur)+'\n');const k=cur;tm=setTimeout(()=>{if(!res[k])res[k]={hang:1};c.kill('SIGKILL')},CAP+5000)}else{const o=JSON.parse(l.slice(2));res[cur]=o}}});
c.on('exit',(code,sig)=>{clearTimeout(tm);if(cur&&!res[cur])res[cur]={crash:sig||code,er};if(q.length)w();else if(!--live)fs.writeFileSync(out,JSON.stringify(res)),console.log('完成',Object.keys(res).length,'/',list.length)})}
let live=+N;for(let i=0;i<N;i++)w();
