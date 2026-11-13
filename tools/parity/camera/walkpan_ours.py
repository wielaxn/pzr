#!/usr/bin/env python3
"""Our client's aim pan while walking with the right button held, measured on a private hidden display (the counterpart of
`tests/oracle/camera/walkpan.lua`, which makes the same legs in the stock client).

    python3 tools/parity/camera/walkpan_ours.py [--radius 520] [--angles 0,22.5,...] [--hold 3.0] [--out DIR] [--taps 0.05,0.1,0.2]

Starts `pz-client pzr play --frame-trace` on a private Xvfb (the helpers of tools/parity/client_window/run_client.py: silent audio, a
scratch home), and for each angle moves the real X pointer to that direction from the window centre, presses the right button and holds a walk
key (a and d alternate) for --hold seconds, releases both and waits for the pan to return. Then reads the trace (`pan`, `offsets`, `mouse`,
`right_button` and `aim_input` of every pass) and prints, per leg: the pointer pair, the aim pan target of rule P3, the pan after the hold against the model
(exponential approach by 0.6875 * zoom * dt per pass, dt in whole milliseconds), the worst per-pass difference, and the seconds between the
button going down and the first non-zero pan (rule P3a: the stock waits 0.15 s and then one update; so does ours). Tap legs press the
button for the given seconds with the pointer at (1160, 360) and report whether the camera moved.

The pointer pair the trace records is the one the camera reads (rule P10: whole pixels, y one less, cut to the window); the model is fed that
pair and the trace's aim input (the aim key, or the right button after 0.15 s: rule P3a).
Standard library plus ImageMagick `import` for `--shots`.
"""
import argparse
import json
import math
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import run_client as rc  # noqa: E402

SIZE = (1280, 720)
CENTRE = (640, 360)
CLIENT = ROOT / "crates" / "target" / "release" / "pz-client"
TAP_POINTER = (1160, 360)


def aim_pan_target(mx, my, w=SIZE[0], h=SIZE[1]):
    dx, dy = mx - w / 2.0, my - h / 2.0
    if w > h:
        ratio = h / w
        dx *= ratio
    else:
        ratio = w / h
        dy *= ratio
    ratio *= w / 1366.0
    short = min(w, h)
    min_pan = short / 2.0 - short / 6.0
    length = math.hypot(dx, dy)
    if length < min_pan:
        return 0.0, 0.0
    scale = (min(length, short / 2.0) - min_pan) / length
    return 7.0 * dx * scale / ratio, 7.0 * dy * scale / ratio


def clamp(value, low, high):
    return max(low, min(high, value))


