#!/usr/bin/env python3
"""Per-tick benchmark of step 2.7 on the patched LuaJIT (spike code, step 2.8).

Imports the step 2.7 driver (spikes/lua-load/analysis/pertick_driver.py, unchanged) and adds two variants:
  E  patched LuaJIT (all patches of spikes/luajit-patches), JIT on
  F  the same build, JIT off
next to the driver's own B (patched Lua 5.1.5), C (stock LuaJIT, JIT on) and D (stock LuaJIT, JIT off).
The E/F binary is the step 2.7 spike source built against the patched tree; build it first with
    spikes/luajit-patches/analysis/pertick_build.sh
Usage: same arguments as the driver, e.g.
    python3 -I pertick_compare.py run --out .local/spikes/luajit-patches/pertick.jsonl --reps 7 \
        --variants B,C,D,E,F --workloads events_tick,ui_inventory
    python3 -I pertick_compare.py summary .local/spikes/luajit-patches/pertick.jsonl
"""
import importlib.util, os, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
spec = importlib.util.spec_from_file_location("driver", os.path.join(ROOT, "spikes/lua-load/analysis/pertick_driver.py"))
driver = importlib.util.module_from_spec(spec)
spec.loader.exec_module(driver)
E_BIN = os.path.join(ROOT, ".local/ljp-pertick/target-E/release/lua-load-spike")
driver.VARIANTS["E"] = (E_BIN, ["--setup", "game"], {})
driver.VARIANTS["F"] = (E_BIN, ["--setup", "game"], {"PZR_JIT": "off"})


def summary(path):
    """Medians per workload and variant, and the ratios that matter for step 2.8."""
    import json, statistics
    rows = [json.loads(l) for l in open(path) if l.strip()]
    rows = [r for r in rows if "median_us" in r]
    by = {}
    for r in rows:
        by.setdefault((r["workload"], r["variant_name"]), []).append(r["median_us"])
    workloads = sorted({k[0] for k in by})
    variants = [v for v in "BCDEF" if any(k[1] == v for k in by)]
    names = {"B": "B patched 5.1", "C": "C LuaJIT stock JIT", "D": "D LuaJIT stock JIT off",
             "E": "E LuaJIT patched JIT", "F": "F LuaJIT patched JIT off"}
    med = lambda w, v: statistics.median(by[(w, v)]) if by.get((w, v)) else None
    print("| workload | " + " | ".join(names[v] for v in variants) + " | E/F | E/C | E/B | F/D |")
    print("|---|" + "---|" * (len(variants) + 4))
    for w in workloads:
        cells = []
        for v in variants:
            xs = by.get((w, v), [])
            cells.append(f"{driver.fmt(statistics.median(xs))} ({driver.fmt(min(xs))}-{driver.fmt(max(xs))})" if xs else "-")
        def ratio(a, b):
            x, y = med(w, a), med(w, b)
            return f"{x / y:.2f}" if x and y else "-"
        print(f"| {w} | " + " | ".join(cells) + f" | {ratio('E', 'F')} | {ratio('E', 'C')} | {ratio('E', 'B')} | {ratio('F', 'D')} |")
    loads = [r["load_before"] for r in rows]
    n = min(len(v) for v in by.values())
    print(f"\nmicroseconds per tick, median of per-run medians (min-max), {n}+ runs each; "
          f"load average before runs: min {min(loads):.1f} median {statistics.median(loads):.1f} max {max(loads):.1f}")


if __name__ == "__main__":
    import argparse
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--out", required=True)
    r.add_argument("--reps", type=int, default=7)
    r.add_argument("--workloads", required=True)
    r.add_argument("--variants", default="B,C,D,E,F")
    r.add_argument("--ticks", type=int, default=2000)
    r.add_argument("--warmup", type=int, default=500)
    r.add_argument("--extra", default="")
    r.add_argument("--tag", default="")
    r.add_argument("--max-wait", type=int, default=600)
    r.add_argument("--timeout", type=int, default=600)
    s = sub.add_parser("summary")
    s.add_argument("file")
    a = ap.parse_args()
    if a.cmd == "run":
        driver.cmd_run(a)
    else:
        summary(a.file)
