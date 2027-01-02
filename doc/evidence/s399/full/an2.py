# 用“没有触发过授权”的干净采集（pc1/pc2/pm）分析权限表、地址、请求
import json,collections,re
def load(*ps):
    o={'res':{},'see':{},'hdr':{}}
    for p in ps:
        d=json.load(open(p))
        for k in o:o[k].update(d[k])
    return o
C,M=load('pc1.json','pc2.json'),load('pm.json')
feat=json.load(open('feat.json'))
base=C['res']['来源']['同源'];mb=M['res']['来源']['同源'];cf={f for f in feat if base['功能 允许 '+f]=='true'};mf={f for f in feat if mb['功能 允许 '+f]=='true'}
print('功能数 C',len(cf),'M',len(mf),'只有C',sorted(cf-mf),'只有M',sorted(mf-cf))
print('基准许可差异',[(k[3:],base[k],mb.get(k,'')[:70]) for k in base if k.startswith('许可') and base[k]!=mb.get(k)])
print('Chrome 默认跨源也允许:',[f for f in feat if C['res']['来源']['跨源']['功能 允许 '+f]=='true'])
print('M 跨源允许数',sum(M['res']['来源']['跨源']['功能 允许 '+f]=='true' for f in feat))
tot=same=0;per=[]
for g in C['res']:
    for f,c in C['res'][g].items():
        m=M['res'][g].get(f,{})
        if len(c)<100:continue
        ks=[k for k in c if k.startswith('功能 允许 ') and k[6:] in cf&mf]
        s=sum(c[k]==m.get(k) for k in ks);tot+=len(ks);same+=s
        kp=[k for k in c if k.startswith('许可 ')];ps=sum(c[k]==m.get(k) for k in kp)
        per.append((g,f,len(ks)-s,sum(c[k]=='true' for k in ks),len(kp)-ps))
print('allowsFeature 一致',same,'/',tot)

cc=collections.Counter()
for g,f,bad,ok,ps in per:cc[(bad,ok)]+=1
print('（不符数, Chrome 允许数）→ 设置数',cc.most_common(40))
al=ab=0
bp={k for k in base if k.startswith('许可') and base[k]!=mb.get(k)}
n=t=0;names=collections.Counter()
for g in C['res']:
    for f,c in C['res'][g].items():
        m=M['res'][g].get(f,{})
        if len(c)<100:continue
        for k in c:
            if k.startswith('许可') and k not in bp:
                t+=1
                if c[k]!=m.get(k):n+=1;names[(k[3:],c[k][:60],str(m.get(k))[:40])]+=1
print('许可不符',n,'/',t);[print('  ',v,k) for k,v in names.most_common(40)]
# 名单
n=t=0;ex=collections.Counter()
for g in C['res']:
    for f,c in C['res'][g].items():
        m=M['res'][g].get(f,{})
        if len(c)<100:continue
        for x in cf&mf:
            for p in('功能 名单 ','功能 对甲源 ','功能 对乙源 ','功能 对外源 '):
                t+=1;ok=c[p+x]==m.get(p+x);n+=not ok
                if not ok and x=='camera':ex[(g+'›'+f,p[3:-1],c[p+x][:70],m.get(p+x,'')[:40])]+=1
print('名单/按来源询问不符',n,'/',t);[print('  ',k) for k in list(ex)[:12]]
