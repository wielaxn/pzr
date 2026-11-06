#!/usr/bin/env python3
"""Totals of a fuzz campaign (run_fuzz.sh): python3 fuzz_summary.py <run-dir>   (.local/spikes/luajit-patches/fuzz/<run>)"""
import collections, glob, os, re, sys

d = sys.argv[1]
tot = collections.Counter()
by_mode = collections.defaultdict(collections.Counter)
by_gc = collections.defaultdict(collections.Counter)
slices = 0
for line in open(os.path.join(d, "summary.txt")):
    m = re.search(r"mode='([^']*)' (?:gc=(\w+) )?rc=(\d+) FUZZ-SUMMARY seed=(\d+) cases=(\d+) failures=(\d+) ub_diffs=(\d+) model_ops=(\d+) parts: (.*)", line)
    if not m:
        tot["slices without summary"] += 1
        continue
    mode, gc, rc, seed, cases, fails, ub, ops, parts = m.groups()
    slices += 1
    vals = {"cases": int(cases), "failures": int(fails), "ub_diffs": int(ub), "model_ops": int(ops), "nonzero_rc": int(rc != "0")}
    for kv in parts.split():
        k, v = kv.split("=")
        vals[k] = int(v)
    for k, v in vals.items():
        tot[k] += v
        by_mode[mode or "on"][k] += v
        by_gc[gc or "normal"][k] += v
    tot["_seed_min"] = min(tot["_seed_min"] or 10**12, int(seed))
print(f"slices {slices}, crashes {len(glob.glob(os.path.join(d, 'crash-*')))}, failed cases {len([f for f in glob.glob(os.path.join(d, 'fail-*')) if 'ubdiff' not in f])}")
keys = ["cases", "prog", "model", "ctor", "conv", "parse", "units", "model_ops", "failures", "ub_diffs"]
print("total      ", {k: tot[k] for k in keys})
for mode, c in sorted(by_mode.items()):
    print(f"mode {mode or 'on':<12}", {k: c[k] for k in keys})
for gc, c in sorted(by_gc.items()):
    print(f"gc {gc:<12}", {k: c[k] for k in keys})
