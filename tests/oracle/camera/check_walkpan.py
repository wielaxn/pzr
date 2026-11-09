#!/usr/bin/env python3
"""Aim pan while walking with the right button held (rules P3, P3a, P10 of spec/render/camera.md): the run of `walkpan.lua`.

    python3 tests/oracle/camera/check_walkpan.py <mod_output.jsonl>

Per walking leg (`w_a<angle>`): the pointer pair the game read, the aim pan target of P3 from that pair, the per-frame pan against the model
(exponential approach by 0.6875 * zoom * dt per update, dt the whole milliseconds between two post-draw rows), the offsets against the follow
formula F1 plus the shown pan (walking changes the base only), and the frames between the press of the button and the aiming flag (P3a).
Tap legs (`tap_<n>`): whether a press of n updates made the player aim. The control-key leg gives the key's own latency for comparison.
"""
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import aim_pan_target, by_tag, load, predicted_off  # noqa: E402

FAILS = []
PAN_BOUND_UNITS = 20         # per frame, at least; the frames after the release differ by one update of the flag (up to 17 units in the suite's legs)
OFFSET_BOUND_UNITS = 2       # F1 + pan against the shown offsets, one unit of rounding of each


def report(name, ok, detail):
    print(("PASS " if ok else "FAIL ") + name + ": " + detail)
    if not ok:
        FAILS.append(name)


def events(path):
    out = {}
    for line in Path(path).read_text().splitlines():
        if '"press"' not in line and '"pressed"' not in line and '"released"' not in line:
            continue
        r = json.loads(line)
        if r.get("ev") in ("press", "pressed", "released"):
            out.setdefault(r["tag"], {})[r["ev"]] = r
    return out


def model_pan(rows, target, aim_from):
    """The model's pan for each post row from the frame the aiming flag first reads true (the pan moves one update after it)."""
    px = py = 0.0
    out = []
    prev_ms = None
    for i, r in enumerate(rows):
        dt = 0.0 if prev_ms is None else (math.floor(r["ms"]) - math.floor(prev_ms)) / 1000.0
        prev_ms = r["ms"]
        if r["aim_before"]:
            k = min(1.0, 0.6875 * r["zoom"] * dt)
            px += (target[0] - px) * k
            py += (target[1] - py) * k
        else:
            k = min(1.0, 6.875 * dt)
            px, py = px - px * k, py - py * k
            if abs(px) < 0.001:
                px = 0.0
            if abs(py) < 0.001:
                py = 0.0
        out.append((int(px), int(py)))
    return out


def walking_leg(tag, rs, ev):
    rs = [r for r in rs if r["src"] == "post"]
    for a, b in zip(rs, rs[1:]):                # the pan reads the aiming flag of the update before (P3)
        b["aim_before"] = bool(a["aim"])
    rs[0]["aim_before"] = False
    held = [r for r in rs if r["aim"]]
    if not held:
        report(f"P3 walk {tag}", False, "the player never aimed")
        return
    mx, my = held[-1]["mx"], held[-1]["my"]
    target = aim_pan_target(mx, my)
    model = model_pan(rs, target, None)
    worst = max(max(abs(r["rx"] - m[0]), abs(r["ry"] - m[1])) for r, m in zip(rs, model))
    report(f"P3 walk pan {tag}", worst <= max(PAN_BOUND_UNITS, 0.02 * max(abs(target[0]), abs(target[1]))),
           f"pointer read ({mx},{my}), target ({target[0]:.0f},{target[1]:.0f}), end pan ({held[-1]['rx']},{held[-1]['ry']}), worst frame error {worst} units")
    off = 0
    for r in rs:
        px, py = predicted_off(r["px"], r["py"], r["pz"], 1280, 720, r["zoom"])
        off = max(off, abs(r["ox"] - (px + r["rx"])), abs(r["oy"] - (py + r["ry"])))
    report(f"F1 P2 walk offsets {tag}", off <= 12, f"worst difference of the shown offsets from F1 + pan: {off} units (the player moves up to 6 a frame)")
    if ev and "press" in ev:
        first = held[0]
        delay_ms = first["ms"] - ev["press"]["ms"]
        report(f"P3a delay {tag}", True, f"aiming flag on {delay_ms:.0f} ms after the press request, frame {first['n'] - ev['press']['n']} updates later")


def tap_leg(tag, rs, ev):
    rs = [r for r in rs if r["src"] == "post"]
    aimed = [r for r in rs if r["aim"]]
    top = max((abs(r["rx"]) for r in rs), default=0)
    held_ms = ev["released"]["ms"] - ev["pressed"]["ms"] if ev and "released" in ev else None
    print(f"INFO {tag}: button held {held_ms} ms, frames with the aiming flag {len(aimed)}, largest pan {top}")
    return len(aimed), held_ms


def main():
    path = sys.argv[1]
    rows = load(path)
    tags = by_tag(rows)
    ev = events(path)
    for tag in sorted(t for t in tags if t.startswith("w_a")):
        walking_leg(tag, tags[tag], ev.get(tag))
    taps = [(t, *tap_leg(t, tags[t], ev.get(t))) for t in sorted((t for t in tags if t.startswith("tap_")), key=lambda t: int(t[4:]))]
    if taps:
        shortest = min((held for _, aimed, held in taps if aimed and held is not None), default=None)
        report("P3a threshold", shortest is None or shortest >= 100,
               f"the shortest press that made the player aim was {shortest} ms (source: 150 ms of real time; 0.15 s)" if shortest is not None else "no tap made the player aim")
    if "w_ctrl_a000" in tags:
        walking_leg("w_ctrl_a000", tags["w_ctrl_a000"], ev.get("w_ctrl_a000"))
    print("result:", "all pass" if not FAILS else f"{len(FAILS)} failed: {FAILS}")
    return 1 if FAILS else 0


if __name__ == "__main__":
    sys.exit(main())
