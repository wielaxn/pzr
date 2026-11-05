#!/usr/bin/env python3
"""Exact comparison of the engine's tile companion readers with experiment E53 (harness tiles_companion).

    python3 tools/parity/tiles_companion/compare.py [--golden RUN_DIR] [--engine FILE] [--show N]
    python3 tools/parity/tiles_companion/compare.py --self-test

The golden is an `explore` run of .local/scratch/companion_probe.lua (made by tests/oracle/tiles/make_companion_probe.py):
what the stock server's seating, seams, sprite model, tile geometry and depth assignment managers answer for every tile
of the stock files, one text line each (`SEAT`, `SEAM`, `MODEL`, `GEOM`, `DEPTH`, and `ERR` for a call that failed). The
engine file has the same lines made from its own readers. Every line must be equal, and the sets of lines must be equal
(55,618 lines). The text of an `ERR` line is the original's own error message, so only its tag and tile are compared; the
8 `ERR` lines are the second block of the seating tileset written twice, which only the merged view finds (spec C3, Q069).
Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "explore" / "20261104T041945Z-e72c08"
EXPECTED_LINES = 55618
EXPECTED_ERR = 8
KINDS = ("SEAT", "SEAM", "MODEL", "GEOM", "DEPTH", "ERR")


def golden_lines(run_dir):
    out = []
    for raw in (Path(run_dir) / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out":
            out.extend(row["text"].split("\n"))
    return [ln for ln in out if ln]


def key_of(line):
    """The part of a line that names what it is about: its tag and tile, or for ERR the call and tile."""
    parts = line.split("|")
    if parts[0] in ("SEAT", "SEAM", "MODEL", "GEOM"):
        return tuple(parts[:4])
    if parts[0] == "DEPTH":
        return tuple(parts[:2])
    return tuple(parts[:2])           # ERR|SEAT tile...


def comparable(line):
    return "|".join(line.split("|")[:2]) if line.startswith("ERR|") else line


def index(lines):
    out, repeats = {}, []
    for ln in lines:
        k = key_of(ln)
        if k in out:
            repeats.append(k)
        out[k] = ln
    return out, repeats


def compare(golden, engine):
    g, g_rep = index(golden)
    e, e_rep = index(engine)
    missing = sorted(set(g) - set(e))
    extra = sorted(set(e) - set(g))
    different = [(k, g[k], e[k]) for k in sorted(set(g) & set(e)) if comparable(g[k]) != comparable(e[k])]
    return {"missing": missing, "extra": extra, "different": different, "repeats": sorted(set(g_rep) | set(e_rep))}


def report(result, golden, engine, show):
    counts = {}
    for ln in golden:
        counts[ln.split("|")[0]] = counts.get(ln.split("|")[0], 0) + 1
    print("golden lines " + ", ".join(f"{k} {counts.get(k, 0)}" for k in KINDS) + f" (total {len(golden)}); engine lines {len(engine)}")
    for what in ("missing", "extra", "repeats"):
        if result[what]:
            print(f"  {what}: {len(result[what])}, first {result[what][:show]}")
    if result["different"]:
        print(f"  different: {len(result['different'])}")
        for k, g, e in result["different"][:show]:
            print(f"    golden {g}\n    engine {e}")


def self_test():
    g = ["SEAT|a|0|0|1|S@0.1,0.2,0.3|nil|nil", "ERR|SEAT a01|attempted index: x", "DEPTH|x_1|x_0", "DEPTH|zz|nil"]
    assert not any(compare(g, list(g)).values())
    e = ["SEAT|a|0|0|1|S@0.1,0.2,0.4|nil|nil", "ERR|SEAT a01|other message", "DEPTH|x_1|x_0", "DEPTH|zz|nil"]
    r = compare(g, e)
    assert [k for k, _, _ in r["different"]] == [("SEAT", "a", "0", "0")] and not r["missing"] and not r["extra"], r
    r = compare(g, e[:2] + ["DEPTH|y_1|y_0"])
    assert r["missing"] == [("DEPTH", "x_1"), ("DEPTH", "zz")] and r["extra"] == [("DEPTH", "y_1")], r
    assert compare(g, g + [g[0]])["repeats"] == [("SEAT", "a", "0", "0")]
    print("self-test OK: equal lines pass (ERR texts aside); a changed value, a missing, an extra and a repeated line are found")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden", type=Path, default=GOLDEN)
    ap.add_argument("--engine", type=Path, default=ROOT / ".local" / "engine" / "tile_companion.txt")
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    golden = golden_lines(args.golden)
    engine = [ln for ln in args.engine.read_text().splitlines() if ln]
    result = compare(golden, engine)
    report(result, golden, engine, args.show)
    problems = [w for w in ("missing", "extra", "different", "repeats") if result[w]]
    if len(golden) != EXPECTED_LINES or sum(1 for ln in golden if ln.startswith("ERR|")) != EXPECTED_ERR:
        problems.append(f"the golden has {len(golden)} lines, expected {EXPECTED_LINES} with {EXPECTED_ERR} ERR")
    print("PASS" if not problems else f"FAIL ({', '.join(problems)})")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
