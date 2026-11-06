#!/usr/bin/env python3
"""Print the rows of the newest golden run of a clothing probe: show.py RUN [kind] [maxlen]"""
import json, sys, glob
from pathlib import Path
run = sys.argv[1]
dirs = sorted(glob.glob(str(Path(__file__).resolve().parents[3] / ".local/golden/sim" / run / "2026*")))
n = int(sys.argv[3]) if len(sys.argv) > 3 else 400
for l in open(dirs[-1] + "/out.jsonl"):
    d = json.loads(l)
    if d.get("kind") in ("start", "ready", "end", "lib"):
        continue
    if len(sys.argv) > 2 and sys.argv[2] != "-" and d.get("kind") != sys.argv[2]:
        continue
    print(str(d)[:n])
