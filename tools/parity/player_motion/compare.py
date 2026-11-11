#!/usr/bin/env python3
"""Compares our player-motion logs with the stock's golden logs, scenario by scenario, metric by metric.

    python3 tools/parity/player_motion/compare.py --golden .local/golden/player_motion/<set> --ours .local/engine/new/player_motion
        [--scenarios reversal,turn_run_d_a] [--strict] [--json OUT] [--noise-from DIR ...]

The stock's runs of a scenario in the golden folder (name.jsonl, name@2.jsonl, ...; and the same scenario in the --noise-from folders) are
the reference: their mean is the stock value and their spread the stock's run-to-run noise. A metric passes when ours differs from the
stock value by at most max(its floor, NOISE_FACTOR x the noise). The floors are the metrics' resolution (metrics/player_move.py FLOORS). They
are never raised to make a run pass; a metric the stock cannot repeat in a scenario shows its noise in the table.
Exit status: 0 all scenarios pass (or without --strict, whatever the table says), 1 a metric failed with --strict, 3 no golden.
Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import logs                        # noqa: E402
import scripts as sc               # noqa: E402
from metrics import REGISTRY       # noqa: E402

NOISE_FACTOR = 2.0       # the tolerance is this many times the stock's own spread between identical runs
# Action states of the stock that are not locomotion: the player met something (a fence it climbs where ours is stopped by the wall, a
# window, a bump). The rows of a scenario that has one are not comparable from that update on.
OBSTACLE_STATES = ("climb", "collide", "bumped", "falldown", "smash", "openwindow", "closewindow")


def stock_runs(folders, name):
    """[(path)] of the stock's runs of a scenario in the folders: name.jsonl, name@2.jsonl, ..."""
    out = []
    for folder in folders:
        folder = Path(folder)
        out += sorted(p for p in folder.glob(f"{name}.jsonl")) + sorted(folder.glob(f"{name}@*.jsonl"))
    return out


def mean(values):
    values = [v for v in values if v is not None]
    return sum(values) / len(values) if values else None


def spread(values):
    values = [v for v in values if v is not None]
    return max(values) - min(values) if len(values) > 1 else 0.0


def reference_series(runs):
    """The per-update mean of the stock's runs (positions, speed, body, tracks) as records, and the per-update noise of positions."""
    n = min(len(r) for r in runs)
    ref = []
    for i in range(n):
        rows = [r[i] for r in runs]
        base = dict(rows[0])
        base["x"] = mean([r["x"] for r in rows])
        base["y"] = mean([r["y"] for r in rows])
        base["speed"] = mean([r["speed"] for r in rows])
        if all(r["body"] is not None for r in rows):
            base["body"] = mean([r["body"] for r in rows])
        clips = set().union(*(r["tracks"] for r in rows))
        base["tracks"] = {c: mean([r["tracks"].get(c, 0.0) for r in rows]) for c in clips}
        ref.append(base)
    return ref


def first_obstacle(records):
    """(update, state) of the first update the stock was in an action state that is not locomotion, or None."""
    for record in records:
        state = record.get("state") or ""
        if state.startswith(OBSTACLE_STATES):
            return record["su"], state
    return None


