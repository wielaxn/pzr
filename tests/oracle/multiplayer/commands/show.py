#!/usr/bin/env python3
"""Print the recorded command answers compactly (prefix of the server log removed): show.py [GOLDEN] [GROUP ...]."""
import json, re, sys
from pathlib import Path
G = Path(sys.argv[1]) if len(sys.argv) > 1 and sys.argv[1].endswith(".jsonl") else Path(__file__).resolve().parents[4] / ".local/golden/multiplayer/commands/golden.jsonl"
groups = [a for a in sys.argv[1:] if not a.endswith(".jsonl")]
PRE = re.compile(r"^(LOG|WARN|ERROR|DEBUG|TRACE)\s*:\s*\w+\s+f:\d+ st:[\d,]+> ")
def clean(ans):
    out = []
    for a in ans:
        if isinstance(a, str):
            if "command entered via" in a:
                continue
            out.append(PRE.sub("", a))
        else:
            out.append(a)
    return out
for ln in G.read_text().splitlines():
    r = json.loads(ln)
    if groups and r["group"] not in groups:
        continue
    print(f'{r["id"]:<22} {r["line"]!r:<50} -> {clean(r["answer"])!r}'[:900])
