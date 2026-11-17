#!/usr/bin/env python3
"""The turning audit's comparison: stock against ours per script and per class, on the corpus of gen.py.

    python3 tools/parity/turning_audit/analyse.py --stock DIR [DIR ...] --ours DIR [--corpus DIR] [--json OUT.json] [--detail NAME --range a:b]

Per script and side: the births of each turn kind (the base layer's or the other layers' nodes), the updates spent in turn nodes, the turn flags
(isTurning, isTurning90, isTurningAround) as updates and births, the path, the displacement along the last key direction, the speeds. Per class: totals,
the per-script distribution (quartiles) of births, and the paired comparison (ours more, equal, less). Per script: the first update where the node set,
the facing (0.02 rad), the body angle (0.05 rad) or the place (0.05 tile) differ. A script whose stock run is not clean (hitches) is left out.
Turn kinds from node names: around = turn_<gait>_180*, start = turn_idleTo<gait>_180*, idle = turn_idle_*, aim = turn_aim_*; `hard` is around + start + idle.
Python 3.11+, standard library only."""
import argparse
import json
import math
import sys
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "player_motion"))
import logs  # noqa: E402

KINDS = ("around", "start", "idle", "aim")


def kind_of(node):
    if not node.startswith("turn_"):
        return None
    if node.startswith("turn_idleTo"):
        return "start"
    if node.startswith("turn_idle_"):
        return "idle"
    if node.startswith("turn_aim_"):
        return "aim"
    return "around"


def flags_of(line):
    anim = line.get("anim") or {}
    v = anim.get("vars") or {}
    def b(name):
        return str(v.get(name, v.get(name.lower(), "false"))).lower() == "true"
    return b("isTurning"), b("isTurning90"), b("isTurningAround")


def load_side(path, settle):
    header, rows = logs.load(path, settle=settle)
    raw = [l for l in logs.read_lines(path) if l.get("kind") == "update"]
    stock = header.get("side") == "stock"
    flags = {}
    for line in raw:
        su = line["su"] if stock else line["n"] - 1 - settle
        if su >= 0:
            flags[su] = flags_of(line)
            # the stock's own lower-case debug variables carry the same three
            dv = (line.get("anim") or {}).get("debug_vars") or {}
            if stock and dv:
                flags[su] = tuple(str(dv.get(k, "false")).lower() == "true" for k in ("isturning", "isturning90", "isturningaround"))
    return header, rows, flags


def summarise(rows, flags):
    prev, births, upd = set(), Counter(), Counter()
    for r in rows:
        cur = {n for n in r["nodes"] + r["turn_nodes"] if kind_of(n)}
        for n in cur:
            upd[kind_of(n)] += 1
            if n not in prev:
                births[kind_of(n)] += 1
        prev = cur
    fl = Counter()
    last = (False, False, False)
    for r in rows:
        f = flags.get(r["su"], (False, False, False))
        for i, name in enumerate(("turning", "turning90", "around")):
            if f[i]:
                fl["upd_" + name] += 1
                if not last[i]:
                    fl["birth_" + name] += 1
        last = f
    moving = [r for r in rows if r["keys"].strip("RPC")]
    speeds = [r["speed"] for r in rows]
    path = sum(r["speed"] for r in rows) / logs.UPDATES_PER_SECOND
    out = {"updates": len(rows), "births": dict(births), "upd": dict(upd), "flags": dict(fl), "path": round(path, 3),
           "mean_speed_keys": round(sum(r["speed"] for r in moving) / max(1, len(moving)), 4), "moving_updates": len(moving),
           "max_speed": round(max(speeds, default=0), 3), "hard_births": sum(births.get(k, 0) for k in ("around", "start", "idle")),
           "hard_updates": sum(upd.get(k, 0) for k in ("around", "start", "idle"))}
    # key changes: the number of updates at which the direction key set changes, the unit the turn births are rated against
    changes, last_keys = 0, None
    for r in rows:
        d = "".join(sorted(set(r["keys"]) & set("WASD")))
        if last_keys is not None and d != last_keys and d:
            changes += 1
        last_keys = d
    out["key_changes"] = changes
    return out


