#!/usr/bin/env python3
"""Reads the run of locomotion_graze.lua: for every sequence the least distance of the player's position from the wall's line (while level
with the wall's run), and whether the position was ever beyond the line.

    python3 tests/oracle/player/check_graze.py [.local/motion/player-graze-*/mod_output.jsonl] [--json FILE]
"""
import collections
import glob
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def gap(info, x, y):
    if info["dx"] == 1:
        return info["lineX"] - x
    if info["dx"] == -1:
        return x - info["lineX"]
    if info["dy"] == 1:
        return info["lineY"] - y
    return y - info["lineY"]


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    path = Path(args[0]) if args else Path(sorted(glob.glob(str(ROOT / ".local/motion/player-graze-*/mod_output.jsonl")))[-1])
    infos, rows = {}, collections.defaultdict(list)
    for line in path.read_text().splitlines():
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("ev") == "graze":
            infos[r["tag"]] = r
        elif r.get("kind") == "row" and r.get("tag", "").startswith("graze_"):
            rows[r["tag"]].append(r)
    out = []
    for tag, info in infos.items():
        least, crossed, states = None, False, collections.Counter()
        for r in rows[tag]:
            p = r["p"]
            states[p["st"]] += 1
            along = p["y"] if info["dx"] != 0 else p["x"]
            if not (info["run_lo"] <= along < info["run_hi"]):
                continue
            g = gap(info, p["x"], p["y"])
            least = g if least is None else min(least, g)
            crossed |= g < 0
        out.append({"tag": tag, "least_gap": least, "crossed": crossed, "updates": len(rows[tag]), "states": dict(states)})
        flag = "  CROSSED" if crossed else ""
        shown = "-" if least is None else f"{least:.3f}"
        print(f"{tag}: least gap {shown} over {len(rows[tag])} updates{flag}  {dict(states)}")
    if "--json" in sys.argv:
        Path(sys.argv[sys.argv.index("--json") + 1]).write_text(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
