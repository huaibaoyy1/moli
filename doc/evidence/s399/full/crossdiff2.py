import json,glob,collections
C={};M={}
for f in glob.glob('zc*.json'):C.update(json.load(open(f)))
for f in glob.glob('zm*.json'):M.update(json.load(open(f)))
g=collections.defaultdict(list)
for k in C:
    if k not in M:print('Moli 无',k);continue
    for f in dict.fromkeys([*C[k],*M[k]]):
        a,b=C[k].get(f),M[k].get(f)
        if f!='内联' and a!=b:g[(f,str(a)[:150],str(b)[:150])].append(k)
print('Chrome 没结果',[k for k in C if 'referrer' not in C[k]]);print('Moli 没结果',[k for k in M if 'referrer' not in M[k]])
for (f,a,b),v in sorted(g.items(),key=lambda x:x[0][0]):print(f'{f}: C={a} | M={b} [{len(v)}]',' '.join(v[:9]))
