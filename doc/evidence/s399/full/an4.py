import json,sys
a,b=(json.load(open(x)) for x in sys.argv[1:3])
n=0
for k in a:
    x,y=a[k],b.get(k)
    if x==y:continue
    if isinstance(x,dict) and isinstance(y,dict):
        for kk in x:
            if x[kk]!=y.get(kk):
                if ' | ' in str(x[kk]):
                    p,q=x[kk].split(' | '),str(y.get(kk)).split(' | ');d=[(i,j) for i,j in zip(p,q) if i!=j]
                    c,m=' | '.join(i for i,_ in d),' | '.join(j for _,j in d)
                else:c,m=x[kk],y.get(kk)
                n+=1;print(f'{k} · {kk}\n    C {str(c)[:330]}\n    M {str(m)[:330]}')
    else:n+=1;print(f'{k}\n    C {str(x)[:330]}\n    M {str(y)[:330]}')
print('不同',n)
