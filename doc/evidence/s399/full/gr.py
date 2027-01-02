import json,collections,sys,re
rows=json.load(open('rows.json'));bad={'沙箱2›沙箱+allow','沙箱2›沙箱 blob'}
g=collections.defaultdict(list)
for k,t,c,m,fs in rows:
    if k.startswith('功能'):continue
    fs=tuple(f for f in fs if f not in bad)
    if not fs:continue
    g[(fs,t)].append((k,c,m))
import itertools
tot=0
for (fs,t),v in sorted(g.items(),key=lambda x:-len(x[0][0])*1):
    tot+=1
    names=[f.split('›')[1] for f in fs]
    if len(sys.argv)>1 and not any(sys.argv[1] in f for f in fs):continue
    print(f'## {t} | {len(fs)} 种设置:',' , '.join(names[:int(sys.argv[2]) if len(sys.argv)>2 else 7]),'…' if len(names)>7 else '')
    for k,c,m in v:print('   ',k,'| C',c[:110],'| M',m[:70])
print(tot)
