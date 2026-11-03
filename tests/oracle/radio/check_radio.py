#!/usr/bin/env python3
"""Compare a radio dump run (probes/r1_dump_body.lua) with the reference reader. usage: check_radio.py RUN [--mods DIR_OF_XML ...]"""
import sys, glob, json, collections, os
sys.path.insert(0, os.path.dirname(__file__))
import radio_ref as R
def unesc(s):
    out, i = [], 0
    while i < len(s):
        if s[i] == '\\' and i + 1 < len(s):
            out.append({'n': '\n', 'r': '\r', 't': '\t', '\\': '\\'}.get(s[i+1], '\\' + s[i+1])); i += 2
        else: out.append(s[i]); i += 1
    return ''.join(out)
run = sys.argv[1]
extra = [a for a in sys.argv[2:] if not a.startswith('--')]
p = glob.glob(f'.local/golden/explore/{run}*')[0] + '/snapshots.jsonl'
rows = [json.loads(l)['text'].split('\t') for l in open(p) if json.loads(l).get('kind') == 'out']
STOCK = '.local/oracle-install/media/radio/RadioData.xml'
import translator_ref as T
table = T.build_table('RadioData', 'EN')
chans = {}
order = []
for path, vanilla in [(STOCK, True)] + [(e, False) for e in extra]:
    try:
        rd, guid = R.read_file(path)
        cs, _ = R.load_channels(rd, table)
    except R.Invalid:
        continue
    for c in cs:
        c['vanilla'] = vanilla
        old = chans.get(c['freq'])
        if old is not None and (not old['vanilla'] or c['vanilla']): continue
        if old is None: order.append(c['freq'])
        chans[c['freq']] = c
got = collections.defaultdict(dict); gorder = []
seg = collections.Counter()
for r in rows:
    k = r[0]
    if k == 'C':
        f = int(r[1]); gorder.append(f); got[f]['C'] = r; got[f]['S'] = {}; cur = f
    elif k == 'S' and len(r) > 3: got[int(r[1])]['S'][r[2]] = dict(row=r, B=[], X=[])
    elif k == 'X': got[int(r[1])]['S'][r[2]]['X'].append(r)
    elif k == 'B': got[int(r[1])]['S'][r[2]]['B'].append(dict(row=r, L=[]))
    elif k == 'L': got[int(r[1])]['S'][r[2]]['B'][int(r[3]) - 1]['L'].append(r)
    elif k == 'G': seg[(r[6], 'adv' if r[1:3] and False else '')] += 1
diff = collections.Counter(); msgs = []; loops = collections.defaultdict(collections.Counter)
def d(what, a, b):
    if a != b:
        diff[what] += 1
        if len(msgs) < 15: msgs.append(f'{what}: expected {a!r} got {b!r}')
# channels the shipped Lua adds after the files are read (dynamic emergency channel) are not file channels
gorder = [f for f in gorder if f in chans or got[f]['C'][5] != 'EMRG-711984']
nv = sum(1 for f in order if chans[f]['vanilla'])
d('vanilla channel order', order[:nv], gorder[:nv])          # file channels of mods come in the game's hash order
d('channel set', sorted(order), sorted(gorder))
d('channel count', len(chans), len(gorder))
nlines = 0
for f, c in chans.items():
    g = got.get(f)
    if not g: d('missing channel', f, None); continue
    C = g['C']
    d('name', c['name'], C[2]); d('category', c['cat'], C[3]); d('isTv', str(c['cat'] == 'Television').lower(), C[4]); d('guid', c['id'], C[5])
    d('vanilla', str(c['vanilla']).lower(), C[6])
    start = c['start']
    d('current script', start if start in c['scripts'] else '<nil>', C[7])
    if start in c['scripts']:
        sc = c['scripts'][start]
        lo, hi = sc['lo'], sc['hi']
        ok = (lo <= int(C[9]) < hi) if (lo != hi and lo <= hi) else int(C[9]) == lo
        d('max loops in range', True, ok)
    d('current loop', '1', C[8])
    if start in c['scripts']: loops[(c['scripts'][start]['lo'], c['scripts'][start]['hi'])][int(C[9])] += 1
    for name, sc in c['scripts'].items():
        gs = g['S'].get(name)
        if gs is None: d('script missing', name, None); continue
        row = gs['row']
        d('script guid', sc['id'], row[3]); d('loopmin', str(sc['lo']), row[4]); d('loopmax', str(sc['hi']), row[5])
        d('broadcast count', len(sc['broadcasts']), int(row[6])); d('exit count', len(sc['exits']), int(row[7]))
        for e, x in zip(sc['exits'], gs['X']):
            d('exit', (e['script'], str(e['chance']), str(e['delay'])), (x[3], x[4], x[5]))
        for b, gb in zip(sc['broadcasts'], gs['B']):
            br = gb['row']
            d('broadcast', (b['id'], str(b['start']), str(b['end']), str(len(b['lines']))), (br[4], br[5], br[6], br[7]))
            for l, gl in zip(b['lines'], gb['L']):
                nlines += 1
                d('line text', l['text'], unesc(gl[5]))
                d('line color', (l['r'], l['g'], l['b']), tuple(R.f32(float(x)) for x in gl[6:9]))
                d('line effects', l['fx'], unesc(gl[9]))
                d('line air time', ('false', -1.0), (gl[10], float(gl[11])))
print('channels', len(gorder), 'lines compared', nlines, 'differences', sum(diff.values()), dict(diff))
for m in msgs: print('  ', m[:300])
print('max loops by (loopmin, loopmax):', {k: dict(sorted(v.items())) for k, v in sorted(loops.items())})
# advert statistics
tot = collections.Counter()
adv_expected = {}
for f, c in chans.items():
    for name, sc in c['scripts'].items():
        for i, b in enumerate(sc['broadcasts']):
            adv_expected[(f, name, i + 1)] = b['advert'] is not None
for r in rows:
    if r[0] == 'G':
        key = (int(r[1]), unesc(r[2]), int(r[3]))
        tot[(adv_expected.get(key), r[6])] += 1
print('advert outcome by eligibility (eligible?, kind):', dict(tot))
