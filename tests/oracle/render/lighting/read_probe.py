#!/usr/bin/env python3
"""Reads the rows of light_probe.lua from a client_motion run (.local/motion/lgprobe-*/mod_output.jsonl) and prints the tables quoted in spec/render/lighting-grid.md."""
import collections, glob, json, sys

def rows(run=None):
    path = run or sorted(glob.glob('.local/motion/lgprobe-*'))[-1]
    out = [json.loads(l) for l in open(path + '/mod_output.jsonl') if l.startswith('{')]
    sec = collections.defaultdict(list)
    for r in out:
        if r.get('kind') == 'lg':
            sec[r['sec']].append(r)
    return sec

def grid(box, cx, cy, r, key):
    for dy in range(-r, r + 1):
        line = ''
        for dx in range(-r, r + 1):
            q = [b for b in box if b['x'] == cx + dx and b['y'] == cy + dy]
            line += key(q[0]) if q else '?'
        print(line)

if __name__ == '__main__':
    sec = rows(sys.argv[1] if len(sys.argv) > 1 else None)
    print({k: len(v) for k, v in sec.items()})
    o = sec['open_E']
    sym = {0: '.', 2: 'c', 4: 'o', 6: 'C', 8: 's', 10: 'S', 12: 'L', 14: 'F'}
    grid(o, 10628, 9278, 9, lambda r: sym.get(r['cs'] * 2 + r['cl'] * 4 + r['sn'] * 8, '?'))
    print(collections.Counter((r['cs'], r['cl'], r['sn'], round(r['dm'], 3), round(r['tdm'], 3)) for r in o).most_common(12))
    print(collections.Counter(tuple(r['v']) for r in o).most_common(5))
