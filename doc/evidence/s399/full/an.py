# an.py：以“普通同源 iframe”为基准，找出每种设置在 Chrome 里引起的变化，再看 Moli 有没有同样的变化
import json,sys,collections,re
def load(ps):
    o={'res':{},'see':{},'hdr':{}}
    for p in ps:
        d=json.load(open(p))
        for k in o:o[k].update(d[k])
    return o
C=load(['c1.json','c2.json']);M=load([sys.argv[1] if len(sys.argv)>1 else 'm.json'])
b='来源';bc,bm=C['res'][b]['同源'],M['res'][b]['同源'];nc,nm=C['res'][b]['同源（重复）'],M['res'][b]['同源（重复）']
noise={k for k in bc if bc.get(k)!=nc.get(k)}|{k for k in bm if bm.get(k)!=nm.get(k)}|{'名字表'}
print('基准噪声',len(noise),sorted(noise)[:12])
stat=collections.Counter();rows=collections.defaultdict(lambda:collections.defaultdict(list))
for g in C['res']:
    if g not in M['res']:print('Moli 缺',g);continue
    for f in C['res'][g]:
        c,m=C['res'][g][f],M['res'][g].get(f,{})
        for k in sorted(set(c)|set(m)):
            if k in noise:continue
            if k not in bc or k not in bm:continue   # 版本差异：接口本来就只有一边有
            cv,mv=c.get(k,'（无）'),m.get(k,'（无）');cc,mc=cv!=bc[k],mv!=bm[k]
            if not cc and not mc:stat['都没变']+=1;continue
            if cv==mv:stat['变得一样']+=1;continue
            if cc and not mc:t='Chrome 变了 Moli 没变'
            elif mc and not cc:t='Moli 多变'
            else:t='都变了但不同'
            stat[t]+=1;rows[k][(t,cv,mv)].append(g+'›'+f)
print(dict(stat),'涉及接口',len(rows))
json.dump([[k,t,c,m,v] for k,d in rows.items() for (t,c,m),v in d.items()],open('rows.json','w'),ensure_ascii=False)
