#!/usr/bin/env python3
"""Checks the world-to-screen rules of spec/render/projection.md against golden screen runs (roadmap step 8.2).

    python3 tests/oracle/render/check_projection.py RUN_ID [RUN_ID ...]

For every sidecar of the runs it checks, with the camera numbers the game reported:
  P1  exact_x = 64 (x - y) - offX and exact_y = 32 (x + y) + 192 (0 - z) - offY for every probed point (residual 0).
  P2  the camera offsets: offX = trunc(64 (px - py) - W zoom / 2), offY = trunc(32 (px + py) - 192 pz - H zoom / 2 - 56),
      where px, py, pz is the player position the camera follows and W, H the window size.
  P3  the screenshot pixel of a point is exact / zoom.
Prints one line per shot and a summary; exit status 1 when a check fails.
"""
import math
import sys

from common import Run

OFFSET_Y = -56   # screen units the player's feet sit below the window centre (spec/render/projection.md rule P2)


def trunc(v):
    return math.trunc(v)


def check_shot(name, sc):
    cam = sc["projection"]["camera"]
    zoom, W, H = cam["zoom"], cam["screenW"], cam["screenH"]
    bad = []
    for pt in sc["projection"]["points"]:
        label, x, y, z, ix, iy, ex, ey = pt[:8]
        want_x = 64 * (x - y) - cam["offX"]
        want_y = 32 * (x + y) + 192 * (0 - z) - cam["offY"]
        if ex != want_x or ey != want_y:
            bad.append(("P1", label, ex, want_x, ey, want_y))
        if len(pt) >= 10 and (abs(pt[8] - ex / zoom) > 0.01 or abs(pt[9] - ey / zoom) > 0.01):
            bad.append(("P3", label, pt[8], ex / zoom, pt[9], ey / zoom))
    want_off_x = trunc(64 * (cam["px"] - cam["py"]) - W * zoom / 2)
    want_off_y = trunc(32 * (cam["px"] + cam["py"]) - 192 * cam["pz"] - H * zoom / 2 + OFFSET_Y)
    if cam["offX"] != want_off_x or cam["offY"] != want_off_y:
        bad.append(("P2", cam["offX"], want_off_x, cam["offY"], want_off_y))
    return cam, bad


def main(argv):
    failures = shots = 0
    for run_id in argv:
        run = Run(run_id)
        for name, sc in run.sidecars.items():
            if "projection" not in sc or not sc["projection"].get("camera"):
                continue
            cam, bad = check_shot(name, sc)
            shots += 1
            failures += bool(bad)
            print(f"{run_id}/{name}: zoom {cam['zoom']} win {cam['screenW']}x{cam['screenH']} "
                  f"player {cam['px']:.2f},{cam['py']:.2f},{cam['pz']} off {cam['offX']},{cam['offY']} "
                  f"{'OK' if not bad else bad[:3]}")
    print(f"{shots} shots, {failures} with a failed check")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
