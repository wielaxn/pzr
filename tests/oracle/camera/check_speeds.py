#!/usr/bin/env python3
"""Player speeds from the follow legs of the camera suite (a by-product of the camera traces, spec/sim/client-rates.md G2).

    python3 tests/oracle/camera/check_speeds.py <mod_output.jsonl>

For each leg f_*: the steady speed in tiles per second between 1.5 s and the end of the key hold, from the player's position at every update event.
The reference values are client-rates G1/G2 (walk 2.168, run 4.219, sprint 5.273 tiles per second at the stock variables); a leg passes within 3 percent.
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import by_tag, load  # noqa: E402

REFERENCE = {"f_walk_n": 2.168, "f_run_n": 4.219, "f_sprint_n": 5.273}
OPEN = {"f_sneak_n": 1.641, "f_sneakrun_n": 2.989}      # reported, not claimed: QUESTIONS render.camera.sneak.001
STEP = 10      # updates per speed sample


def main():
    rows = load(sys.argv[1], "f_")
    bad = 0
    for tag, rs in by_tag(rows).items():
        ts = [r for r in rs if r["src"] == "tick"]
        speeds = []
        for i in range(0, len(ts) - STEP, STEP):
            x, y = ts[i], ts[i + STEP]
            speeds.append((y["ms"], math.hypot(y["px"] - x["px"], y["py"] - x["py"]) / ((y["ms"] - x["ms"]) / 1000.0)))
        top = max(s for _, s in speeds)
        if top < 0.5:
            continue
        first = next(t for t, s in speeds if s > 0.5 * top)
        steady = sorted(s for t, s in speeds if t >= first + 1500 and s >= 0.6 * top)
        if not steady:
            continue
        speed = steady[len(steady) // 2]
        a, b = ts[0], ts[-1]
        if tag in OPEN:
            print(f"INFO {tag}: {speed:.3f} tiles per second; client-rates G7 says {OPEN[tag]} (open: render.camera.sneak.001)")
            continue
        want = REFERENCE.get(tag)
        ok = want is None or abs(speed - want) / want < 0.03
        bad += not ok
        print(("PASS " if ok else "FAIL ") + f"{tag}: {speed:.3f} tiles per second (median of {len(steady)} samples of {STEP} updates; reference {want})")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
