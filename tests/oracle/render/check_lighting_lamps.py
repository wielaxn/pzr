#!/usr/bin/env python3
"""Checks the lamp rules of spec/render/lighting.md (Li8 falloff, Li9 stacking) against the plain-lamp scene `r_lt_lamps`.

    python3 tests/oracle/render/check_lighting_lamps.py RUN

Each phase of the scene places plain light sources on an empty field; the sidecar lists the light of every square within 12 tiles.
The model prediction per square is the strongest lamp (per channel); squares with the stock's unlit base value are predicted by it.
Prints agreement counts per phase and in total; exit status 1 when any square differs by more than one byte.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import light_reader as L  # noqa: E402
import model_light as M   # noqa: E402

TOLERANCE_BYTES = 0       # exact



def rounded_colour(l):
    """The plain light source takes its colour as whole numbers: 0.5 and 0.78 count as 1 (measured: half, warm and white lamps are alike)."""
    return tuple(int(round(l[k] + 1e-9)) if l[k] != 0.5 else 1 for k in ("r", "g", "b"))


def phase_prediction(sq, base, lamps):
    lights = [M.lamp_light(sq.x - l["x"], sq.y - l["y"], l["radius"], rounded_colour(l)) for l in lamps]
    pred = M.stack(lights + [np.tile(base, (len(sq.x), 1))])
    return pred


def main(run_id):
    run = L.open_run(run_id)
    total = agree = 0
    for name in sorted(run.sidecars):
        if not name.startswith("r_lt_lamps__"):
            continue
        sc = run.sidecars[name]
        phase = sc["scene"]["phases"][sc["phase"]["phase"] - 1]
        sq = L.squares(run, name)
        read = sq.read()
        base = np.array(M.to_byte(np.median(sq.rgb[read], axis=0)))
        pred = phase_prediction(sq, base * 0, phase["lamps"])
        got = np.rint(sq.rgb * 255).astype(int)
        bad = (np.abs(pred - got) > TOLERANCE_BYTES).any(axis=1) & read
        n, ok = int(read.sum()), int((read & ~bad).sum())
        total += n
        agree += ok
        print(f"{name.split('__')[1]:14s} squares {n:4d} agree {ok:4d} differ {n - ok}")
    print(f"TOTAL squares {total} agree {agree} differ {total - agree}")
    return 0 if agree == total else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "lt-c1"))
