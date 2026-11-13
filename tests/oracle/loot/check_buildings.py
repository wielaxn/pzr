#!/usr/bin/env python3
"""Summarise bc1_census runs (buildings after the first load, by SurvivorHouseChance). usage: check_buildings.py RUN_DIR [RUN_DIR ...]"""
import json, sys, glob, collections, statistics
def load(d):
    fn = glob.glob(d + '/out.jsonl')[0]
    for l in open(fn):
        r = json.loads(l)
        if r['kind'] == 'bc1': return r
def residential(b): return any(n in ('bedroom', 'bathroom', 'kitchen', 'livingroom') for n in (b['roomnames'] or [])) and 'bedroom' in b['roomnames'] and 'bathroom' in b['roomnames'] and ('kitchen' in b['roomnames'] or 'livingroom' in b['roomnames'])
for d in sys.argv[1:]:
    r = load(d)
    rows = [b for b in r['rows'] if b.get('streamed') is not False]
    print('RUN', d.split('/')[-2], 'opts', r['opts'], 'bot', r['bot'], 'buildings', len(rows))
    ordinary = [b for b in rows if residential(b)]
    print('  ordinary houses (bedroom+bathroom+kitchen|livingroom): %d' % len(ordinary))
    def frac(l, f): return '%d/%d=%.2f' % (sum(1 for b in l if f(b)), len(l), sum(1 for b in l if f(b)) / max(1, len(l)))
    for label, l in (('all', rows), ('houses', ordinary)):
        print('  [%s] allExplored %s | alarmed %s | zombies>0 %s | corpses>0 %s | fires>0 %s | windowsSmashed>0 %s | barricades>0 %s | toiletPaper>=10 %s' % (
            label, frac(l, lambda b: b['allExplored']), frac(l, lambda b: b['alarmed']), frac(l, lambda b: b['zombies'] > 0), frac(l, lambda b: b['corpses'] > 0), frac(l, lambda b: b['fires'] > 0),
            frac(l, lambda b: b['windowsSmashed'] > 0), frac(l, lambda b: b['barricades'] > 0), frac(l, lambda b: b['toiletPaper'] >= 10)))
    do = sum(b['doorsOpen'] for b in ordinary); di = sum(b['doorsInterior'] for b in ordinary); dt = sum(b['doors'] for b in ordinary)
    print('  houses: doors open %d of %d (interior %d); floor items per house %.2f; container items per house %.1f; newchunk %s' % (do, dt, di, statistics.mean([b['floorItems'] for b in ordinary] or [0]), statistics.mean([b['containerItems'] for b in ordinary] or [0]), frac(rows, lambda b: b['newchunk'])))
    odd = [b for b in rows if b['fires'] > 3 or b['corpses'] > 0 or b['barricades'] > 2 or b['toiletPaper'] >= 10 or b['windowsSmashed'] > 2]
    for b in odd[:20]:
        print('   odd', (b['x'], b['y']), 'rooms', b['rooms'], sorted(set(b['roomnames']))[:5], 'zombies', b['zombies'], 'corpses', b['corpses'], 'fires', b['fires'], 'smash', b['windowsSmashed'], 'barr', b['barricades'], 'tp', b['toiletPaper'], 'explored', b['allExplored'])
