#!/usr/bin/env python3
"""Reads the stock's object-collision run (`mod_output.jsonl` of a `.local/motion/objcol-*` folder, made by
`python3 tools/oracle/player_motion_stock.py --scenarios objcol --label objcol --out DIR`) and our run of the same scenarios
(`python3 tools/parity/player_motion/probe.py --no-build --scenarios objcol --out DIR`), and prints for each scenario the stock verdict and ours:

    python3 tests/oracle/object_collision/check_object_collision.py --stock .local/motion/objcol-XXXX --ours .local/golden/player_motion/objcol-ours-a \
        [--targets .local/object_collision/targets.json] [--json OUT.json]

Verdicts (spec/sim/object-collision.md, "Measuring"): the player walks LANE squares and then into the target. `progress` is how far past the edge of the last free
square F (the edge toward the next square R) the player's place gets, along the walk: the largest value over the run.
  BLOCK   progress stays below -0.15: the player ends standing short of the edge (the usual stop is 0.30 to 0.50 short, spec player-collision PK3)
  PASS    progress is above 0.15: the player went into R (a wall further on may stop it there, 0.5 short of R's far edge)
  HOP     the player went into R through a climb state (a fence, a window frame): the stock's state names list a climb
  PART    in between, from -0.15 to 0.15 (the player went part way: a sub-square footprint, or slowed)
The exit code is 1 when a scenario has no stock log or no log of ours. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

DIRS = {"E": (1, 0), "W": (-1, 0), "S": (0, 1), "N": (0, -1)}
BLOCK_BELOW = -0.15
PASS_ABOVE = 0.15
CLIMB_WORDS = ("climb", "vault", "hop")


def along(place, final, d):
    """Signed distance past the edge F to R: positive after crossing it."""
    if d == "E":
        return place[0] - (final[0] + 1.0)
    if d == "W":
        return final[0] - place[0]
    if d == "S":
        return place[1] - (final[1] + 1.0)
    return final[1] - place[1]


def read_stock(path):
    """Per scenario: the rows of its last run, its probe rows and near-object count (they come before the run's header in the file)."""
    folder = Path(path)
    file = folder / "mod_output.jsonl" if folder.is_dir() else folder
    out, pending_squares, pending_near, pending_windows = {}, {}, {}, {}
    for text in file.read_text(errors="replace").splitlines():
        try:
            row = json.loads(text)
        except json.JSONDecodeError:
            continue
        kind, scn = row.get("kind"), row.get("scn")
        if kind == "pmo":
            pending_squares.setdefault(scn, []).append(row)
        elif kind == "pmv":
            pending_near[scn] = row
        elif kind == "pmw":
            pending_windows.setdefault(scn, []).append(row)
        elif kind == "pmh":
            out[scn] = {"rows": [], "complete": False, "squares": pending_squares.pop(scn, []), "near": pending_near.pop(scn, None), "head": row,
                         "windows": pending_windows.pop(scn, [])}
        elif kind == "pm" and scn in out:
            out[scn]["rows"].append(row)
        elif kind == "pme" and scn in out:
            out[scn]["complete"] = True
    return out


def read_ours(path, name):
    file = Path(path) / f"{name}.jsonl"
    if not file.exists():
        return None
    rows = []
    for text in file.read_text().splitlines():
        row = json.loads(text)
        if row.get("kind") == "update":
            rows.append(row)
    return rows


def places_stock(rows):
    return [(r["x"], r["y"]) for r in rows]


def places_ours(rows):
    return [(r["pos"][0], r["pos"][1]) for r in rows]


def verdict(places, final, d, states=()):
    """(verdict, best progress, final progress, stop distance short of the edge or None)."""
    if not places:
        return "NONE", None, None, None
    values = [along(p, final, d) for p in places]
    best, last = max(values), values[-1]
    climbed = any(any(w in s.lower() for w in CLIMB_WORDS) for s in states if s)
    if best > PASS_ABOVE:
        return ("HOP" if climbed else "PASS"), best, last, None
    if best < BLOCK_BELOW:
        return "BLOCK", best, last, -best
    return ("HOP" if climbed else "PART"), best, last, (-best if best < 0 else None)


def collided_flags(rows):
    seen = set()
    for r in rows:
        for key, value in (r.get("fl") or {}).items():
            if key.startswith("isCollided") and value is True and key != "isCollided":
                seen.add(key[len("isCollided"):])
    return "".join(sorted(seen))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", required=True, type=Path)
    ap.add_argument("--ours", type=Path)
    ap.add_argument("--targets", type=Path, default=Path(__file__).resolve().parents[3] / ".local" / "object_collision" / "targets.json")
    ap.add_argument("--json", type=Path)
    ap.add_argument("--prefix", default="objcol_,objcolb_", help="scenario name prefixes to check, comma separated (furn_ for the furniture walks)")
    args = ap.parse_args()
    args.prefix = tuple(args.prefix.split(","))
    sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "parity" / "player_motion"))
    import scripts as sc
    catalog = sc.catalog()
    stock = read_stock(args.stock)
    rows_out, missing = [], 0
    for name, lines in catalog.items():
        if not name.startswith(args.prefix):
            continue
        head = lines[0]
        target = head["target"]
        final, d = target["final"], target["dir"]
        run = stock.get(name)
        ours = read_ours(args.ours, name) if args.ours else None
        if run is None or not run["rows"]:
            missing += 1
            sv = ("NONE", None, None, None)
            flags, states, collided = "", [], ""
        else:
            states = sorted({r.get("st") or "" for r in run["rows"]} | {r.get("act") or "" for r in run["rows"]})
            sv = verdict(places_stock(run["rows"]), final, d, states)
            flags, collided = collided_flags(run["rows"]), sorted({r["co"] for r in run["rows"] if r.get("co")})
        ours_states = sorted({(r.get("anim") or {}).get("state") or "" for r in ours}) if ours else []
        ov = verdict(places_ours(ours), final, d, ours_states) if ours else ("NONE", None, None, None)
        if ours is None:
            missing += 1
        rows_out.append({"scenario": name, "kind": target["kind"], "tile": target["tile"], "target": target["target"], "dir": d, "gait": name.rsplit("_", 1)[1],
                         "expect": target.get("expect"), "facing": target.get("facing"), "stock": sv[0], "stock_best": sv[1], "stock_stop": sv[3], "stock_collided": flags, "stock_collided_object": collided if run and run["rows"] else [],
                         "stock_states": [s for s in states if s] if run and run["rows"] else [], "ours": ov[0], "ours_best": ov[1], "ours_stop": ov[3],
                         "stock_squares": [{k: q.get(k) for k in ("x", "y", "objs", "fl", "free", "blockedTo", "testCollide", "mov", "veh")} for q in (run["squares"] if run else [])],
                         "stock_near": run["near"] if run else None, "stock_windows": run["windows"] if run else []})
    for r in rows_out:
        best = "" if r["stock_best"] is None else f"{r['stock_best']:+.2f}"
        obest = "" if r["ours_best"] is None else f"{r['ours_best']:+.2f}"
        flag = "" if r["stock"] == r["ours"] else "  <-- differs"
        data = "" if not r["expect"] else f" data {r['expect']:5s}"
        windows = " win " + ",".join(f"{w['op']}:{'ok' if w.get('found') and not w.get('errors') else 'ERR'}:open={w.get('open')}:smashed={w.get('smashed')}" for w in r["stock_windows"]) if r["stock_windows"] else ""
        print(f"{r['scenario']:52s} stock {r['stock']:5s} {best:>6s} {r['stock_collided']:>4s}  ours {r['ours']:5s} {obest:>6s}{data}{windows}{flag}")
    if args.json:
        args.json.write_text(json.dumps(rows_out, indent=1) + "\n")
    differ = sum(1 for r in rows_out if r["stock"] != r["ours"])
    print(f"{len(rows_out)} scenarios, {differ} differ, {missing} missing a log")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
