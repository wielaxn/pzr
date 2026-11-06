#!/usr/bin/env python3
"""Wall pieces of one square (spec/render/vision.md V31, V32): does sight pass a row or column whose squares hold several tile objects?

    python3 tests/oracle/vision/walls_report.py RUN [--cuts]

Reads the `vis` rows of the scenes `r_vis_walls_n` (rows 3 squares north of the player), `r_vis_walls_w` (columns 3 squares east) and `r_vis_walls_cut` of a golden run
(`make_vision_scenes.py`).  For every phase it takes the squares well behind the row (within 3 squares to either side of the player's line, 4 to 10 squares past it) and prints
the share the game flags as could-see, and what four readings of the tile flags predict for the row:

  union   the flags of all objects of the square are joined, then the edge is blocked when it collides and is neither transparent nor a door piece
  strip   as union, but the joined transparent flag is first dropped when any object of the square has the cut flag of that edge, no transparent flag of that edge and no corner post
          flag (the reading of spec V31)
  any     each object is decided alone and the edge is blocked when any object collides without being transparent or a door piece
  first   only the first object of the square counts
  last    only the last object of the square counts

A row that blocks hides every square behind it (share 0), one that passes shows them all (share 1); a share between the two is reported as mixed.  With --cuts the cut-away flags
of the squares of the row in `r_vis_walls_cut` are printed (flag 1 = north wall cut) with the game's own `cutprops` (sprite flags cutN / cutW joined over the objects).
"""
import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import model  # noqa: E402

PX, PY = 10652, 9311


def blocks(flags, axis):
    return f"collide{axis}" in flags and f"transparent{axis}" not in flags and f"door{axis}" not in flags


def strips_transparent(f, axis):
    return f"cut{axis}" in f and f"transparent{axis}" not in f and "WallSE" not in f


def readings(sprite_flags, axis):
    """Predicted 'row blocks' under each reading; sprite_flags is the list of flag sets of the square's objects in order."""
    union = set().union(*sprite_flags) if sprite_flags else set()
    stripped = set(union)
    if any(strips_transparent(f, axis) for f in sprite_flags):
        stripped.discard(f"transparent{axis}")
    return {"union": blocks(union, axis), "strip": blocks(stripped, axis), "any": any(blocks(f, axis) for f in sprite_flags),
            "first": blocks(sprite_flags[0], axis) if sprite_flags else False, "last": blocks(sprite_flags[-1], axis) if sprite_flags else False}


def square_flags(sq, sprites):
    out = []
    for entry in sq[7].split("|") if sq[7] else []:
        name = entry.split(":")[0]
        if name in sprites and sprites[name]["type"] != "floor" and not name.startswith(("blends_", "floors_")):
            out.append((name, sprites[name]["flags"]))
    return out


def phase_rows(run):
    names = model.phase_names(run)
    for scene, d in model.load_scene(run):
        yield scene, names.get((scene, d.get("phase", 1)), str(d.get("phase", 1))), d


def share_behind(d, axis):
    seen = total = 0
    for x, y, z, flags, *_ in d["squares"]:
        if not flags & 1:
            continue
        dx, dy = x - PX, y - PY
        if axis == "N":
            ok = abs(dx) <= 3 and -10 <= dy <= -4
        else:
            ok = abs(dy) <= 3 and 4 <= dx <= 10
        if ok:
            total += 1
            seen += bool(flags & 4)
    return seen, total


def report_los(run, sprites):
    print(f"{'phase':14s} {'row objects':60s} {'could':>9s} {'verdict':>8s}  union strip any first last")
    score = {"union": 0, "strip": 0, "any": 0, "first": 0, "last": 0}
    rows = 0
    for scene, phase, d in phase_rows(run):
        if scene not in ("r_vis_walls_n", "r_vis_walls_w"):
            continue
        axis = "N" if scene.endswith("_n") else "W"
        x, y = (PX, PY - 3) if axis == "N" else (PX + 3, PY)
        sq = next(s for s in d["squares"] if s[0] == x and s[1] == y and s[2] == 0)
        objs = square_flags(sq, sprites)
        seen, total = share_behind(d, axis)
        verdict = "passes" if seen == total else "blocks" if seen == 0 else "mixed"
        pred = {k: ("blocks" if v else "passes") for k, v in readings([f for _, f in objs], axis).items()}
        if phase.startswith("cross"):
            continue
        rows += 1
        for k in score:
            score[k] += pred[k] == verdict
        print(f"{phase:14s} {','.join(n for n, _ in objs):60s} {seen:4d}/{total:<4d} {verdict:>8s}  " + " ".join(f"{pred[k]:>6s}" for k in ("union", "strip", "any", "first", "last")))
    print(f"phases where the reading is right, of {rows}: {score}")


def report_cross(run, sprites):
    for scene, phase, d in phase_rows(run):
        if scene == "r_vis_walls_n" and phase.startswith("cross"):
            sq = next(s for s in d["squares"] if s[0] == PX and s[1] == PY - 3 and s[2] == 0)
            seen, total = share_behind(d, "N")
            print(f"{phase:14s} {sq[7]} could {seen}/{total}")


def report_cuts(run, sprites):
    for scene, phase, d in phase_rows(run):
        if scene != "r_vis_walls_cut":
            continue
        cuts = {(c[0], c[1]): c for c in d.get("cuts", [])}
        row = [cuts.get((PX + k, PY - 3)) for k in range(-3, 4)]
        flags = [c[3] if c else 0 for c in row]
        props = [c[9] if c else 0 for c in row]
        sq = next(s for s in d["squares"] if s[0] == PX and s[1] == PY - 3 and s[2] == 0)
        print(f"{phase:10s} cutflags {flags} cutprops {props} objects {sq[7]}")


CASE_FLAGS = ("collide", "transparent", "door", "cut")        # the edge flags that matter, with the axis letter appended


def write_cases(run, sprites, out):
    """The measured rows as unit-test cases for a square-flag implementation: per case the edge flags of every object (no sprite names) and what the game did."""
    lines = ["# case\taxis\tobjects (edge flags of each object, in order; + joins objects)\tgame (passes or blocks)\tsource run"]
    for scene, phase, d in phase_rows(run):
        if scene not in ("r_vis_walls_n", "r_vis_walls_w") or phase.startswith("cross"):
            continue
        axis = "N" if scene.endswith("_n") else "W"
        x, y = (PX, PY - 3) if axis == "N" else (PX + 3, PY)
        sq = next(s for s in d["squares"] if s[0] == x and s[1] == y and s[2] == 0)
        objs = square_flags(sq, sprites)
        seen, total = share_behind(d, axis)
        cells = []
        for _, flags in objs:
            names = [f"{c}{axis}" for c in CASE_FLAGS if f"{c}{axis}" in flags]
            if "WallSE" in flags:
                names.append("WallSE")
            cells.append(",".join(names) or "-")
        lines.append(f"{phase}\t{axis}\t{'+'.join(cells)}\t{'passes' if seen == total else 'blocks'}\t{run}")
    Path(out).write_text("\n".join(lines) + "\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--cuts", action="store_true")
    ap.add_argument("--cases", help="write the measured rows as flag-level unit-test cases to this file")
    args = ap.parse_args()
    sprites = model.load_sprites()
    if args.cases:
        write_cases(args.run, sprites, args.cases)
        return
    if args.cuts:
        report_cuts(args.run, sprites)
        return
    report_los(args.run, sprites)
    report_cross(args.run, sprites)


if __name__ == "__main__":
    main()
