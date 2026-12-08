import {createRequire} from 'node:module';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
const {createBrowser}=createRequire(import.meta.url)('../../../bindings/node');
const browser=await createBrowser({libraryPath:resolve(process.argv[2]??'target/quick-dev/huaibao.dll')});
/** 运行默认无计算示例；无参数，输出配置模式实际结果；错误向宿主传递，finally释放Page及Browser。 */
async function run(){const page=await browser.newPage();try{console.log(JSON.stringify(await page.evaluate(await readFile(new URL('./probe.js',import.meta.url),'utf8')+'\nprofileRenderingProbe()'),null,2));}finally{await page.close();}}
try{await run();}finally{await browser.close();}
