import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import assert from 'node:assert/strict';
const {createBrowser}=createRequire(import.meta.url)('../../bindings/node');
const libraryPath=resolve(process.argv[2]??'target/quick-dev/huaibao.dll');
const browser=await createBrowser({libraryPath}),order=[],start=performance.now();
/** 创建、运行并关闭自己的Page；index决定结果与延时，返回结果/耗时，异常交外层allSettled统一检查。 */
async function task(index){let page;try{const url=`https://concurrency.fixture/${index}`;page=await browser.newPage({resources:{local:[{url,body:'<!doctype html><title>local</title>',contentType:'text/html'}]}});await page.goto(url);const value=await page.evaluate(`new Promise(resolve=>setTimeout(()=>resolve(${index}),${index===0?600:10}))`);order.push(index);return {value,wallMs:performance.now()-start};}finally{await page?.close();}}
try{const results=await Promise.allSettled([0,1,2].map(task));const failures=results.filter(r=>r.status==='rejected');if(failures.length)throw new AggregateError(failures.map(r=>r.reason),'Page任务失败');assert.equal(order.at(-1),0);console.log(JSON.stringify({passed:true,libraryPath,order,results:results.map(r=>r.value),wallMs:performance.now()-start}));}
finally{await browser.close();}
