#!/usr/bin/env python3
"""Camera follow check (rules F1 to F4 of spec/render/camera.md): the offsets of every event of every frame against rule C1 of
spec/render/projection.md applied to the player's position at that event and at the previous update.

    python3 tests/oracle/camera/check_follow.py <mod_output.jsonl> [--tag-prefix f_] [--width 1280 --height 720]
"""
import argparse
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import load, predicted_off  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--tag-prefix", default="f_")
    ap.add_argument("--width", type=int, default=1280)
    ap.add_argument("--height", type=int, default=720)
    a = ap.parse_args()
    rows = load(a.out, a.tag_prefix)
    stats = defaultdict(lambda: [0, 0, 0, 0, 0])      # n, exact now, exact previous update, worst now, worst previous
    last_pos = {}
    for r in rows:
        key = (r["tag"], r["src"])
        now = predicted_off(r["px"], r["py"], r["pz"], a.width, a.height, r["zoom"])
        prev = last_pos.get(r["tag"], (r["px"], r["py"], r["pz"]))
        pv = predicted_off(*prev, a.width, a.height, r["zoom"])
        dn = max(abs(r["ox"] - now[0]), abs(r["oy"] - now[1]))
        dp = max(abs(r["ox"] - pv[0]), abs(r["oy"] - pv[1]))
        s = stats[key]
        s[0] += 1
        s[1] += dn == 0
        s[2] += dp == 0
        s[3] = max(s[3], dn)
        s[4] = max(s[4], dp)
        if r["src"] == "tick":
            last_pos[r["tag"]] = (r["px"], r["py"], r["pz"])
    check_order(a.out, a.tag_prefix)
    print(f"{'tag':14} {'event':7} {'n':>5} {'= now':>7} {'= prev tick':>12} {'worst now':>10} {'worst prev':>11}")
    for (tag, src), s in sorted(stats.items()):
        print(f"{tag:14} {src:7} {s[0]:5} {s[1]:7} {s[2]:12} {s[3]:10} {s[4]:11}")


def check_order(path, prefix):
    """O1: the events of a frame come in the order tick, post, render, pupd (then the next frame's tick)."""
    rows = sorted(load(path, prefix), key=lambda r: r["seq"])
    cycle = ["tick", "post", "render", "pupd"]
    bad = 0
    total = 0
    for a, b in zip(rows, rows[1:]):
        if a["tag"] != b["tag"] or b["seq"] != a["seq"] + 1:
            continue
        total += 1
        if cycle[(cycle.index(a["src"]) + 1) % 4] != b["src"]:
            bad += 1
    print(("PASS" if not bad else "FAIL") + f" O1 event order: {total - bad} of {total} successive events follow tick, post, render, pupd")
    return bad


if __name__ == "__main__":
    main()
