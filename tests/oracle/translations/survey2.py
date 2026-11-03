import json, os, re, collections
ROOT = '.local/oracle-install/media/lua/shared/Translate'
def load(l, f):
    p = f'{ROOT}/{l}/{f}'
    return json.load(open(p, encoding='utf-8')) if os.path.exists(p) else None
en = {f: load('EN', f) for f in os.listdir(f'{ROOT}/EN') if f.endswith('.json') and f != 'language.json'}
pat = collections.Counter()
ex = {}
for f, d in en.items():
    for k, v in d.items():
        for name, rx in [('pct_digit', r'%[1-9]'), ('pct_pct', r'%%'), ('pct_other', r'%[^1-9%]'), ('pct_end', r'%$'), ('br_lower', r'<br>'), ('br_upper', r'<BR>'), ('nl', '\n'), ('braces', r'\{\}'), ('LINE', r'<LINE>'), ('tab', '\t'), ('pct_d', r'%d'), ('pct_s', r'%s')]:
            if re.search(rx, v):
                pat[(f, name)] += 1; ex.setdefault((f, name), (k, v[:70]))
for key, c in sorted(pat.items()):
    print(key, c, ex[key])
