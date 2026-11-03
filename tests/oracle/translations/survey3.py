import json, os, collections
ROOT = '.local/oracle-install/media/lua/shared/Translate'
langs = sorted(d for d in os.listdir(ROOT) if os.path.isdir(f'{ROOT}/{d}'))
def load(l, f):
    p = f'{ROOT}/{l}/{f}'
    return json.load(open(p, encoding='utf-8')) if os.path.exists(p) else None
files = [f for f in os.listdir(f'{ROOT}/EN') if f.endswith('.json') and f != 'language.json']
print('lang  keys_missing_vs_EN  extra_keys_not_in_EN  empty_values  files_missing')
for l in langs:
    miss = extra = empty = fmiss = 0
    for f in files:
        en = load('EN', f); o = load(l, f)
        if o is None: fmiss += 1; miss += len(en); continue
        miss += len(set(en) - set(o)); extra += len(set(o) - set(en)); empty += sum(1 for v in o.values() if v == '')
    print(f'{l:6} {miss:7} {extra:6} {empty:7} {fmiss}')
