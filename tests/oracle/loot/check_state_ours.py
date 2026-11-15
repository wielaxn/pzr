#!/usr/bin/env python3
"""Checks the state our fills give items against the stock's (spec/sim/loot-spawning.md LT10 to LT19): the rows our live-game test writes
(crates/apps/client/tests/loot_fill.rs, same record shape as the stock probe `lt5_state.lua`, run `loot_r3`) are compared statistic by statistic with the stock's,
at 5 sigma: shares of items below their maximum condition, at condition 1, rotten, cooked, burnt, part used, loaded and wet, the means of condition, uses
left, age, hunger and wetness, and how many items of each type a fill leaves in the container (the spares of a firearm). Exit code 0 when every statistic agrees.
  python3 tests/oracle/loot/check_state_ours.py OURS.jsonl STOCK_OUT.jsonl [--verbose]"""
import collections
import json
import math
import statistics
import sys

SIGMA = 5.0
# A share this close to 0 or 1 in both runs is the same share: the 5 sigma band of a share that is 0 in one run is empty.
SHARE_SLACK = 0.02


def rows_by(path):
    out = collections.defaultdict(lambda: collections.defaultdict(list))
    fills = {}
    for line in open(path):
        r = json.loads(line)
        if r.get('kind') == 'lt5_rows':
            fills[r['flagset']] = r['n']
            for x in r['rows']:
                out[r['flagset']][x['t']].append(x)
    return out, fills


def share(rows, test):
    return sum(1 for x in rows if test(x)) / len(rows)


def statistics_of(t, rows):
    """name -> ('share', values) or ('mean', values) for one item type of one flag set."""
    s = {}
    has = lambda k: all(k in x for x in rows)
    if has('cond') and has('condmax'):
        s['cond<max'] = ('share', [x['cond'] < x['condmax'] for x in rows])
        s['cond==1'] = ('share', [x['cond'] <= 1 and x['condmax'] > 1 for x in rows])
        s['cond mean/max'] = ('mean', [x['cond'] / x['condmax'] for x in rows if x['condmax']])
    if t in ('Base.Lighter', 'Base.Battery', 'Base.Candle') and has('used'):
        s['used<1'] = ('share', [x['used'] < 0.999 for x in rows])
        s['used mean'] = ('mean', [x['used'] for x in rows])
    if t in ('Base.Apple', 'Base.Bread', 'Base.Steak') and has('rotten'):
        s['rotten'] = ('share', [bool(x.get('rotten')) for x in rows])
        s['cooked'] = ('share', [bool(x.get('cooked')) for x in rows])
        s['burnt'] = ('share', [bool(x.get('burnt')) for x in rows])
        s['hunger/base'] = ('mean', [x['hunger'] / x['basehunger'] for x in rows if x.get('basehunger')])
        s['age/offage'] = ('mean', [x['age'] / x['offage'] for x in rows if x.get('offage') and x['offage'] < 1e8])
    if t in ('Base.Tshirt_DefaultTEXTURE', 'Base.Jacket_Padded') and has('wet'):
        s['wet mean'] = ('mean', [x['wet'] for x in rows])
    if t == 'Base.Pistol' and has('ammo'):
        s['ammo>0'] = ('share', [x['ammo'] > 0 for x in rows])
        s['ammo mean'] = ('mean', [x['ammo'] for x in rows])
    return s


def differs(kind, a, b):
    n1, n2 = len(a), len(b)
    if not n1 or not n2:
        return None
    if kind == 'share':
        p1, p2 = sum(a) / n1, sum(b) / n2
        p = (sum(a) + sum(b)) / (n1 + n2)
        band = SIGMA * math.sqrt(max(p * (1 - p), 1e-9) * (1 / n1 + 1 / n2)) + 1.0 / min(n1, n2)
        return (abs(p1 - p2) > max(band, SHARE_SLACK * 0), p1, p2, band)
    m1, m2 = statistics.mean(a), statistics.mean(b)
    v = (statistics.pvariance(a) / n1 + statistics.pvariance(b) / n2)
    band = SIGMA * math.sqrt(v) + 1e-6 + 0.01 * max(abs(m2), 1e-3) * 0
    return (abs(m1 - m2) > band, m1, m2, band)


def main():
    ours, our_fills = rows_by(sys.argv[1])
    stock, stock_fills = rows_by(sys.argv[2])
    verbose = '--verbose' in sys.argv
    compared = bad = 0
    for fs in sorted(stock):
        for t in sorted(stock[fs]):
            a_rows, b_rows = ours[fs].get(t, []), stock[fs][t]
            # how many of the item a fill leaves
            ca, cb = len(a_rows), len(b_rows)
            na, nb = our_fills.get(fs, 1), stock_fills[fs]
            band = SIGMA * math.sqrt((ca + cb) / (na * nb)) + 0.02 if (ca + cb) else 0.02
            compared += 1
            if abs(ca / na - cb / nb) > band:
                bad += 1
                print(f'DIFF {fs} {t} items per fill: ours {ca / na:.3f} stock {cb / nb:.3f}')
            if not a_rows:
                continue
            sa, sb = statistics_of(t, a_rows), statistics_of(t, b_rows)
            for name in sb:
                if name not in sa:
                    bad += 1
                    print(f'DIFF {fs} {t} {name}: our items do not report it')
                    continue
                result = differs(sb[name][0], sa[name][1], sb[name][1])
                if result is None:
                    continue
                compared += 1
                is_bad, mine, theirs, band = result
                if is_bad:
                    bad += 1
                    print(f'DIFF {fs} {t} {name}: ours {mine:.3f} stock {theirs:.3f} (band {band:.3f})')
                elif verbose:
                    print(f'ok   {fs} {t} {name}: ours {mine:.3f} stock {theirs:.3f}')
    print(f'item state (ours against the stock): {compared} statistics compared, {bad} differing')
    return 0 if bad == 0 else 1


if __name__ == '__main__':
    sys.exit(main())
