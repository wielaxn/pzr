#!/usr/bin/env python3
"""Compare side of the client_window harness: what the window showed against the offscreen render of the same view.

Reads `client_window/manifest.json` under the engine output folder (`.local/engine/new`) (made by run_client.py) and checks, per case:

  start   the presented picture of the default scene at zoom 1.0 is the offscreen picture, pixel for pixel
  keys    after keys and the wheel the camera moved and the zoom changed, the client exited with status 0 on Escape, and
          the presented picture is the offscreen picture of the camera and zoom the client reports (pixel for pixel)
  drag    the camera moved exactly as a drag of (+100, +60) pixels moves it (the world follows the mouse), the picture is
          the offscreen picture of the reported camera
  resize  the swapchain became 960 by 540 and the picture is the offscreen picture of that size
  term    SIGTERM ends the client with status 0
  idle    nothing touched for 3 s: the window keeps presenting (the default, paced by the display)
  zoom_filter  walking pictures at zoom 0.75 and 1.5 change at most 2 percent more per step than with the stock zoom filter (no crawl)
  idle_rest  the same with --idle-rest: at most a few pictures presented, and a pass with nothing to draw costs at most 0.5 ms (95th percentile)

Every case also keeps the client's timing log (`--timing`) and is held to the speed limits below: the time from the start of
the process to the first picture, the work of a pass that has nothing to draw (with --idle-rest an idle window must cost nothing), and the
time to put a new picture of a moving camera together (a scrolled copy of the canvas). The limits come from measurements on
the development machine at a load average of 14 to 22, with margin; they only get tighter.

Every case also needs a hardware adapter (a software one fails unless --allow-software), a plain 8-bit surface format,
and the video driver `x11` of the hidden display.

"Pixel for pixel" is the rule of the final pass (spec/render/final-pass.md): the window only copies the picture the
renderer made, so any difference is a bug of the presentation path, not a rendering tolerance.

Exit status: 0 pass, 1 fail, 3 cannot run here (the manifest says blocked).
"""
import argparse
import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
# The runner sets PZR_ENGINE_OUT to the engine output folder; without it `.local/engine/new` is read.
DEFAULT_MANIFEST = Path(os.environ.get("PZR_ENGINE_OUT") or ROOT / ".local/engine/new") / "client_window/manifest.json"
START_CAMERA = (10690.5, 9377.5)
MOVED_AT_LEAST_TILES = 1.0
DRAG_PIXELS = (100.0, 60.0)
TILE_WIDTH_UNITS = 128.0
TILE_HEIGHT_UNITS = 64.0
POSITION_TOLERANCE = 1e-6
RESIZED_TO = (960, 540)
# Speed limits, release build, 2026-11-05 (docs/dev/running-the-client.md, "Measured"): measured 1.45 s, 0.03 ms and 0.2 ms.
FIRST_PICTURE_LIMIT_MS = 4000.0
IDLE_PASS_P95_LIMIT_MS = 0.5   # unchanged; it now binds the case run with --idle-rest, since by default an idle pass presents
IDLE_PRESENTED_MIN_PER_SECOND = 30   # by default an idle window keeps presenting (a 60 Hz display gives 60)
IDLE_PRESENTED_MAX_PER_SECOND = 500  # the loop is paced: the pass floor is 2 ms
IDLE_REST_PRESENTED_MAX = 10         # with --idle-rest only the first picture and a few exposures are presented
COMPOSE_P95_LIMIT_MS = 3.0
COMPOSE_STEP = "compose"


def load_rgb(path):
    import numpy
    from PIL import Image
    return numpy.array(Image.open(path).convert("RGB")).astype(int)


def picture_difference(a, b):
    """(number of differing pixels, largest channel difference); a size mismatch is reported as None."""
    if a.shape != b.shape:
        return None
    different = (a != b).any(axis=2)
    return int(different.sum()), int(abs(a - b).max()) if different.any() else 0


def drag_camera_step(pixels, zoom=1.0):
    """How far (x, y in tiles) the camera moves when the mouse is dragged by `pixels` (right, down): the world follows
    the mouse, so the camera goes the other way; the inverse of the ground projection of spec render.projection.world.001."""
    right, down = -pixels[0] * zoom, -pixels[1] * zoom
    return right / TILE_WIDTH_UNITS + down / TILE_HEIGHT_UNITS, down / TILE_HEIGHT_UNITS - right / TILE_WIDTH_UNITS