def run_scenario(name, golden_folders, ours_path, script_lines, module):
    stock_paths = stock_runs(golden_folders, name)
    if not stock_paths:
        return None
    stock_paths = [p for p in stock_paths if logs.is_clean(p)]
    if not stock_paths:
        return {"scenario": name, "stock_runs": 0, "ours_updates": 0, "rows": [], "note": "every stock run of this scenario had frame-time hitches"}
    stock = [logs.load(p)[1] for p in stock_paths]
    ours = logs.load(ours_path, script_lines[0]["settle"])[1]
    ref = reference_series(stock)
    # noise: every pair of stock runs measured like ours is against the reference
    pair_values = [module.pair_metrics(run, stock[0]) for run in stock[1:]] if len(stock) > 1 else []
    own_values = [{**module.measure(run, script_lines), **module.sequence_metrics(run, stock[0])} for run in stock]
    stock_value = {}
    noise = {}
    names = set(module.FLOORS)
    for metric in names:
        values = [v.get(metric) for v in own_values]
        if any(v is not None for v in values):
            stock_value[metric] = mean(values)
            noise[metric] = spread(values)
    for metric in ("pos_err_max", "pos_err_rms", "speed_err_rms", "speed_err_max", "body_err_max", "body_err_rms", "track_err_rms", "track_err_max", "root_err_rms", "root_err_max", "start_offset"):
        # noise of the error metrics: the error of one stock run against another (0 when the stock was run once)
        values = [v.get(metric) for v in pair_values]
        noise[metric] = max((v for v in values if v is not None), default=0.0)
        stock_value[metric] = 0.0
    mine = {**module.pair_metrics(ours, ref), **module.measure(ours, script_lines), **module.sequence_metrics(ours, ref)}
    rows = []
    for metric in sorted(set(mine) | set(stock_value)):
        o, s = mine.get(metric), stock_value.get(metric)
        if o is None and s is None:
            continue
        tol = max(module.FLOORS.get(metric, 0.0), NOISE_FACTOR * noise.get(metric, 0.0))
        diff = None if o is None or s is None else abs(o - s)
        rows.append({"scenario": name, "metric": metric, "stock": s, "ours": o, "diff": diff, "noise": noise.get(metric, 0.0), "tol": tol,
                     "pass": diff is not None and diff <= tol})
    obstacle = first_obstacle(stock[0])
    return {"scenario": name, "stock_runs": len(stock), "ours_updates": len(ours), "rows": rows,
            "obstacle": None if obstacle is None else {"update": obstacle[0], "state": obstacle[1]}}


def fmt(v):
    return "-" if v is None else f"{v:.4f}"


def print_table(results, only_fail=False):
    print(f"{'scenario':26} {'metric':20} {'stock':>9} {'ours':>9} {'diff':>9} {'noise':>8} {'tol':>8}  ")
    for res in results:
        for r in res["rows"]:
            if only_fail and r["pass"]:
                continue
            print(f"{r['scenario']:26} {r['metric']:20} {fmt(r['stock']):>9} {fmt(r['ours']):>9} {fmt(r['diff']):>9} {fmt(r['noise']):>8} {fmt(r['tol']):>8}  {'ok' if r['pass'] else 'FAIL'}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden", required=True, type=Path)
    ap.add_argument("--noise-from", action="append", default=[], type=Path, help="more folders with stock runs of the same scenarios")
    ap.add_argument("--ours", required=True, type=Path)
    ap.add_argument("--scenarios", default="all")
    ap.add_argument("--strict", action="store_true")
    ap.add_argument("--only-fail", action="store_true")
    ap.add_argument("--json", type=Path)
    args = ap.parse_args()
    if not args.golden.exists():
        print(f"no golden folder {args.golden}: capture the stock first (tools/oracle/player_motion_stock.py)", file=sys.stderr)
        return 3
    module = REGISTRY["player"]
    catalog = sc.catalog()
    results, missing_ours, skipped = [], [], []
    for name in sc.select(args.scenarios):
        ours = args.ours / f"{name}.jsonl"
        if not ours.exists():
            missing_ours.append(name)
            continue
        res = run_scenario(name, [args.golden, *args.noise_from], ours, catalog[name], module)
        if res and res["rows"]:
            results.append(res)
        elif res:
            skipped.append(f"{name}: {res['note']}")
    if not results:
        print("no scenario has both a stock golden and our log", file=sys.stderr)
        return 3
    print_table(results, args.only_fail)
    for line in skipped:
        print("skipped", line)
    for res in results:
        if res.get("obstacle"):
            print(f"obstacle {res['scenario']}: the stock was in `{res['obstacle']['state']}` from update {res['obstacle']['update']} "
                  "(a fence or window it climbs; ours is stopped by it): its stop, turn and error rows are not locomotion differences")
    failed = [(r["scenario"], r["metric"]) for res in results for r in res["rows"] if not r["pass"]]
    total = sum(len(res["rows"]) for res in results)
    if args.json:
        args.json.write_text(json.dumps(results, indent=1))
    print(f"result: {len(results)} scenarios, {total - len(failed)} of {total} metrics within the stock's noise, {len(failed)} outside")
    return 1 if failed and args.strict else 0


if __name__ == "__main__":
    sys.exit(main())
