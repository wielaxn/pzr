#!/usr/bin/env python3
"""Turn a pzr-profile/1 file (docs/dev/tool-formats.md, section 5) from our engine into a pzr-bench-result/1 result,
so compare.py can put it next to the stock server's results.

    python3 tools/bench/from_profile.py run.profile.jsonl --scenario idle_empty --condition quiet \\
        --implementation pzr --build <git revision> --pinned-cpus 12-15,28-31 [--cpu-s 12.3 --rss-kb-peak 250000]

The profile gives the exact per-tick cost (`dur_ns` of each tick line) and the tick start times; the process cpu and
resident memory are not in a profile, so pass them from the wrapper that started the engine (they are optional; the
comparison then skips those metrics). The scenario's SHA-256 is taken from tools/bench/scenarios/<scenario>.toml.
Python 3.11+, standard library only.
"""
import argparse
import hashlib
import json
import os
import platform
import sys
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import benchlib as bl  # noqa: E402

WINDOW_NS = 1_000_000_000


def read_ticks(path):
    header, ticks = None, []
    for line in Path(path).read_text().splitlines():
        row = json.loads(line)
        if row.get("kind") == "header":
            header = row
        elif row.get("kind") == "tick":
            ticks.append(row)
    return header, ticks


def window_costs_ms(ticks):
    """Mean tick cost (ms) over each window of about one second of profile time."""
    out, bucket, edge = [], [], None
    for t in ticks:
        edge = t["start_ns"] + WINDOW_NS if edge is None else edge
        if t["start_ns"] >= edge:
            out.append(sum(bucket) / len(bucket) / 1e6)
            bucket, edge = [], t["start_ns"] + WINDOW_NS
        bucket.append(t["dur_ns"])
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("profile")
    ap.add_argument("--scenario", required=True)
    ap.add_argument("--condition", choices=("quiet", "loaded"), required=True)
    ap.add_argument("--implementation", default="pzr")
    ap.add_argument("--build", default="")
    ap.add_argument("--pinned-cpus", required=True)
    ap.add_argument("--warmup-ticks", type=int, default=0, help="ticks at the start of the profile to leave out")
    ap.add_argument("--cpu-s", type=float, default=None, help="process cpu seconds over the profiled span")
    ap.add_argument("--rss-kb-peak", type=int, default=None)
    ap.add_argument("--clean", action="store_true", help="the wrapper checked the condition label held")
    ap.add_argument("--out", default=None, help="result file (default .local/bench/<scenario>/<run-id>.json)")
    args = ap.parse_args()

    header, ticks = read_ticks(args.profile)
    ticks = ticks[args.warmup_ticks:]
    if header is None or len(ticks) < 2:
        raise SystemExit("profile has no header or fewer than two tick lines")
    scenario_file = HERE / "scenarios" / f"{args.scenario}.toml"
    seconds = (ticks[-1]["start_ns"] - ticks[0]["start_ns"]) / 1e9
    intervals = [(b["start_ns"] - a["start_ns"]) / 1e6 for a, b in zip(ticks, ticks[1:])]
    work = [t["dur_ns"] / 1e6 for t in ticks]
    n = len(ticks)
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    result = {
        "schema": bl.SCHEMA, "scenario": args.scenario,
        "scenario_sha256": hashlib.sha256(scenario_file.read_bytes()).hexdigest(), "scenario_title": "",
        "run_id": run_id, "label": "from " + Path(args.profile).name,
        "started_utc": datetime.fromtimestamp(header.get("started_ms", 0) / 1000, timezone.utc).isoformat(),
        "implementation": {"name": args.implementation, "build": args.build, "launcher": "pz-server --profile"},
        "condition": args.condition, "valid": True, "clean": bool(args.clean), "unclean_reasons": [] if args.clean else
        ["converted from a profile without the wrapper's condition checks"],
        "checks": [{"check": "profile_has_ticks", "ok": True, "detail": f"{n} ticks"}],
        "window": {"seconds": round(seconds, 2), "nominal_tick_hz": header.get("tick_hz")},
        "setup": {}, "ticks": {"count": n, "per_second": round((n - 1) / seconds, 3) if seconds else None,
                               "interval_ms": intervals, "work_ms": work, "window_cost_ms": window_costs_ms(ticks)},
        "process": {"cpu_s": args.cpu_s, "cpu_ms_per_tick": 1000 * args.cpu_s / n if args.cpu_s is not None else None,
                    "game_thread_ms_per_tick": sum(work) / n, "rss_kb_peak": args.rss_kb_peak},
        "environment": {"host": platform.node(), "kernel": platform.release(), "logical_cpus": os.cpu_count(),
                        "cpu_model": next((ln.split(":", 1)[1].strip() for ln in Path("/proc/cpuinfo").read_text().splitlines()
                                           if ln.startswith("model name")), "?"),
                        "pinned_cpus": args.pinned_cpus},
    }
    dest = Path(args.out) if args.out else HERE.parents[1] / ".local" / "bench" / args.scenario / f"{run_id}.json"
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(json.dumps(result, separators=(",", ":")) + "\n")
    print(dest)
    return 0


if __name__ == "__main__":
    sys.exit(main())
