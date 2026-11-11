#!/usr/bin/env python3
"""Checker of the roof floors probes (roof_floors.lua, roof_floors2.lua): the floors the stock added when the player stood above a room, square by square,
against the reference model (tests/oracle/render/roof_floor_model.py).

    python3 tests/oracle/motion/roof_floor_report.py .local/motion/<run> [--model-places FILE]

For each place of the run: the squares whose object list gained a floor sprite between the "_before" and the "_after" listing (the floor sprites are
the ones of the rule: the carpentry floor, the roof sheet floors and the invisible floor), against the model's squares and sprites for the room under
the player. Standard library only.
"""
import argparse
import collections
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "render"))
import roof_floor_model as model  # noqa: E402

FLOORS = set(model.FLOOR_BY_GROUP.values())


def load(run):
    snaps = collections.defaultdict(dict)
    events = []
    for line in open(Path(run) / "mod_output.jsonl"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("ev") == "sq":
            snaps[d["tag"]][(d["x"], d["y"], d["z"])] = d["objs"]
        elif d.get("ev"):
            events.append(d)
    return snaps, events


def added(before, after):
    out = {}
    for key, objs in after.items():
        gained = list((collections.Counter(objs) - collections.Counter(before.get(key, []))).elements())
        floors = [o for o in gained if o in FLOORS]
        if floors:
            out[key] = floors
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("run")
    a = ap.parse_args()
    snaps, events = load(a.run)
    m = model.Map()
    places = sorted({t[:-len("_before")] for t in snaps if t.endswith("_before")})
    for name in places:
        got = added(snaps[name + "_before"], snaps[name + "_after"])
        arrived = next((e for e in events if e.get("ev") == "arrived" and e.get("tag") == name), {})
        z = min((k[2] for k in snaps[name + "_before"]), default=None)
        # the room under the player: the first room of the model that has the measured squares
        best = None
        for room in m.world.rooms.values():
            if room["level"] != z - 1 or room["name"].lower() == "emptyoutside":
                continue
            columns = {(k[0], k[1]) for k in got}
            if not any((x, y) in columns for x, y in m.squares_of(room)):
                continue
            res = m.fix(room)
            score = len(set(res) & set(got))
            if best is None or score > best[0]:
                best = (score, room, res)
        if best is None:
            print(f"{name}: measured {len(got)} floors, no room of the model matches")
            continue
        _, room, res = best
        listed = {k[2] for k in snaps[name + "_before"]}
        res = {k: v for k, v in res.items() if k[2] in listed}      # only the levels the probe listed
        same = [k for k in res if k in got and got[k][0] == res[k]]
        miss = [k for k in res if k not in got]
        extra = [k for k in got if k not in res]
        wrong = [(k, res[k], got[k]) for k in res if k in got and got[k][0] != res[k]]
        copies = collections.Counter(len(v) for v in got.values())
        kinds = collections.Counter(v[0] for v in got.values())
        print(f"{name}: room {room['name']} ({room['x']}, {room['y']}) level {room['level']}: model {len(res)} floors, measured {len(got)}; equal (square and sprite) {len(same)},"
              f" model only {len(miss)}, measured only {len(extra)}, other sprite {len(wrong)}; objects per square {dict(copies)}; sprites {dict(kinds)}; player z after {arrived.get('z')}")
        for k in miss[:5]:
            print("   model only", k, res[k])
        for k in extra[:5]:
            print("   measured only", k, got[k])
        for w in wrong[:5]:
            print("   sprite differs", w)


if __name__ == "__main__":
    sys.exit(main())
