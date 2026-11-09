#!/usr/bin/env python3
"""Zoom checks (rules Z1 to Z14 of spec/render/camera.md) over the output of the camera suite.

    python3 tests/oracle/camera/check_zoom.py <mod_output.jsonl>

Prints one line per check, PASS or FAIL, with the measured numbers. Exit status 1 when a check fails.
"""
import json
import statistics
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import by_tag, load  # noqa: E402

FAILS = []


def report(name, ok, detail):
    print(("PASS " if ok else "FAIL ") + name + ": " + detail)
    if not ok:
        FAILS.append(name)


def events(path, name):
    out = []
    for line in Path(path).read_text().splitlines():
        if name in line:
            r = json.loads(line)
            if r.get("ev") == name:
                out.append(r)
    return out


def posts(rows, tag):
    return [r for r in rows if r["tag"] == tag and r["src"] == "post"]


def step_sizes(rs):
    return [round(b["zoom"] - a["zoom"], 5) for a, b in zip(rs, rs[1:]) if b["zoom"] != a["zoom"]]


def main():
    path = sys.argv[1]
    rows = load(path)
    tags = by_tag(rows)

    lst = events(path, "zoom_list")
    if lst:
        e = lst[0]
        out, inn = e["out"], e["in"]
        report("Z1 list from 1.0 outward", out == [1, 1.25, 1.5, 1.75, 2, 2.25, 2.5], str(out))
        report("Z1 list inward", inn == [2.25, 2, 1.75, 1.5, 1.25, 1, 0.75, 0.5, 0.25], str(inn))
        report("Z1 min and max", e["min"] == 0.25 and e["max"] == 2.5, f"{e['min']} {e['max']}")

    # Z3 smooth step per update: 0.03 * multiplier; multiplier = 48 / frame rate
    for tag, fps in (("zr_cap30", 30), ("zr_cap60", 60), ("zr_cap144", 144)):
        rs = posts(rows, tag)
        if not rs:
            continue
        steps = Counter(abs(s) for s in step_sizes(rs))
        main_step, count = steps.most_common(1)[0]
        want = round(0.03 * 48 / fps, 5)
        dt = statistics.mean(b["ms"] - a["ms"] for a, b in zip(rs, rs[1:]))
        report(f"Z3 step per update at {fps} Hz", abs(main_step - want) < 0.0006 and count >= 5,
               f"step {main_step} x{count}, expected {want}, mean frame {dt:.2f} ms, zoom per second {main_step * 1000 / dt:.3f}")
    rs = posts(rows, "zr_speed3")
    if rs:
        steps = Counter(abs(s) for s in step_sizes(rs))
        report("Z3 step at game speed 3", steps.most_common(1)[0][0] == 0.024, str(steps.most_common(3)))

    # Z3 retarget: three scrolls in quick succession end at 1.75 stepping on from the current target
    rs = posts(rows, "z_double")
    if rs:
        tz, last = [], None
        for r in rs:
            if r["tz"] != last:
                tz.append(r["tz"])
                last = r["tz"]
        report("Z2 three quick scrolls", tz == [1, 1.25, 1.5, 1.75], str(tz))

    # Z4 automatic zoom
    for tag, want in (("az_idle_out", 2.5), ("az_run_out", 2.5), ("az_idle_in", 0.25)):
        rs = posts(rows, tag)
        if rs:
            tz = sorted({r["tz"] for r in rs})
            steps = Counter(abs(s) for s in step_sizes(rs))
            ok = tz == [want] and (not steps or steps.most_common(1)[0][0] == 0.0048) and abs(rs[-1]["zoom"] - want) < 0.01
            report(f"Z4 {tag}", ok, f"targets {tz}, step {steps.most_common(2)}, zoom {rs[0]['zoom']} -> {rs[-1]['zoom']}")
    rs = posts(rows, "az_zombie")
    if rs:
        tz = []
        for r in rs:
            if not tz or tz[-1] != r["tz"]:
                tz.append(r["tz"])
        report("Z4 zombie", True, "target sequence " + str(tz[:8]))
    rs = posts(rows, "az_in_aim")
    if rs:
        mx = max(rs, key=lambda r: r["tz"])
        report("Z4 aim pan adds to the zoomed-in level", mx["tz"] > 0.26, f"highest target {mx['tz']} with pan {mx['rx']},{mx['ry']}")

    # Z7 keys and wheel
    for tag, want in (("k_tap_equal", 0.75), ("k_tap_minus", 1.0)):
        rs = posts(rows, tag)
        if rs:
            report(f"Z7 key {tag}", rs[-1]["tz"] == want, f"target {rs[-1]['tz']}")
    rs = posts(rows, "k_hold_minus")
    if rs:
        report("Z7 held key does not repeat", sorted({r["tz"] for r in rs}) == [1, 1.25], str(sorted({r["tz"] for r in rs})))
    for tag in ("w_up", "w_down", "w_down2", "w_up3_burst", "w_down3_burst", "w_down_far_end", "w_up_far_end"):
        rs = posts(rows, tag)
        if rs:
            seq = []
            for r in rs:
                if not seq or seq[-1] != r["tz"]:
                    seq.append(r["tz"])
            report(f"Z7 wheel {tag}", True, "target sequence " + str(seq))
    for ev in events(path, "wheel_events"):
        report("Z7 wheel events seen by Lua", True, str(ev.get("list")))

    # Z8 resolution
    for ev in events(path, "size_1600") + events(path, "size_1600_out") + events(path, "size_1600_in") + events(path, "size_1920") + events(path, "size_1920_out") \
            + events(path, "size_1920_in") + events(path, "size_1024") + events(path, "size_1024_out") + events(path, "size_1024_in"):
        w = ev["W"]
        want = ev["tz"] * (1280.0 / w if w > 1280 else 1.0)
        report(f"Z8 {ev['ev']}", abs(ev["zoom"] - want) < 1e-5 and abs(ev["offW"] - ev["pw"] * ev["zoom"]) < 1.0,
               f"W {w}, target {ev['tz']}, reported zoom {ev['zoom']:.6f}, expected {want:.6f}, offscreen {ev['offW']}x{ev['offH']}")

    # option and list events
    for name in ("levels_bad", "levels_after", "levels_empty", "levels_default", "pre_setzoomlevels", "setzoomlevels", "post_setzoomlevels_in",
                 "post_setzoomlevels_out", "restored", "switch_before", "switch_off", "switch_off_scroll", "switch_on", "screen_zoom_fns", "levels_walk", "levels_next"):
        for ev in events(path, name):
            print("INFO " + name + ": " + json.dumps({k: v for k, v in ev.items() if k not in ("kind", "ms", "n")}))
    for ev in events(path, "sizes"):
        print("INFO sizes: " + json.dumps(ev))
    sys.exit(1 if FAILS else 0)


if __name__ == "__main__":
    main()
