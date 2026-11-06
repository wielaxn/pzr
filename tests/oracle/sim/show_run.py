#!/usr/bin/env python3
"""Prints the result lines of the newest valid golden run of a sim run name: show_run.py tun_live"""
import json, sys, glob
from pathlib import Path
root = Path(__file__).resolve().parents[3] / ".local" / "golden" / "sim"
run = sorted(glob.glob(str(root / sys.argv[1] / "2026*")))[-1]
for line in open(run + "/out.jsonl"):
    r = json.loads(line)
    if r.get("format") == "pzr-sim-result/1":
        print(r["id"], r["ok"], r["reads"], r.get("error") or "")
