#!/usr/bin/env python3
"""Comparison of the engine's system colour table with the oracle's dump (harness data_colors).

    python3 tools/parity/data_colors/compare.py [--engine FILE] [--golden RUN_DIR] [--show N]
    python3 tools/parity/data_colors/compare.py --self-test

Exact: the 144 named colours and the 25 colour-blind palette colours, in order, with r, g, b, a to six decimals, and the
two counts. Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "explore" / "20261103T204312Z-f129c4"
DEFAULT_ENGINE = ROOT / ".local" / "engine" / "data_colors.jsonl"


def golden_lines(run):
    rows = []
    for raw in (Path(run) / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out" and not row["text"].startswith("done"):
            rows.append(row["text"])
    return rows


def engine_lines(path):
    return [json.loads(t)["text"] for t in Path(path).read_text().splitlines() if t.strip()]


def differences(golden, engine, show=5):
    problems = []
    if len(golden) != len(engine):
        problems.append(f"{len(golden)} golden lines, {len(engine)} engine lines")
    bad = [(i, g, e) for i, (g, e) in enumerate(zip(golden, engine)) if g != e]
    if bad:
        problems.append(f"{len(bad)} lines differ; first: " + "; ".join(f"#{i} golden {g!r} engine {e!r}" for i, g, e in bad[:show]))
    return problems


def self_test():
    golden = golden_lines(GOLDEN)
    kinds = [t.split("\t")[0] for t in golden]
    assert (kinds.count("color"), kinds.count("cb"), kinds.count("count")) == (144, 25, 1), kinds.count("color")
    assert not differences(golden, list(golden))
    changed = list(golden)
    changed[3] = changed[3].replace("0.753000", "0.754000")
    assert len(differences(golden, changed)) == 1
    assert differences(golden, golden[:-1])
    print("self-test OK: 170 golden lines; equal passes; a changed component and a missing line are found")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine", type=Path, default=DEFAULT_ENGINE)
    ap.add_argument("--golden", type=Path, default=GOLDEN)
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    golden = golden_lines(args.golden)
    problems = differences(golden, engine_lines(args.engine), args.show)
    print(f"colours: {len(golden)} compared, {len(problems)} differences")
    for p in problems:
        print("  " + p[:1500])
    print("FAIL" if problems else "PASS")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
