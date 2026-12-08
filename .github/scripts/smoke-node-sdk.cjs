const assert = require('node:assert/strict');
const {existsSync} = require('node:fs');
const {resolve} = require('node:path');

/** 输出最小验证阶段；name为固定阶段名，无返回/错误，不输出业务参数或响应正文；原生崩溃时用于确定最后成功调用。 */
function mark(name){process.stdout.write('[sdk-smoke] '+name+'\n');}

/** 验证打包SDK真实加载/创建/执行/关闭；无参数，返回Promise；文件、架构、接口或执行错误抛出，原生信号由CI保留，不加载业务站点。 */
async function main(){
  assert.equal(process.platform,process.env.MOLI_EXPECTED_PLATFORM);assert.equal(process.arch,process.env.MOLI_EXPECTED_ARCH);
  const sdk=resolve('bindings/node/release'),core=process.env.MOLI_EXPECTED_CORE;
  for(const file of ['index.js','index.d.ts','file-checksum.js','package.json','build/huaibao.node','build/'+core])assert(existsSync(resolve(sdk,file)),'Missing '+file);
  assert.equal(require(resolve(sdk,'package.json')).name,'@huaibao/node');delete process.env.MOLI_EMBED_LIBRARY;
  mark('require');const {createBrowser}=require(sdk);mark('createBrowser');const browser=await createBrowser();
  mark('browser-ready');try{assert.equal(typeof browser.runtimeStats,'undefined');mark('newPage');const page=await browser.newPage();
    mark('page-ready');try{mark('evaluate');assert.equal(await page.evaluate('21 * 2'),42);mark('evaluate-ok');}finally{mark('page-close');await page.close();mark('page-closed');}
  }finally{mark('browser-close');await browser.close();mark('browser-closed');}mark('done');
}
if(require.main===module)main().catch(error=>{console.error(error);process.exitCode=1;});
module.exports={main};
