#!/usr/bin/env python3
"""Turns the mod output of a stock motion run (`.local/motion/<run>/mod_output.jsonl`) into position logs, for scripts of the turning audit corpus (their names are not in the catalog of
scripts.py, so `player_motion_stock.py --from-run` cannot). Used when the capture tool died after the client finished.

    python3 tools/parity/turning_audit/convert_run.py --run .local/motion/taB-... --corpus .local/turnaudit/corpus --out .local/turnaudit/stock/B"""
import argparse
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
import scripts as sc      # noqa: E402
import stock_log          # noqa: E402


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--run", type=Path, required=True)
    ap.add_argument("--corpus", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--mod-output", type=Path, help="the mod's raw output when the run folder has none (the scratch profile's Lua/pzr_motion_out.txt)")
    args = ap.parse_args()
    scripts = {}
    for f in args.corpus.rglob("*.jsonl"):
        lines = sc.read_jsonl(f)
        scripts[lines[0]["name"]] = lines
    source = args.mod_output or (args.run / "mod_output.jsonl")
    rows = stock_log.read_mod_rows(source)
    names = {r["scn"] for r in rows if r.get("kind") == "pmh"}
    written = stock_log.write_logs(rows, {n: scripts[n] for n in names if n in scripts}, args.out, args.run.name)
    print(f"converted {len(written)} scenario runs into {args.out}")


if __name__ == "__main__":
    main()
