import json,sys
a,b=(json.load(open(f)) for f in sys.argv[1:3]); lim=int(sys.argv[3]) if len(sys.argv)>3 else 200
def flat(v,p=''):
    if isinstance(v,dict): return {k2:x for k,y in v.items() for k2,x in flat(y,p+'/'+k).items()} or {p:v}
    if isinstance(v,list) and v and any(isinstance(i,(dict,list)) for i in v): return {k2:x for k,y in enumerate(v) for k2,x in flat(y,p+f'[{k}]').items()}
    return {p:v}
A,B=flat(a),flat(b); K=list(dict.fromkeys([*A,*B])); d=[k for k in K if A.get(k,'<缺>')!=B.get(k,'<缺>')]
print(f'共 {len(K)} 项，一致 {len(K)-len(d)}，不同 {len(d)}')
for k in d: print(k,'\n   Chrome',str(A.get(k,'<缺>'))[:lim],'\n   Moli  ',str(B.get(k,'<缺>'))[:lim])
