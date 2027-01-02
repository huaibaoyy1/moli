# 标准清单（WPT interfaces 与全部用例目录）对照已测内容，机械列出没测的
import re,json,glob,collections
S='wpt/src/';src=''.join(open(f).read() for f in['perm2/sets.js','perm2/csp.cjs','perm2/act.cjs','perm2/probe.js','perm2/run.cjs'])
def cov(n,xs):
    miss=[x for x in xs if not re.search(r'(?<![\w-])'+re.escape(x)+('' if x.endswith('-') else r'(?![\w-])'),src,re.I)];print(f'{n}: {len(xs)-len(miss)}/{len(xs)}，没测：',' '.join(miss) or '无')
idl=''.join(open(f).read() for f in glob.glob(S+'interfaces/*.idl'));at=set()
for m in re.finditer(r'(?:partial )?interface (?:mixin )?HTMLIFrameElement[^{]*\{(.*?)\n\};',idl,re.S):at|=set(re.findall(r'attribute [\w ?]+? (\w+);',m[1]))
cov('iframe 属性',sorted(at))
cov('sandbox 开关','allow-downloads allow-forms allow-modals allow-orientation-lock allow-pointer-lock allow-popups allow-popups-to-escape-sandbox allow-presentation allow-same-origin allow-scripts allow-storage-access-by-user-activation allow-top-navigation allow-top-navigation-by-user-activation allow-top-navigation-to-custom-protocols'.split())
cov('referrerpolicy 取值','no-referrer no-referrer-when-downgrade same-origin origin strict-origin origin-when-cross-origin strict-origin-when-cross-origin unsafe-url'.split())
cov('CSP 指令','default-src script-src script-src-elem script-src-attr style-src style-src-elem style-src-attr img-src font-src connect-src media-src object-src frame-src child-src worker-src manifest-src base-uri form-action frame-ancestors sandbox report-uri report-to upgrade-insecure-requests require-trusted-types-for trusted-types'.split())
cov('CSP 来源写法',"'none' 'self' 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval' 'trusted-types-eval' 'unsafe-hashes' 'strict-dynamic' 'report-sample' 'nonce- 'sha256- data: blob: https:".split())
cov('响应头','content-security-policy content-security-policy-report-only x-frame-options permissions-policy feature-policy cross-origin-embedder-policy cross-origin-opener-policy cross-origin-resource-policy referrer-policy document-policy origin-agent-cluster content-type content-disposition refresh clear-site-data'.split())
s=json.load(open('wpt/sum.json'));g=collections.Counter();ran=collections.Counter()
R=set();[R.update(json.load(open(f))) for f in glob.glob('wpt/r-*.json')]
for k in s:
    p=k.split('/')
    if p[1]=='content-security-policy' or k.startswith('/html/browsers/') and re.search('iframe|frame|sandbox|srcdoc|windows|origin',k) or k.startswith('/referrer-policy/') or re.search(r'srcdoc',k):
        d='/'.join(p[1:3]);g[d]+=1;ran[d]+=k in R
print('WPT 相关目录（已跑/总数）');print('  '.join(f'{d} {ran[d]}/{n}' for d,n in g.most_common(60)))
