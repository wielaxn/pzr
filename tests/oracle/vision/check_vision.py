#!/usr/bin/env python3
"""Vision checker (spec/render/vision.md): the could-see and can-see squares of a scene against the game's flags, per scene.

    python3 tests/oracle/vision/check_vision.py [--runs RUN ...] [--scenes NAME ...] [--model corner_low|java] [--ours DIR] [--show] [--list]

Reference: the `vis` rows of the golden screen runs (`.local/golden/screens/<run>/mod_output.jsonl`): every square within 14 of the player has
flags 2 (can see) and 4 (could see).  Compared per scene, on the player's level:
  could-see   a square the game flags 4 or 2, against the set a vision implementation reports
  can-see     a square the game flags 2, against the set reported (cone and near circle)
The implementation is either the reference model of `model.py` (`--model`, a spec-writer model, not engine code) or our own output (`--ours DIR`):
one file `<scene>.sight.json` per scene with `{"could_see": [[x, y, z], ...], "can_see": [[x, y, z], ...]}`, every square of level z of the player that
the implementation marks, for the squares listed in the golden (the golden listing is the 29 by 29 block round the player; other squares are ignored).

Scenes are the ones with a known facing (cardinal) and a player; every scene is taken from the first run that holds it.
Targets (what the reference model reaches, the implementation must reach at least): could-see agreement 98.0 percent of squares, can-see 97.5 percent
of the squares the game flags could-see (100 percent on the open scenes r_light_N, E, W; indoor scenes use a narrower, state dependent cone, see vision.md rule Vn5).
Exit code 1 with --strict when a target is missed.
"""
import argparse
import glob
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import model  # noqa: E402

ROOT = model.ROOT
FACING = {"N": (0, -1), "E": (1, 0), "S": (0, 1), "W": (-1, 0)}
DEFAULT_RUNS = ["cut-g4", "cut-g5a", "cut-g5b", "rend-g3"]
CONE_HALF_ANGLE_AT_144 = 74.7        # degrees, measured: between 74.67 (seen) and 74.74 (not seen) for the default cone of 144 degrees
CONE_HALF_ANGLE_OFFSET = 2.7         # degrees added to half the cone value (two measured points: 144 and about 133 degrees)
NEAR_RADIUS = 3.5                    # squares, measured between 3.452 and 3.538
COULD_TARGET, CAN_TARGET = 0.980, 0.975


def scene_facings():
    out = {}
    for f in glob.glob(str(ROOT / "tools" / "oracle" / "screen_scenes" / "r_*.json")):
        out[Path(f).stem] = json.loads(Path(f).read_text()).get("facing")
    return out


def golden_scenes(runs, wanted):
    """One entry per scene, or per phase for a scene held in several phases (named `scene__phase`, the key `wanted` may also be the bare scene name)."""
    facings = scene_facings()
    seen = set()
    for run in runs:
        rows = list(model.load_scene(run))
        per_scene = {}
        for name, d in rows:
            per_scene[name] = per_scene.get(name, 0) + 1
        phase_name = model.phase_names(run)
        for base, d in rows:
            name = base if per_scene[base] == 1 else f"{base}__{phase_name.get((base, d.get('phase', 1))) or d.get('phase', 1)}"
            if name in seen or (wanted and name not in wanted and base not in wanted):
                continue
            facing = d.get("player_dir") or facings.get(base)
            players = [c for c in d.get("characters", []) if c[0] == "player"]
            if facing not in FACING or not players:
                continue
            seen.add(name)
            yield run, name, d, facing, players[0]


def reference_can_see(grid, could, player, facing, cone_degrees=144.0):
    """The cone and near circle of vision.md applied to a could-see set (the can-see rule of the reference model)."""
    half = cone_degrees / 2 + CONE_HALF_ANGLE_OFFSET
    fx, fy = FACING[facing]
    out = set()
    for (x, y, z) in could:
        dx, dy = x + 0.5 - player[1], y + 0.5 - player[2]
        dist = math.hypot(dx, dy)
        angle = math.degrees(math.acos(max(-1.0, min(1.0, (dx * fx + dy * fy) / dist)))) if dist else 0.0
        if dist <= NEAR_RADIUS or angle <= half or (int(player[1]), int(player[2])) == (x, y):
            out.add((x, y, z))
    return out


