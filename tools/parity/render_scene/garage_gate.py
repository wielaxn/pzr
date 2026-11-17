#!/usr/bin/env python3
"""Gate of the garage scenes: our cut flags and our pictures against the stock's, scene by scene (spec/render/cutaway.md C8, Terms; QUESTIONS "Garage cut-away").

    python3 tools/parity/render_scene/garage_gate.py OURS_DIR [--base BASE_DIR] [--json OUT]

OURS_DIR is the output folder of `vanilla_offscreen --profile faithful` for the scenes of GARAGE_SCENES (`--scene-list` of the names). The lit and night scenes of
`gar-2` take the stock's seen squares, climate, lights and shut curtains as inputs, as the stock's picture had them (a second call):
    vanilla_offscreen --scene-list GAR2_NAMES --out DIR --profile faithful --stock-seen .local/golden/screens/gar-2 --stock-climate .local/golden/screens/gar-2 \\
        --stock-lights .local/golden/screens/gar-2 --stock-curtains .local/golden/screens/gar-2
and the gate is called on a folder that holds both calls' files.
For each scene: the squares whose cut flags differ from the stock's listing (only squares the stock listed count), the picture's RMSE in percent, and the same for
BASE_DIR when given (a build before a change). The gate fails (exit 1) when a scene gets more flag differences or a higher RMSE than BASE, or, without BASE, when
a flag difference of a scene is more than its limit in LIMITS.
Needs the goldens `gar-1`, `gar-2`, `gates-2` and `cut-store` under `.local/golden/screens`.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"
# scene -> golden run
GARAGE_SCENES = {
    **{f"r_gar_a_d{d}": "gar-1" for d in range(4)},
    **{f"r_gar_a_{p}_d1": "gar-1" for p in ("ne", "nw")},
    **{f"r_gar_d_n{d}": "gar-1" for d in range(4)},
    **{f"r_gar_f_w{d}": "gar-1" for d in range(4)},
    "r_gar_a_lit_d0": "gar-2", "r_gar_a_lit_d1": "gar-2",
    **{f"r_gar_a_n_d{d}": "gar-2" for d in range(3)},
    "r_gar_d_n1_lit": "gar-2", "r_gar_d_n2_lit": "gar-2", "r_gar_d_n1_night": "gar-2",
    "r_gar_f_w1_lit": "gar-2", "r_gar_f_w1_night": "gar-2",
    "r_gate_map_10738_9556": "gates-2", "r_gate_map_10824_9409": "gates-2",
    "r_cutstore_in_s": "cut-store", "r_cutstore_lot": "cut-store",
}
# The squares with a different flag that are known and open (QUESTIONS render.cutaway.garage.001: the square left of the open door's row;
# render.cutaway.collapse.adjacent.001: the neighbour house beside a closed door; render.gate.ghost.001).
LIMITS = {"r_gar_a_d0": 1, "r_gar_a_n_d0": 1, "r_gar_a_lit_d0": 1, "r_gar_d_n0": 9, "r_gate_map_10738_9556": 3}


def stock_flags(scene, run):
    sidecar = json.loads((GOLDEN / run / f"{scene}.json").read_text())["visibility"]  # a missing golden is a scene to leave out of GARAGE_SCENES
    return {(c[0], c[1], c[2]): c[3] for c in sidecar["cuts"]}


def ours_flags(folder, scene):
    squares = json.loads((folder / f"{scene}.squares.json").read_text())
    return {(c[0], c[1], c[2]): c[3] for c in squares["cuts"]}


def flag_differences(stock, ours):
    """The listed squares of the stock whose flags ours does not have, equal or not (a square ours does not list counts as flag 0)."""
    return sorted(at for at, flag in stock.items() if ours.get(at, 0) != flag)


def rmse_percent(stock_png, ours_png):
    from PIL import Image
    import numpy
    a = numpy.asarray(Image.open(stock_png).convert("RGB")).astype(float)
    b = numpy.asarray(Image.open(ours_png).convert("RGB")).astype(float)
    return float(numpy.sqrt(((a - b) ** 2).mean()) / 255 * 100)


def measure(folder, scene, run):
    stock, ours = stock_flags(scene, run), ours_flags(folder, scene)
    differing = flag_differences(stock, ours)
    # flags ours has on squares the stock lists as unflagged are differences too (the listing has them with flag 0)
    return {"flag_differences": len(differing), "squares": differing[:12],
            "rmse_percent": round(rmse_percent(GOLDEN / run / f"{scene}.png", folder / f"{scene}.png"), 3)}


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("ours", type=Path)
    parser.add_argument("--base", type=Path)
    parser.add_argument("--json", type=Path)
    args = parser.parse_args()
    rows, failed = {}, False
    for scene, run in GARAGE_SCENES.items():
        if not (args.ours / f"{scene}.png").is_file():
            print(f"{scene}: not in {args.ours}")
            continue
        now = measure(args.ours, scene, run)
        before = measure(args.base, scene, run) if args.base else None
        rows[scene] = {"ours": now, "base": before}
        worse = before and (now["flag_differences"] > before["flag_differences"] or now["rmse_percent"] > before["rmse_percent"] + 0.05)
        over = not before and now["flag_differences"] > LIMITS.get(scene, 0)
        failed |= bool(worse or over)
        print(f"{scene:26} flags off {now['flag_differences']:3}" + (f" (was {before['flag_differences']:3})" if before else "")
              + f"  rmse {now['rmse_percent']:6.3f}" + (f" (was {before['rmse_percent']:6.3f})" if before else "")
              + ("  WORSE" if worse else "  OVER" if over else ""))
    if args.json:
        args.json.write_text(json.dumps(rows, indent=1))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
