#!/usr/bin/env python3
"""Summarises light-switch initial-state rows (l7_light_init.lua) of one or more runs: .local/golden/sim/<id>/snapshots.jsonl."""
import collections, glob, json, sys

def load(run):
    path = sorted(glob.glob(f'.local/golden/sim/{run}/*/*'))
    f = [p for p in path if p.endswith('snapshots.jsonl')] or [p for p in path if p.endswith('.jsonl')]
    rows = [json.loads(l) for l in open(f[0]) if l.startswith('{')]
    return [r for r in rows if r.get('tag') in ('env', 'sw', 'done')]

def summary(run):
    rows = load(run)
    env = [r for r in rows if r['tag'] == 'env'][0]
    sw = [r for r in rows if r['tag'] == 'sw']
    room = [r for r in sw if r.get('room') is not None and r.get('spr', '').startswith('lighting_indoor')]
    rooms = {}
    for r in sw:
        if r.get('rid') is not None:
            rooms.setdefault(r['rid'], []).append(r)
    on_rooms = sum(1 for v in rooms.values() if any(s['on'] == 1 for s in v))
    return env, sw, rooms, on_rooms

if __name__ == '__main__':
    for run in sys.argv[1:]:
        env, sw, rooms, on_rooms = summary(run)
        print(run, {k: env[k] for k in ('hydro', 'elec_mod', 'age_h', 'tod', 'month', 'day')}, 'switches', len(sw), 'rooms with a switch', len(rooms), 'rooms on', on_rooms)
        c = collections.Counter((r.get('spr', '')[:20], r['on'], r['can']) for r in sw)
        print(' by sprite/on/can:', c.most_common(12))
