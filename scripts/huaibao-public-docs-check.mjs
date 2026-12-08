import assert from 'node:assert/strict';
import {readFile,stat} from 'node:fs/promises';
import {resolve,dirname,extname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {filesFrom} from './package-huaibao-docs.mjs';

const root=resolve(dirname(fileURLToPath(import.meta.url)),'..');

/** 读取Markdown标题和显式锚点；text为正文，返回锚点Set；无错误或写入，忽略代码围栏中的注释标题。 */
function anchors(text){
  const clean=text.replace(/^\s*(```|~~~)[\s\S]*?^\s*\1[^\n]*$/gm,''),result=new Set(),counts=new Map();
  for(const match of clean.matchAll(/<(?:a|span)\b[^>]*(?:id|name)=["']([^"']+)["']/g))result.add(match[1]);
  for(const match of clean.matchAll(/^#{1,6}\s+(.+)$/gm)){
    const name=match[1].replace(/<[^>]+>|[`*]/g,'').toLowerCase().replace(/[^\p{L}\p{N}\p{M}\p{Pc}\- ]/gu,'').replace(/ /g,'-'),count=counts.get(name)??0;
    counts.set(name,count+1);result.add(name+(count?'-'+count:''));
  }
  return result;
}

/** 检查公开源手册或已装配SDK；base为可选SDK根，成功输出摘要并返回空Promise；文件/锚点缺失拒绝，无网络或Core加载，SDK外部源码链接保留为HTTPS。 */
async function check(base){
  const target=base?resolve(base):root;
  const files=base?JSON.parse(await readFile(resolve(target,'huaibao-docs.json'),'utf8')).files:filesFrom(JSON.parse(await readFile(resolve(root,'Huaibao/PUBLIC_FILES.json'),'utf8')));
  const failures=[],cache=new Map();let links=0;
  for(const file of files.filter(file=>file.endsWith('.md'))){
    const text=await readFile(resolve(target,file),'utf8');
    for(const match of text.matchAll(/\[([^\]\n]+)\]\(([^)\n]+)\)/g)){
      const href=match[2];if(/^[a-z][a-z\d+.-]*:/i.test(href))continue;
      const mark=href.indexOf('#'),path=(mark<0?href:href.slice(0,mark)).replace(/^<|>$/g,''),anchor=mark<0?'':decodeURIComponent(href.slice(mark+1));
      const resolved=path?resolve(target,dirname(file),path):resolve(target,file);links++;
      try{
        const info=await stat(resolved);
        if(anchor&&info.isFile()&&extname(resolved)==='.md'){
          if(!cache.has(resolved))cache.set(resolved,anchors(await readFile(resolved,'utf8')));
          if(!cache.get(resolved).has(anchor))failures.push(file+' -> '+href+' [anchor]');
        }
      }catch(error){if(error.code==='ENOENT')failures.push(file+' -> '+href+' [missing]');else throw error;}
    }
  }
  assert.equal(failures.length,0,failures.join('\n'));console.log(JSON.stringify({manuals:files.filter(file=>file.endsWith('.md')).length,files:files.length,links,missing:0}));
}
if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url))await check(process.argv[2]);
