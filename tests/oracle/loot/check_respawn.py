#!/usr/bin/env python3
"""Summarise a lr1_respawn run: per phase and group, how many containers changed (refilled), flag changes, and the added item counts.
usage: check_respawn.py RUN_DIR_OR_JSONL"""
import json, sys, glob, collections
p = sys.argv[1]
fn = p if p.endswith('.jsonl') else glob.glob(p + '/out.jsonl')[0]
rows = [json.loads(l) for l in open(fn)]
groups = {}
phases = []
prev = None
for r in rows:
    k = r.get('kind')
    if k == 'groups':
        groups = {i + 1: g for i, g in enumerate(r['rows'])}
        print('groups', r.get('tag'))
    if k == 'state':
        phases.append(r)
def idx(st):
    return {x['i']: x for x in st['rows']}
prepared = None
for ph in phases:
    tag = ph['tag']
    if tag.endswith('_prepared'):
        prepared = idx(ph)
        continue
    if prepared is None or not groups:
        continue
    cur = idx(ph)
    agg = collections.defaultdict(lambda: collections.Counter())
    added = collections.defaultdict(list)
    for i, g in groups.items():
        a, b = prepared.get(i), cur.get(i)
        if not a or not b:
            continue
        key = g['group']
        agg[key]['n'] += 1
        if b['n'] > a['n']:
            agg[key]['grew'] += 1
            added[key].append(b['n'] - a['n'])
        if b['n'] < a['n']:
            agg[key]['shrank'] += 1
        if a['lo'] and not b['lo']:
            agg[key]['looted_cleared'] += 1
    print('PHASE', tag, 'wa=%.1f' % ph['wa'])
    for key in sorted(agg):
        c = agg[key]
        ad = added[key]
        print('   %-22s n=%3d grew=%3d shrank=%d lootedCleared=%3d meanAdded=%s' % (key, c['n'], c['grew'], c['shrank'], c['looted_cleared'], ('%.2f' % (sum(ad) / len(ad))) if ad else '-'))