def first_divergence(a, b):
    """The first update at which the two sides differ; places are compared as the displacement from the first update (the two sides stand at different places)."""
    n = min(len(a), len(b))
    ax, ay, bx, by = (a[0]["x"], a[0]["y"], b[0]["x"], b[0]["y"]) if n else (0, 0, 0, 0)
    for i in range(n):
        ra, rb = a[i], b[i]
        if ra["facing"] is not None and rb["facing"] is not None and logs.angle_difference(ra["facing"], rb["facing"]) > 0.02:
            return i, "facing"
        if math.hypot((ra["x"] - ax) - (rb["x"] - bx), (ra["y"] - ay) - (rb["y"] - by)) > 0.05:
            return i, "place"
        if ra["body"] is not None and rb["body"] is not None and logs.angle_difference(ra["body"], rb["body"]) > 0.05:
            return i, "body"
        if {kind_of(x) for x in ra["nodes"] + ra["turn_nodes"]} - {None} != {kind_of(x) for x in rb["nodes"] + rb["turn_nodes"]} - {None}:
            return i, "turnnode"
    return None, None


def quartiles(values):
    v = sorted(values)
    if not v:
        return [0, 0, 0, 0, 0]
    q = lambda p: v[min(len(v) - 1, int(p * (len(v) - 1) + 0.5))]
    return [v[0], q(0.25), q(0.5), q(0.75), v[-1]]


