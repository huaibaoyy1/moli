import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {createHash} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {readFile,writeFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
const root=fileURLToPath(new URL('../../../',import.meta.url)),exe=resolve(process.env.MOLI_EXE??resolve(root,'target/quick-dev/moli.exe'));
const probe=new URL('./probe.js',import.meta.url),source=await readFile(probe,'utf8');
const output=process.argv.indexOf('--output');if(output>=0)assert(process.argv[output+1],'--output需要路径');
const server=createServer((_request,response)=>{response.setHeader('content-type','text/html;charset=utf-8');response.end('<!doctype html><title>Shift fixture</title><body></body>');});
await new Promise((done,fail)=>{server.once('error',fail);server.listen(0,'127.0.0.1',done);});
try{
    const args=['fetch',`http://127.0.0.1:${server.address().port}/`,'--http-no-proxy','*','--layout','--wait','load','--timeout','40000','--eval-file',fileURLToPath(probe)];
    const result=await new Promise(done=>{const child=execFile(exe,args,{cwd:root,windowsHide:true,timeout:50000,maxBuffer:4*1024*1024},(error,stdout,stderr)=>done({exit:child.exitCode,error:error?.message,stdout,stderr}));});
    const hash=createHash('sha256');for await(const chunk of createReadStream(exe))hash.update(chunk);
    let value;try{value=JSON.parse(result.stdout);}catch{}
    const report={collectedAt:new Date().toISOString(),node:process.version,exe,exeHash:hash.digest('hex'),sourceHash:createHash('sha256').update(source).digest('hex'),args,...result,value};
    if(output>=0)await writeFile(resolve(process.argv[output+1]),JSON.stringify(report)+'\n');
    assert.equal(result.exit,0,result.error??result.stderr);assert(value,'页面没有返回报告');
    for(const row of value.rows??[])console.log(`${row.passed?'PASS':'FAIL'} ${row.name}${row.error?' '+row.error:''}`);
    assert(value.passed,JSON.stringify(value.rows.filter(row=>!row.passed)));console.log(JSON.stringify({passed:true,cases:value.cases,exeHash:report.exeHash}));
}finally{server.closeAllConnections();await new Promise(done=>server.close(done));}
