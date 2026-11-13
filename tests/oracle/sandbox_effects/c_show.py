#!/usr/bin/env python3
"""Print the rows of a c_ run by kind (summary of the oracle numbers behind spec/sim/sandbox-effects.md, part C).
usage: c_show.py RUN_ID [kind-prefix ...]   (run folder .local/golden/sim/RUN_ID/<latest>/out.jsonl)"""
import glob, json, sys
from pathlib import Path

root = Path(__file__).resolve().parents[3] / ".local" / "golden" / "sim" / sys.argv[1]
dirs = sorted(glob.glob(str(root / "2*"))) or sorted(glob.glob(str(root / "discarded" / "*")))
rows = [json.loads(l) for l in open(dirs[-1] + "/out.jsonl")]
want = sys.argv[2:]
for r in rows:
    k = r.get("kind") or r.get("tag") or ""
    if want and not any(str(k).startswith(w) for w in want):
        continue
    print(json.dumps({a: b for a, b in r.items() if a not in ("kind",)}, separators=(",", ":"))[:900], "<-", k)
