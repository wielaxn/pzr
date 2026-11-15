#!/usr/bin/env python3
"""The gates G1 to G6 and G8 (flag part) of spec/render/vision-smooth.md on a directory of flag logs of ours (`ours.py flags`, our client's `--flag-log`).

    python3 tools/parity/vision_smooth/gates.py .local/golden/vision_smooth/<set>/ours_flags [--updates-per-second 60]

Prints one line per gate with the numbers and PASS or FAIL against the limits of the spec's table; G7 (the doorway) and G9 (video) are not read here. At 30 updates a
second only G1 and G2 apply and the numbers are those of the 30 a second tolerance. Python 3.11+, numpy."""
import argparse
import sys
from collections import Counter
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import analyse  # noqa: E402
import series  # noqa: E402

# G2 limits by family at 60 a second: (low, high) of the fractional best lag.
LAG_LIMITS = {"turn90_aim": (5.9, 7.0), "turn180_aim": (5.9, 7.0), "keyturn90_walk": (6.3, 7.1), "walk_e": (4.7, 6.1), "run_e": (5.6, 6.4)}
LAG_LIMITS_30 = (2.8, 3.9)
FIRST_CHANGE = (5, 8)
ENTRY_MEDIAN, ENTRY_QUARTILES = (5, 8), (4, 9)
MAX_LOOK_STEP = 11.0


def check(name, ok, text):
    print(f"{'PASS' if ok else 'FAIL'}  {name}: {text}")
    return ok


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("dir", type=Path)
    ap.add_argument("--updates-per-second", type=int, default=60)
    args = ap.parse_args()
    period = 4 if args.updates_per_second == 60 else 2
    runs = {p.stem: series.load(p) for p in sorted(args.dir.glob("*.jsonl")) if not p.stem.startswith("door")}
    reports = {n: analyse.report(r) for n, r in runs.items() if not n.startswith("pan")}
    families = {}
    for name, rep in reports.items():
        families.setdefault(analyse.family(name), []).append(rep)
    ok = True
    # G1
    gaps = Counter()
    for fam, reps in families.items():
        for rep in reps:
            gaps.update(rep["gap_hist"])
    total = sum(gaps.values())
    multiples = all(g % period == 0 for g in gaps)
    share = gaps.get(period, 0) / total if total else 0
    ok &= check("G1 gaps", multiples and share >= 0.9, f"every gap a multiple of {period}: {multiples}; {100 * share:.0f} % equal {period} ({dict(sorted(gaps.items()))})")
    moving = Counter()
    for fam, reps in families.items():
        if fam.startswith(("walk", "run", "keyturn")):
            for rep in reps:
                moving.update(rep["gap_hist"])
    if moving:
        ok &= check("G1 gaps while the player moves", moving.get(period, 0) / sum(moving.values()) >= 0.9, f"{100 * moving.get(period, 0) / sum(moving.values()):.0f} % equal {period} ({dict(sorted(moving.items()))})")
    # G2
    for fam, reps in families.items():
        low, high = LAG_LIMITS.get(fam, (None, None)) if args.updates_per_second == 60 else LAG_LIMITS_30
        for rep in reps[:1]:
            lag = rep["lag"]["fractional"]
            ok &= check(f"G2 lag {fam}", low <= lag <= high, f"fractional {lag:.2f} (limits {low} to {high}), best whole {rep['lag']['best']}")
    # G3
    for fam, reps in families.items():
        for rep in reps[:1]:
            t = rep["trigger"]
            start = t.get("look") if "turn" in fam else t.get("move")
            first = (rep["block_changes_after_trigger"] or [None])[0]
            if start is None or first is None:
                continue
            if "turn" in fam:
                ok &= check(f"G3 first change {fam}", FIRST_CHANGE[0] <= first <= FIRST_CHANGE[1], f"+{first} updates after the look first moves (limits {FIRST_CHANGE[0]} to {FIRST_CHANGE[1]})")
            else:
                print(f"info  G3 first change {fam}: +{first} updates after the position first moves (the stock: walk +4 to +7, run +11; no limit in the spec's table)")
    # G4
    entries = [d for reps in families.values() for rep in reps for d in rep["entry_delays"] + rep["exit_delays"]]
    if entries:
        q = analyse.quantiles(entries)
        ok &= check("G4 entry and exit", ENTRY_MEDIAN[0] <= q["median"] <= ENTRY_MEDIAN[1] and q["q1"] >= ENTRY_QUARTILES[0] and q["q3"] <= ENTRY_QUARTILES[1], analyse.fmt_q(q))
    # G5 (the step; the 50 and 90 percent times are compare.py's)
    steps = [rep["look_turn_deg_per_update"] for reps in families.values() for rep in reps if rep.get("look_turn_deg_per_update")]
    if steps:
        ok &= check("G5 look step", max(steps) <= MAX_LOOK_STEP, f"largest step in the first 30 updates {max(steps):.2f} degrees an update (limit {MAX_LOOK_STEP}); 50 and 90 percent times: compare.py --ours-flags")
    # G6
    faded = 0
    for rep in (r for reps in families.values() for r in reps):
        for square in rep["fresh"]:
            for (dm, tdm, _, _), _ in square["seq"]:
                if round(dm, 2) not in (0.0, 0.5, 0.65, 1.0) or round(tdm, 2) not in (0.0, 0.5, 0.65, 1.0):
                    faded += 1
                    break
    changed = sum(rep["leaving_kept_changed"][1] for reps in families.values() for rep in reps)
    ok &= check("G6 steps", faded == 0 and changed == 0, f"{faded} fresh squares with a fade, {changed} seen squares that leave the cone changed")
    # G8 flag part
    for name, run in runs.items():
        if name.startswith("pan"):
            changes = analyse.block_changes(run, 10)
            ok &= check(f"G8 {name}", not changes, f"{len(changes)} flag changes after update 10")
    print("ALL PASS" if ok else "SOME FAIL")


if __name__ == "__main__":
    main()
