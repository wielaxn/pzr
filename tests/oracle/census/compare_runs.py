#!/usr/bin/env python3
"""Compares the reads of two sim runs case by case (golden folders under .local/golden/sim/). Prints counts and the first differences.

    python3 tests/oracle/census/compare_runs.py CONTROL_RUN_DIR VARIANT_RUN_DIR [--show N]"""
import argparse
import json
import sys
from pathlib import Path


def load(run):
    rows = {}
    for line in (Path(run) / "out.jsonl").read_text().splitlines():
        d = json.loads(line)
        if d.get("format") == "pzr-sim-result/1":
            rows[d["id"]] = d
    return rows


def diff(control, variant):
    """Returns (cases compared, list of (case id, why))."""
    out = []
    for cid, a in control.items():
        b = variant.get(cid)
        if b is None:
            out.append((cid, "missing in variant"))
        elif a.get("ok") != b.get("ok"):
            out.append((cid, f"ok {a.get('ok')} -> {b.get('ok')}: {b.get('error')}"))
        elif a.get("reads") != b.get("reads"):
            out.append((cid, f"reads {a.get('reads')} -> {b.get('reads')}"))
    return len(control), out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("control")
    ap.add_argument("variant")
    ap.add_argument("--show", type=int, default=3)
    args = ap.parse_args()
    n, out = diff(load(args.control), load(args.variant))
    print(f"{n} cases, {len(out)} differ")
    for cid, why in out[: args.show]:
        print(" ", cid, why[:200])
    return 0


if __name__ == "__main__":
    sys.exit(main())
