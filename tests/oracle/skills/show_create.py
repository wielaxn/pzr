#!/usr/bin/env python3
"""Prints the creation sweep: the bot's character after creation with the chosen traits (probe s2)."""
import glob, json, re, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
for d in sorted(glob.glob(str(ROOT / ".local/golden/sim/skills_cr_*"))):
    runs = sorted(glob.glob(d + "/2026*"))
    if not runs: continue
    for line in open(runs[-1] + "/out.jsonl"):
        x = json.loads(line)
        if x.get("kind") == "bot":
            nz = [k for k in x["perks"].split() if not k.endswith("=0/0")]
            print(Path(d).name[10:].ljust(16), x["traits"].ljust(50), x["boost"].ljust(24), "w", x["weight"], nz)
