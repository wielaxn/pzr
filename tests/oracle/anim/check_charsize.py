#!/usr/bin/env python3
"""Size of the player's body and shadow at each zoom, from the frames of scene r_char_zoom (spec/render/models-scene.md MS4, MS13).

    python3 tests/oracle/anim/check_charsize.py RUN_ID [--scene r_char_zoom]

Frames z<zoom*100>_hidden and z<zoom*100>_visible: the difference of luma is the player and its shadow. Reports, per zoom, the bounding box of pixels that
changed by more than 60 of 255 (the body), the bounding box of the dark change (the shadow; luma change under -6 below the feet row) and the feet pixel
predicted by projection C3 (W/2, H/2 + 56/Z), together with the size at zoom 1 divided by the zoom.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "oracle" / "render"))
from common import Run  # noqa: E402

LUMA = np.array([0.299, 0.587, 0.114])


def main(run_id, scene):
    run = Run(run_id)
    pre = scene + "__"
    zooms = sorted({n[len(pre):].split("_")[0] for n in run.names(pre)})
    base_height = None
    for z in zooms:
        zoom = int(z[1:]) / 100
        hid, vis = run.image(f"{pre}{z}_hidden"), run.image(f"{pre}{z}_visible")
        h, w = hid.shape[:2]
        d = vis @ LUMA - hid @ LUMA
        body = np.abs(d) > 60
        window = np.zeros_like(body)           # only the neighbourhood of the feet: the rest of the frame differs by grass and light noise
        fy0, fx0 = int(h / 2 + 56 / zoom), int(w / 2)
        window[max(0, fy0 - int(150 / zoom)): fy0 + int(30 / zoom), max(0, fx0 - int(70 / zoom)): fx0 + int(70 / zoom)] = True
        body &= window
        ys, xs = np.nonzero(body)
        fx, fy = w / 2, h / 2 + 56 / zoom
        dark = (d < -6) & np.pad(window, 0)
        dark[: int(fy) - int(8 / zoom)] = False
        ys2, xs2 = np.nonzero(dark)
        if not len(ys):
            print(f"{z}: no body pixels")
            continue
        height = ys.max() - ys.min() + 1
        base_height = base_height or (height * zoom if zoom == 1.0 else None)
        print(f"zoom {zoom:4.2f}: feet pixel ({fx:.0f}, {fy:.1f}); body x {xs.min() - fx:+.0f}..{xs.max() - fx:+.0f} y {ys.min() - fy:+.0f}..{ys.max() - fy:+.0f} (height {height}, x zoom {height * zoom:.1f});"
              f" shadow x {xs2.min() - fx:+.0f}..{xs2.max() - fx:+.0f} y {ys2.min() - fy:+.0f}..{ys2.max() - fy:+.0f} (width {xs2.max() - xs2.min() + 1}, x zoom {(xs2.max() - xs2.min() + 1) * zoom:.1f})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[sys.argv.index("--scene") + 1] if "--scene" in sys.argv else "r_char_zoom"))
