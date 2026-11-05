#!/usr/bin/env python3
"""Sums check_model.py results over groups of dumps and prints the totals for the spec's evidence table.

    python3 tests/oracle/erosion/summary.py GROUP=GLOB [GROUP=GLOB ...]      (globs relative to .local/golden/erosion, without .jsonl)
Research tool (spec writer).
"""
import ast
import collections
import glob
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def main(args):
    for arg in args:
        group, pattern = arg.split("=", 1)
        names = sorted(Path(p).stem for p in glob.glob(str(ROOT / ".local/golden/erosion" / f"{pattern}.jsonl")))
        total = collections.Counter()
        for i in range(0, len(names), 12):
            out = subprocess.run([sys.executable, str(ROOT / "tests/oracle/erosion/check_model.py"), *names[i:i + 12]],
                                 capture_output=True, text=True).stdout
            for line in out.splitlines():
                if "{" in line:
                    total.update(ast.literal_eval(line[line.index("{"):]))
        print(f"{group}: {len(names)} dumps; {dict(sorted(total.items()))}")


if __name__ == "__main__":
    main(sys.argv[1:])
