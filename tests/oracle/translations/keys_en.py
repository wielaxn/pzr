import json, os, re, collections
ROOT = '.local/oracle-install/media/lua/shared/Translate/EN'
for f in sorted(os.listdir(ROOT)):
    if not f.endswith('.json') or f == 'language.json' : continue
    d = json.load(open(f'{ROOT}/{f}', encoding='utf-8'))
    pre = collections.Counter()
    for k in d:
        m = re.match(r'^([A-Za-z]+_?)', k)
        pre[m.group(1) if m else '?'] += 1
    print(f, len(d), dict(pre.most_common(6)), list(d)[:3])
