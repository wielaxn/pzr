#!/usr/bin/env python3
"""Objects that stand on the levels above a seen street are lit as the stock lights them (decision D215, `lighting-grid.md` LG13, LG14).

    python3 tools/parity/render_scene/upper_level_objects.py [--case NAME] [--limit LEVELS] [--flags] [--window]

Pictures. For each case a stock run (a street lamp's head on level 1, a wooden power pole whose cross-arm, insulators and wires stand on
level 2) is drawn twice by ours: from the stock's flags of the squares of level 0 only (the rows of the levels above are dropped, so what lights the
air above a seen square is our rule) and from every flag the stock lists. The two pictures must agree over the boxes of the upper parts (a
lamp: a fixed box of the picture; a pole: the head and the wires, placed from the player's screen position in the sidecar and the pole's
column): at most `--limit` of the pixels (default 0.5 percent) may differ by more than 8 levels in a channel. That isolates the rule from the
drawing (ours against the stock's own picture is printed too: its floor is the noise of the drawing, 2 to 6 levels in these boxes). With the
rule of one level the head of a pole on level 2 is black and the check fails on it. A case whose stock run is missing prints
BLOCKED for that case and does not fail. Needs Pillow and numpy, the stock runs under `.local/golden/screens` and the built
`vanilla_offscreen` example.

Flags (`--flags`, no picture, no build). The rule on the stock's own listings: a square that holds objects, has no solid floor of its own and
has only floorless squares between it and a seen square of level 0 counts as seen (the chain of D215 up through the levels), against the
stock's seen flag of that square, over every listing in which the player stands on level 0. The agreement of the chain and of the rule of
one level only is printed per level; the chain must agree with the stock at least as often as the rule of one level (it does 0.83 against
0.34 on level 2: `lighting-grid.md` LG14). The squares the chain misses (stock sees them, the ground below is unseen) belong to the sight
across levels (`vision.md` V35), not to this rule.

Window (`--window`, needs the built `pz-client`). The owner's place: the window client (profile `faithful-cosmetic`, silent, a private hidden
display through `tools/parity/client_window/run_client.py`, size 1280 by 1000: the pole's head is about 500 pixels above its foot) starts
at (10690.5, 9377.5, 0), walks `WA` for 300 updates and writes its picture at update 330, which shows the pole at (10679, 9381) from the driveway.
At most 0.5 percent of the pixels of the box of the head and cross-arm (`WINDOW_HEAD_BOX`) may be colour 0 (black); unlit, 26 percent were, and the one black pixel
of the lit picture is the art of a wire (a chosen bar, like the pictures' limit). The sight across levels alone already lights
this pole in the window, so the check guards the whole path (sight, memory, chain, drawing) and does not isolate the chain; the pictures above do.
"""
import argparse
import collections
import glob
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"
EXAMPLE = ROOT / "crates" / "target" / "release" / "examples" / "vanilla_offscreen"
TILES_DUMP = ROOT / ".local" / "golden" / "tiles_dump"
# The picture's pixels: a square is 128 wide and 64 high, a level 192 high (zoom 1).
SQUARE_W, SQUARE_H, LEVEL_H = 128, 64, 192
# Two pixels differ when a channel differs by more than this many levels.
PIXEL_STEP = 8
# The street lamp's head and the upper pole of `r_lt_pole`, in the picture's pixels (x0, y0, x1, y1).
LAMP_BOX = (1076, 0, 1094, 250)
# The pole's head, cross-arm and insulators in the window picture of `--window` (x0, y0, x1, y1), read off the picture of the walk below.
WINDOW_HEAD_BOX = (270, 170, 415, 265)
WINDOW_BLACK_LIMIT = 0.005
WINDOW_SIZE = "1280x1000"
WINDOW_START = (10690.5, 9377.5, 0)
WINDOW_WALK_UPDATES, WINDOW_CAPTURE_UPDATE, WINDOW_SETTLE = 300, 330, 60
# Cases: name -> (stock run, scene, the column of the pole whose upper parts stand on level 2, or None for the lamp's fixed box).
# `lamp` is the first rule of D215 (level 1); the poles are the chain (level 2): `pole` the owner's, `pole_behind` the same pole with the player
# facing away, `pole_holdout` another pole of the same kind (another head) at the same offset, which no constant was fitted on.
CASES = {
    "lamp": ("lt4-pole", "r_lt_pole", None),
    "pole": ("lt5-pole3", "r_lt_pole3", (10679, 9381)),
    "pole_behind": ("lt5-pole3", "r_lt_pole3n", (10679, 9381)),
    "pole_holdout": ("lt5-pole3", "r_lt_pole4", (10599, 9381)),
}


