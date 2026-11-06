#!/usr/bin/env python3
"""Table for the Lua speed comparison: the stock server's interpreter against our Lua VM variants.

    python3 tests/oracle/lua_speed/summarize.py --server RUN_DIR [RUN_DIR ...] --ours ours.jsonl

RUN_DIR is a golden folder of the explore scenario that ran server_bench.lua. ours.jsonl holds the lines of
spikes/luajit-patches/analysis/pertick_compare.py (variants B patched 5.1, C stock LuaJIT, D stock LuaJIT JIT off,
E patched LuaJIT JIT on, F patched LuaJIT JIT off). Times are microseconds per tick. For the server a cell is the median
of the per-pass medians over the passes after the first two (the first two are warm-up of the Java side and are listed
separately); for ours it is the median over runs of the per-run mean, because the server side is timed in batches
(a batch mean includes the collector, so the comparable figure on our side is the mean, not the median tick).
"""
import argparse, json, statistics, sys
from pathlib import Path

SERVER_NAMES = {"micro_pure": "micro_pure", "micro_bridge_java": "micro_bridge"}
SKIP_PASSES = 2


def load_server(run_dir):
    out = {}
    for line in (Path(run_dir) / "snapshots.jsonl").read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") != "out":
            continue
        t = json.loads(d["text"])
        out.setdefault(t.get("workload", t.get("kind")), []).append(t)
    return out


def server_cells(run_dirs):
    res = {}
    for rd in run_dirs:
        data = load_server(rd)
        for name, lines in data.items():
            passes = [x for x in lines if x.get("kind") == "pass"]
            if not passes:
                continue
            late = [p["median_us"] for p in passes if p["pass"] > SKIP_PASSES]
            allp = [p["median_us"] for p in passes]
            alloc = [x for x in lines if x.get("kind") == "alloc"]
            r = res.setdefault(name, {"late": [], "all": [], "first": [], "alloc": [], "valid": True, "rounds": 0, "batch": 0})
            r["late"].append(statistics.median(late))
            r["all"].append(statistics.median(allp))
            r["first"].append(passes[0]["median_us"])
            r["valid"] &= all(p["valid"] for p in passes)
            r["rounds"] = len(passes) * passes[0]["rounds"]
            r["batch"] = passes[0]["batch_ticks"]
            if alloc:
                r["alloc"].append(alloc[0]["bytes_per_tick"])
    return res


def ours_cells(path):
    rows = [json.loads(l) for l in open(path) if l.strip()]
    rows = [r for r in rows if "mean_us" in r and not r.get("errors")]
    by = {}
    for r in rows:
        by.setdefault((r["workload"], r["variant_name"]), []).append(r)
    return by


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--server", nargs="+", required=True)
    ap.add_argument("--ours", required=True)
    a = ap.parse_args()
    srv = server_cells(a.server)
    ours = ours_cells(a.ours)
    print("| workload | server (Kahlua) us/tick | B patched 5.1 | C stock LuaJIT JIT on | E ours JIT on | F ours JIT off | server/E | server/F | server/B |")
    print("|---|---|---|---|---|---|---|---|---|")
    for sname, oname in SERVER_NAMES.items():
        s = srv.get(sname)
        if not s:
            continue
        sv = statistics.median(s["late"])
        cells, med = {}, {}
        for v in "BCEF":
            rs = ours.get((oname, v), [])
            if rs:
                m = statistics.median([r["mean_us"] for r in rs])
                med[v] = m
                cells[v] = f"{m:.2f} ({min(r['mean_us'] for r in rs):.2f}-{max(r['mean_us'] for r in rs):.2f})"
            else:
                cells[v] = "-"
        rat = lambda v: f"{sv / med[v]:.1f}x" if v in med else "-"
        print(f"| {oname} | {sv:.1f} ({min(s['late']):.1f}-{max(s['late']):.1f}) | {cells['B']} | {cells['C']} | {cells['E']} | {cells['F']} | {rat('E')} | {rat('F')} | {rat('B')} |")
    print()
    for sname, s in srv.items():
        print(f"server {sname}: runs {len(s['late'])}, passes x rounds per run {s['rounds']}, batch {s['batch']} ticks, "
              f"pass-1 median {[round(x, 1) for x in s['first']]}, all-pass median {[round(x, 1) for x in s['all']]}, "
              f"valid {s['valid']}, alloc bytes/tick {s['alloc']}")
    for (w, v), rs in sorted(ours.items()):
        al = statistics.median([r["alloc_bytes_per_tick"] for r in rs])
        print(f"ours {w} {v}: runs {len(rs)}, ticks {rs[0]['ticks']}, median-tick {statistics.median([r['median_us'] for r in rs]):.2f}, "
              f"mean {statistics.median([r['mean_us'] for r in rs]):.2f}, alloc bytes/tick {al:.0f}, lua_mem_kb {statistics.median([r['lua_mem_kb'] for r in rs]):.0f}, "
              f"load before {statistics.median([r['load_before'] for r in rs]):.1f}, game_running {any(r.get('game_running') for r in rs)}")


if __name__ == "__main__":
    main()
