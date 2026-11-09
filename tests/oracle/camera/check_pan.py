#!/usr/bin/env python3
"""Pan checks (rules P1 to P8 of spec/render/camera.md): target of the aim pan and the pan key, approach rate, return rate.

    python3 tests/oracle/camera/check_pan.py <mod_output.jsonl>
"""
import statistics
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import aim_pan_target, by_tag, load, pan_key_target  # noqa: E402

FAILS = []


def report(name, ok, detail):
    print(("PASS " if ok else "FAIL ") + name + ": " + detail)
    if not ok:
        FAILS.append(name)


def final_hold(rs):
    """The last post-update row with the aim input held and the last one with the pan key (the mouse position is recorded)."""
    held = [r for r in rs if r["aim"]]
    return held[-1] if held else rs[0]


def rate(rs, target, test):
    """Mean fraction of the remaining distance covered per frame, over frames selected by test."""
    ks = []
    for a, b in zip(rs, rs[1:]):
        if test(a, b) and abs(target - a["rx"]) > 1:
            ks.append((b["rx"] - a["rx"]) / (target - a["rx"]))
    return statistics.mean(ks) if ks else None


def main():
    rows = load(sys.argv[1])
    tags = by_tag(rows)
    # aim pan target: the value reached by the end of the hold against the model (the pan is still approaching, so use the model's own approach)
    for tag in sorted(t for t in tags if t.startswith("a_") and "off" not in t):
        rs = [r for r in tags[tag] if r["src"] == "post"]
        h = final_hold(rs)
        tx, ty = aim_pan_target(h["mx"], h["my"])
        z = h["zoom"]
        # the model's value after n frames of approach at k = 0.6875 * zoom * dt
        t0 = next((r for r in rs if r["aim"]), rs[0])
        frames = [r for r in rs if r["aim"]]
        k = 0.6875 * z * (statistics.mean(b["ms"] - a["ms"] for a, b in zip(rs, rs[1:])) / 1000)
        n = len(frames)
        grow = 1 - (1 - k) ** n
        wx, wy = tx * grow, ty * grow
        ok = abs(h["rx"] - wx) <= max(8, 0.01 * abs(tx)) and abs(h["ry"] - wy) <= max(8, 0.01 * abs(ty))
        report(f"P3 {tag}", ok, f"mouse {h['mx']},{h['my']} zoom {z}: target {tx:.1f},{ty:.1f}; pan after {n} frames {h['rx']},{h['ry']} (model {wx:.1f},{wy:.1f})")
    # rates against zoom and frame time
    for tag in sorted(t for t in tags if t.startswith("ar_")):
        rs = [r for r in tags[tag] if r["src"] == "post"]
        tx = aim_pan_target(1240, 360)[0]
        dt = statistics.mean(b["ms"] - a["ms"] for a, b in zip(rs, rs[1:])) / 1000
        z = statistics.median(r["zoom"] for r in rs)
        k = rate(rs, tx, lambda a, b: a["aim"] and b["aim"] and 50 < a["rx"] < 0.7 * tx)
        kr = rate(rs, 0.0, lambda a, b: (not a["aim"]) and (not b["aim"]) and a["rx"] > 30)
        if k is not None:
            report(f"P3 approach rate {tag}", abs(k / (dt * z) - 0.6875) < 0.01, f"k {k:.5f} per frame, frame {dt * 1000:.2f} ms, zoom {z}: k/(dt*zoom) = {k / (dt * z):.4f}")
        if kr is not None:
            report(f"P3 return rate {tag}", abs(abs(kr) / dt - 6.875) < 0.2, f"fraction per frame {abs(kr):.5f}, / dt = {abs(kr) / dt:.3f}")
    # pan key
    for tag in ("pa_pankey_paused", "pa_pankey_run", "pa_both"):
        if tag in tags:
            rs = [r for r in tags[tag] if r["src"] == "render"]
            m = max(rs, key=lambda r: abs(r["rx"]))
            mx, my = (1100, 499) if tag != "pa_both" else (1240, 360)
            tx, ty = pan_key_target(mx, my)
            z = m["zoom"]
            k = 0.6875 * z * 0.016667
            want = tx * (1 - (1 - k) ** 240)
            report(f"P4 {tag}", abs(m["rx"] - want) <= max(8, 0.01 * tx), f"pan {m['rx']},{m['ry']} after 240 frames, target {tx:.1f},{ty:.1f}, model {want:.1f}")
    # pause
    rs = [r for r in tags.get("pa_aim_paused", []) if r["src"] == "render"]
    if rs:
        report("P5 aim pan skipped while paused", abs(rs[-1]["rx"]) <= 1 and abs(rs[0]["rx"]) > 500, f"pan {rs[0]['rx']} -> {rs[-1]['rx']} in {len(rs)} frames")
    for tag in ("a_off_right600",):
        if tag in tags:
            rs = tags[tag]
            report("P8 option off", max(abs(r["rx"]) for r in rs) <= 1, f"largest pan {max(abs(r['rx']) for r in rs)}")
    if "a_rmb_right600" in tags:
        rs = tags["a_rmb_right600"]
        report("P9 right mouse button aims", max(abs(r["rx"]) for r in rs) > 500, f"largest pan {max(abs(r['rx']) for r in rs)}")
    sys.exit(1 if FAILS else 0)


if __name__ == "__main__":
    main()
