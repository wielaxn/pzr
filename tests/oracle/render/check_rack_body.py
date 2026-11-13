#!/usr/bin/env python3
"""Gate of task BODY-GHOST (spec/render/char-fence-depth.md FD6): the body behind a shop rack faded to 0.66 is drawn through the rack in the same
way when the window draws it over a held canvas (the camera moves) as when the canvas holds it (at rest), which is how the stock draws it in every state.

    python3 tests/oracle/render/check_rack_body.py [--binary PATH] [--out DIR]

Draws `tests/oracle/render/rack_body/scene.json` twice with `vanilla_offscreen` (`--through-window-pass`: the body in the canvas; `--body-over-canvas`: the
body over the canvas) and compares the pixels of the legs below the knee, where the rack lies over the body: no pixel may differ by more than
CHANNEL_STEPS (the two ways round their 8-bit blends in another order). The legs' region is the 120 by 65 pixels below the waist at the scene's
place in a 1280 by 720 picture. The same pictures with the rack hiding the body (before BODY-GHOST) differ there in about 760 pixels by more than 8.
Needs a Vulkan adapter. Exit status 0 on pass, 1 on a difference, 3 when the binary is missing. Python 3.11+, numpy and Pillow.
"""
import argparse
import os
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
BINARY = ROOT / "crates" / "target" / "release" / "examples" / "vanilla_offscreen"
SCENE = ROOT / "tests" / "oracle" / "render" / "rack_body" / "scene.json"
LEGS = (375, 440, 580, 700)  # rows from, to, columns from, to
CHANNEL_STEPS = 8
SHOT = "scene.png"


def draw(binary, flag, out):
    env = dict(os.environ, PZR_AUDIO="nosound")
    argv = [str(binary), "--profile", "faithful", "--seed", "pzr", "--scene", str(SCENE), flag, "--out", str(out)]
    subprocess.run(argv, cwd=ROOT, env=env, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return np.asarray(Image.open(out / SHOT).convert("RGB"), dtype=np.int16)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--binary", type=Path, default=BINARY)
    ap.add_argument("--out", type=Path, default=ROOT / ".local" / "bodyghost" / "check_rack_body")
    args = ap.parse_args()
    if not args.binary.exists():
        print(f"missing {args.binary}: cargo build --release -p pz-render-vanilla --example vanilla_offscreen")
        return 3
    in_canvas = draw(args.binary, "--through-window-pass", args.out / "canvas")
    over_canvas = draw(args.binary, "--body-over-canvas", args.out / "over")
    top, bottom, left, right = LEGS
    apart = np.abs(in_canvas - over_canvas).max(axis=2)[top:bottom, left:right]
    off = int((apart > CHANNEL_STEPS).sum())
    print(f"legs below the knee: {off} pixels differ by more than {CHANNEL_STEPS} levels, largest difference {int(apart.max())}")
    return 0 if off == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
