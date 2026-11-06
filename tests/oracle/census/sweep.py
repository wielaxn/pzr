#!/usr/bin/env python3
"""Runs all sim cases that have a golden control run in ONE server session with a tuning mod, and compares the reads with the controls.

    python3 tests/oracle/census/sweep.py VARIANT MOD.lua [--only-file CASEIDS.txt] [--port P]

The cases of every tests/sim/cases/<area>/<name>.jsonl with a valid golden run `<area>_<name>` are joined into one file (case ids are
unique) and handed to tools/oracle/sim.py, which takes a server slot and waits for memory. Each variant case is compared with the same
case of the latest control run. `noise` per file is the same comparison between the two latest control runs (random cases differ
without any mod). Output: .local/golden/census/sweep_<VARIANT>.tsv (one line per case file) and sweep_<VARIANT>.cases.tsv (every
differing case id). Not committed."""
import argparse
import glob
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare_runs  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
import regen_tables  # noqa: E402
GOLDEN = ROOT / ".local/golden/sim"
SKIP = {"_smoke", "_probe"}


def case_files():
    """[(run_name, case file, [control run dirs])] for every case file that has a valid control run."""
    out = []
    regen_tables.ensure_present(ROOT)          # the generated case files that are not committed
    for case_file in sorted(glob.glob(str(ROOT / "tests/sim/cases/*/*.jsonl"))):
        area, name = Path(case_file).parent.name, Path(case_file).stem
        controls = sorted(glob.glob(str(GOLDEN / f"{area}_{name}" / "2026*")))
        if name not in SKIP and controls:
            out.append((f"{area}_{name}", case_file, controls))
    return out


def case_lines(path):
    return [l for l in Path(path).read_text().splitlines() if l.strip() and not l.startswith("#")]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("variant")
    ap.add_argument("mod", type=Path)
    ap.add_argument("--only-file", type=Path, help="text file with case ids to run (default: all)")
    ap.add_argument("--port", type=int, default=27711)
    args = ap.parse_args()
    only = set(args.only_file.read_text().split()) if args.only_file else None
    files = case_files()
    combined = ROOT / ".local/golden/census" / f"sweep_{args.variant}.cases.jsonl"
    combined.parent.mkdir(parents=True, exist_ok=True)
    import json
    lines = []
    for _, path, _ in files:
        lines += [l for l in case_lines(path) if only is None or json.loads(l)["id"] in only]
    combined.write_text("\n".join(lines) + "\n")
    cmd = [sys.executable, str(ROOT / "tools/oracle/sim.py"), "--bot", "--port", str(args.port), "--timeout", "1500",
           "--cases", str(combined), "--id", f"census_{args.variant}", "--mod-file", f"media/lua/server/PzrScale.lua={args.mod}"]
    res = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=7200)
    text = res.stdout + res.stderr
    print(text[-1500:])
    runs = re.findall(r"-> (/\S+)", text)
    if not runs:
        return 1
    variant = compare_runs.load(runs[-1])
    rows, diff_ids = ["file\tcases\tdiffer\tnoise\tfirst_differences"], []
    for run_name, path, controls in files:
        ids = {json.loads(l)["id"] for l in case_lines(path)} if only is None else {json.loads(l)["id"] for l in case_lines(path)} & only
        control = {k: v for k, v in compare_runs.load(controls[-1]).items() if k in ids}
        n, d = compare_runs.diff(control, variant)
        noise = -1
        if len(controls) > 1:
            prev = {k: v for k, v in compare_runs.load(controls[-2]).items() if k in ids}
            noise = len(compare_runs.diff(prev, compare_runs.load(controls[-1]))[1])
        diff_ids += [c for c, _ in d]
        rows.append(f"{run_name}\t{n}\t{len(d)}\t{noise}\t" + " | ".join(f"{c}: {w[:90]}" for c, w in d[:2]))
    (ROOT / ".local/golden/census" / f"sweep_{args.variant}.tsv").write_text("\n".join(rows) + "\n")
    (ROOT / ".local/golden/census" / f"sweep_{args.variant}.cases.tsv").write_text("\n".join(diff_ids) + "\n")
    print("\n".join(r[:200] for r in rows))
    return 0


if __name__ == "__main__":
    sys.exit(main())