def stripped_run(golden, scene, scratch):
    """A copy of the stock run's sidecar with only the squares of level 0 listed."""
    out = scratch / "stripped"
    out.mkdir(exist_ok=True)
    sidecar = json.loads((GOLDEN / golden / f"{scene}.json").read_text())
    sidecar["visibility"]["squares"] = [row for row in sidecar["visibility"]["squares"] if row[2] == 0]
    (out / f"{scene}.json").write_text(json.dumps(sidecar))
    shutil.copy(GOLDEN / golden / f"{scene}.png", out / f"{scene}.png")
    return out


def draw(scene, golden, seen_dir, label, scratch):
    scenes = scratch / "scenes.txt"
    scenes.write_text(scene + "\n")
    run = GOLDEN / golden
    size = json.loads((run / f"{scene}.json").read_text())["resolution"]
    argv = [str(EXAMPLE), "--profile", "faithful", "--seed", "pzr", "--scene-list", str(scenes), "--out", str(scratch / label),
            "--run-id", f"upper_level_objects_{label}", "--size", size, "--stock-climate", str(run), "--stock-lights", str(run),
            "--stock-seen", str(seen_dir)]
    done = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
    if done.returncode != 0:
        raise RuntimeError(done.stdout + done.stderr)
    return scratch / label / f"{scene}.png"


def pole_boxes(golden, scene, column):
    """The boxes of a pole's head and of its wires, placed from the player's screen position of the sidecar: the head is the part above the
    base of level 2, the wires run north (up the picture) and south-west from it."""
    sidecar = json.loads((GOLDEN / golden / f"{scene}.json").read_text())
    player = next(c for c in sidecar["visibility"]["characters"] if c[0] == "player")
    foot_x = player[5] + ((column[0] + 0.5 - player[1]) - (column[1] + 0.5 - player[2])) * SQUARE_W / 2
    foot_y = player[6] + ((column[0] + 0.5 - player[1]) + (column[1] + 0.5 - player[2])) * SQUARE_H / 2
    base = foot_y - 2 * LEVEL_H
    head = (foot_x - 70, base - 140, foot_x + 70, base + 6)
    wires = (foot_x - 640, base - 330, foot_x + 140, base + 330)
    return {"head": head, "wires": wires}


def clipped(box, picture):
    height, width = picture.shape[:2]
    x0, y0, x1, y1 = (int(round(v)) for v in box)
    x0, y0, x1, y1 = max(x0, 0), max(y0, 0), min(x1, width), min(y1, height)
    return (x0, y0, x1, y1) if x1 > x0 and y1 > y0 else None


def case_results(golden, scene, column):
    """{box name: (share of the box's pixels where ours from the level 0 flags differs from ours from every stock flag, mean absolute error of
    the first against the stock's picture, the same for the second), or None when the box is outside the picture}."""
    import numpy as np
    from PIL import Image

    def load(path):
        return np.asarray(Image.open(path).convert("RGB")).astype(float)

    boxes = {"upper part": LAMP_BOX} if column is None else pole_boxes(golden, scene, column)
    with tempfile.TemporaryDirectory() as tmp:
        scratch = Path(tmp)
        rule = load(draw(scene, golden, stripped_run(golden, scene, scratch), "rule", scratch))
        given = load(draw(scene, golden, GOLDEN / golden, "given", scratch))
        stock = load(GOLDEN / golden / f"{scene}.png")
    results = {}
    for name, box in boxes.items():
        place = clipped(box, stock)
        if place is None:
            results[name] = None
            continue
        x0, y0, x1, y1 = place
        part = (slice(y0, y1), slice(x0, x1))
        share = float((np.abs(rule[part] - given[part]).max(axis=2) > PIXEL_STEP).mean())
        results[name] = (share, np.abs(rule[part] - stock[part]).mean(axis=(0, 1)), np.abs(given[part] - stock[part]).mean(axis=(0, 1)))
    return results


def run_pictures(names, limit):
    if not EXAMPLE.exists():
        print("BLOCKED: the vanilla_offscreen example is not built")
        return 0
    failed = False
    for name in names:
        golden, scene, column = CASES[name]
        if not (GOLDEN / golden / f"{scene}.json").exists():
            print(f"{name}: BLOCKED, no stock run {golden}/{scene}")
            continue
        for box, result in case_results(golden, scene, column).items():
            if result is None:
                print(f"{name} {box}: FAIL, the box is outside the picture")
                failed = True
                continue
            share, error, floor = result
            ok = share <= limit
            failed |= not ok
            print(f"{name} {box}: {'ok' if ok else 'FAIL'} {100 * share:.2f} % of the pixels differ from ours drawn with every stock flag "
                  f"(limit {100 * limit:.2f} %); error against the stock {error.round(2).tolist()}, drawn with every stock flag {floor.round(2).tolist()}")
    return 1 if failed else 0


def solid_floor_names():
    """Names of the sprites with a solid floor, from the tiles dump of the oracle."""
    runs = sorted(TILES_DUMP.glob("*/snapshots.jsonl"))
    for run in runs:
        names = set()
        for raw in run.read_text().splitlines():
            line = json.loads(raw)
            if line.get("kind") == "sprite" and "solidfloor" in line.get("flags", []):
                names.add(line["name"])
        if names:
            return names
    return None


