#!/usr/bin/env python3
"""Compares a server erosion dump (dump_region.py) with a client survey scene of the screenshot oracle, square by square.

    python3 tests/oracle/erosion/compare_client.py DUMP_NAME CLIENT_RUN SCENE

The client survey lists every square within 28 tiles with its object sprite names; the server dump lists the sprite names
after the game's per-square erosion call on a freshly loaded chunk. Prints how many squares have equal lists and what the
others differ in (by sprite family). Spec writer research tool.
"""
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def family(name):
    return re.sub(r"_\d+$", "", name)


def server_lists(name):
    out = {}
    for line in open(ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
        d = json.loads(line)
        if d["kind"] != "chunk":
            continue
        for s in d["sq"]:
            out[(s[0], s[1])] = [o.split("~")[0] for o in s[-1].split("|")] if s[-1] else []
    return out


def client_lists(run, scene):
    d = json.loads((ROOT / ".local/golden/screens" / run / f"{scene}.json").read_text())
    out = {}
    for s in d["visibility"]["squares"]:
        if s[3] & 1 and s[2] == 0:
            out[(s[0], s[1])] = [o.split(":")[0] for o in s[7].split("|")] if s[7] else []
    return out


def main(argv):
    name, run, scene = argv
    a, b = server_lists(name), client_lists(run, scene)
    keys = sorted(set(a) & set(b))
    same = [k for k in keys if a[k] == b[k]]
    print(f"squares in both {len(keys)}; equal lists {len(same)}; server only {len(set(a) - set(b))}; client only {len(set(b) - set(a))}")
    diff = collections.Counter()
    for k in keys:
        if a[k] != b[k]:
            if len(a[k]) != len(b[k]):
                diff[("length", len(a[k]), len(b[k]))] += 1
            for x, y in zip(a[k], b[k]):
                if x != y:
                    diff[(family(x), family(y))] += 1
    for k, v in diff.most_common(15):
        print(f"  {v:4d} {k}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
