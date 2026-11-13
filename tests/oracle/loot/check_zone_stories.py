#!/usr/bin/env python3
"""Summarise st2_zone: what each zone story spawned per rep (zombies, corpses, ground items, objects). usage: check_zone_stories.py RUN_DIR"""
import json, sys, glob, collections
fn = glob.glob(sys.argv[1] + '/out.jsonl')[0]
rows = [json.loads(l) for l in open(fn)]
def d(x): return x if isinstance(x, dict) else {}
by = collections.defaultdict(list)
for r in rows:
    if r['kind'] == 'st2_sites': print('sites', r['n'], r['bot'])
    if r['kind'] == 'st2_rep': by[r['story']].append(r)
for s, l in by.items():
    errs = [x['err'] for x in l if not x['ok']]
    z = [x['zombies'] for x in l]; c = [x['corpses'] for x in l]
    it = collections.Counter(); ob = collections.Counter()
    for x in l:
        for k, v in d(x['items']).items(): it[k] += v
        for k, v in d(x['objs']).items(): ob[k] += v
    print('%-26s reps=%d err=%s zombies=%s corpses=%s items/rep=%s objs/rep=%.1f' % (s, len(l), (errs[:1] or ''), z, c, {k: round(v / len(l), 1) for k, v in it.most_common(4)}, sum(ob.values()) / len(l)))
