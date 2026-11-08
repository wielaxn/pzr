#!/usr/bin/env python3
"""Runs the three comparisons of harness map_basements (see scenario.toml); exit status 0 only when all pass.

    python3 tools/parity/map_basements/run_cases.py --golden RUN_DIR
"""
import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
COMPARE = ROOT / "tools" / "parity" / "map_basements" / "compare.py"
E51 = ROOT / ".local/golden/map_basements/20261104T035616Z-d8d6c8"
E52 = ROOT / ".local/golden/map_basements/discarded/20261104T041108Z-2a0b7c"
ENGINE = engine_out(ROOT)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden", type=Path, required=True)
    args = ap.parse_args()
    cases = [("file", args.golden, ENGINE / "map_basements_file.jsonl"),
             ("e51", E51, ENGINE / "map_basements_e51.jsonl"),
             ("e52", E52, ENGINE / "map_basements_e52.jsonl")]
    failed = []
    for name, golden, engine in cases:
        run = subprocess.run([sys.executable, str(COMPARE), "--case", name, "--golden", str(golden), "--engine", str(engine)])
        if run.returncode != 0:
            failed.append(name)
    print("PASS" if not failed else f"FAIL: {', '.join(failed)}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
