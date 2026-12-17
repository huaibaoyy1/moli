"""逐项比较 Chromium 与 Moli 的对照 JSON：按叶子路径列出相同/不同。用法：python3 oracle-diff.py chromium.json moli.json"""
import json, sys
a, b = (json.load(open(f)) for f in sys.argv[1:3])
IGNORE = {'browser', 'collectedAt'}

def leaves(v, path=''):
    if isinstance(v, dict):
        for k, x in v.items():
            yield from leaves(x, f'{path}.{k}' if path else k)
    else:
        yield path, v

la, lb = dict(leaves(a)), dict(leaves(b))
same = diff = 0
for k in sorted(set(la) | set(lb), key=lambda k: list(la).index(k) if k in la else 10**6):
    if k.split('.')[0] in IGNORE:
        continue
    va, vb = la.get(k, '<缺>'), lb.get(k, '<缺>')
    if va == vb:
        same += 1
    else:
        diff += 1
        print(f'DIFF {k}: chromium={json.dumps(va, ensure_ascii=False)} moli={json.dumps(vb, ensure_ascii=False)}')
print(f"相同 {same} 项，不同 {diff} 项；{a.get('browser', sys.argv[1])} vs {b.get('browser', sys.argv[2])}")
