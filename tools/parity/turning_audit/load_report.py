#!/usr/bin/env python3
"""Loaded against unloaded, one side at a time (the turning audit, owner symptom 2: encumbered A and D spam faster than an unencumbered walk).

    python3 tools/parity/turning_audit/load_report.py --logs DIR [DIR ...] [--label ours]

For each `ad_<gait>_rNN` script and its loaded copies `ld<L>_ad_<gait>_rNN` found in the logs: path length (sum of the update steps), net displacement, mean speed over the
updates with a direction key held, the highest single-update speed, the updates in turn nodes, and for the loaded ones the ratio to the unloaded run. Rows of the same gait are
averaged over the rates. Python 3.11+, standard library only."""
import argparse
import math
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "player_motion"))
import analyse  # noqa: E402
import logs  # noqa: E402


def metrics(path):
    settle = logs.read_lines(path)[0].get("settle", 60)
    header, rows, flags = analyse.load_side(path, settle)
    s = analyse.summarise(rows, flags)
    xs = [(r["x"], r["y"]) for r in rows]
    # the window the spam plays in: from the first update with a direction key to the last
    first = next((i for i, r in enumerate(rows) if r["keys"].strip("RPC")), 0)
    last = max((i for i, r in enumerate(rows) if r["keys"].strip("RPC")), default=0)
    seg = rows[first:last + 1]
    path_len = sum(r["speed"] for r in seg) / 60
    net = math.hypot(xs[last][0] - xs[first][0], xs[last][1] - xs[first][1])
    peak = max((r["speed"] for r in seg), default=0)
    return {"path": path_len, "net": net, "mean": path_len / max(1e-9, len(seg) / 60), "peak": peak, "hard_upd": s["hard_updates"], "hard_births": s["hard_births"], "updates": len(seg)}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--logs", nargs="+", required=True)
    ap.add_argument("--label", default="")
    args = ap.parse_args()
    found = analyse.find_stock(args.logs)      # the first clean run of each script (works for our logs, which have no repeats, as well)
    table = defaultdict(lambda: defaultdict(list))
    for name, f in found.items():
        if not name.startswith("ld") or "_ad_" not in name:
            continue
        level, base = name.split("_", 1)
        if base not in found:
            continue
        m_l, m_u = metrics(f), metrics(found[base])
        gait = base.split("_")[1]
        rate = int(base.split("_r")[-1][:2])
        for key in ("path", "net", "mean", "peak", "hard_upd", "hard_births"):
            table[(gait, level)][key].append((m_l[key], m_u[key]))
        table[(gait, level)]["rows"].append((rate, m_l, m_u))
    print(f"{args.label} loaded against unloaded, A and D spam (ad_<gait>_rNN), mean over the rates 2 4 6 8 10 12")
    print("gait   load | path loaded/unloaded (ratio) | net displacement l/u | mean speed l/u | peak speed l/u | turn-node updates l/u | births l/u")
    for (gait, level), t in sorted(table.items()):
        def pair(key):
            a = sum(x for x, _ in t[key]) / len(t[key])
            b = sum(y for _, y in t[key]) / len(t[key])
            return a, b
        p, pu = pair("path"); n, nu = pair("net"); m, mu = pair("mean"); k, ku = pair("peak"); h, hu = pair("hard_upd"); b, bu = pair("hard_births")
        print(f"{gait:7s}{level:5s}| {p:6.2f}/{pu:6.2f} ({p / max(pu, 1e-9):.2f}) | {n:5.2f}/{nu:5.2f} | {m:5.2f}/{mu:5.2f} | {k:5.2f}/{ku:5.2f} | {h:6.1f}/{hu:6.1f} | {b:5.1f}/{bu:5.1f}")
    print("per rate (path loaded/unloaded, net l/u):")
    for (gait, level), t in sorted(table.items()):
        print(f"  {gait} {level}: " + "  ".join(f"r{r}:{ml['path']:.1f}/{mu['path']:.1f} net {ml['net']:.1f}/{mu['net']:.1f}" for r, ml, mu in sorted(t["rows"], key=lambda x: x[0])))


if __name__ == "__main__":
    main()
