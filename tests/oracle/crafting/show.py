#!/usr/bin/env python3
"""Print the lines of the newest golden run of a crafting probe: show.py RUNNAME"""
import glob, json, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
runs = sorted(glob.glob(str(ROOT / ".local/golden/sim" / sys.argv[1] / "2026*")))
for l in (Path(runs[-1]) / "out.jsonl").read_text().splitlines():
    d = json.loads(l)
    if "label" in d: print(f"{d['label']:34} {'ok ' if d['ok'] else 'ERR'} {d['v'][:1500]}")
    elif d.get("kind") not in ("start", "ready", "end", "summary"): print(json.dumps(d)[:1500])
