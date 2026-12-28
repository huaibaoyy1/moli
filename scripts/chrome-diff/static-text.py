"""列出源码里会抛给网页、但 Chrome 二进制中找不到的报错文字，即疑似 Moli 自造的文字。

用法（在仓库根目录执行）：
    strings -n 6 <chrome 可执行文件> > chrome.txt
    python3 scripts/chrome-diff/static-text.py chrome.txt

只看文字是否存在，不判断用得对不对；V8 内建报错和按片段拼接的文字可能误报，需再用 error-text 用例核对。
"""
import re,os,sys
C=open(sys.argv[1],encoding='utf8',errors='ignore').read()
LIT=re.compile(r'"((?:[^"\\]|\\.)*)"',re.S)
CALL=re.compile(r'\b(throw_type_error|throw_range_error|throw_dom_exception\w*|throw_error_with\w*|throw_plain|throw_syntax_error|new_dom_exception_value|worker_dom_exception_value|dom_exception_value|type_error|range_error|WebIdlError::custom(?:_message)?|type_error_value|syntax_error\w*|reject_with_\w+)\s*\(')
rows={}
for root in ('moli-renderer-v8/src','moli-webidl/src','moli-streams/src','moli-webcrypto/src','moli-v8-util/src','moli-indexeddb/src'):
    for d,_,fs in os.walk(root):
        if 'tests' in d: continue
        for f in fs:
            if not f.endswith('.rs') or 'tests' in f: continue
            p=d+'/'+f
            if '/huaibao' in p or 'webidl_debug' in p: continue
            t=open(p).read(); t=re.split(r'#\[cfg\(test\)\]\s*\nmod tests',t)[0]
            for m in CALL.finditer(t):
                i=m.end(); dep=1; k=i; ins=False
                while k<len(t) and dep and k<i+900:
                    c=t[k]
                    if ins:
                        if c=='\\': k+=1
                        elif c=='"': ins=False
                    elif c=='"': ins=True
                    elif c=='(': dep+=1
                    elif c==')': dep-=1
                    k+=1
                for l in LIT.finditer(t[i:k]):
                    s=l.group(1).replace('\\"','"').replace("\\n","\n"); s=re.sub(r'\\\s*\n\s*','',s)
                    if len(s)<12 or ' ' not in s: continue
                    body=re.sub(r"^Failed to (?:execute|construct|set|read)[^:]*: ",'',s)
                    parts=[q.strip(" .,:;()'\"`") for q in re.split(r"\{[^}]*\}|'[^']*'|\"[^\"]*\"|\b\d+\b",body)]
                    parts=[q for q in parts if len(q)>7]
                    if all(q in C for q in parts): continue
                    rows.setdefault(s,[]).append(f"{p.replace('moli-renderer-v8/src/','')}:{t.count(chr(10),0,m.start())+1}")
print(len(rows))
for s,ps in sorted(rows.items(),key=lambda x:x[1][0]): print(ps[0],f'×{len(ps)}',s[:150].replace('\n',' '))
