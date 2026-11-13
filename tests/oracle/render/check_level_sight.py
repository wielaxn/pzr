#!/usr/bin/env python3
"""Our could-see flags of every level against the stock's listings (spec/render/vision.md V35, V36): per level the could-see count of squares that hold an object
and the share of squares on which the two agree.

    python3 tests/oracle/render/check_level_sight.py [--out DIR] [--no-render] [--strict] [--can-see]

The scenes are the ten listings of the cross-level task (K-3) and, apart, the held-out ones, rendered by `vanilla_offscreen` (release build, profile faithful, offscreen, no window, no audio) with
OUR sight (`--own-sight`) and the doors as the stock listing of each shot has them. Output goes to `.local/engine/level_sight` unless `--out` says otherwise.
Prints one line per scene and level that holds a could-see square in either listing: the stock's count, ours, the relative difference and the agreement over the squares both
worlds have. With `--strict` the exit status is 1 when a level's count is more than 5 percent off (for a stock count of 20 or more) or an agreement is below 90 percent.
`--can-see` prints the same for the can-see flag. Pillow is not needed.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"
OFFSCREEN = ROOT / "crates" / "target" / "release" / "examples" / "vanilla_offscreen"

# (run, scene): the could-see listings the stock wrote with the player on a roof, a mezzanine, a stair, a ground floor and in a basement.
SCENES = [
    ("ca-g1", "ca_up1_S"),
    ("ca-g3", "ca_up1_N2"),
    ("ca-g3", "ca_up1_W"),
    ("ca-g4", "ca_m1_z1"),
    ("ca-g4", "ca_m2_z1"),
    ("ca-g4", "ca_m2_stairs_z0"),
    ("ca-g4", "ca_m2_z0"),
    ("ca-g4", "ca_m1_z0"),
    ("ca-g4", "ca_b1_z0"),
    ("ca-g4", "ca_b1_zm1"),
]
# Scenes the one-level share of the line rule was not fitted on (listed apart; they never fail `--strict`). The two-level shares were fitted on the six out-of-doors ones
# (`ca_m1_out_*`, `ca_m2_out_se`, `ca_m5_out`, `ca_ws3_N`, `ca_ww3_E`): their level 2 rows are fit rows, not hold-out rows.
HELD_OUT = [
    ("ca-g4", "ca_m1_out_nw"),
    ("ca-g4", "ca_m1_out_se"),
    ("ca-g4", "ca_m2_out_se"),
    ("ca-g4", "ca_m5_out"),
    ("ca-g1", "ca_we1_W"),
    ("ca-g1", "ca_ws3_N"),
    ("ca-g1", "ca_ww3_E"),
    ("ca-g4", "ca_m1_z2"),
    ("ca-g4", "ca_m1_z3"),
    ("ca-g4", "ca_m5_z0"),
    ("ca-g4", "ca_m5_zm1"),
    ("ca-g4", "ca_b1_z1"),
]
COUNT_TOLERANCE = 0.05
AGREEMENT_FLOOR = 0.90
SMALLEST_COUNT_CHECKED = 20
COULD_SEE, CAN_SEE = 4, 2
EXISTS = 1


def run_folder(run):
    folder = GOLDEN / run
    return folder if folder.exists() else GOLDEN / "discarded" / run


def render(out):
    for run in sorted({run for run, _ in SCENES + HELD_OUT}):
        names = [name for r, name in SCENES + HELD_OUT if r == run]
        doors = out / run / "doors"
        subprocess.run([sys.executable, str(ROOT / "tests/oracle/render/scene_door_states.py"), run, str(doors), *names], check=True)
        command = [str(OFFSCREEN), "--out", str(out / run), "--run-id", f"level-sight-{run}", "--profile", "faithful", "--door-states-dir", str(doors)]
        for name in names:
            command += ["--scene", str(ROOT / "tools/oracle/screen_scenes" / f"{name}.json")]
        done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
        if done.returncode not in (0, 1):
            sys.exit(done.stderr[-2000:])


def stock_squares(run, name):
    listing = json.loads((run_folder(run) / f"{name}.json").read_text())
    return {(r[0], r[1], r[2]): (r[3], bool(r[7])) for r in listing["visibility"]["squares"] if r[3] & EXISTS}


def our_flags(out, run, name):
    cuts = json.loads((out / run / f"{name}.squares.json").read_text())["cuts"]
    return {(r[0], r[1], r[2]): r[4] for r in cuts}


def compare(stock, ours, bit):
    rows = {}
    for place, (flags, has_object) in stock.items():
        if place not in ours:
            continue
        z = place[2]
        row = rows.setdefault(z, {"stock": 0, "ours": 0, "agree": 0, "both": 0})
        stock_sees = bool(flags & (COULD_SEE | CAN_SEE if bit == COULD_SEE else CAN_SEE))
        our_sees = bool(ours[place] & (COULD_SEE | CAN_SEE if bit == COULD_SEE else CAN_SEE))
        row["both"] += 1
        row["agree"] += stock_sees == our_sees
        if has_object:
            row["stock"] += stock_sees
            row["ours"] += our_sees
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out")
    parser.add_argument("--no-render", action="store_true")
    parser.add_argument("--strict", action="store_true")
    parser.add_argument("--can-see", action="store_true")
    args = parser.parse_args()
    out = Path(args.out) if args.out else ROOT / ".local" / "engine" / "level_sight"
    if not args.no_render:
        render(out)
    bit = CAN_SEE if args.can_see else COULD_SEE
    failures = 0
    for run, name in SCENES + HELD_OUT:
        if (run, name) == HELD_OUT[0]:
            print("held out for the one-level share (the two-level shares were fitted on the out-of-doors ones):")
        rows = compare(stock_squares(run, name), our_flags(out, run, name), bit)
        for z in sorted(rows):
            row = rows[z]
            if row["stock"] == 0 and row["ours"] == 0:
                continue
            difference = (row["ours"] - row["stock"]) / row["stock"] if row["stock"] else float("inf")
            agreement = row["agree"] / row["both"]
            bad = agreement < AGREEMENT_FLOOR or (row["stock"] >= SMALLEST_COUNT_CHECKED and abs(difference) > COUNT_TOLERANCE)
            failures += bad and (run, name) in SCENES
            print(f"{name:<18} level {z:>2}: stock {row['stock']:>4} ours {row['ours']:>4} ({difference * 100:+6.1f}%) agreement {agreement * 100:5.1f}% of {row['both']}{'  <-- OUT' if bad else ''}")
    if args.strict and failures:
        sys.exit(1)


if __name__ == "__main__":
    main()
