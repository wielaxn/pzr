#!/usr/bin/env python3
"""Model and measures for spec/sim/zombie-population.md, rules P12 and later (zombies leaving and re-entering the loaded area, redistribution,
respawn, world age).  Our own code, standard library only.

Two kinds of function:
  * readers of the census goldens written by tests/oracle/population/prun.py (`load`, `compare`, `outdoor_in_zero`, `edge_count`);
  * the rules as predictions (`expect_*`) that check_population.py tests the goldens against, and that an engine run is tested against in the same way.
The numbers in the predictions are the measured ones of the spec, not constants of the original."""
import glob
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLD = ROOT / ".local" / "golden" / "zombies"
SAME_POSITION_TILES = 0.2
EDGE_TILES = 1.5


def load(label):
    """The latest run directory with this label -> {census name: {"z": [zombie lines], "chunks": {(cx, cy): intensity}}}, {census name: world age}."""
    dirs = sorted(glob.glob(str(GOLD / (label + "-*"))))
    if not dirs:
        return None, None
    d = Path(dirs[-1])
    sets = {}
    for line in (d / "lines.jsonl").read_text().splitlines():
        r = json.loads(line)
        s = sets.setdefault(r.get("set"), {"z": [], "chunks": {}, "bot": None})
        if r.get("t") == "z":
            s["z"].append(r)
        elif r.get("t") == "chunk":
            s["chunks"][(r["cx"], r["cy"])] = r["int"]
        if "bx" in r:
            s["bot"] = (r["bx"], r["by"])
    ages = {}
    for line in (d / "events.jsonl").read_text().splitlines():
        e = json.loads(line)
        if e.get("kind") == "census" and e.get("age"):
            ages[e["tag"]] = e["age"]["age"]
    return sets, ages


def compare(before, after):
    """Pair each zombie of `before` with the nearest unused zombie of `after`. -> dict of counts: same position (within 0.2 tiles), same outfit among those,
    same health among those, new (unpaired in after), sitting-by-a-wall that were standing."""
    left = list(after)
    same = []
    for z in before:
        best = min(left, key=lambda w: math.hypot(w["x"] - z["x"], w["y"] - z["y"]), default=None)
        if best is not None and math.hypot(best["x"] - z["x"], best["y"] - z["y"]) < SAME_POSITION_TILES:
            same.append((z, best))
            left.remove(best)
    return {"before": len(before), "after": len(after), "same_position": len(same), "same_outfit": sum(1 for z, w in same if z["out"] == w["out"]),
            "same_health": sum(1 for z, w in same if abs(z["hp"] - w["hp"]) < 0.002), "new": len(left),
            "new_sitting": sum(1 for w in left if w["sit"] and not w["room"]), "new_indoor": sum(1 for w in left if w["room"]),
            "new_rest": [w for w in left]}


def outdoor_in_zero(s):
    """Outdoor zombies standing in a chunk of stored intensity 0, and all outdoor zombies, of one census."""
    out = [z for z in s["z"] if not z["room"]]
    zero = [z for z in out if s["chunks"].get((int(z["x"] // 8), int(z["y"] // 8)), 0) == 0]
    return len(zero), len(out)


def edge_count(s):
    """Zombies within 1.5 tiles of the border of the loaded area: the border is the bounding box of the census's chunks."""
    if not s["chunks"]:
        return 0
    cx = [k[0] for k in s["chunks"]]
    cy = [k[1] for k in s["chunks"]]
    x0, x1, y0, y1 = min(cx) * 8, max(cx) * 8 + 8, min(cy) * 8, max(cy) * 8 + 8
    return sum(1 for z in s["z"] if min(abs(z["x"] - x0), abs(z["x"] - x1), abs(z["y"] - y0), abs(z["y"] - y1)) < EDGE_TILES)


def nonzero_chunks(s):
    return sum(1 for v in s["chunks"].values() if v > 0)


# ---- the rules as predictions (measured values; see the spec) ----

def expect_reload_same_position_share():
    """P12: of the zombies of an area that was unloaded and loaded again (no redistribution), this share are within 0.2 tiles of where they were.
    Measured 0.84 to 0.95 in 7 reloads of 51 to 67 zombies (the rest stand 1 to 3 tiles away, mostly sitting against a wall)."""
    return 0.80


def expect_reload_health_kept():
    """P13: health is never kept over a reload (0 of 4xx paired zombies)."""
    return 0.0


OUTDOOR_PER_NONZERO_CHUNK = 0.555


def expect_outdoor_per_nonzero_chunk(day, start_multiplier, peak_multiplier, peak_day):
    """P19: the outdoor zombies per non-zero chunk at the first load of a place on world day `day` (world age in days): the stock rate 0.555 times a multiplier that
    rises in a straight line from the start multiplier on day 0 to the peak multiplier on the peak day and stays there. Measured on 8 places-in-time (7 to 56 days,
    peak multipliers 0, 1.5, 3, peak days 14 and 28): every run 0 to 11 percent above this line (mean +4.5 percent)."""
    ramp = min(max(day / peak_day, 0.0), 1.0)
    return OUTDOOR_PER_NONZERO_CHUNK * (start_multiplier + (peak_multiplier - start_multiplier) * ramp)