def run(args, out):
    scratch = Path(tempfile.mkdtemp(prefix="walkpan-ours-"))
    display = rc.Display(scratch, SIZE)
    env = rc.client_env(display, scratch)
    env["PZR_AUDIO"] = "nosound"
    rc.require_silent_audio(env, "walkpan_ours")
    client = subprocess.Popen(
        [str(CLIENT), "-nosound", "pzr", "--window", f"{SIZE[0]}x{SIZE[1]}", "--fixed-size", "--profile", args.profile,
         "--frame-trace", str(out / "trace.jsonl"), "play"],
        cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    legs = []
    try:
        rc.wait_for_window(env, client)
        rc.xdo(env, "mousemove", *CENTRE)
        time.sleep(3.0)
        for index, angle in enumerate(args.angles):
            x = clamp(round(CENTRE[0] + args.radius * math.cos(math.radians(angle))), 0, SIZE[0] - 1)
            y = clamp(round(CENTRE[1] + args.radius * math.sin(math.radians(angle))), 0, SIZE[1] - 1)
            key = "ad"[index % 2]
            rc.xdo(env, "mousemove", x, y)
            time.sleep(0.3)
            rc.xdo(env, "mousedown", 3)
            rc.xdo(env, "keydown", key)
            time.sleep(args.hold * 0.7)
            if args.shots:
                subprocess.run(["import", "-window", "root", "-display", display.name, str(out / f"shot_{angle:05.1f}.png")], check=False)
            time.sleep(args.hold * 0.3)
            rc.xdo(env, "keyup", key)
            rc.xdo(env, "mouseup", 3)
            legs.append({"kind": "walk", "angle": angle, "pointer": [x, y], "key": key})
            time.sleep(2.0)
            rc.xdo(env, "mousemove", *CENTRE)
            time.sleep(0.5)
        for seconds in args.taps:
            rc.xdo(env, "mousemove", *TAP_POINTER)
            time.sleep(0.3)
            rc.xdo(env, "mousedown", 3)
            time.sleep(seconds)
            rc.xdo(env, "mouseup", 3)
            legs.append({"kind": "tap", "seconds": seconds, "pointer": list(TAP_POINTER)})
            time.sleep(1.5)
            rc.xdo(env, "mousemove", *CENTRE)
            time.sleep(0.5)
        rc.press_escape(env)
        rc.finish(client, "Escape", out)
    finally:
        display.stop()
    return legs


def segments(frames):
    """The runs of passes with the right button down: (index of the first pass, passes), plus the passes up to the end of the return."""
    found, start = [], None
    for i, f in enumerate(frames):
        if f["right_button"] and start is None:
            start = i
        elif not f["right_button"] and start is not None:
            found.append((start, i))
            start = None
    return found


def model_pan(frames, first, last, target):
    """The model over the passes first..last (the button's passes and the return after): the flag is the aim input of the pass before."""
    x = y = 0.0
    out, prev = [], None
    for i in range(first, last):
        f = frames[i]
        now = math.floor(f["at_ms"])
        dt = 0.0 if prev is None else (now - prev) / 1000.0
        prev = now
        if frames[i - 1]["aim_input"]:
            k = min(1.0, 0.6875 * f["zoom"] * dt)
            x, y = x + (target[0] - x) * k, y + (target[1] - y) * k
        else:
            k = min(1.0, 6.875 * dt)
            x, y = x - x * k, y - y * k
        out.append((int(x), int(y)))
    return out


def analyse(out, legs):
    frames = [json.loads(line) for line in (out / "trace.jsonl").read_text().splitlines() if '"frame"' in line]
    runs = segments(frames)
    if len(runs) != len(legs):
        print(f"WARNING: {len(runs)} button runs in the trace for {len(legs)} legs")
    for leg, (a, b) in zip(legs, runs):
        end = min(len(frames), b + 150)
        first_move = next((i for i in range(a, b) if frames[i]["pan"] != [0, 0]), None)
        delay = None if first_move is None else (frames[first_move]["at_ms"] - frames[a]["at_ms"]) / 1000.0
        if leg["kind"] == "tap":
            print(f"tap {leg['seconds']:.2f} s: button down {b - a} passes, first pan after "
                  f"{'never' if delay is None else f'{delay * 1000:.0f} ms'}, largest pan {max((abs(f['pan'][0]) for f in frames[a:end]), default=0)}")
            continue
        mx, my = frames[b - 1]["mouse"]
        target = aim_pan_target(mx, my)
        model = model_pan(frames, a, end, target)
        worst = max(max(abs(frames[a + j]["pan"][0] - m[0]), abs(frames[a + j]["pan"][1] - m[1])) for j, m in enumerate(model))
        held = frames[b - 1]
        print(f"walk {leg['angle']:6.1f} deg pointer ({mx:.0f},{my:.0f}) target ({target[0]:7.1f},{target[1]:7.1f}) pan at release {held['pan']}"
              f" worst pass error {worst:2d}  first pan after {'never' if delay is None else f'{delay * 1000:.0f} ms'}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--radius", type=int, default=520)
    parser.add_argument("--angles", default=",".join(str(22.5 * i) for i in range(16)))
    parser.add_argument("--hold", type=float, default=3.0)
    parser.add_argument("--taps", default="")
    parser.add_argument("--profile", default="faithful")
    parser.add_argument("--shots", action="store_true", help="a screenshot of each leg's pose (ImageMagick import)")
    parser.add_argument("--out", default=str(ROOT / ".local" / "engine" / "new" / "camera_walkpan"))
    parser.add_argument("--from-trace", action="store_true", help="only analyse --out/trace.jsonl with --out/legs.json")
    args = parser.parse_args()
    args.angles = [float(a) for a in args.angles.split(",") if a]
    args.taps = [float(t) for t in args.taps.split(",") if t]
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    if args.from_trace:
        legs = json.loads((out / "legs.json").read_text())
    else:
        legs = run(args, out)
        (out / "legs.json").write_text(json.dumps(legs))
    analyse(out, legs)


if __name__ == "__main__":
    main()
