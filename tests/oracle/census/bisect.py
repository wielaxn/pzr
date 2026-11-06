#!/usr/bin/env python3
"""Finds which census tables reach the rules: runs the combined sim cases (the file sweep.py wrote) with groups of tables doubled and
splits every group that changes a stable case, until single tables are left.

    python3 tests/oracle/census/bisect.py NAMES.txt [--cases FILE] [--out PREFIX]

Run it inside one server slot: python3 tools/oracle/resource_guard.py run -- python3 tests/oracle/census/bisect.py ...
Steps: two control runs (no table scaled); cases whose reads differ between them are noise and ignored; then the whole group, then halves.
Output: .local/golden/census/<PREFIX>.tsv (table, number of changed cases, first case ids) and <PREFIX>.log. Not committed."""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare_runs  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
TMP = ROOT / ".local/scratch/census_tmp"
state = {"n": 0, "log": None, "port": 27730}


def say(text):
    print(text, flush=True)
    state["log"].write(text + "\n")
    state["log"].flush()


def run_variant(names, cases):
    """Doubles the named tables, runs all cases once, returns {case id: result row}."""
    state["n"] += 1
    TMP.mkdir(parents=True, exist_ok=True)
    names_file = TMP / f"bisect_{state['n']}.txt"
    names_file.write_text("\n".join(names) + ("\n" if names else ""))
    mod = TMP / f"PzrScale_b{state['n']}.lua"
    mod.write_text(subprocess.run([sys.executable, str(ROOT / "tests/oracle/census/gen_scale_mod.py"), str(names_file)],
                                  capture_output=True, text=True, check=True).stdout)
    state["port"] += 1
    cmd = [sys.executable, str(ROOT / "tools/oracle/sim.py"), "--bot", "--port", str(state["port"]), "--timeout", "600", "--cases", str(cases),
           "--id", f"census_b{state['n']}", "--mod-file", f"media/lua/server/PzrScale.lua={mod}"]
    res = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=1800)
    text = res.stdout + res.stderr
    runs = re.findall(r"VALID -> (/\S+)", text) if "INVALID" not in text else []
    if not runs:
        say(f"run {state['n']} ({len(names)} tables) failed: {text[-300:]!r}")
        return None
    return compare_runs.load(runs[-1])


def changed(control, stable, variant):
    return sorted(cid for cid in stable if variant[cid].get("reads") != control[cid].get("reads") or variant[cid].get("ok") != control[cid].get("ok"))


def find(names, control, stable, cases, found):
    variant = run_variant(names, cases)
    if variant is None:
        found.append((",".join(names), ["RUN FAILED"]))
        return
    diff = changed(control, stable, variant)
    say(f"run {state['n']}: {len(names)} tables ({names[0]}..{names[-1]}) -> {len(diff)} changed cases")
    if not diff:
        return
    if len(names) == 1:
        found.append((names[0], diff))
        return
    half = len(names) // 2
    find(names[:half], control, stable, cases, found)
    find(names[half:], control, stable, cases, found)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("names", type=Path)
    ap.add_argument("--cases", type=Path, default=ROOT / ".local/golden/census/sweep_all.cases.jsonl")
    ap.add_argument("--out", default="bisect")
    args = ap.parse_args()
    out_dir = ROOT / ".local/golden/census"
    state["log"] = open(out_dir / f"{args.out}.log", "w")
    names = [n for n in args.names.read_text().split() if n]
    c1 = run_variant([], args.cases)
    c2 = run_variant([], args.cases)
    if c1 is None or c2 is None:
        return 1
    stable = [cid for cid in c1 if cid in c2 and c1[cid].get("reads") == c2[cid].get("reads") and c1[cid].get("ok") == c2[cid].get("ok")]
    say(f"controls: {len(c1)} cases, {len(stable)} identical in both, {len(c1) - len(stable)} noise")
    found = []
    find(names, c1, set(stable), args.cases, found)
    with open(out_dir / f"{args.out}.tsv", "w") as f:
        f.write("table\tchanged_cases\tfirst_ids\n")
        for name, diff in found:
            f.write(f"{name}\t{len(diff)}\t{' '.join(diff[:6])}\n")
    say(f"done: {len(found)} tables change a stable case")
    for name, diff in found:
        say(f"  {name}: {len(diff)} {diff[:3]}")
    (out_dir / f"{args.out}.noise.txt").write_text("\n".join(sorted(set(c1) - set(stable))) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
