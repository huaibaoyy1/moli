// node poldiff.cjs <moli.json...>：与 Chrome 样本逐键比对，按键归类
const z=require("zlib"),fs=require("fs");const D=''+__dirname+'/';
const c=JSON.parse(z.gunzipSync(fs.readFileSync(D+"chrome159-policy.json.gz"))).res;const SKIP=new Set("browsing-topics interest-cohort unload digital-credentials-create focus-without-user-activation media-playback-while-not-visible speaker-selection web-app-installation".split(' '));
const N=s=>String(s).replace(/:\d{4,5}(?=\D|$)/g,":P");let n=0,bad=0;const by={};
for(const f of process.argv.slice(2)){const m=JSON.parse(fs.readFileSync(f)).res;for(const g in m)for(const k in m[g]){const a=c[g]?.[k],b=m[g][k];if(!a)continue;for(const x in a){const t=x.replace(/^功能 (允许|名单|对.源) /,'');if(x.startsWith('功能')&&SKIP.has(t))continue;if(/[�]/.test(x))continue;n++;if(N(a[x])!==N(b?.[x])){bad++;const key=x.startsWith('功能')?x.slice(0,6)+'*':x;(by[key]??=[]).push(`${g}›${k} ${x.startsWith('功能')?t:''} C=${N(a[x]).slice(0,110)} M=${N(b?.[x]).slice(0,110)}`)}}}}
console.log('比对',n,'不符',bad);for(const k of Object.keys(by).sort((a,b)=>by[b].length-by[a].length))console.log(`${by[k].length}\t${k}\t${by[k][0]}`);
