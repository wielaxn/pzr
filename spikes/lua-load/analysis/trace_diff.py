#!/usr/bin/env python3
"""Diff two load traces from `lua-load-spike --trace` (roadmap step 2.6).

Usage: python3 -I trace_diff.py <trace_a> <trace_b> [--sites]
Trace lines: F file start, G engine-global read, I member read on a stub, C call on a stub with rendered
arguments, W Lua global write, P pairs() call (entries, string keys, digest of key order), D final global
contents (keys sorted), R per-file load outcome. Output is counts and file names only.
"""
import sys
from collections import Counter, defaultdict


def parse(path):
    segs = defaultdict(list)  # file -> effect lines
    order = []
    dump, res = {}, {}
    cur = None
    with open(path, errors="replace") as f:
        for line in f:
            line = line.rstrip("\n")
            k = line[:1]
            if k == "F":
                cur = line[2:]
                order.append(cur)
            elif k in "GICWP":
                segs[cur].append(line)
            elif k == "D":
                name, _, body = line[2:].partition(" ")
                dump[name] = body
            elif k == "R":
                parts = line[2:].split(" ", 2)
                res[parts[1]] = (parts[0], parts[2] if len(parts) > 2 else "")
    return order, segs, dump, res


def kind_of(line):
    k = line[0]
    if k == "C" and line[2:].startswith("Events.") and ".Add(" in line:
        return "events_add"
    return {"G": "global_read", "I": "member_read", "C": "engine_call", "W": "global_write", "P": "pairs"}[k]


def main():
    a_path, b_path = sys.argv[1], sys.argv[2]
    show_sites = "--sites" in sys.argv
    oa, sa, da, ra = parse(a_path)
    ob, sb, db, rb = parse(b_path)
    print(f"A {a_path.split('/')[-1]}: {len(oa)} files, {sum(len(v) for v in sa.values())} effect lines, {len(da)} globals")
    print(f"B {b_path.split('/')[-1]}: {len(ob)} files, {sum(len(v) for v in sb.values())} effect lines, {len(db)} globals")
    # pairs calls seen at load time
    pa = [l for v in sa.values() for l in v if l[0] == "P"]
    pb = [l for v in sb.values() for l in v if l[0] == "P"]
    print(f"pairs calls with >=2 entries at load: A {len(pa)}, B {len(pb)}; with >=2 string keys: A {sum(1 for l in pa if int(l.split()[2]) >= 2)}")
    same_files = diff_files = 0
    cat = Counter()  # classification of differing files
    effect_delta = Counter()  # kinds of lines that differ (multiset difference)
    order_only_kinds = Counter()
    pairs_diff_calls = 0
    sites = []
    for fn in oa:
        x, y = sa.get(fn, []), sb.get(fn, [])
        xe = [l for l in x if l[0] != "P"]
        ye = [l for l in y if l[0] != "P"]
        px = [l for l in x if l[0] == "P"]
        py = [l for l in y if l[0] == "P"]
        if len(px) == len(py):
            pairs_diff_calls += sum(1 for p, q in zip(px, py) if p != q)
        if xe == ye:
            same_files += 1
            continue
        diff_files += 1
        if Counter(xe) == Counter(ye):
            kinds = frozenset(kind_of(l) for l, m in zip(xe, ye) if l != m)
            cat["same effects, different order"] += 1
            for k in kinds:
                order_only_kinds[k] += 1
            sites.append((fn, "reorder:" + "+".join(sorted(kinds))))
        else:
            cat["effects added or removed"] += 1
            ca, cb = Counter(xe), Counter(ye)
            for l in (ca - cb) + (cb - ca) if False else list((ca - cb).elements()) + list((cb - ca).elements()):
                effect_delta[kind_of(l)] += 1
            sites.append((fn, "content"))
    print(f"files with identical effect sequence: {same_files}; differing: {diff_files}")
    for k, v in cat.items():
        print(f"  {k}: {v}")
    if order_only_kinds:
        print("  reorder-only files by kind of reordered effect (a file can count under several):", dict(order_only_kinds))
    if effect_delta:
        print("  lines present in only one trace, by kind:", dict(effect_delta))
    print(f"pairs calls whose key-order digest differs (segments with equal pairs-call counts): {pairs_diff_calls}")
    nd = [n for n in set(da) | set(db) if da.get(n) != db.get(n)]
    print(f"final globals: {len(set(da) | set(db))}; contents differ: {len(nd)}; present in one trace only: {len(set(da) ^ set(db))}")
    rd = [n for n in set(ra) | set(rb) if ra.get(n) != rb.get(n)]
    print(f"per-file load outcome differs: {len(rd)}")
    if show_sites:
        for fn, c in sites:
            print("site", fn, c)
        for n in sorted(nd):
            print("global", n)
        for n in sorted(rd):
            print("outcome", n, ra.get(n, ("-", ""))[0], rb.get(n, ("-", ""))[0])


if __name__ == "__main__":
    main()
