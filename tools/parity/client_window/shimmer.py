#!/usr/bin/env python3
"""Does a moving picture shimmer at a zoom factor? (roadmap, zoom-out report of 2026-11-07)

Renders a camera that walks across a built-up scene in small steps, one picture per step, with the offscreen renderer the client presents,
once per render profile, and measures how much the picture changes from one step to the next. A smooth picture changes by about the same
amount at every step (the change is the step times the picture's gradient). A picture read by nearest neighbour from a larger one
changes by a different amount at every step, because each window pixel takes whichever source pixel the camera happens to put under it:
that is shimmer. The numbers: the mean change per step, and its spread over the steps (standard deviation / mean). A camera that
stands (step 0) must give no change at all in any profile.

    python3 tools/parity/client_window/shimmer.py [--zoom 2.0] [--steps 24] [--pixels 2.4] [--size 960x540] [--profiles faithful,faithful-cosmetic]
"""
import argparse
import json
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run_client  # noqa: E402

TILE_WIDTH_UNITS = 128.0


def scene_with_walk(zoom, steps, pixels, scene_name="r_ero_c"):
    """A scene file whose phases move the camera `pixels` window pixels to the right per phase, at `zoom`."""
    scene = json.loads((run_client.ROOT / "tools/oracle/screen_scenes" / f"{scene_name}.json").read_text())
    base_x, base_y = scene["x"], scene["y"]
    phases = []
    for k in range(steps):
        units = pixels * zoom * k          # screen units to the right; the world axes run diagonally across the picture
        dx = units / TILE_WIDTH_UNITS
        place_x, place_y = base_x + 0.5 + dx, base_y + 0.5 - dx
        phases.append({"name": f"s{k:03d}", "zoom": zoom, "x": int(place_x // 1), "y": int(place_y // 1),
                       "ox": place_x % 1, "oy": place_y % 1})
    scene.update(name="shimmer_probe", phases=phases)
    return scene


def render(scene, size, profile, label, out, install_args):
    folder = f"{profile}-{label}"
    path = out / f"scene_{folder}.json"
    path.write_text(json.dumps(scene))
    target = run_client.target_dir() / "release" / "examples" / run_client.OFFSCREEN_EXAMPLE
    done = subprocess.run([str(target), "--scene", str(path), "--size", size, "--out", str(out / folder), "--run-id", "shimmer",
                           "--profile", profile, *install_args], cwd=run_client.ROOT, capture_output=True, text=True)
    if done.returncode != 0:
        raise RuntimeError(f"offscreen render failed:\n{done.stdout[-800:]}{done.stderr[-800:]}")
    return sorted((out / folder).rglob("s*.png"))


def client_pictures(binary, scene, size, profile, out, extra=()):
    """The pictures the window client presents for the phases of `scene`, one client run per phase on a private hidden display."""
    path = out / f"client_scene_{profile}.json"
    path.write_text(json.dumps(scene))
    width, height = size.split("x")
    display = run_client.Display(out, (int(width), int(height)))
    env = run_client.client_env(display, out)
    pictures = []
    try:
        for phase in scene["phases"]:
            png = out / f"client_{profile}_{phase['name']}.png"
            run_client.require_silent_audio(env, "shimmer")
            done = subprocess.run([str(binary), "-nosound", "pzr", "view", str(path), "--shot", f"{scene['name']}__{phase['name']}", "--window", size, "--profile", profile,
                                   "--frames", "3", "--capture", str(png), "--report", str(out / "client_report.json"), *extra],
                                  cwd=run_client.ROOT, env=env, capture_output=True, text=True, timeout=300)
            if done.returncode != 0 or not png.exists():
                raise RuntimeError(f"client failed on {phase['name']}:\n{done.stderr[-800:]}")
            pictures.append(png)
    finally:
        display.stop()
    return pictures


def mean_change(a, b):
    return float(abs(a.astype(int) - b.astype(int)).mean())


def measure(pictures):
    import numpy
    from PIL import Image
    frames = [numpy.array(Image.open(p).convert("RGB")) for p in pictures]
    changes = [mean_change(a, b) for a, b in zip(frames, frames[1:])]
    mean = statistics.fmean(changes)
    return {"steps": len(changes), "mean_change": mean, "cv": statistics.pstdev(changes) / mean if mean else float("nan"),
            "min": min(changes), "max": max(changes)}


ZOOM_LEVELS = (0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5)
EXTRA_CHANGE_LIMIT = 1.02   # a level may change this much more per step than the same profile with the stock zoom filter


def all_levels(args):
    """The change per step of the client's pictures at every zoom level, with the profile's zoom filter and with the stock one (the
    setting fix-zoom-filter off). The stock filter averages and does not shimmer; a level that changes more per step shimmers more,
    except at a whole magnification (zoom 1, 0.5, 0.25) where nearest neighbour is clean and only sharper."""
    failed = False
    print(f"{'zoom':>5} | {'profile filter':>14} | {'stock filter':>12} | ratio")
    with tempfile.TemporaryDirectory(prefix="pzr-shimmer-") as tmp:
        for zoom in ZOOM_LEVELS:
            means = []
            for label, extra in (("ours", ()), ("stock", ("--set", "fix-zoom-filter=false"))):
                out = Path(tmp) / f"{zoom}-{label}"
                out.mkdir()
                scene = scene_with_walk(zoom, args.steps, args.pixels)
                means.append(measure(client_pictures(Path(args.client), scene, args.size, args.profiles.split(",")[0], out, extra))["mean_change"])
            ratio = means[0] / means[1]
            whole = zoom <= 1.0 and abs(1 / zoom - round(1 / zoom)) < 1e-6
            bad = ratio > EXTRA_CHANGE_LIMIT and not whole
            failed = failed or bad
            print(f"{zoom:>5} | {means[0]:14.3f} | {means[1]:12.3f} | {ratio:5.3f}{'  SHIMMERS' if bad else ('  (whole magnification: sharper, not a crawl)' if ratio > EXTRA_CHANGE_LIMIT else '')}")
    return 1 if failed and args.check else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--zoom", type=float, default=2.0)
    parser.add_argument("--steps", type=int, default=24)
    parser.add_argument("--pixels", type=float, default=2.4, help="window pixels of the camera's step (2.4 is a walk at 1.6 squares a second on a 60 Hz display)")
    parser.add_argument("--size", default="960x540")
    parser.add_argument("--profiles", default="faithful,faithful-cosmetic", help="the profiles; --all-levels uses the first (give faithful-cosmetic)")
    parser.add_argument("--install", default="")
    parser.add_argument("--all-levels", action="store_true", help="every zoom level of the client (needs --client): the profile's picture against the same profile with the stock zoom filter")
    parser.add_argument("--check", action="store_true", help="with --all-levels: exit 1 when a level changes more per step than with the stock filter (limit 2 percent)")
    parser.add_argument("--client", default=None, metavar="BINARY", help="measure the pictures this window client presents instead of the offscreen renderer's")
    args = parser.parse_args()
    if args.all_levels:
        return all_levels(args)
    install_args = ["--install", args.install] if args.install else []
    subprocess.run(["cargo", "build", "--release", *run_client.MANIFEST, "-p", run_client.OFFSCREEN_PACKAGE, "--example", run_client.OFFSCREEN_EXAMPLE],
                   cwd=run_client.ROOT, check=True, capture_output=True)
    with tempfile.TemporaryDirectory(prefix="pzr-shimmer-") as tmp:
        out = Path(tmp)
        for label in ("walking", "standing"):
            (out / label).mkdir()
        print(f"zoom {args.zoom}, {args.steps} steps of {args.pixels} window pixels, {args.size}")
        for profile in args.profiles.split(","):
            for label, pixels in (("walking", args.pixels), ("standing", 0.0)):
                scene = scene_with_walk(args.zoom, args.steps, pixels)
                pictures = (client_pictures(Path(args.client), scene, args.size, f"{profile}", out / f"{label}") if args.client
                            else render(scene, args.size, profile, label, out, install_args))
                stats = measure(pictures)
                print(f"  {profile:18} {label:9} mean change {stats['mean_change']:7.3f}  spread (sd/mean) {stats['cv']:6.3f}  min {stats['min']:7.3f}  max {stats['max']:7.3f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