def check_common(name, case, case_dir, allow_software, problems):
    if "error" in case:
        problems.append(f"{name}: the run failed: {case['error']}")
        return None
    report_path = case_dir / "report.json"
    if not report_path.exists():
        problems.append(f"{name}: the client wrote no report (exit {case.get('exit')})")
        return None
    report = json.loads(report_path.read_text())
    if report["software"] and not allow_software:
        problems.append(f"{name}: drew on a software adapter ({report['adapter']}); pin a GPU or pass --allow-software")
    if report["surface_format"] not in ("Rgba8Unorm", "Bgra8Unorm"):
        problems.append(f"{name}: surface format {report['surface_format']} is not a plain 8-bit format")
    if report["video_driver"] != "x11":
        problems.append(f"{name}: video driver {report['video_driver']!r}, wanted the hidden display's x11")
    if case.get("killed") or (case_dir / "killed").exists():
        problems.append(f"{name}: the client had to be killed")
    return report


def check_same_picture(name, case, case_dir, problems):
    shown, offscreen = case_dir / "presented.png", case.get("offscreen_png")
    if not shown.exists():
        problems.append(f"{name}: no presented picture was captured")
        return
    if not offscreen:
        problems.append(f"{name}: no offscreen picture to compare with (offscreen exit {case.get('offscreen_exit')})")
        return
    difference = picture_difference(load_rgb(shown), load_rgb(case_dir / offscreen))
    if difference is None:
        problems.append(f"{name}: the presented and offscreen pictures differ in size")
    elif difference[0] != 0:
        problems.append(f"{name}: {difference[0]} pixels differ (largest channel difference {difference[1]})")


def check_timing(name, case_dir, problems):
    """The speed limits, from the client's timing log."""
    path = case_dir / "timing.jsonl"
    if not path.exists():
        problems.append(f"{name}: the client wrote no timing log")
        return
    summary = json.loads(path.read_text().splitlines()[-1])
    first = summary.get("first_picture_ms")
    if first is None:
        problems.append(f"{name}: the client never put a picture together")
    elif name == "start" and first > FIRST_PICTURE_LIMIT_MS:
        problems.append(f"{name}: the first picture took {first:.0f} ms, limit {FIRST_PICTURE_LIMIT_MS:.0f}")
    idle = summary.get("idle_ms", {})
    if name == "idle_rest" and idle.get("calls", 0) and idle["p95"] > IDLE_PASS_P95_LIMIT_MS:
        problems.append(f"{name}: an idle pass costs {idle['p95']:.3f} ms (95th percentile), limit {IDLE_PASS_P95_LIMIT_MS}")
    compose = next((s for s in summary.get("systems", []) if s["name"] == COMPOSE_STEP), None)
    if name in ("keys", "drag") and compose and compose["p95"] > COMPOSE_P95_LIMIT_MS:
        problems.append(f"{name}: putting a picture together costs {compose['p95']:.2f} ms (95th percentile), limit {COMPOSE_P95_LIMIT_MS}")


def distance(report, start):
    return ((report["camera"][0] - start[0]) ** 2 + (report["camera"][1] - start[1]) ** 2) ** 0.5


ZOOM_FILTER_EXTRA_CHANGE_LIMIT = 1.02   # the default profile may change this much more per step than the same profile with the stock filter


def check_zoom_filter(case):
    """At a zoom whose ratio is not whole the picture must not change more per step than with the stock filter (nearest crawls there)."""
    problems = []
    if "error" in case:
        return [f"zoom_filter: the run failed: {case['error']}"]
    for zoom, means in case.get("zoom_filter", {}).items():
        ratio = means["ours"] / means["stock"] if means["stock"] else float("inf")
        if ratio > ZOOM_FILTER_EXTRA_CHANGE_LIMIT:
            problems.append(f"zoom_filter: zoom {zoom} changes {ratio:.3f} times as much per step as with the stock filter (limit {ZOOM_FILTER_EXTRA_CHANGE_LIMIT})")
    if not case.get("zoom_filter"):
        problems.append("zoom_filter: nothing was measured")
    return problems


