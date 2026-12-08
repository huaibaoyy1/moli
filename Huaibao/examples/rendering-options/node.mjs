import {createRequire} from 'node:module';import {readFile} from 'node:fs/promises';import {resolve} from 'node:path';
const {createBrowser}=createRequire(import.meta.url)('../../../bindings/node');
const browser=await createBrowser({libraryPath:resolve(process.argv[2]??'target/quick-dev/huaibao.dll')});
try{const page=await browser.newPage({rendering:{layout:false,styles:true,fonts:false}});try{console.log(JSON.stringify(await page.evaluate(await readFile(new URL('./probe.js',import.meta.url),'utf8')+'\nrenderingProbe()'),null,2));}finally{await page.close();}}finally{await browser.close();}
