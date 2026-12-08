import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir,realpath,rm} from 'node:fs/promises';
import {resolve,relative,dirname,sep,posix} from 'node:path';
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';

const repo=resolve(dirname(fileURLToPath(import.meta.url)),'..');
const repository='https://github.com/huaibaoyy1/moli';

/** 检查受管理文档路径；file为仓库相对路径，返回布尔，无异常/IO；禁止旧二进制、私有脚本和路径越界进入交付。 */
function publicPath(file){return typeof file==='string'&&!file.includes('\\')&&!file.startsWith('/')&&!file.split('/').includes('..')&&(/^Huaibao\/(?:[^/]+\.md|PUBLIC_FILES\.json|examples\/.+\.(?:md|mjs|cjs|js|json|html|rs)|resource-options-example\/.+\.(?:json|js|css))$/.test(file)||/^doc\/references\/(?:MOLI_IMPROVEMENTS\.md|HUAIBAO_UPDATES\.md|GHOST_CURSOR_LICENSE\.txt)$/.test(file)||file==='moli-embed/include/moli.h');}

/** 校验唯一公开清单；value为解析后的JSON，返回唯一相对路径数组；版本、越界、重复或非手册范围抛错，不读写文件。 */
export function filesFrom(value){
  assert(value?.version===1&&Array.isArray(value.files)&&value.files.length>0,'无效手册发布清单');
  const seen=new Set();
  for(const file of value.files){
    assert(publicPath(file)&&!seen.has(file),'清单包含越界、重复或非公开手册/示例路径');
    seen.add(file);
  }
  return [...seen];
}

/** 重定位手册链接；text/source/output为正文和仓库/SDK相对位置，destinations为映射，tracked为目标到blob/tree的Map，ref为源码SHA；返回文本，未知目标抛错，无网络或写入。 */
export function rewrite(text,source,output,destinations,tracked,ref){
  return text.replace(/\[([^\]\n]+)\]\(([^)\n]+)\)/g,(whole,label,href)=>{
    if(/^(?:[a-z][a-z\d+.-]*:|#)/i.test(href))return whole;
    const mark=href.indexOf('#'),raw=(mark<0?href:href.slice(0,mark)).replace(/^<|>$/g,''),anchor=mark<0?'':href.slice(mark);
    const target=posix.normalize(posix.join(posix.dirname(source),raw));
    if(destinations.has(target)){const local=posix.relative(posix.dirname(output),destinations.get(target))||posix.basename(output);return `[${label}](${local}${anchor})`;}
    assert(tracked.has(target),'未知手册链接：'+source+' -> '+target);
    return `[${label}](${repository}/${tracked.get(target)}/${ref}/${target}${anchor})`;
  });
}

