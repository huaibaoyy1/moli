// 自动扫描：每个接口的构造器无参/直接调用、原型成员用错误 receiver 调用（不碰真实对象，避免副作用）
self.TESTS=[];const seen=new Set();
for(const n of Object.getOwnPropertyNames(self).sort()){ let C;try{C=self[n]}catch{continue} if(typeof C!=='function'||!C.prototype||seen.has(C)||!/^[A-Z]/.test(n))continue;seen.add(C);
 TESTS.push([n+' new()',()=>{const o=new C();return Object.prototype.toString.call(o)}],[n+' call()',()=>typeof C()]);
 for(const k of Reflect.ownKeys(C)){if(['prototype','length','name','arguments','caller'].includes(k))continue;const d=Object.getOwnPropertyDescriptor(C,k);if(typeof d.value==='function'&&typeof k==='string'&&!['Array','Object','Promise','Reflect'].includes(n))TESTS.push([n+'.'+k+'()',()=>{const r=d.value.call(C);return r instanceof Promise?r.then(()=>'兑现',err):typeof r}]);}
 for(const k of Reflect.ownKeys(C.prototype)){if(k==='constructor')continue;const d=Object.getOwnPropertyDescriptor(C.prototype,k),q=n+'#'+String(k);
  for(const t of ['get','set','value']) if(typeof d[t]==='function') TESTS.push([q+' '+t+' 错误receiver',()=>{const r=d[t].call({},1);return r instanceof Promise?r.then(()=>'兑现',err):show(r)}]);
 }}