def find_stock(dirs):
    """name -> the first clean run of the script (the replay repeats a run that had a hitch: `name.jsonl`, `name@2.jsonl`, ...); the last run when none is clean.
    A script found in several folders is taken from the last folder that has it (a session played again replaces the one before)."""
    found = {}
    for d in dirs:
        runs = {}
        for f in sorted(Path(d).glob("*.jsonl")):
            runs.setdefault(f.stem.split("@")[0], []).append(f)
        for name, files in runs.items():
            files.sort(key=lambda f: int(f.stem.split("@")[1]) if "@" in f.stem else 1)
            found[name] = next((f for f in files if logs.is_clean(f)), files[-1])
    return found


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", nargs="+", required=True)
    ap.add_argument("--ours", required=True)
    ap.add_argument("--json", type=Path)
    ap.add_argument("--detail")
    ap.add_argument("--range", default="0:60")
    ap.add_argument("--prefix", default="", help="only scripts whose name starts with this")
    args = ap.parse_args()
    stock = find_stock(args.stock)
    ours_dir = Path(args.ours)
    result, skipped = {}, []
    for name, f in stock.items():
        if not name.startswith(args.prefix):
            continue
        o = ours_dir / f"{name}.jsonl"
        if not logs.is_clean(f):
            skipped.append((name, "stock not clean"))
            continue
        settle = logs.read_lines(f)[0].get("settle", 60)
        hs, rs, fs = load_side(f, settle)
        if any(float(((l.get("anim") or {}).get("vars") or {}).get("WalkInjury", 0) or 0) != 0 for l in logs.read_lines(f)[1:20] if l.get("kind") == "update"):
            skipped.append((name, "stock leg wound (WalkInjury above 0 from an earlier scenario of its session)"))
            continue
        if rs and {"onback", "wall", "bumpFall", "fromScramble", "left"} & set(rs[0]["nodes"] + rs[0]["turn_nodes"]):
            skipped.append((name, "stock starts down (the fall or knock-down of the script before is still playing)"))
            continue
        entry = {"stock": summarise(rs, fs)}
        if o.exists():
            ho, ro, fo = load_side(o, settle)
            entry["ours"] = summarise(ro, fo)
            i, what = first_divergence(rs, ro)
            entry["first_div"] = [i, what]
            n = min(len(rs), len(ro))
            dx0, dy0 = (rs[0]["x"] - ro[0]["x"], rs[0]["y"] - ro[0]["y"]) if n else (0, 0)
            entry["place_err_max"] = round(max((math.hypot(rs[k]["x"] - ro[k]["x"] - dx0, rs[k]["y"] - ro[k]["y"] - dy0) for k in range(n)), default=0), 3)
            entry["place_err_end"] = round(math.hypot(rs[n - 1]["x"] - ro[n - 1]["x"] - dx0, rs[n - 1]["y"] - ro[n - 1]["y"] - dy0), 3) if n else 0
            if args.detail == name:
                a, b = (int(x) for x in args.range.split(":"))
                print("u keys | stock: node(s) body speed isT/90/ard | ours")
                for k in range(a, min(b, n)):
                    s, w = rs[k], ro[k]
                    print(f"{k:4d} {s['keys']:5s} | {','.join(s['nodes'] + s['turn_nodes'])[:34]:34s} {s['body']:+.3f} {s['speed']:.2f} {''.join('1' if x else '0' for x in fs.get(k, ()))} | "
                          f"{','.join(w['nodes'] + w['turn_nodes'])[:34]:34s} {w['body']:+.3f} {w['speed']:.2f} {''.join('1' if x else '0' for x in fo.get(k, ()))}")
        else:
            skipped.append((name, "no ours"))
        result[name] = entry
    by_class = defaultdict(list)
    for name, e in result.items():
        by_class[name.split("_")[0]].append((name, e))
    print(f"scripts with a clean stock run: {len(result)}; left out: {len(skipped)}")
    print("class  n  | hard births stock/ours  (per script quartiles stock | ours) | hard upd stock/ours | ours>stock = < | flags turning90 births stock/ours | key changes")
    summary = {}
    for cls, items in sorted(by_class.items()):
        both = [(n, e) for n, e in items if "ours" in e]
        if not both:
            continue
        hs = [e["stock"]["hard_births"] for _, e in both]
        ho = [e["ours"]["hard_births"] for _, e in both]
        us = sum(e["stock"]["hard_updates"] for _, e in both)
        uo = sum(e["ours"]["hard_updates"] for _, e in both)
        more = sum(1 for a, b in zip(hs, ho) if b > a)
        same = sum(1 for a, b in zip(hs, ho) if b == a)
        less = sum(1 for a, b in zip(hs, ho) if b < a)
        f90s = sum(e["stock"]["flags"].get("birth_turning90", 0) for _, e in both)
        f90o = sum(e["ours"]["flags"].get("birth_turning90", 0) for _, e in both)
        kc = sum(e["stock"]["key_changes"] for _, e in both)
        print(f"{cls:6s} {len(both):3d} | {sum(hs):5d}/{sum(ho):5d} ({quartiles(hs)} | {quartiles(ho)}) | {us:6d}/{uo:6d} | {more} {same} {less} | {f90s}/{f90o} | {kc}")
        summary[cls] = {"n": len(both), "hard_births_stock": sum(hs), "hard_births_ours": sum(ho), "hard_upd_stock": us, "hard_upd_ours": uo,
                        "ours_more": more, "equal": same, "ours_less": less, "turning90_births": [f90s, f90o], "key_changes": kc,
                        "q_stock": quartiles(hs), "q_ours": quartiles(ho),
                        "path_stock": round(sum(e["stock"]["path"] for _, e in both), 1), "path_ours": round(sum(e["ours"]["path"] for _, e in both), 1)}
    print("per kind, births stock/ours (around = turn while moving, start = turn from standing into a gait, idle = turn on the spot) and births per key change")
    for cls, items in sorted(by_class.items()):
        both = [(n, e) for n, e in items if "ours" in e]
        if not both:
            continue
        kc = max(1, sum(e["stock"]["key_changes"] for _, e in both))
        row = []
        for kind in ("around", "start", "idle", "aim"):
            a = sum(e["stock"]["births"].get(kind, 0) for _, e in both)
            b = sum(e["ours"]["births"].get(kind, 0) for _, e in both)
            row.append(f"{kind} {a}/{b}")
        ha = sum(e["stock"]["hard_births"] for _, e in both) / kc
        hb = sum(e["ours"]["hard_births"] for _, e in both) / kc
        print(f"{cls:6s} {' | '.join(row)} | hard per key change {ha:.3f}/{hb:.3f}")
    divs = Counter(tuple(e["first_div"]) [1] for e in result.values() if "first_div" in e)
    print("first divergence kinds:", dict(divs))
    if args.json:
        args.json.write_text(json.dumps({"scripts": result, "classes": summary, "skipped": skipped}, indent=1))


if __name__ == "__main__":
    main()
