import json,collections
C,M={},{}
for i in range(1,6):
    C.update(json.load(open(f'ac{i}.json')));
    for k,v in json.load(open(f'am{i}.json')).items():
        if k not in M or v.get('r')!='顶层页没有回应' or v.get('hit'):M[k]=v
C.update(json.load(open('acf.json')));M.update(json.load(open('amf.json')))
def eff(v):
    h={i.split(' ')[1] for i in v.get('hit',[])}
    return '发出请求('+'/'.join(sorted(h))+')' if h else '无请求'
def r(v):
    x=str(v.get('r'));return x.replace('顶层页没有回应','—')
S=[s for s in dict.fromkeys(k.split('|')[0] for k in C if '|' in k and not k.startswith('额外'))]
sh={'无沙箱':'无','无沙箱 跨源':'无跨','只脚本':'s','脚本+同源':'s+同源','脚本+弹窗+脱离':'s+弹窗脱离','脚本+弹窗':'s+弹窗','脚本+表单':'s+表单','脚本+对话框':'s+对话框','脚本+下载':'s+下载','脚本+顶层跳转':'s+顶层','脚本+手势顶层跳转':'s+手势顶层','脚本+同源+顶层+弹窗+表单':'s+全'}
g=collections.defaultdict(list);tot=same=0
for k in C:
    if k.startswith('额外') or k not in M:continue
    s,a=k.split('|',1);c,m=C[k],M[k];tot+=1
    import re
    n=lambda x:re.sub(r"'http[^']*'","'…'",r(x))[:140]
    x,y=(n(c),eff(c)),(n(m),eff(m))
    if x==y or (r(m)=='—' and eff(m)==eff(c)!='无请求'):same+=1;continue
    g[a].append((sh.get(s,s),x,y))
print('动作',tot,'一致',same)
for a in sorted(g):
    print('##',a)
    q=collections.defaultdict(list)
    for s,x,y in g[a]:q[(x,y)].append(s)
    for (x,y),s in q.items():print('  ',','.join(s),'\n      C',' ｜ '.join(x),'\n      M',' ｜ '.join(y))
