#!/usr/bin/env python3
"""Summarise bs1_building_stories: validity of each story on each building and the deltas of each direct run. usage: check_building_stories.py RUN_DIR"""
import json, sys, glob, collections
fn = glob.glob(sys.argv[1] + '/out.jsonl')[0]
rows = [json.loads(l) for l in open(fn)]
def d(x): return x if isinstance(x, dict) else {}
for r in rows:
    k = r['kind']
    if k == 'bs1_buildings':
        print('buildings', r['n'], 'bot', r['bot'])
        for i, b in enumerate(r['b']): print('  b%d rooms=%s %s explored=%s rural=%s' % (i + 1, b['rooms'], sorted(set(b['names']))[:6], b['allExplored'], b['rural']))
    if k == 'bs1_valid':
        print('RB validity (building index list of valid):')
        for s in r['rows']:
            v = s['v']; print('  %-28s valid on %s' % (s['name'], [i + 1 for i, x in enumerate(v) if x == 1]))
    if k == 'bs1_rds_list':
        print('RDS list (name chance minD maxD unique rat, valid on):')
        for s in r['rows']:
            print('  %-34s w=%s min=%s max=%s uniq=%s rat=%s valid=%s' % (s.get('name'), s.get('chance'), s.get('minD'), s.get('maxD'), s.get('unique'), s.get('rat'), [i + 1 for i, x in enumerate(s['v']) if x == 1]))
def show(kind):
    by = collections.defaultdict(list)
    for r in rows:
        if r['kind'] == kind: by[str(r.get('story'))].append(r)
    for s, l in by.items():
        if l[0].get('none'): print('  %-34s no valid building' % s); continue
        out = []
        for x in l:
            dd = d(x['delta'])
            keys = ['zombies', 'corpses', 'fires', 'floorItems', 'smashed', 'barricades', 'doorsDestroyed', 'doorsOpen', 'containerItems', 'toiletPaper']
            out.append('b%s %s err=%s' % (x['b'], ' '.join('%s%+d' % (k[:5], dd.get(k, 0)) for k in keys if dd.get(k, 0)), (x.get('err') or '')[:50]))
        print('  %-34s %s' % (s, ' | '.join(out)))
print('RB runs:'); show('bs1_rb')
print('RDS runs:'); show('bs1_rds')
