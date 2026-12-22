addEventListener('load',async()=>{const o={};const t=(k,f)=>{try{f();o[k]='无异常'}catch(e){o[k]=[e.name+': '+e.message,String(e.stack).split('\n').slice(0,3)]}};
const f=document.createDocumentFragment(),s=document.createElement('style');document.head.append(s);const x=document.implementation.createDocument(null,'r');
t('fragQ',()=>f.querySelector('!'));t('elQ',()=>document.body.querySelector('!'));t('docQ',()=>document.querySelector('!'));t('xEl',()=>x.createElement('a b'));t('dEl',()=>document.createElement('a b'));
t('ins',()=>s.sheet.insertRule('}{'));t('del',()=>s.sheet.deleteRule(9));t('cmp',()=>indexedDB.cmp({},1));t('sc',()=>{const b=new ArrayBuffer(1);structuredClone(b,{transfer:[b,b]})});
t('gcs',()=>getComputedStyle({}));t('sh',()=>document.createElement('div').attachShadow({mode:'bad'}));t('mx',()=>new DOMMatrix('bad'));t('it',()=>{document.body.innerText=Symbol()});t('reg',()=>CSS.registerProperty({name:'a',syntax:'*',inherits:true}));t('loc',()=>location.assign('http://[bad/'));t('href',()=>{location.href='http://[bad/'});
await fetch('/report',{method:'POST',body:JSON.stringify(o)})});
