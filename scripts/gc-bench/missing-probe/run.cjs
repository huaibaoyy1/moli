const http=require('http'),fs=require('fs'),{spawn}=require('child_process'),{join}=require('path');const [eng,bin,outf]=process.argv.slice(2);
const png=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGD4DwABBAEAX+XDSwAAAABJRU5ErkJggg==','base64');
const child=`<!doctype html><body><script>const E=f=>{try{const v=f();return v===undefined?'undefined':v===null?'null':typeof v==='object'||typeof v==='function'?Object.prototype.toString.call(v):v}catch(e){return e.name+': '+e.message}};
const x={G0:E(()=>window.frameElement),U3:['eval','Function','Image','CSS','chrome'].map(k=>k+'='+E(()=>parent[k])),U4:E(()=>{const c=parent[0];return c===window?'返回子帧window':c})};
{const o=[];for(const s of ['',' srcdoc="x"']){const d=document.createElement('div');d.innerHTML='<iframe'+s+'></iframe>';document.body.append(d);const w=d.firstChild.contentWindow;o.push(E(()=>[w.origin===origin,typeof w.navigator,typeof w.screen,typeof w.CSS,typeof w.chrome].join()))}x.E23跨域内=o}
x.U5=E(()=>{parent.location.hash;});parent.postMessage({x},'*')</script>`;
let stop;const s=http.createServer((q,r)=>{const u=q.url;r.setHeader('content-type',u==='/tests.js'?'text/javascript':u==='/p.png'?'image/png':'text/html; charset=utf-8');
if(u==='/report'){let b='';q.on('data',d=>b+=d).on('end',async()=>{fs.writeFileSync(outf,b);r.end();await stop();process.exit(0)});return}
if(u.startsWith('/slow'))return setTimeout(()=>r.end('ok'),60);if(u==='/tests.js')return r.end(fs.readFileSync(process.env.T||join(__dirname,'tests.js')));if(u==='/p.png')return r.end(png);if(u==='/child')return r.end(child);
r.end('<!doctype html><html lang="fr"><body><p>x</p><script src=/tests.js></script></body></html>')});
s.listen(0,'127.0.0.1',async()=>{const url='http://localhost:'+s.address().port+'/';if(eng==='moli'){const b=await require(bin).createBrowser();stop=()=>b.close();const p=await b.newPage(process.env.OPTF?JSON.parse(fs.readFileSync(process.env.OPTF)):process.env.OPT?JSON.parse(process.env.OPT):undefined);await p.goto(url).catch(e=>console.log('goto',e.message))}
else{const d=fs.mkdtempSync(join(__dirname,'prof-'));const c=spawn(bin,['--no-sandbox','--no-first-run','--disable-field-trial-config','--enable-unsafe-swiftshader','--window-size=1280,900','--user-data-dir='+d,url],{stdio:'ignore'});stop=async()=>{c.kill();await new Promise(r=>setTimeout(r,700));fs.rmSync(d,{recursive:true,force:true})}}});
setTimeout(async()=>{console.log('总超时');await stop?.();process.exit(2)},50000);
