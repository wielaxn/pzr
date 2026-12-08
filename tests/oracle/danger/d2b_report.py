#!/usr/bin/env python3
"""DANGER-PROBE-2 part II report (d2b_blocks.lua rows `d2b`): wound share by reach cell and by swing cell.

    python3 tests/oracle/danger/d2b_report.py [RUN_DIR_OR_JSONL]
"""
import json, math, sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def wilson(k, n, z=1.96):
    if n == 0:
        return (float("nan"), float("nan"))
    p = k / n
    d = 1 + z * z / n
    c = p + z * z / (2 * n)
    r = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return ((c - r) / d, (c + r) / d)


def main():
    run = sys.argv[1] if len(sys.argv) > 1 else str(ROOT / ".local/golden/danger_probes/d2b_full")
    p = Path(run)
    if p.is_dir():
        p = p / "mod_output.jsonl"
    rows = [json.loads(l) for l in p.read_text().splitlines() if l.strip()]
    d = [r for r in rows if r.get("ev") == "d2b"]
    cells = defaultdict(list)
    for r in d:
        cells[r["tag"]].append(r)
    print(f"{'cell':20s} {'n':>3s} {'wounded':>8s} {'95% interval':>14s}   attack started  reaction texts")
    for tag, v in cells.items():
        n = len(v)
        w = sum(1 for r in v if r.get("wk"))
        lo, hi = wilson(w, n)
        tx = Counter(x.split("@")[0] for r in v for x in r["react"].split(",") if x and not x.startswith("-"))
        started = sum(1 for r in v if r.get("atk"))
        print(f"{tag:20s} {n:3d} {w:5d}/{n:<3d} {lo:6.3f}..{hi:6.3f}   {started:3d}            {dict(tx)}")


if __name__ == "__main__":
    main()
