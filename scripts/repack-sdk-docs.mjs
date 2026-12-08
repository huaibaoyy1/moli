import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {createReadStream} from 'node:fs';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {resolve,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {render} from '../bindings/node/build-package.mjs';
import {packageDocs} from './package-huaibao-docs.mjs';

const root=resolve(dirname(fileURLToPath(import.meta.url)),'..');
const nativePaths=['Cargo.toml','Cargo.lock','rust-toolchain','.cargo','moli','moli-*','vendor','build-windows.bat','build-node-windows.bat','bindings/node/src','bindings/node/index.js','bindings/node/index.d.ts','bindings/node/file-checksum.js','bindings/node/package.json','bindings/node/build-windows.bat','bindings/node/build-posix.sh'];

/** 对既有原生库流式求摘要；file为文件路径，返回SHA256；IO错误拒绝，不加载二进制或把整个文件放入内存。 */
async function hash(file){const value=createHash('sha256');for await(const chunk of createReadStream(file))value.update(chunk);return value.digest('hex');}

/** 为三个已验收SDK仅补手册；无参数，返回Promise；run/源码/接口/IO错误拒绝，不编译、不执行其他架构二进制，保留库hash。 */
async function main(){
  const [id,directory]=process.argv.slice(2);assert(/^\d+$/.test(id)&&directory&&process.argv.length===4,'用法：node scripts/repack-sdk-docs.mjs <成功构建run-id> <已下载SDK目录>');
  const repository=process.env.GITHUB_REPOSITORY;assert(/^[\w.-]+\/[\w.-]+$/.test(repository??''),'缺少GITHUB_REPOSITORY');assert(process.env.GITHUB_TOKEN,'缺少只读Actions令牌');
  const response=await fetch(`https://api.github.com/repos/${repository}/actions/runs/${id}`,{headers:{Authorization:`Bearer ${process.env.GITHUB_TOKEN}`,'User-Agent':'Huaibao-docs-package'}});
  assert(response.ok,'无法读取原构建：'+response.status);const run=await response.json();assert(run.conclusion==='success'&&run.path==='.github/workflows/build-core.yml','必须使用本仓库已完整成功的原生构建');
  const source=execFileSync('git',['rev-parse','HEAD'],{cwd:root,encoding:'utf8'}).trim();
  execFileSync('git',['diff','--exit-code',run.head_sha,'--',...nativePaths],{cwd:root,stdio:'pipe'});
  const workflow='.github/workflows/build-core.yml',marker='      # 先保留编译产物';
  const beforeWorkflow=execFileSync('git',['show',`${run.head_sha}:${workflow}`],{cwd:root,encoding:'utf8'}).replace(/\r\n/g,'\n');
  const nowWorkflow=(await readFile(resolve(root,workflow),'utf8')).replace(/\r\n/g,'\n');
  assert(beforeWorkflow.includes(marker)&&nowWorkflow.includes(marker)&&beforeWorkflow.split(marker)[0]===nowWorkflow.split(marker)[0],'原生构建配置已变化，不能仅补手册');
  const expectedJs=render(await readFile(resolve(root,'bindings/node/index.js'),'utf8'),'release').replace(/\r\n/g,'\n');
  const expectedTypes=render(await readFile(resolve(root,'bindings/node/index.d.ts'),'utf8'),'release').replace(/\r\n/g,'\n');
  const packages=[['win32-x64','huaibao.dll'],['linux-x64','libhuaibao.so'],['linux-arm64','libhuaibao.so']],results=[];
  // 先确认所有平台运行文件与源码合同，再改任何文档；源代码有原生变更时必须走完整构建。
  for(const [platform,core] of packages){
    const sdk=resolve(directory,'huaibao-node-'+platform);assert.equal(JSON.parse(await readFile(resolve(sdk,'package.json'),'utf8')).name,'@huaibao/node');
    assert.equal((await readFile(resolve(sdk,'index.js'),'utf8')).replace(/\r\n/g,'\n'),expectedJs,'SDK包装器已变化');
    assert.equal((await readFile(resolve(sdk,'index.d.ts'),'utf8')).replace(/\r\n/g,'\n'),expectedTypes,'SDK声明已变化');
    results.push({platform,sdk,core,before:{core:await hash(resolve(sdk,'build',core)),addon:await hash(resolve(sdk,'build/huaibao.node'))}});
  }
  for(const item of results){
    item.docs=await packageDocs(item.sdk,{sourceRef:source,binaryRef:run.head_sha});
    item.after={core:await hash(resolve(item.sdk,'build',item.core)),addon:await hash(resolve(item.sdk,'build/huaibao.node'))};assert.deepEqual(item.after,item.before,'文档装配改动了原生库');
  }
  const evidence={version:1,binaryRun:id,binarySource:run.head_sha,manualSource:source,compiled:false,packages:results.map(({sdk,...item})=>item)};
  await writeFile(resolve(directory,'docs-repack.json'),JSON.stringify(evidence,null,2)+'\n');console.log(JSON.stringify(evidence));
}
if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url))await main();
