# 地址/请求/导航请求头/外层所见 的差异（只列真正不同的）
import json,collections
def load(*ps):
    o={'res':{},'see':{},'hdr':{}}
    for p in ps:
        d=json.load(open(p))
        for k in o:o[k].update(d[k])
    return o
C,M=load('pc1.json','pc2.json'),load('pm.json')
import re
def nz(x):
    x=re.sub(r'data:text/html[^" |]*','data:…',x);x=re.sub(r'127.0.0.1(%3A|:)\d+','主机',x);x=re.sub(r'top\?g=[^" ]*','top',x);x=re.sub(r'\?g=[^" #]*','?…',x);return re.sub(r'FRAME.*','…',x)
def show(title,it,n=5):
    g=collections.defaultdict(list)
    for who,k,c,m in it:
        c,m=nz(c),nz(m)
        if c!=m:g[(k,c,m)].append(who)
    print('####',title,len(g))
    for (k,c,m),w in sorted(g.items(),key=lambda x:(x[0][0],-len(x[1]))):print(f'{k} [{len(w)}] {"；".join(w[:n])}\n      C {c[:190]}\n      M {m[:190]}')
import sys
w=sys.argv[1]
if w=='地址' or w=='请求':
    show(w,[(f,k,c,M['res'][g].get(f,{}).get(k,'（无）')) for g in C['res'] for f,cc in C['res'][g].items() if len(cc)>100 for k,c in cc.items() if k.startswith(w+' ')])
if w=='头':
    show('导航请求头',[(x.split(' › ')[-1],k,c,M['hdr'].get(x,{}).get(k,'（没请求）')) for x,cc in C['hdr'].items() for k,c in cc.items() if k!='cookie'])
if w=='外层':
    show('外层所见',[(f,k,c,M['see'][g].get(f,{}).get(k,'（无）')) for g in C['see'] for f,cc in C['see'][g].items() for k,c in cc.items() if not k.startswith('元素策略')])
