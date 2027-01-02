import json,sys
def flat(x,p=()):
    if isinstance(x,dict):
        for k in x: yield from flat(x[k],p+(k,))
    elif isinstance(x,list) and x and isinstance(x[0],(dict,list)):
        for i,k in enumerate(x): yield from flat(k,p+(str(i),))
    else: yield p,json.dumps(x,ensure_ascii=False)
import re
N=lambda s:re.sub(r':\d{4,5}(?=\D)',':P',s)
c,b,m=[dict(flat(json.load(open(f)))) for f in sys.argv[1:4]]
n=old=bad=0
for k in c:
    if k not in m and len(sys.argv)>4: continue
    n+=1;o=N(b.get(k,'无'))!=N(c[k]);w=N(m.get(k,'无'))!=N(c[k]);old+=o;bad+=w
    if w: print(('仍不同 ' if o else '★退步 ')+' › '.join(k),'\n   C',c[k][:260],'\n   旧',b.get(k,'无')[:200],'\n   新',m.get(k,'无')[:260])
print('共',n,'修前不同',old,'现在不同',bad)
