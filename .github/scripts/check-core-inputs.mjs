import assert from 'node:assert/strict';
import {existsSync,statSync} from 'node:fs';
import {execFileSync,spawnSync} from 'node:child_process';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

/** 当前三平台Core/Node构建入口；纯源码清单，不能把待生成的dll/node当成提交输入。 */
export const requiredInputs=Object.freeze(['.github/scripts/smoke-node-sdk.cjs','.github/scripts/diagnose-linux-sdk.sh','.github/workflows/build-core.yml','.github/scripts/check-core-inputs.mjs','Cargo.toml','Cargo.lock','rust-toolchain','build-windows.bat','build-node-windows.bat','moli-embed/Cargo.toml','moli-embed/src/lib.rs','bindings/node/index.js','bindings/node/index.d.ts','bindings/node/file-checksum.js','bindings/node/package.json','bindings/node/README.md','bindings/node/build-package.mjs','bindings/node/build-windows.bat','bindings/node/build-posix.sh','bindings/node/src/addon.cc','vendor/v8-152.2.0/build.rs','vendor/v8-152.2.0/moli_build/bootstrap.rs','vendor/v8-152.2.0/moli_build/artifacts.rs','vendor/v8-152.2.0/moli_build/toolchain.rs','vendor/v8-152.2.0/moli_build/tests.rs','vendor/v8-152.2.0/moli_build/moli_cxx.rs','vendor/v8-152.2.0/moli_build/abi_check.h','vendor/v8-152.2.0/moli_build/unpack_headers.py','vendor/v8-152.2.0/moli_build/libcxx-headers.tar.gz','vendor/v8-152.2.0/moli_build/libcxx-config.tar.gz','vendor/v8-152.2.0/moli_build/LLVM-LICENSE.txt','vendor/v8-152.2.0/moli_build/CHROMIUM-LICENSE.txt']);

/** 校验输入集合；hasFile为纯存在性查询，返回清单长度；缺失则一次列全并抛错，不创建文件或加载Core。 */
export function assertInputs(hasFile){const missing=requiredInputs.filter(file=>!hasFile(file));if(missing.length)throw Error('构建源码缺失，请提交这些输入：\n'+missing.join('\n'));return requiredInputs.length;}

/** 核对当前仓库；root为绝对仓库根、tracked是否还要求加入Git索引，返回检查结果；缺失/被忽略/未跟踪或Git错误抛出；不stage/提交/联网。 */
export function checkRepository(root,tracked=false){
  const count=assertInputs(file=>{const path=resolve(root,file);return existsSync(path)&&statSync(path).isFile();});
  const result=spawnSync('git',['check-ignore','--no-index','--stdin'],{cwd:root,input:requiredInputs.join('\n')+'\n',encoding:'utf8',maxBuffer:1048576});
  if(result.error)throw result.error;if(result.status!==0&&result.status!==1)throw Error(result.stderr||'git check-ignore失败');
  if(result.stdout.trim())throw Error('构建输入被gitignore排除：\n'+result.stdout.trim());
  return finish(root,tracked,count);
}

/** 检查Git索引；root/tracked/count为已核目录、模式、输入数，返回摘要；未跟踪时抛错，索引存在不等于已commit/push。 */
function finish(root,tracked,count){
  const paths=new Set(execFileSync('git',['ls-files','--',...requiredInputs],{cwd:root,encoding:'utf8'}).trim().split('\n'));
  const untracked=requiredInputs.filter(file=>!paths.has(file));
  if(tracked&&untracked.length)throw Error('构建输入尚未加入Git索引，请检查并提交：\n'+untracked.join('\n'));
  return {required:count,untracked,trackedRequired:tracked};
}

/** 运行存在性故障注入；无参数/返回，断言失败抛错；不写测试文件、不读取DLL、不改变真实源码。 */
function selfTest(){const present=new Set(requiredInputs);assert.equal(assertInputs(file=>present.has(file)),requiredInputs.length);present.delete('bindings/node/file-checksum.js');assert.throws(()=>assertInputs(file=>present.has(file)),/file-checksum\.js/);for(const file of requiredInputs)if(file.startsWith('bindings/'))present.delete(file);assert.throws(()=>assertInputs(file=>present.has(file)),/bindings\/node\/src\/addon\.cc/);console.log('PASS: 完整输入、缺少新增JS模块、缺少绑定目录；无Core加载或文件变更');}

if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  const args=process.argv.slice(2);if(args.length>1||args.some(arg=>!['--tracked','--self-test'].includes(arg)))throw Error('用法：node .github/scripts/check-core-inputs.mjs [--tracked|--self-test]');
  if(args[0]==='--self-test')selfTest();else{const root=fileURLToPath(new URL('../../',import.meta.url));try{console.log(JSON.stringify(checkRepository(root,args[0]==='--tracked')));}catch(error){console.error(error.message);process.exitCode=1;}}
}