/** 复制同一套公开手册到SDK；sdk为既有运行包目录，options含手册/二进制源码SHA，返回文件数；校验/IO失败拒绝，不构建、加载或覆盖Core与addon。 */
export async function packageDocs(sdk,options={}){
  const target=await realpath(resolve(sdk));assert(target!==repo&&target!==resolve(repo,'bindings/node')&&!target.startsWith(resolve(repo,'Huaibao')+sep)&&target!==resolve(repo,'Huaibao'),'目标不能是手册源码目录');
  assert(JSON.parse(await readFile(resolve(target,'package.json'),'utf8')).name==='@huaibao/node','目标不是Huaibao SDK');
  const ref=options.sourceRef??execFileSync('git',['rev-parse','HEAD'],{cwd:repo,encoding:'utf8'}).trim();assert(/^[0-9a-f]{40}$/.test(ref)&&(!options.binaryRef||/^[0-9a-f]{40}$/.test(options.binaryRef)),'源码SHA非法');
  const files=filesFrom(JSON.parse(await readFile(resolve(repo,'Huaibao/PUBLIC_FILES.json'),'utf8')));
  const tracked=new Map(execFileSync('git',['ls-files'],{cwd:repo,encoding:'utf8'}).trim().split('\n').map(file=>[file,'blob']));
  for(const file of [...tracked.keys()])for(let dir=posix.dirname(file);dir!=='.';dir=posix.dirname(dir))tracked.set(dir,'tree');
  const destinations=new Map(files.map(file=>[file,file]));
  for(const [from,to] of [['bindings/node/README.md','README.md'],['bindings/node/index.d.ts','index.d.ts'],['bindings/node/index.js','index.js']])destinations.set(from,to);
  for(const file of files)for(let dir=posix.dirname(file);dir!=='.';dir=posix.dirname(dir))destinations.set(dir,dir);
  destinations.set('bindings/node','.');destinations.set('bindings/node/release','.');
  const items=[];
  // 在修改SDK前读完并校验所有源文件/链接，避免缺依赖时交付一半手册；约百个小文件，不读二进制库。
  for(const source of [...files,'bindings/node/README.md']){
    const file=resolve(repo,source),actual=await realpath(file);assert(actual.startsWith(repo+sep),'手册源文件越界');
    const output=destinations.get(source),data=await readFile(file);assert(resolve(target,output)!==actual,'手册输出覆盖了源码');
    items.push({output,data:source.endsWith('.md')?rewrite(data.toString('utf8'),source,output,destinations,tracked,ref):data});
  }
  const marker=resolve(target,'huaibao-docs.json');let old=[];
  try{const prior=JSON.parse(await readFile(marker,'utf8'));assert(prior.version===1&&Array.isArray(prior.files),'旧手册清单非法');old=prior.files;}catch(error){if(error.code!=='ENOENT')throw error;}
  const current=new Set(items.map(item=>item.output));
  for(const file of old)assert(publicPath(file)||file==='README.md','旧手册清单非法');
  for(const item of items){const file=resolve(target,item.output);assert(file.startsWith(target+sep),'手册目标越界');await mkdir(dirname(file),{recursive:true});await writeFile(file,item.data);}
  for(const file of old)if(!current.has(file)){const path=resolve(target,file);assert(path.startsWith(target+sep),'旧手册删除越界');await rm(path,{force:true});}
  await writeFile(marker,JSON.stringify({version:1,repository,sourceCommit:ref,binarySourceCommit:options.binaryRef??ref,files:[...current]},null,2)+'\n');
  return items.length;
}

/** 内存自检；无参数/返回，非法清单和链接断言失败抛错；不写文件、不加载Core。 */
function selfTest(){
  assert.deepEqual(filesFrom({version:1,files:['Huaibao/README.md']}),['Huaibao/README.md']);
  for(const files of [['../secret'],['Huaibao/lib.rs'],['Huaibao/a.md','Huaibao/a.md']])assert.throws(()=>filesFrom({version:1,files}));
  const map=new Map([['Huaibao/README.md','Huaibao/README.md'],['bindings/node/index.d.ts','index.d.ts']]);
  assert.equal(rewrite('[手册](../../Huaibao/README.md#x)','bindings/node/README.md','README.md',map,new Map(),'a'.repeat(40)),'[手册](Huaibao/README.md#x)');
  assert.equal(rewrite('[类型](../bindings/node/index.d.ts)','Huaibao/README.md','Huaibao/README.md',map,new Map(),'a'.repeat(40)),'[类型](../index.d.ts)');
  assert.throws(()=>rewrite('[缺失](missing.md)','Huaibao/README.md','Huaibao/README.md',map,new Map(),'a'.repeat(40)));
  console.log('PASS: 公开清单边界/重复、SDK链接映射及缺失目标拒绝，无Core加载或文件变更');
}

if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  const args=process.argv.slice(2);if(args[0]==='--self-test'&&args.length===1)selfTest();else{assert(args.length===1,'用法：node scripts/package-huaibao-docs.mjs <SDK目录> | --self-test');console.log('Packaged handbook files:',await packageDocs(args[0]));}
}
