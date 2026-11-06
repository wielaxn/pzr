#!/usr/bin/env python3
"""Summarises a c1 client run (experience that accrues by use): per activity the experience gained per second for each watched skill.
usage: python3 tests/oracle/skills/c1_report.py [RUN_DIR]   (default: the newest .local/motion/skills_c1-*)"""
import glob, json, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
run = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(sorted(glob.glob(str(ROOT / ".local" / "motion" / "skills_c1-*")))[-1])
rows = [json.loads(l) for l in open(run / "mod_output.jsonl")]
xp = [r for r in rows if r.get("ev") == "xp"]
by = {}
for r in xp:
    tag, _, part = r["tag"].rpartition("_")
    by.setdefault(tag, []).append(r)
print(run.name)
for tag, rs in by.items():
    first, last = rs[0], rs[-1]
    secs = (last["n"] - first["n"]) / 60
    gains = {k: round((last["watch"][k] - first["watch"][k]), 4) for k in first["watch"]}
    print(f"{tag:10s} {secs:6.1f} s  gained {gains}  endurance {first['endurance']:.2f}->{last['endurance']:.2f}  others at end: {last['others']}")
