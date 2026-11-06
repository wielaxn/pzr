#!/usr/bin/env python3
"""show.py RUN [kind ...]  prints the lines of the newest run (valid or discarded) of .local/golden/sim/RUN, optionally only the given kinds."""
import glob, json, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
def rows(run):
    dirs = sorted(glob.glob(str(ROOT / ".local/golden/sim" / run / "2026*")) + glob.glob(str(ROOT / ".local/golden/sim" / run / "discarded/2026*")), key=lambda p: Path(p).name)
    return [json.loads(l) for l in (Path(dirs[-1]) / "out.jsonl").read_text().splitlines()] if dirs else []
if __name__ == "__main__":
    kinds = set(sys.argv[2:])
    for d in rows(sys.argv[1]):
        if not kinds or d.get("kind") in kinds or d.get("kind") == "error":
            print(json.dumps(d)[:1500])
