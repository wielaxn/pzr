#!/usr/bin/env python3
"""Checks the weight ease function of spec/render/animation-clips.md AC13 against the game's own function.

    python3 tests/oracle/anim/check_ease.py RUN_ID        # a golden run of tests/oracle/anim/ease_probe.lua (scenario explore)

Prints the largest difference between the formula 2 x^2 (x < 0.5), 0.5 + (1 - (2 - 2 x)^2) / 2 (x >= 0.5) and the 21 values the stock server returned.
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def formula(x):
    return 2 * x * x if x < 0.5 else 0.5 + (1 - (2 - 2 * x) ** 2) / 2


def main(run):
    rows = []
    for line in (ROOT / ".local" / "golden" / "explore" / run / "snapshots.jsonl").read_text().splitlines():
        text = json.loads(line).get("text", "")
        if text.startswith("ease "):
            _, x, v = text.split()
            rows.append((float(x), float(v)))
    worst = max(abs(v - formula(x)) for x, v in rows)
    print(f"{len(rows)} points, largest difference {worst:.2e}")
    return 0 if len(rows) == 21 and worst < 1e-5 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
