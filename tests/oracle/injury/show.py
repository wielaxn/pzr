#!/usr/bin/env python3
"""Prints the emitted rows of the newest run (valid or discarded) of an injury probe run: show.py inj_i1 [kind ...]"""
import json, sys, glob
from pathlib import Path
root = Path(__file__).resolve().parents[3] / ".local" / "golden" / "sim"
dirs = sorted(glob.glob(str(root / sys.argv[1] / "2026*")) + glob.glob(str(root / sys.argv[1] / "discarded" / "2026*")), key=lambda p: Path(p).name)
kinds = set(sys.argv[2:])
for line in open(dirs[-1] + "/out.jsonl"):
    r = json.loads(line)
    if r.get("format") == "pzr-sim-result/1" or r.get("kind") in ("start", "ready", "summary", "end") and not kinds:
        pass
    if kinds and r.get("kind") not in kinds:
        continue
    print(json.dumps(r, separators=(",", ":")))
