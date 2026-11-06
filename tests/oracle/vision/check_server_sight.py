#!/usr/bin/env python3
"""Server against client could-see flags (spec/sim/vision.md S2, S3).

    python3 tests/oracle/vision/check_server_sight.py RUN [--show]

A scene with `"server_sight": true` makes the client ask the server (the scratch dedicated server the client is connected to) for its own flags of the
29 by 29 box, in the same phase as the client's `vis` listing. Rows `server_sight` of `mod_output.jsonl`: "x,y,flags" entries (1 exists, 2 can see, 4 could see).
Prints per scene how many squares the server flags could-see against the client's flags (4 or 2 set).
"""
import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import model  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--show", action="store_true")
    args = ap.parse_args()
    vis, srv = {}, {}
    for line in open(model.GOLDEN / args.run / "mod_output.jsonl"):
        d = json.loads(line)
        if d.get("kind") == "vis":
            vis[(d["scene"], d["phase"])] = d
        elif d.get("kind") == "server_sight":
            srv[(d["scene"], d["phase"])] = d
    tot = [0, 0, 0, 0, 0]
    print(f"{'scene':<18}{'squares':>8}{'client could':>13}{'server could':>13}{'both':>6}{'client only':>12}{'server only':>12}{'server can':>11}{'client can':>11}")
    for key, d in sorted(vis.items()):
        if key not in srv:
            continue
        server = {}
        for entry in srv[key]["rows"].split(";"):
            x, y, f = (int(v) for v in entry.split(","))
            server[(x, y)] = f
        client = {(s[0], s[1]): s[3] for s in d["squares"] if s[2] == 0}
        cs = {k for k, f in client.items() if f & 6}
        ss = {k for k, f in server.items() if f & 4}
        both, only_c, only_s = len(cs & ss), cs - ss, ss - cs
        can_s = sum(1 for f in server.values() if f & 2)
        can_c = sum(1 for f in client.values() if f & 2)
        print(f"{key[0]:<18}{len(client):>8}{len(cs):>13}{len(ss):>13}{both:>6}{len(only_c):>12}{len(only_s):>12}{can_s:>11}{can_c:>11}")
        for i, v in enumerate((len(client), len(cs), len(ss), both, len(only_c))):
            tot[i] += v
        tot[4] = tot[4]
        if args.show:
            print("   client only", sorted(only_c)[:20], "server only", sorted(only_s)[:20])


if __name__ == "__main__":
    main()
