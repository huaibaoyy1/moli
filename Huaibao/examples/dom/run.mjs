import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {createHash} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {readFile,writeFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const root=fileURLToPath(new URL('../../../',import.meta.url));
const exe=resolve(process.env.MOLI_EXE??resolve(root,'target/quick-dev/moli.exe'));
const probe=new URL('./probe.js',import.meta.url);
const source=await readFile(probe,'utf8');
const outputIndex=process.argv.indexOf('--output');
if(outputIndex>=0)assert(process.argv[outputIndex+1],'--output需要JSON路径');
const servers=[];let crossOrigin;
/** 提供独占fixture；request/response为HTTP对象，无返回值，传输错误由运行器处理；只在本地给当前探针提供子frame源码。 */
function fixture(request,response){
    const url=new URL(request.url,'http://fixture');
    response.setHeader('content-type','text/html;charset=utf-8');
    if(url.pathname==='/child'){
        const name=url.searchParams.get('case');
        response.end(`<!doctype html><body><button id="${name}-light" data-deep="yes">light</button><div id="${name}-host"></div><script>const root=document.getElementById(${JSON.stringify(name+'-host')}).attachShadow({mode:'closed'});const button=document.createElement('button');button.id=${JSON.stringify(name+'-shadow')};button.setAttribute('data-deep','yes');button.textContent='shadow';root.appendChild(button);</script>`);
    }else if(url.pathname==='/outer')response.end('<!doctype html><body><iframe src="/child?case=nested-frame"></iframe>');
    else response.end(`<!doctype html><title>Deep DOM fixture</title><body><script>globalThis.deepDomCrossOrigin=${JSON.stringify(crossOrigin)};</script>`);
}

try{
    for(let index=0;index<2;index++){const server=createServer(fixture);servers.push(server);await new Promise((done,fail)=>{server.once('error',fail);server.listen(0,'127.0.0.1',done);});}
    const origins=servers.map(server=>`http://127.0.0.1:${server.address().port}`);crossOrigin=origins[1];
    const args=['fetch',origins[0]+'/', '--http-no-proxy','*','--wait','load','--timeout','20000','--eval-file',fileURLToPath(probe)];
    const result=await new Promise(done=>{const child=execFile(exe,args,{cwd:root,windowsHide:true,timeout:30000},(error,stdout,stderr)=>done({exit:child.exitCode,error:error?.message,stdout,stderr}));});
    const hash=createHash('sha256');for await(const chunk of createReadStream(exe))hash.update(chunk);
    let value;try{value=JSON.parse(result.stdout);}catch{}
    const report={collectedAt:new Date().toISOString(),node:process.version,exe,exeHash:hash.digest('hex'),sourceHash:createHash('sha256').update(source).digest('hex'),args,...result,value};
    if(outputIndex>=0)await writeFile(resolve(process.argv[outputIndex+1]),JSON.stringify(report,null,2));
    assert.equal(result.exit,0,result.error??result.stderr);assert(value,'页面未返回JSON报告');
    for(const row of value.rows??[])console.log(`${row.passed?'PASS':'FAIL'} ${row.name}${row.error?' '+row.error:''}`);
    assert.equal(value.passed,true,JSON.stringify(value.rows?.filter(row=>!row.passed)));
    console.log(JSON.stringify({passed:true,cases:value.cases,exeHash:report.exeHash}));
}finally{for(const server of servers){server.closeAllConnections();if(server.listening)await new Promise(done=>server.close(done));}}
