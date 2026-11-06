#!/usr/bin/env python3
"""Readers and printouts for the population wave goldens (our own code, standard library only).
  python3 an.py LABEL list                  every census: age, zombies, room, edge counts, non-zero chunks
  python3 an.py LABEL diff TAG_A TAG_B      pair the zombies of A with B (0.2 tiles): same, gone, new, new by side of the loaded area and by chunk intensity
  python3 an.py LABEL events [KIND]         event lines (compact)
LABEL is the label of the run folder under .local/golden/zombies/ (the latest one)."""
import glob, json, math, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLD = ROOT / ".local" / "golden" / "zombies"
SAME = 0.2
BORDER = 10.0


def folder(label):
    d = sorted(glob.glob(str(GOLD / (label + "-*"))))
    return Path(d[-1]) if d else None


def load(label):
    d = folder(label)
    sets, order = {}, []
    for line in (d / "lines.jsonl").read_text().splitlines():
        r = json.loads(line)
        n = r.get("set")
        if n not in sets:
            sets[n] = {"z": [], "chunks": {}, "bot": None, "ts": None}
            order.append(n)
        s = sets[n]
        if r.get("t") == "z":
            s["z"].append(r)
        elif r.get("t") == "chunk":
            s["chunks"][(r["cx"], r["cy"])] = r["int"]
        if "bx" in r:
            s["bot"] = (r["bx"], r["by"])
            s["ts"] = r.get("ts")
    events = [json.loads(l) for l in (d / "events.jsonl").read_text().splitlines()]
    for e in events:
        if e.get("kind") == "census" and e["tag"] in sets:
            sets[e["tag"]]["age"] = (e.get("age") or {}).get("age")
            sets[e["tag"]]["t"] = e["t"]
    return sets, order, events


def box(s):
    if not s["chunks"]:
        return None
    cx = [k[0] for k in s["chunks"]]
    cy = [k[1] for k in s["chunks"]]
    return min(cx) * 8, max(cx) * 8 + 8, min(cy) * 8, max(cy) * 8 + 8


def side(s, z):
    """Nearest edge of the loaded area and the distance to it."""
    b = box(s)
    if not b:
        return None, 1e9
    x0, x1, y0, y1 = b
    d = {"W": z["x"] - x0, "E": x1 - z["x"], "N": z["y"] - y0, "S": y1 - z["y"]}
    k = min(d, key=d.get)
    return k, d[k]


def nonzero(s):
    return sum(1 for v in s["chunks"].values() if v > 0)


def inten(s, z):
    return s["chunks"].get((int(z["x"] // 8), int(z["y"] // 8)), -1)


def pair(a, b):
    left = list(b["z"])
    same = []
    gone = []
    for z in a["z"]:
        best = min(left, key=lambda w: math.hypot(w["x"] - z["x"], w["y"] - z["y"]), default=None)
        if best is not None and math.hypot(best["x"] - z["x"], best["y"] - z["y"]) < SAME:
            same.append((z, best))
            left.remove(best)
        else:
            gone.append(z)
    return same, gone, left


def cmd_list(label):
    sets, order, ev = load(label)
    for n in order:
        s = sets[n]
        zs = s["z"]
        edge = sum(1 for z in zs if side(s, z)[1] < BORDER)
        out = [z for z in zs if not z["room"]]
        zero = sum(1 for z in out if inten(s, z) == 0)
        age = s.get("age")
        print(f"{n:34s} age {("-" if age is None else format(age, ".1f")):>7} n {len(zs):3d} outdoor {len(out):3d} room {len(zs) - len(out):2d} border {edge:2d} out_in_zero {zero:2d} chunks {len(s['chunks']):3d} nz {nonzero(s):3d} bot {s['bot']}")


def cmd_diff(label, a, b):
    sets, order, ev = load(label)
    A, B = sets[a], sets[b]
    same, gone, new = pair(A, B)
    print(f"{a} -> {b}: before {len(A['z'])} after {len(B['z'])} same {len(same)} gone {len(gone)} new {len(new)}; age {A.get('age')} -> {B.get('age')}")
    sides = {}
    for z in new:
        k, d = side(B, z)
        key = (k if d < BORDER else "in", "room" if z["room"] else "out", "I0" if inten(B, z) == 0 else "I+")
        sides[key] = sides.get(key, 0) + 1
    print(" new by (side if within 10 tiles of the edge else in, room/out, intensity zero/non-zero):", dict(sorted(sides.items())))
    sg = {}
    for z in gone:
        k, d = side(A, z)
        key = (k if d < BORDER else "in", "room" if z["room"] else "out", "I0" if inten(A, z) == 0 else "I+")
        sg[key] = sg.get(key, 0) + 1
    print(" gone by the same keys:", dict(sorted(sg.items())))


def cmd_events(label, kind=None):
    sets, order, ev = load(label)
    for e in ev:
        if kind and e.get("kind") != kind:
            continue
        print(json.dumps(e)[:260])


if __name__ == "__main__":
    a = sys.argv
    if a[2] == "list":
        cmd_list(a[1])
    elif a[2] == "diff":
        cmd_diff(a[1], a[3], a[4])
    elif a[2] == "events":
        cmd_events(a[1], a[3] if len(a) > 3 else None)


def cmd_passes(label, job, places, passes):
    """For each place the successive passes: age, zombies, same-position share against the previous pass, new, gone (with the absence in hours)."""
    sets, order, ev = load(label)
    for pl in places:
        prev = None
        for k in passes:
            tag = f"{job}.p{k}_{pl}"
            if tag not in sets:
                continue
            s = sets[tag]
            line = f"{pl} pass {k} age {s.get('age') and round(s['age'], 1)} n {len(s['z'])} room {sum(1 for z in s['z'] if z['room'])} nz {nonzero(s)} chunks {len(s['chunks'])}"
            if prev is not None:
                same, gone, new = pair(prev, s)
                line += f" | absent {round((s.get('age') or 0) - (prev.get('age') or 0), 1)} h: same {len(same)} of {len(prev['z'])} gone {len(gone)} new {len(new)} (new in room {sum(1 for z in new if z['room'])})"
            print(line)
            prev = s


if __name__ == "__main__" and sys.argv[2] == "passes":
    cmd_passes(sys.argv[1], sys.argv[3], sys.argv[4].split(","), [int(x) for x in sys.argv[5].split(",")])


def cmd_trips(label, job):
    """Respawn trips: for every `*_back` census: unseen hours (from the clear event to the return), the return count, outdoor, rooms, in intensity-0 chunks, border."""
    sets, order, ev = load(label)
    clears = [e for e in ev if e.get("kind") == "clear" and e.get("job") == job]
    backs = [n for n in order if n.startswith(job + ".") and n.endswith("_back")]
    for i, n in enumerate(backs):
        s = sets[n]
        zs = s["z"]
        out = [z for z in zs if not z["room"]]
        a_clear = clears[i]["age"] if i < len(clears) else None
        unseen = (s.get("age") - a_clear) if a_clear is not None and s.get("age") else None
        print(f"{n[len(job) + 1:]:18s} clear age {a_clear and round(a_clear, 2)} back age {s.get('age') and round(s['age'], 2)} unseen {unseen and round(unseen, 2)} n {len(zs)} outdoor {len(out)} room {len(zs) - len(out)} border {sum(1 for z in zs if side(s, z)[1] < BORDER)} out_in_zero {sum(1 for z in out if inten(s, z) == 0)} nz {nonzero(s)}")


if __name__ == "__main__" and sys.argv[2] == "trips":
    cmd_trips(sys.argv[1], sys.argv[3])
