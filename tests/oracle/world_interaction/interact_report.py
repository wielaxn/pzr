#!/usr/bin/env python3
"""The interact-key trials (tests/oracle/world_interaction/interact_client.lua): one line per trial.

    python3 tests/oracle/world_interaction/interact_report.py RUN_DIR [TAG_PREFIX]

For each trial tag: the held updates, the object state before and 3 updates after the release and 150 updates later, the timed actions queued after the release, the number of
`OnContextKey` events, and the player's state names as they changed (state, first update of the press in which it was seen), so the update at which a climb or a window state began can
be read. RUN_DIR holds mod_output.jsonl. Standard library only.
"""
import json
import sys
from pathlib import Path


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    prefix = argv[2] if len(argv) > 2 else ""
    trials, rows, order = {}, {}, []
    for line in open(Path(argv[1]) / "mod_output.jsonl"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        ev, tag = d.get("ev"), d.get("tag")
        if ev == "trial_start":
            trials[tag] = {"start": d}
            order.append(tag)
        elif ev in ("trial_after_release", "trial_end") and tag in trials:
            trials[tag][ev] = d
        elif d.get("kind") == "row" and tag in trials:
            rows.setdefault(tag, []).append(d)
    for tag in order:
        if not tag.startswith(prefix):
            continue
        t = trials[tag]
        s, a, e = t["start"], t.get("trial_after_release", {}), t.get("trial_end", {})
        seq, last, first_n = [], None, None
        for r in rows.get(tag, []):
            first_n = r["n"] if first_n is None else first_n
            st = r["p"].get("st")
            if st != last:
                seq.append(f"{st}@{r['n'] - first_n}")
                last = st
        print(f"{tag}: held {s.get('updates')} shift={s.get('shift')} dir={s.get('dir')} at ({s.get('x'):.2f},{s.get('y'):.2f})")
        print(f"   before {s.get('before')}")
        print(f"   +3     {a.get('obj')} queue={a.get('queue')} ctxEvents={a.get('ctxEvents')} state={a.get('state')}")
        print(f"   +150   {e.get('after')} queue={e.get('queue')} ctxEvents={e.get('ctxEvents')} end=({e.get('x', 0):.2f},{e.get('y', 0):.2f},{e.get('z', 0)}) state={e.get('state')}")
        print(f"   states {' '.join(seq)}")
        if e.get("changes") is not None:
            print(f"   changes (update counted from the key-down request; released at {e.get('released_at')}): " + "; ".join(
                f"{c['at']}:" + (f" obj {c['obj']}" if c.get('obj') else "") + (f" state {c['state']}" if c.get('state') else "") for c in e["changes"]))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
