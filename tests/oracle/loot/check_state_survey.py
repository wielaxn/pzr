#!/usr/bin/env python3
"""Checks the state our fills give one item of each of many item types against the stock's survey (runs `loot_r6` and `loot_r7`, probe `lt7_survey.lua`): per
item type and list, the shares of fills that leave the item below its maximum condition, part used, rotten, cooked or burnt are compared at 5 sigma, and per
class of item and list the means of condition (as a share of the maximum), uses left and wetness are compared within a tolerance. Our rows come from
crates/apps/client/tests/loot_fill.rs, one text line per (list, type): "list,type,n,condmax,condlt,condsum,uses_n,usedlt,usedsum,rotten,cooked,burnt,wetsum".
  python3 tests/oracle/loot/check_state_survey.py OURS.txt STOCK_RUN_DIR... [--verbose]"""
import collections
import glob
import json
import math
import sys

SIGMA = 5.0
# Class means are compared within this share of the scale of the statistic (a share of the maximum condition, of the uses, 100 for wetness).
MEAN_TOLERANCE = 0.03


def load_stock(dirs):
    stock = {}
    for d in dirs:
        for path in glob.glob(d + '/2026*/out.jsonl') + glob.glob(d + '/out.jsonl'):
            for line in open(path):
                r = json.loads(line)
                if r.get('kind') == 'lt7' and r.get('n', 0) > 0:
                    stock[(r['fs'], r['t'])] = r
    return stock


def load_ours(path):
    ours = {}
    for line in open(path):
        f = line.strip().split(',')
        if len(f) < 13:
            continue
        v = [float(x) for x in f[2:]]
        keys = ['n', 'cmax', 'condlt', 'condsum', 'uses_n', 'usedlt', 'usedsum', 'rotten', 'cooked', 'burnt', 'wetsum']
        ours[(f[0], f[1])] = dict(zip(keys, v))
    return ours


def share_differs(x1, n1, x2, n2):
    p1, p2 = x1 / n1, x2 / n2
    p = (x1 + x2) / (n1 + n2)
    band = SIGMA * math.sqrt(max(p * (1 - p), 1e-9) * (1 / n1 + 1 / n2)) + 1.0 / min(n1, n2)
    return abs(p1 - p2) > band, p1, p2


def main():
    ours = load_ours(sys.argv[1])
    stock = load_stock([a for a in sys.argv[2:] if not a.startswith('--')])
    verbose = '--verbose' in sys.argv
    compared = bad = missing = 0
    groups = collections.defaultdict(lambda: collections.defaultdict(lambda: [0.0, 0.0, 0.0, 0.0]))
    for key, a in sorted(ours.items()):
        b = stock.get(key)
        if b is None:
            missing += 1
            continue
        fs, t = key
        pairs = [('cond<max', a['condlt'], b['condlt']), ('rotten', a['rotten'], b['rotten']),
                 ('cooked', a['cooked'], b['cooked']), ('burnt', a['burnt'], b['burnt'])]
        if b.get('uses', 0) > 0:
            pairs.append(('used<1', a['usedlt'], b['usedlt']))
        for name, xa, xb in pairs:
            compared += 1
            is_bad, p1, p2 = share_differs(xa, a['n'], xb, b['n'])
            if is_bad:
                bad += 1
                print(f'DIFF {fs} {t} {name}: ours {p1:.3f} stock {p2:.3f}')
            elif verbose:
                print(f'ok   {fs} {t} {name}: ours {p1:.3f} stock {p2:.3f}')
        g = groups[(fs, b.get('cls'))]
        if b['cmax']:
            g['cond'][0] += a['condsum'] / a['n'] / max(a['cmax'], 1)
            g['cond'][1] += b['condmean'] / b['cmax']
            g['cond'][2] += 1
        if b.get('uses', 0) > 0:
            g['used'][0] += a['usedsum'] / max(a['uses_n'], 1)
            g['used'][1] += b['usedmean']
            g['used'][2] += 1
        if b.get('wet') is not None:
            g['wet'][0] += a['wetsum'] / a['n'] / 100.0
            g['wet'][1] += b['wet'] / 100.0
            g['wet'][2] += 1
    for (fs, cls), g in sorted(groups.items(), key=lambda kv: (kv[0][0], str(kv[0][1]))):
        for name, (sa, sb, n, _) in g.items():
            if n < 5:
                continue
            compared += 1
            ma, mb = sa / n, sb / n
            if abs(ma - mb) > MEAN_TOLERANCE:
                bad += 1
                print(f'DIFF {fs} class {cls} mean {name}: ours {ma:.3f} stock {mb:.3f} ({int(n)} types)')
            elif verbose:
                print(f'ok   {fs} class {cls} mean {name}: ours {ma:.3f} stock {mb:.3f} ({int(n)} types)')
    print(f'item state by type (ours against the stock survey): {len(ours)} (list, type) pairs, {missing} without a stock row, '
          f'{compared} statistics compared, {bad} differing')
    return 0 if bad == 0 and ours else 1


if __name__ == '__main__':
    sys.exit(main())
