#!/usr/bin/env python3
"""Summarise bench_raw.tsv from bench.sh: median over rounds of the in-process medians (ms), per case and variant,
plus ratios. Columns of the raw file: round, 'bench', variant, mode, case, median, min, max."""
import statistics, sys
from collections import defaultdict
rows = defaultdict(list)
for line in open(sys.argv[1]):
    f = line.rstrip("\n").split("\t")
    if len(f) < 8 or f[1] != "bench":
        continue
    rows[(f[4], f[2] + "/" + f[3])].append(float(f[5]))
cases = list(dict.fromkeys(k[0] for k in rows))
cols = ["stock/jit", "all/jit", "all/interp", "stock/interp", "p1/jit", "puc/puc"]
names = {"stock/jit": "LuaJIT stock, JIT", "all/jit": "LuaJIT patched, JIT", "all/interp": "LuaJIT patched, JIT off",
         "stock/interp": "LuaJIT stock, JIT off", "p1/jit": "LuaJIT order patch only, JIT", "puc/puc": "Lua 5.1 patched (2.6)"}
print("| case | " + " | ".join(names[c] for c in cols) + " | patched JIT / patched JIT off | patched JIT / stock JIT |")
print("|---|" + "---|" * (len(cols) + 2))
for case in cases:
    med = {c: statistics.median(rows[(case, c)]) for c in cols if rows.get((case, c))}
    cells = [("%.1f" % med[c]) if c in med else "-" for c in cols]
    r1 = med["all/jit"] / med["all/interp"] if "all/jit" in med and "all/interp" in med else float("nan")
    r2 = med["all/jit"] / med["stock/jit"] if "all/jit" in med and "stock/jit" in med else float("nan")
    print(f"| {case} | " + " | ".join(cells) + f" | {r1:.2f} | {r2:.2f} |")
n = min(len(v) for v in rows.values())
print(f"\n(ms; median of {n} rounds of in-process medians)")
