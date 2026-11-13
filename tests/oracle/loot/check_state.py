#!/usr/bin/env python3
"""Summarise lt5_state (state of items at spawn by list flags) and zw1_attached (weapons attached to zombies). usage: check_state.py RUN_DIR"""
import json, sys, glob, collections, statistics
fn = glob.glob(sys.argv[1] + '/out.jsonl')[0]
rows = [json.loads(l) for l in open(fn)]
def fr(l, f): return sum(1 for x in l if f(x)) / len(l)
for r in rows:
    k = r['kind']
    if k == 'lt5_sq': print(r)
    if k == 'lt5_rows':
        by = collections.defaultdict(list)
        for x in r['rows']: by[x['t']].append(x)
        print('== flagset', r['flagset'], 'items per fill %.2f' % (len(r['rows']) / r['n']))
        for t, l in sorted(by.items()):
            s = '  %-26s n=%3d' % (t, len(l))
            if t in ('Base.Hammer', 'Base.Axe', 'Base.Screwdriver', 'Base.Pistol'):
                s += ' cond<max %.2f cond==1 %.2f mean %.2f/%s' % (fr(l, lambda x: x['cond'] < x['condmax']), fr(l, lambda x: x['cond'] <= 1), statistics.mean(x['cond'] for x in l), l[0]['condmax'])
            if t in ('Base.Lighter', 'Base.Battery', 'Base.Candle'):
                u = [x['used'] for x in l]
                s += ' used<1 %.2f mean %.3f min %.3f' % (fr(l, lambda x: x['used'] < 0.999), statistics.mean(u), min(u))
            if t in ('Base.Apple', 'Base.Bread', 'Base.Steak', 'Base.TinnedBeans'):
                s += ' rotten %.2f cooked %.2f burnt %.2f age/offage %.2f hunger/base %.2f' % (fr(l, lambda x: x.get('rotten')), fr(l, lambda x: x.get('cooked')), fr(l, lambda x: x.get('burnt')), statistics.mean((x['age'] / x['offage']) if x.get('offage') and x['offage'] < 1e8 else 0 for x in l), statistics.mean(x['hunger'] / x['basehunger'] if x.get('basehunger') else 0 for x in l))
            if t == 'Base.Pistol':
                s += ' ammo>0 %.2f mean %.2f' % (fr(l, lambda x: x.get('ammo', 0) > 0), statistics.mean(x.get('ammo', 0) for x in l))
            if t.startswith('Base.Tshirt') or t.startswith('Base.Jacket'):
                s += ' wet %.2f dirt %.2f cond<max %.2f' % (statistics.mean(x.get('wet', 0) for x in l), statistics.mean(x.get('dirt', 0) for x in l), fr(l, lambda x: x['cond'] < x['condmax']))
            print(s)
    if k == 'lt5_age':
        by = collections.defaultdict(list)
        for x in r['rows']: by[x['t']].append(x)
        out = []
        for t, l in sorted(by.items()):
            out.append('%s: rotten %.2f age %.2f (off %.1f)' % (t.split('.')[1], fr(l, lambda x: x.get('rotten')), statistics.mean(x['age'] for x in l), l[0].get('offage', -1)))
        print('AGE %s wa=%.1f h (%.1f d): ' % (r['key'], r['wa'], r['wa'] / 24) + ' | '.join(out))
    if k == 'zw1_sq': print(r)
    if k == 'zw1_err': print(r)
    if k == 'zw1_batch':
        rs = r['rows']
        locs = collections.Counter(i['loc'] for x in rs for i in x['items'])
        ts = collections.Counter(i['t'] for x in rs for i in x['items'])
        print('ZW1', r['tag'], 'zombies', r['total'], 'with', r['with'], '%.3f' % (r['with'] / max(1, r['total'])), 'days %.1f' % r['days'], dict(locs), ts.most_common(8))