def check_case(name, case, case_dir, allow_software):
    if name == "zoom_filter":
        return check_zoom_filter(case)
    problems = []
    report = check_common(name, case, case_dir, allow_software, problems)
    if case.get("exit") != 0:
        problems.append(f"{name}: exit status {case.get('exit')}, wanted 0")
    if report is None or name == "term":
        return problems
    if name == "start":
        if report["frames_presented"] != 5 or report["zoom"] != 1.0 or tuple(report["camera"][:2]) != START_CAMERA:
            problems.append(f"start: frames {report['frames_presented']}, zoom {report['zoom']}, camera {report['camera']}")
    elif name == "keys":
        if distance(report, START_CAMERA) < MOVED_AT_LEAST_TILES:
            problems.append(f"keys: the camera did not move: {report['camera']}")
        if report["zoom"] != 0.75:
            problems.append(f"keys: zoom {report['zoom']}, wanted 0.75 (wheel in, in, out from 1.0)")
    elif name == "drag":
        step = drag_camera_step(DRAG_PIXELS)
        moved = (report["camera"][0] - START_CAMERA[0], report["camera"][1] - START_CAMERA[1])
        if max(abs(moved[0] - step[0]), abs(moved[1] - step[1])) > POSITION_TOLERANCE:
            problems.append(f"drag: the camera moved by {moved}, a drag of {DRAG_PIXELS} moves it by {step}")
    elif name == "resize":
        if tuple(report["window_size"]) != RESIZED_TO:
            problems.append(f"resize: the swapchain is {report['window_size']}, wanted {list(RESIZED_TO)}")
    if name in ("idle", "idle_rest"):
        check_idle(name, case, report, problems)
    else:
        check_same_picture(name, case, case_dir, problems)
    check_timing(name, case_dir, problems)
    return problems


def check_idle(name, case, report, problems):
    """An idle window presents on every pass by default, and presents nothing with --idle-rest."""
    presented, seconds = report["frames_presented"], case.get("idle_seconds", 0)
    if name == "idle":
        low, high = IDLE_PRESENTED_MIN_PER_SECOND * seconds, IDLE_PRESENTED_MAX_PER_SECOND * seconds
        if not low <= presented <= high:
            problems.append(f"idle: {presented} pictures presented in {seconds} s of nothing, wanted {low:.0f} to {high:.0f}")
    elif presented > IDLE_REST_PRESENTED_MAX:
        problems.append(f"idle_rest: {presented} pictures presented while idle, wanted at most {IDLE_REST_PRESENTED_MAX}")


def run(manifest_path, allow_software):
    if not manifest_path.exists():
        print(f"{manifest_path} is missing: run tools/parity/client_window/run_client.py first")
        return 3
    manifest = json.loads(manifest_path.read_text())
    if "blocked" in manifest:
        print(f"blocked: {manifest['blocked']}")
        print(f"result: blocked ({manifest['blocked']})")
        return 3
    if "error" in manifest:
        print(f"FAIL: {manifest['error']}")
        return 1
    all_problems = []
    for name, case in manifest["cases"].items():
        problems = check_case(name, case, manifest_path.parent / name, allow_software)
        print(f"{'ok  ' if not problems else 'FAIL'} {name}")
        for problem in problems:
            print(f"     {problem}")
        all_problems += problems
    wanted = {"start", "keys", "drag", "resize", "term", "idle", "idle_rest", "zoom_filter"}
    for name in sorted(wanted - set(manifest["cases"])):
        all_problems.append(f"{name}: case was not run")
        print(f"FAIL {name}: case was not run")
    print(f"result: {len(manifest['cases']) - len({p.split(':')[0] for p in all_problems})} of {len(wanted)} cases pass")
    return 1 if all_problems else 0


def self_test():
    import numpy
    a = numpy.zeros((2, 2, 3), dtype=int)
    b = a.copy()
    assert picture_difference(a, b) == (0, 0)
    b[1, 1, 2] = 5
    assert picture_difference(a, b) == (1, 5)
    assert picture_difference(a, numpy.zeros((3, 2, 3), dtype=int)) is None
    step = drag_camera_step((100.0, 60.0))
    assert abs(step[0] - -1.71875) < 1e-12 and abs(step[1] - -0.15625) < 1e-12, step
    zoomed = drag_camera_step((100.0, 60.0), zoom=2.0)
    assert abs(zoomed[0] - 2 * step[0]) < 1e-12
    print("self-test ok")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--manifest", default=str(DEFAULT_MANIFEST))
    parser.add_argument("--allow-software", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    return run(Path(args.manifest), args.allow_software)


if __name__ == "__main__":
    sys.exit(main())
