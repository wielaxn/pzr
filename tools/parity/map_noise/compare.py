#!/usr/bin/env python3
"""Exact comparison of the engine's zombie intensity noise mask with the oracle's golden runs of experiment E50
(harness map_noise; spec map-files Z3).

    python3 tools/parity/map_noise/compare.py [--engine FILE] [--show N]
    python3 tools/parity/map_noise/compare.py --self-test

Each golden is an `explore` run of tests/oracle/maps/z3_intensity_probe.lua: the stored intensity of all 1024 chunks of
every cell (4065) with the noise on, for one seed text. The engine file holds the same cell lines for every seed of CASES.
Every cell's 2048 hex digits must be equal, the cell sets must be equal, and the totals must be the spec's numbers: 143,061
non-zero stored values, and 63,461, 65,758 and 65,840 of them cut. Exit status 0: no difference.
Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
GOLDEN = ROOT / ".local" / "golden" / "explore"
# seed text -> (golden run, values the mask cuts, spec map-files Z3e)
CASES = {
    "pzr": ("20261104T040314Z-a06f8a", 63461),
    "z3alpha": ("20261104T040512Z-6cb4d2", 65758),
    "Wq9": ("20261104T040538Z-42d603", 65840),
}
STORED_NONZERO = 143061
CELLS = 4065


def golden_cells(run_dir):
    """{(x, y): hex} from a run's cell lines (written directly or inside `out` lines)."""
    out = {}
    for text in (Path(run_dir) / "snapshots.jsonl").read_text().splitlines():
        if not text.strip():
            continue
        row = json.loads(text)
        if row.get("kind") == "out":
            row = json.loads(row["text"])
        if row.get("kind") == "cell":
            out[(row["x"], row["y"])] = row["intensity"]
    return out


def engine_lines(path):
    cells, totals = {}, {}
    for text in Path(path).read_text().splitlines():
        if not text.strip():
            continue
        row = json.loads(text)
        if row["kind"] == "cell":
            cells.setdefault(row["seed"], {})[(row["x"], row["y"])] = row["intensity"]
        elif row["kind"] == "totals":
            totals[row["seed"]] = row
    return cells, totals


def compare(golden, engine, show=5):
    """Differences between two {(x, y): hex} maps: (missing, extra, [(cell, chunk index, golden, engine)])."""
    missing = sorted(set(golden) - set(engine))
    extra = sorted(set(engine) - set(golden))
    different = []
    for cell in sorted(set(golden) & set(engine)):
        g, e = golden[cell], engine[cell]
        if g != e:
            first = next((i for i in range(0, min(len(g), len(e)), 2) if g[i:i + 2] != e[i:i + 2]), min(len(g), len(e)))
            different.append((cell, first // 2, g[first:first + 2], e[first:first + 2]))
    return missing, extra, different


def check_seed(seed, golden, engine, totals, run, expected_cut):
    problems = []
    missing, extra, different = compare(golden, engine)
    values = sum(len(v) // 2 for v in golden.values())
    print(f"seed {seed!r} (run {run}): golden cells {len(golden)}, engine cells {len(engine)}, values {values}, "
          f"cells differing {len(different)}, missing {len(missing)}, extra {len(extra)}")
    if len(golden) != CELLS:
        problems.append(f"{seed}: the golden has {len(golden)} cells, not {CELLS}")
    if missing or extra or different:
        problems.append(f"{seed}: {len(different)} cells differ (first {different[:3]}), {len(missing)} missing, {len(extra)} extra")
    if totals is None:
        problems.append(f"{seed}: no totals line")
    else:
        print(f"seed {seed!r}: stored non-zero {totals['stored_nonzero']}, cut by the mask {totals['cut']}")
        if totals["stored_nonzero"] != STORED_NONZERO or totals["cut"] != expected_cut:
            problems.append(f"{seed}: totals {totals['stored_nonzero']}/{totals['cut']}, spec says {STORED_NONZERO}/{expected_cut}")
    return problems


def self_test():
    a = {(0, 0): "00" * 1024, (1, 0): "0a" * 1024}
    assert compare(a, dict(a)) == ([], [], [])
    broken = dict(a)
    broken[(1, 0)] = "0a" * 5 + "00" + "0a" * 1018
    missing, extra, different = compare(a, broken)
    assert (missing, extra) == ([], []) and different == [((1, 0), 5, "0a", "00")]
    assert compare(a, {(0, 0): a[(0, 0)], (9, 9): "00"}) == ([(1, 0)], [(9, 9)], [])
    print("self-test OK: equal masks pass; a changed value, a missing and an extra cell are found")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine", type=Path, default=engine_out(ROOT) / "map_noise.jsonl")
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    cells, totals = engine_lines(args.engine)
    problems = []
    for seed, (run, expected_cut) in CASES.items():
        problems += check_seed(seed, golden_cells(GOLDEN / run), cells.get(seed, {}), totals.get(seed), run, expected_cut)
    for p in problems:
        print("PROBLEM", p)
    print("PASS" if not problems else "FAIL")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
