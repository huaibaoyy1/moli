addEventListener('load',async()=>{const o={};const seen=new Set;
const walk=(p,x)=>{if(!x||seen.has(x)||(typeof x!=='object'&&typeof x!=='function'))return;seen.add(x);for(const k of Reflect.ownKeys(x)){if(k==='huaibao')continue;let d;try{d=Object.getOwnPropertyDescriptor(x,k)}catch{continue}if(!d)continue;const n=p+'.'+String(k);
 if(typeof d.value==='function'&&k!=='constructor'){o[n]=d.value.length+'|'+d.value.name;if(d.value.prototype)walk(n+'#',d.value.prototype);if(p==='w')walk(n+'~',d.value)}
 else if(p==='w'&&d.value&&typeof d.value==='object'&&/^(CSS|WebAssembly|Intl|Math|JSON|Reflect|Atomics|console|chrome)$/.test(String(k)))walk(n+'~',d.value);
 if(d.get)o[n+' get']=d.get.length+'|'+d.get.name;if(d.set)o[n+' set']=d.set.length+'|'+d.set.name}};
walk('w',window);walk('Window.prototype',Window.prototype);await fetch('/report',{method:'POST',body:JSON.stringify(o)})});
