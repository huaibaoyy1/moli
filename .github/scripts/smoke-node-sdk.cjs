const assert = require('node:assert/strict');
const {existsSync,writeSync} = require('node:fs');
const {resolve} = require('node:path');

/** 同步输出最小验证阶段；name为固定阶段名，无返回值，输出失败抛错；不含业务正文，避免原生崩溃前日志仍在异步缓冲区。 */
function mark(name){writeSync(1,'[sdk-smoke] '+name+'\n');}

/** 验证打包SDK真实加载/创建/执行/关闭；无参数，返回Promise；文件、架构、接口或执行错误抛出，原生信号由CI保留，不加载业务站点。 */
async function main(){
  assert.equal(process.platform,process.env.MOLI_EXPECTED_PLATFORM);assert.equal(process.arch,process.env.MOLI_EXPECTED_ARCH);
  const sdk=resolve('bindings/node/release'),core=process.env.MOLI_EXPECTED_CORE;
  for(const file of ['index.js','index.d.ts','file-checksum.js','package.json','build/huaibao.node','build/'+core])assert(existsSync(resolve(sdk,file)),'Missing '+file);
  assert.equal(require(resolve(sdk,'package.json')).name,'@huaibao/node');delete process.env.MOLI_EMBED_LIBRARY;
  mark('require');const {createBrowser}=require(sdk);mark('createBrowser');const browser=await createBrowser();
  mark('browser-ready');try{assert.equal(typeof browser.runtimeStats,'undefined');mark('newPage');const page=await browser.newPage();
    mark('page-ready');try{await page.addInitScript('self.moliSmoke = 1');mark('evaluate');assert.equal(await page.evaluate('21 * 2 * moliSmoke'),42);mark('evaluate-ok');}finally{mark('page-close');await page.close();mark('page-closed');}
  }finally{mark('browser-close');await browser.close();mark('browser-closed');}mark('done');
}
if(require.main===module)main().catch(error=>{console.error(error);process.exitCode=1;});
module.exports={main};
