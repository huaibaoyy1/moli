import json,collections
import glob
C={};M={}
for f in glob.glob('x?.json'):C.update(json.load(open(f)))
for f in glob.glob('y-*.json'):M.update(json.load(open(f)))
nz={'es'}
T=collections.OrderedDict()
for k in M:
    c,w,p=k.split('|');x=C.get(k);y=M[k]
    if not x:T[k]='Chrome 无数据';continue
    d=[]
    a,b=set(x['请求'].split())-nz,set(y['请求'].split())-nz
    if b-a:d.append('多发 '+' '.join(sorted(b-a)))
    if a-b:d.append('少发 '+' '.join(sorted(a-b)))
    for f in('内联','eval','TT','动态脚本','点击属性','样式表','样式属性','违规'):
        if x.get(f)!=y.get(f):d.append(f'{f} C={x.get(f)} M={y.get(f)}'[:110])
    T[k]=d
for k,d in T.items():print(k,'：','一致' if d==[] else d)
