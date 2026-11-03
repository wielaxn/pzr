#!/usr/bin/env python3
"""Compare a candidate's benchmark results with a baseline's and apply the benchmark gate rule.

    python3 tools/bench/compare.py --baseline .local/bench/idle_empty --candidate path/to/our/results [--scenario S]
                                   [--condition quiet|loaded] [--include-unclean] [--json]

Both sides are result files (or folders of them) in the pzr-bench-result/1 schema (tools/bench/README.md), the
stock server's from bench.py and the candidate's from our engine. Quiet and loaded runs are never mixed: each
(scenario, condition) pair is compared on its own. Exit status: 0 gate passed, 1 gate failed, 2 nothing comparable.
Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import benchlib as bl  # noqa: E402

# The gate rule (docs/performance/approach.md, "Benchmark gate"; constants proposed by the harness author, owner may change):
NOISE_BAND = 0.10     # a ratio within 1 +/- this is lost in noise, as the approach document says of quiet runs
MIN_RUNS = 5          # fewer runs per side than this: the verdict is only advisory
TAIL_FROM_POOLED = ("tick_ms.p999", "tick_ms.max", "tick_interval_ms.p999", "tick_interval_ms.max")
TICK_RATE_TOLERANCE = 0.05  # candidate and baseline must tick at the same rate for per-tick costs to be comparable

# Lower is better for every metric. The first list that both sides can supply is used for the tick cost.
TICK_COST_SETS = [
    ("exact per-tick cost", ["tick_ms.p50", "tick_ms.p95", "tick_ms.p99", "tick_ms.p999"]),
    ("1 s window cost", ["tick_cost_1s_ms.p50", "tick_cost_1s_ms.p95", "tick_cost_1s_ms.max"]),
]
ALWAYS = ["game_thread_ms_per_tick", "cpu_ms_per_tick", "rss_mb_peak", "tick_interval_ms.p99", "tick_interval_ms.p999"]
LABELS = dict(bl.METRIC_PATHS)


def side_value(runs, path):
    """Representative value of a metric over a side's runs: the median over runs of the per-run figure, except the
    far tail, which is read from the series pooled over all runs (one run holds too few ticks for a p99.9)."""
    if path in TAIL_FROM_POOLED:
        kind, stat = path.split(".")
        name = {"tick_ms": "work_ms", "tick_interval_ms": "interval_ms"}[kind]
        pooled = bl.pooled_series(runs, name)
        if not pooled:
            return None, None, None
        s = bl.summarize(pooled)
        return s["p999" if stat == "p999" else "max"], s["p999" if stat == "p999" else "max"], s["p999" if stat == "p999" else "max"]
    per_run = [v for v in (bl.metric_value(r, path) for r in runs) if v is not None]
    if not per_run:
        return None, None, None
    return bl.percentile(per_run, 50), min(per_run), max(per_run)


def verdict(ratio):
    if ratio < 1 - NOISE_BAND:
        return "faster"
    if ratio > 1 + NOISE_BAND:
        return "slower"
    return "within noise"


def metric_rows(base_runs, cand_runs):
    """[(path, base median, cand median, ratio, verdict, ranges overlap)] for the metrics both sides have."""
    paths = []
    for _name, group in TICK_COST_SETS:
        if all(side_value(base_runs, p)[0] is not None and side_value(cand_runs, p)[0] is not None for p in group):
            paths += group
            break
    paths += [p for p in ALWAYS if side_value(base_runs, p)[0] is not None and side_value(cand_runs, p)[0] is not None]
    rows = []
    for p in paths:
        b, bmin, bmax = side_value(base_runs, p)
        c, cmin, cmax = side_value(cand_runs, p)
        ratio = c / b if b else float("inf") if c else 1.0
        rows.append({"metric": p, "label": LABELS.get(p, p), "baseline": b, "candidate": c, "ratio": ratio,
                     "verdict": verdict(ratio), "baseline_range": [bmin, bmax], "candidate_range": [cmin, cmax],
                     "ranges_overlap": not (cmax < bmin or cmin > bmax)})
    return rows


def warnings_for(base_runs, cand_runs):
    out = []
    for name, runs in (("baseline", base_runs), ("candidate", cand_runs)):
        if len(runs) < MIN_RUNS:
            out.append(f"{name} has {len(runs)} runs, fewer than {MIN_RUNS}: verdict is advisory")
        if len({r["scenario_sha256"] for r in runs}) > 1:
            out.append(f"{name} runs used different versions of the scenario file")
    if base_runs[0]["scenario_sha256"] != cand_runs[0]["scenario_sha256"]:
        out.append("scenario file differs between baseline and candidate: the runs are not the same scenario")
    be, ce = base_runs[0]["environment"], cand_runs[0]["environment"]
    for key in ("host", "cpu_model", "logical_cpus", "pinned_cpus"):
        if be.get(key) != ce.get(key):
            out.append(f"{key} differs: baseline {be.get(key)!r}, candidate {ce.get(key)!r} (comparison needs the same machine)")
    rb = bl.percentile([r["ticks"]["per_second"] for r in base_runs if r["ticks"].get("per_second")], 50)
    rc = bl.percentile([r["ticks"]["per_second"] for r in cand_runs if r["ticks"].get("per_second")], 50)
    if rb and rc and abs(rc - rb) > TICK_RATE_TOLERANCE * rb:
        out.append(f"tick rate differs: baseline {rb:.2f}/s, candidate {rc:.2f}/s: per-tick costs are not comparable")
    return out


def compare_pair(scenario, condition, base_runs, cand_runs):
    rows = metric_rows(base_runs, cand_runs)
    warns = warnings_for(base_runs, cand_runs)
    slower = [r for r in rows if r["verdict"] == "slower"]
    if not rows:
        status = "no common metric"
    elif slower:
        status = "FAIL"
    elif warns:
        status = "PASS (with warnings)"
    else:
        status = "PASS"
    return {"scenario": scenario, "condition": condition, "baseline_runs": len(base_runs),
            "candidate_runs": len(cand_runs), "rows": rows, "warnings": warns, "status": status,
            "baseline_impl": base_runs[0]["implementation"]["name"], "candidate_impl": cand_runs[0]["implementation"]["name"]}


def print_pair(res):
    print(f"\n== {res['scenario']} / {res['condition']}: {res['candidate_impl']} ({res['candidate_runs']} runs) against "
          f"{res['baseline_impl']} ({res['baseline_runs']} runs)   {res['status']}")
    print(f"   {'metric':36} {'baseline':>10} {'candidate':>10} {'ratio':>7}  verdict")
    for r in res["rows"]:
        note = "" if r["ranges_overlap"] or r["verdict"] == "within noise" else "  (run ranges do not overlap)"
        print(f"   {r['label']:36} {r['baseline']:10.3f} {r['candidate']:10.3f} {r['ratio']:7.2f}  {r['verdict']}{note}")
    for w in res["warnings"]:
        print(f"   warning: {w}")


GATE_TEXT = f"""Gate rule: each (scenario, condition) is compared on its own; per metric the ratio is candidate / baseline
(lower is better, medians over runs, far tails from pooled ticks); a ratio within 1 +/- {NOISE_BAND:.0%} is lost in noise; the
gate fails if any metric is slower than that band, and passes otherwise (a pass needs at least {MIN_RUNS} clean runs per side
to be more than advisory). The loaded condition is the realistic gate, the quiet one catches regressions."""


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--baseline", nargs="+", required=True, help="result files or folders of the baseline (stock server)")
    ap.add_argument("--candidate", nargs="+", required=True, help="result files or folders of the candidate (our engine)")
    ap.add_argument("--scenario", action="append", default=[], help="only these scenarios")
    ap.add_argument("--condition", choices=("quiet", "loaded"), help="only this condition")
    ap.add_argument("--include-unclean", action="store_true", help="also use valid runs whose condition label is not clean")
    ap.add_argument("--json", action="store_true", help="print the comparison as JSON")
    args = ap.parse_args()

    base = bl.group_results(bl.load_results(args.baseline), args.include_unclean)
    cand = bl.group_results(bl.load_results(args.candidate), args.include_unclean)
    keys = sorted(k for k in base if k in cand and (not args.scenario or k[0] in args.scenario)
                  and (not args.condition or k[1] == args.condition))
    if not keys:
        print("nothing to compare: no (scenario, condition) with valid, clean runs on both sides", file=sys.stderr)
        print(f"  baseline has {sorted(base)}", file=sys.stderr)
        print(f"  candidate has {sorted(cand)}", file=sys.stderr)
        return 2
    results = [compare_pair(s, c, base[(s, c)], cand[(s, c)]) for s, c in keys]
    if args.json:
        print(json.dumps(results, indent=2))
    else:
        print(GATE_TEXT)
        for res in results:
            print_pair(res)
    return 1 if any(r["status"] == "FAIL" for r in results) else 0


if __name__ == "__main__":
    sys.exit(main())
