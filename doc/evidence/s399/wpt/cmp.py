import json,sys,collections,re
# python3 cmp.py 结果... ：只算 Chrome 通过的子项，看 Moli 通过多少
C=json.load(open('chrome.json'));drv=set('/'+l.strip() for l in open('driver.txt'));R={}
for f in sys.argv[1:]:R.update(json.load(open(f)))
N={0:'PASS',1:'FAIL',2:'TIMEOUT',3:'NOTRUN',4:'PRECONDITION_FAILED'}
src=lambda k:re.sub(r'\?.*','',k)
def isdrv(k):
    s=src(k);return any(x in drv for x in(s,s.replace('.any.html','.any.js').replace('.window.html','.window.js'),re.sub(r'\.any\..*','.any.js',s),s.replace('.https.any.html','.https.any.js')))
dirs=['html/browsers/sandboxing','html/semantics/embedded-content/the-iframe-element','permissions-policy','x-frame-options','content-security-policy/sandbox','content-security-policy/inheritance','content-security-policy/frame-ancestors','trusted-types']
T=[0]*6;fail={}
for d in dirs:
    a=[0]*6
    for k,v in R.items():
        if not k.startswith('/'+d+'/') or k not in C:continue
        if isdrv(k):a[4]+=1;continue
        good=[n for n,s in C[k]['t'].items() if s=='PASS']
        m={n:N.get(s) for n,s,_ in v['r']['t']} if v.get('r') else {}
        ok=[n for n in good if m.get(n)=='PASS'];a[0]+=1;a[1]+=len(ok)==len(good);a[2]+=len(good);a[3]+=len(ok)
        if len(ok)<len(good):
            a[5]+=not v.get('r');msg={n:x for n,_,x in v['r']['t']} if v.get('r') else {}
            fail[k]=('崩溃' if v.get('crash') else '进程卡死' if v.get('hang') else '无结果' if not v.get('r') else '',len(good)-len(ok),len(good),[(n,m.get(n),(msg.get(n) or '')[:160]) for n in good if n not in ok][:3])
    print(f'{d}: 用例 {a[1]}/{a[0]}  子项 {a[3]}/{a[2]}  无结果 {a[5]}  需驱动未计 {a[4]}');T=[x+y for x,y in zip(T,a)]
print(f'合计: 用例 {T[1]}/{T[0]}  子项 {T[3]}/{T[2]}  无结果 {T[5]}  需驱动未计 {T[4]}')
json.dump(fail,open('fail.json','w'),ensure_ascii=False,indent=0)
