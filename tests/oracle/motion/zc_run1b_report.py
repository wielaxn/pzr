#!/usr/bin/env python3
"""Report of ZC-RUN-1b (tests/oracle/motion/zc_run1b.lua): the shove pressed K updates after the attack starts, by the zombie's side.

    python3 tests/oracle/motion/zc_run1b_report.py .local/motion/<run>/mod_output.jsonl [--json OUT]

Per trial the first attack of the zombie is read: did it reach the bite update (33 updates after its start), was the player in a shove at that update, did a wound land then.
"""
import argparse
import json
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import zc_run1_report as R  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("path")
    ap.add_argument("--json")
    a = ap.parse_args()
    rows, evs = R.load(a.path)
    cells = defaultdict(lambda: {"trials": 0, "first_attack_reached_bite": 0, "shoving_at_bite": 0, "bite_landed_shoving": 0, "bite_landed_not_shoving": 0, "not_shoving_at_bite": 0})
    for tag, rs in rows.items():
        if not tag.startswith("shoveK"):
            continue
        k, side = tag.split("_")[0], tag.split("_")[1]
        c = cells[(k, side)]
        c["trials"] += 1
        eps = R.episodes(rs)
        if not eps:
            continue
        first, last, start = eps[0]
        if last - first < R.BITE_OFFSET:
            continue
        by_n = {r["n"]: r for r in rs if r["z"]}
        at = by_n.get(first + R.BITE_OFFSET)
        if at is None:
            continue
        c["first_attack_reached_bite"] += 1
        wounds = [e["n"] for e in evs[tag] if e["ev"] == "wound"]
        landed = any(first + R.BITE_OFFSET - 1 <= w <= first + R.BITE_OFFSET + 2 for w in wounds)
        shoving = at["p"]["st"] == "SwipeStatePlayer"
        if shoving:
            c["shoving_at_bite"] += 1
            c["bite_landed_shoving"] += 1 if landed else 0
        else:
            c["not_shoving_at_bite"] += 1
            c["bite_landed_not_shoving"] += 1 if landed else 0
    out = {f"{k} {s}": v for (k, s), v in sorted(cells.items())}
    for k, v in out.items():
        print(k, v)
    tot = defaultdict(lambda: [0, 0])
    for (k, s), v in cells.items():
        tot[(s, "shoving")][0] += v["shoving_at_bite"]
        tot[(s, "shoving")][1] += v["bite_landed_shoving"]
        tot[(s, "not shoving")][0] += v["not_shoving_at_bite"]
        tot[(s, "not shoving")][1] += v["bite_landed_not_shoving"]
    print("\nall K together (side, state at the bite update): attacks, bites")
    for key, (n, b) in sorted(tot.items()):
        print(" ", key, n, b)
    if a.json:
        json.dump(out, open(a.json, "w"), indent=1)


if __name__ == "__main__":
    main()
