#!/usr/bin/env python3
"""Compare a language-switch probe run (gen_lang_probe.py) with the reference reader. usage: check_lang.py RUN_ID"""
import sys, glob, json, collections, os
sys.path.insert(0, os.path.dirname(__file__))
import translator_ref as T
PREFIX_FILES = None
def unesc(s):
    out, i = [], 0
    while i < len(s):
        if s[i] == '\\' and i + 1 < len(s):
            n = s[i + 1]
            out.append({'n': '\n', 'r': '\r', 't': '\t', '\\': '\\'}.get(n, '\\' + n)); i += 2
        else:
            out.append(s[i]); i += 1
    return ''.join(out)
run = sys.argv[1]
p = glob.glob(f'.local/golden/explore/{run}*')[0] + '/snapshots.jsonl'
lang = None; tables = {}; stats = collections.Counter(); bad = collections.defaultdict(list)
for l in open(p):
    d = json.loads(l)
    if d.get('kind') != 'out': continue
    parts = d['text'].split('\t')
    if parts[0] == 'LANG':
        lang = parts[1]; tables = {}
        if parts[2] != lang: bad['lang'].append((parts[1], parts[2]))
        continue
    if parts[0] != 'K': continue
    _, kind, f, key, val = parts[0], parts[1], parts[2], parts[3], '\t'.join(parts[4:])
    if f not in tables: tables[f] = T.build_table(f, lang)
    t = tables[f]
    got = None if val == '<nil>' else unesc(val)
    if kind == 'text':
        exp = T.get_text_noargs(t, key) if T.route(key) == f else None
    elif kind in ('recipe', 'group'):
        exp = t.get(key); exp = key if (exp is None or exp == '') else exp
    elif kind in ('item', 'evolved'):
        exp = t.get(key)
        if exp is None:
            stats['fallback_' + kind] += 1
            if got != key: stats['fallback_not_key_' + kind] += 1; bad['fb'].append((lang, f, key, got))
            continue
    elif kind == 'moveable':
        exp = t.get(key)
    stats[(lang, f, 'n')] += 1
    if got != exp:
        stats[(lang, f, 'diff')] += 1
        bad[(lang, f)].append((key, exp, got))
tot = sum(v for k, v in stats.items() if isinstance(k, tuple) and k[2] == 'n')
diff = sum(v for k, v in stats.items() if isinstance(k, tuple) and k[2] == 'diff')
print('compared', tot, 'differences', diff, {k: v for k, v in stats.items() if isinstance(k, str)})
for k, v in bad.items():
    print(k, len(v)); [print('   ', repr(x)[:300]) for x in v[:4]]