def compare(game, mine, universe):
    tp = len(game & mine)
    fp = len(mine - game)
    fn = len(game - mine)
    agree = len(universe) - fp - fn
    return tp, fp, fn, agree


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", nargs="*", default=DEFAULT_RUNS)
    ap.add_argument("--scenes", nargs="*")
    ap.add_argument("--model", choices=model.VARIANTS, default="corner_low")
    ap.add_argument("--ours", help="folder with <scene>.sight.json files of our implementation")
    ap.add_argument("--show", action="store_true", help="print every differing square")
    ap.add_argument("--list", action="store_true", help="list the scenes (player, facing, counts) and exit")
    ap.add_argument("--strict", action="store_true")
    args = ap.parse_args()
    sprites = model.load_sprites()
    tot = {"could": [0, 0, 0, 0, 0], "can": [0, 0, 0, 0, 0]}
    print(f"{'scene':<16}{'run':<9}{'face':<5}{'game could':>11}{'ours':>6}{'fp':>5}{'fn':>5}{'agree%':>8}   {'game can':>9}{'ours':>6}{'fp':>5}{'fn':>5}")
    for run, name, d, facing, player in golden_scenes(args.runs, args.scenes):
        z = int(player[3])
        grid = model.Grid(d, sprites)
        universe = {(s.x, s.y, s.z) for s in grid.sq.values() if s.exists and s.z == z}
        game_could = {k for k in universe if grid.sq[k].flags & 6}
        game_can = {k for k in universe if grid.sq[k].flags & 2}
        if args.list:
            print(f"{name:<16}{run:<9}{facing:<5} player {player[1]:.2f},{player[2]:.2f},{z}  could {len(game_could)} can {len(game_can)} squares {len(universe)}")
            continue
        if args.ours:
            f = Path(args.ours) / f"{name}.sight.json"
            if not f.exists():
                continue
            data = json.loads(f.read_text())
            mine_could = {tuple(k) for k in data["could_see"]} & universe
            mine_can = {tuple(k) for k in data.get("can_see", [])} & universe
        else:
            mine_could = model.could_see_set(grid, int(player[1] // 1), int(player[2] // 1), z, args.model)
            mine_can = reference_can_see(grid, mine_could, player, facing)
        a = compare(game_could, mine_could, universe)
        b = compare(game_can, mine_can, game_could)
        for key, vals in (("could", a), ("can", b)):
            for i, v in enumerate(vals):
                tot[key][i] += v
            tot[key][4] += len(universe) if key == "could" else len(game_could)
        print(f"{name:<16}{run:<9}{facing:<5}{len(game_could):>11}{len(mine_could):>6}{a[1]:>5}{a[2]:>5}{100 * a[3] / len(universe):>8.1f}   {len(game_can):>9}{len(mine_can):>6}{b[1]:>5}{b[2]:>5}")
        if args.show:
            for k in sorted(mine_could - game_could):
                print("    could: ours only", k)
            for k in sorted(game_could - mine_could):
                print("    could: game only", k)
    if args.list:
        return
    could_pct = tot["could"][3] / max(1, tot["could"][4])
    can_pct = tot["can"][3] / max(1, tot["can"][4])
    print(f"TOTAL could-see: true positives {tot['could'][0]}, ours only {tot['could'][1]}, game only {tot['could'][2]}, agreement {100 * could_pct:.2f} percent of {tot['could'][4]} squares (target {100 * COULD_TARGET:.1f})")
    print(f"TOTAL can-see (over game could-see squares): ours only {tot['can'][1]}, game only {tot['can'][2]}, agreement {100 * can_pct:.2f} percent of {tot['can'][4]} squares (target {100 * CAN_TARGET:.1f}; open scenes are exact, the indoor cone is state dependent)")
    if args.strict and (could_pct < COULD_TARGET or can_pct < CAN_TARGET):
        sys.exit(1)


if __name__ == "__main__":
    main()
