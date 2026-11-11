#!/usr/bin/env python3
"""Live-client check of the tree fade over time (spec tree-fade.md TF8, TF11, TF12; ledger render.treefade.*).

Starts the window client on a private hidden display at a scene that has trees near the player, with `--frames N` for several N, and
compares each presented picture with the settled picture of the offscreen renderer. The trees of the map start whole (Q298, as the trees of a
reloaded chunk do in the stock) and a tree the character is near fades down to 0.05 by 0.045 x m a frame (about 43 frames at 60 a second), so the
share of changed pixels falls as N rises and reaches 0 by the time the fade is done; a client that shows the settled picture at once (no clock)
has 0 at every N.

    python3 tools/parity/client_window/tree_fade.py [--scene r_roof_z1] [--frames 3,10,20,30,45,60,120] [--json OUT]

Prints one line per N: changed pixels (a channel off by more than 24 of 255) against the settled picture. Silence and display rules are those of
run_client.py.
"""
import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import run_client as rc  # noqa: E402

CHANGED_OVER = 24


def changed_share(a, b):
    d = np.abs(np.asarray(a.convert("RGB")).astype(int) - np.asarray(b.convert("RGB")).astype(int)).max(axis=2)
    return float((d > CHANGED_OVER).mean() * 100), int((d > CHANGED_OVER).sum())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--scene", default="r_roof_z1")
    ap.add_argument("--frames", default="3,10,20,30,45,60,120")
    ap.add_argument("--set", action="append", default=[], metavar="KEY=VALUE",
                    help="a switch for the client and the settled picture, e.g. extra-tree-dither-fade=true (repeatable)")
    ap.add_argument("--json")
    ap.add_argument("--check", action="store_true", help="exit 1 unless the client fades the trees in and ends on the settled picture")
    args = ap.parse_args()
    out = Path(tempfile.mkdtemp(prefix="pzr-treefade-"))
    ctx = rc.Context()
    with open(out / "build.log", "w") as log:
        rc.build(log)
    target = rc.target_dir() / "release"
    ctx.client, ctx.offscreen = target / rc.CLIENT_BINARY, target / "examples" / rc.OFFSCREEN_EXAMPLE
    ctx.client_args = [*rc.FORCE_FAITHFUL, *rc.CLIENT_FOLLOWS_SCENE, *[part for pair in args.set for part in ("--set", pair)]]
    scratch = Path(tempfile.mkdtemp(prefix="pzr-client-window-"))
    display = rc.Display(scratch)
    ctx.env = rc.client_env(display, scratch)
    rows = []
    try:
        reference = out / "offscreen"
        done = subprocess.run([str(ctx.offscreen), "--scene", args.scene, "--size", "1280x720", "--out", str(reference),
                               "--run-id", "tree_fade", *rc.FORCE_FAITHFUL,
                               *[part for pair in args.set for part in ("--setting", pair)]], cwd=rc.ROOT, capture_output=True, text=True)
        settled = Image.open(next(reference.glob("*.png")))
        for n in (int(v) for v in args.frames.split(",")):
            case = out / f"frames_{n}"
            case.mkdir()
            client = rc.start_client(ctx.client, ctx.env, case, ["--scene", args.scene, "--frames", str(n), *ctx.client_args])
            code = rc.finish(client, f"{n} frames", case)
            shot = case / "presented.png"
            if code != 0 or not shot.exists():
                rows.append({"frames": n, "error": f"exit {code}"})
                continue
            share, count = changed_share(Image.open(shot), settled)
            rows.append({"frames": n, "changed_percent": round(share, 3), "changed_pixels": count})
            print(f"frames {n:4d}: {share:7.3f} percent of the pixels differ from the settled picture ({count})", flush=True)
    finally:
        display.stop()
        shutil.rmtree(scratch, ignore_errors=True)
    if args.json:
        Path(args.json).write_text(json.dumps(rows, indent=1))
    shutil.rmtree(out, ignore_errors=True)
    if args.check:
        sys.exit(0 if fades_in(rows) else 1)


def fades_in(rows):
    """The picture changes while the trees fade in (some frame count shows over 1 percent of the pixels unlike the settled picture), the share
    never rises again once it has begun to fall, and the last frame count equals the settled picture."""
    shares = [r["changed_percent"] for r in rows if "changed_percent" in r]
    if len(shares) != len(rows) or not shares:
        return False
    peak = shares.index(max(shares))
    falling = all(a >= b for a, b in zip(shares[peak:], shares[peak + 1:]))
    ok = max(shares) > 1.0 and falling and shares[-1] == 0.0
    print("tree fade check:", "ok" if ok else "FAILED", shares)
    return ok


if __name__ == "__main__":
    main()
