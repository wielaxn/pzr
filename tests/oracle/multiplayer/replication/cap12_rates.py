#!/usr/bin/env python3
"""Per-type packet rates of the stock client capture (cap12), from second 60 on: the numbers of replication.md R2.20 to R2.27.

    python3 tests/oracle/multiplayer/replication/cap12_rates.py [capture dir]

Prints direction, type, count, per second, median/min/max gap and mean body size; then the gaps between consecutive player updates
by the standing/moving flag of the later packet. Standard library only; needs tools/protocol (session.py).
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import session as S  # noqa: E402


def main():
    cap = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / ".local/captures/cap12"
    _, evs = S.decode_capture(S.read_capture(cap))
    games = [e for e in evs if getattr(e, "type_id", None) is not None]
    end = max(e.t for e in games)
    by = {}
    for e in games:
        by.setdefault((e.dir, e.type_id), []).append(e)
    for (d, t), es in sorted(by.items()):
        es = [e for e in es if e.t >= 60]
        if len(es) < 4:
            continue
        gaps = sorted(b.t - a.t for a, b in zip(es, es[1:]))
        print(d, t, "n", len(es), "per_s", round(len(es) / (end - 60), 3), "median", round(gaps[len(gaps) // 2], 3), "min", round(gaps[0], 3),
              "max", round(gaps[-1], 3), "mean_body", round(sum(len(e.body) for e in es) / len(es)))
    pu = [e for e in by.get(("c2s", 13), []) if e.t >= 30]
    res = {}
    for a, b in zip(pu, pu[1:]):
        key = (hex(int.from_bytes(a.body[28:30], "big")), hex(int.from_bytes(b.body[28:30], "big")))
        res.setdefault(key, []).append(b.t - a.t)
    for k, v in sorted(res.items()):
        v.sort()
        print("player update gap", k, len(v), "median", round(v[len(v) // 2], 3), "min", round(v[0], 3), "max", round(v[-1], 3))


if __name__ == "__main__":
    main()
