#!/usr/bin/env python3
"""Reads a client motion run of terrain2.lua and prints, per recorded stretch (tag): the states the player went through with update counts, the position where
it ended, for a climb its length in updates and tiles, and speeds. Usage: terrain2_report.py mod_output.jsonl [tag-prefix ...]"""
import json, math, sys

CLIMBS = ("ClimbOverFenceState", "ClimbThroughWindowState", "ClimbOverWallState")


def load(path):
    rows, evs = {}, []
    for line in open(path):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "row":
            rows.setdefault(r["tag"], []).append(r)
        elif r.get("kind") == "ev":
            evs.append(r)
    return rows, evs


def seconds(rs):
    """Time in seconds spanned by the rows (each update lasts tf / 30 s)."""
    return sum(r["tf"] for r in rs) / 30.0


def runs(rs):
    out, start = [], 0
    for i in range(1, len(rs) + 1):
        if i == len(rs) or rs[i]["p"]["st"] != rs[start]["p"]["st"]:
            out.append((rs[start]["p"]["st"], start, i - 1))
            start = i
    return out


def stretch(rs):
    """One recorded stretch as data: where it started and ended and the runs of equal state (name, updates, seconds, dx, dy, dz)."""
    first, last = rs[0]["p"], rs[-1]["p"]
    out = {"start": [first["x"], first["y"], first["z"]], "end": [last["x"], last["y"], last["z"]], "updates": len(rs), "runs": []}
    for st, a, b in runs(rs):
        pa, pb = rs[a]["p"], rs[b]["p"]
        out["runs"].append([st, b - a + 1, round(seconds(rs[a:b + 1]), 4), round(pb["x"] - pa["x"], 4), round(pb["y"] - pa["y"], 4), round(pb["z"] - pa["z"], 4)])
    return out


def stretches(path):
    rows, _ = load(path)
    return {tag: stretch(rs) for tag, rs in rows.items() if rs}


def describe(tag, rs):
    first, last = rs[0]["p"], rs[-1]["p"]
    print(f"{tag}: {len(rs)} updates, from {first['x']:.2f},{first['y']:.2f},z{first['z']:.2f} to {last['x']:.2f},{last['y']:.2f},z{last['z']:.2f}")
    for st, a, b in runs(rs):
        if st in ("IdleState",) and a not in (0, len(rs) - 1) and b - a < 3:
            continue
        pa, pb = rs[a]["p"], rs[b]["p"]
        length = math.hypot(pb["x"] - pa["x"], pb["y"] - pa["y"])
        extra = ""
        if st in CLIMBS or st == "BumpedState" or st == "CollideWithWallState":
            extra = f"  <-- {b - a + 1} updates {seconds(rs[a:b + 1]):.2f} s, moved {pb['x'] - pa['x']:+.2f},{pb['y'] - pa['y']:+.2f}, z {pa['z']:.2f}->{pb['z']:.2f}"
        print(f"    {st:28s} n{rs[a]['n']}..{rs[b]['n']} ({b - a + 1}) x {pa['x']:.2f}->{pb['x']:.2f} y {pa['y']:.2f}->{pb['y']:.2f} z {pa['z']:.2f}->{pb['z']:.2f}{extra}")


def main(path, prefixes):
    rows, evs = load(path)
    for tag, rs in rows.items():
        if prefixes and not any(tag.startswith(p) for p in prefixes):
            continue
        describe(tag, rs)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])


STAIR_NEAR, STAIR_FAR = 10167.5, 10165.5            # the player's y when it is 0.5 tile into the bottom step and on the top step


def stair_speeds(rows):
    """Tiles per second along y between STAIR_NEAR and STAIR_FAR for every stairs stretch (up: y falls, down: y rises); None when the stretch did not cross both."""
    out = {}
    for tag, rs in rows.items():
        if not tag.startswith("stairs_"):
            continue
        up = "_up_" in tag
        a = next((i for i, r in enumerate(rs) if (r["p"]["y"] <= STAIR_NEAR if up else r["p"]["y"] >= STAIR_FAR)), None)
        b = next((i for i, r in enumerate(rs) if (r["p"]["y"] <= STAIR_FAR if up else r["p"]["y"] >= STAIR_NEAR)), None)
        if a is None or b is None or b <= a:
            out[tag] = None
            continue
        out[tag] = (STAIR_NEAR - STAIR_FAR) / seconds(rs[a:b + 1])
    return out


if __name__ == "__main__" and "--stairs" in sys.argv:
    rows_, _ = load(sys.argv[1])
    for tag_, speed_ in stair_speeds(rows_).items():
        print(f"{tag_}: {speed_ if speed_ is None else round(speed_, 3)} tiles per second along the stairs")