def run_flags():
    floors = solid_floor_names()
    if floors is None:
        print("BLOCKED: no tiles dump under .local/golden/tiles_dump")
        return 0
    tally = {}
    for path in sorted(glob.glob(str(GOLDEN / "*" / "*.json"))):
        if path.endswith("meta.json") or "/discarded/" in path:
            continue
        try:
            sidecar = json.loads(Path(path).read_text())
        except ValueError:
            continue
        visibility = sidecar.get("visibility")
        if not isinstance(visibility, dict) or "squares" not in visibility:
            continue
        players = [c for c in visibility.get("characters", []) if c[0] == "player"]
        if not players or players[0][3] != 0:
            continue
        add_listing(tally, visibility["squares"], floors)
    print("level  squares  chain agrees  rule of one level agrees")
    worse = False
    for level in sorted(tally):
        counts = tally[level]
        total = counts["total"]
        chain = (counts[True, True] + counts[False, False]) / total
        one = counts["one_level_agrees"] / total
        worse |= level <= 2 and chain < one
        print(f"{level:5d}  {total:7d}  {chain:12.3f}  {one:24.3f}")
    return 1 if worse else 0


def add_listing(tally, rows, floors):
    """Adds the squares of a listing that hold objects and no floor of their own, above level 0, to the tally of their level."""
    by_place = {(r[0], r[1], r[2]): r for r in rows}

    def has_floor(row):
        return any(name.split(":")[0] in floors for name in str(row[7]).split("|") if name)

    for (x, y, z), row in by_place.items():
        if z < 1 or not row[3] & 1 or not row[7] or has_floor(row):
            continue
        ground = by_place.get((x, y, 0))
        ground_seen = bool(ground and ground[3] & 8)
        chain = ground_seen
        for level in range(1, z):
            between = by_place.get((x, y, level))
            if between and between[3] & 1 and has_floor(between):
                chain = False
        stock = bool(row[3] & 8)
        counts = tally.setdefault(z, collections.Counter())
        counts["total"] += 1
        counts[chain, stock] += 1
        counts["one_level_agrees"] += (ground_seen and z == 1) == stock


def run_window():
    """The window client's picture at the owner's place: no black pixel in the pole's head box."""
    import numpy as np
    from PIL import Image
    sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
    sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
    import capture_ours
    from run_client import Display, client_env
    if not capture_ours.CLIENT.exists():
        print("BLOCKED: the pz-client binary is not built")
        return 0
    lines = [{"kind": "scenario", "name": "pole_window", "actor": "player", "start": list(WINDOW_START), "facing": [0.7071, 0.7071],
              "settle": WINDOW_SETTLE, "updates": WINDOW_CAPTURE_UPDATE + 30},
             {"u": 0, "keys": "WA"}, {"u": WINDOW_WALK_UPDATES, "keys": ""}]
    size = tuple(int(v) for v in WINDOW_SIZE.split("x"))
    with tempfile.TemporaryDirectory() as tmp:
        scratch = Path(tmp)
        script, picture = scratch / "pole_window.jsonl", scratch / "pole_window.png"
        script.write_text("\n".join(json.dumps(line) for line in lines) + "\n")
        display = Display(scratch, size)
        try:
            capture_ours.capture_update(script, WINDOW_SETTLE, WINDOW_CAPTURE_UPDATE, picture, client_env(display, scratch), WINDOW_SIZE,
                                        ["--profile", "faithful-cosmetic"])
        finally:
            display.stop()
        shot = np.asarray(Image.open(picture).convert("RGB")).astype(int)
    x0, y0, x1, y1 = WINDOW_HEAD_BOX
    black = int((shot[y0:y1, x0:x1].sum(axis=2) == 0).sum())
    share = black / ((x1 - x0) * (y1 - y0))
    print(f"window head box: {'ok' if share <= WINDOW_BLACK_LIMIT else 'FAIL'} {black} pixels of colour 0 ({100 * share:.2f} % of the box, limit {100 * WINDOW_BLACK_LIMIT:.2f} %)")
    return 1 if share > WINDOW_BLACK_LIMIT else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--case", action="append", choices=sorted(CASES), help="a case to run (default: all)")
    parser.add_argument("--limit", type=float, default=0.005, help="the share of a box's pixels that may differ (default 0.5 percent)")
    parser.add_argument("--flags", action="store_true", help="the rule on the stock's flags, no picture")
    parser.add_argument("--window", action="store_true", help="the window client at the owner's place: no black pixel in the pole's head")
    args = parser.parse_args()
    if args.flags:
        return run_flags()
    if args.window:
        return run_window()
    return run_pictures(args.case or list(CASES), args.limit)


if __name__ == "__main__":
    sys.exit(main())
