#!/usr/bin/env python3
"""Summary of a `pzr-audio-trace/1` file: the calls by event name with counts and first frame, per phase of the scenario.

    python3 tools/audio/trace_summary.py TRACE.jsonl [--commands] [--json]

Prints the validity checks, the events (created, started, stopped, first audio frame and time, first phase, starts per phase), the parameter and
mix commands, the commands of each phase in order, and the call counts by function. `--commands` prints the canonical command sequence instead.
Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import audio_trace as T  # noqa: E402


def format_table(trace):
    lines = []
    header = trace.header
    lines.append(f"{trace.path.name}: {header.get('format')} producer={header.get('producer')} pid={header.get('pid')} "
                 f"{len(trace.calls)} calls, {len(T.update_calls(trace))} updates, {len(trace.marks)} marks, end line {'yes' if trace.end else 'no (process was stopped)'}")
    lines.append("")
    lines.append("events (instances of an event path):")
    lines.append(f"  {'event':<44} {'create':>6} {'start':>5} {'stop':>4} {'rel':>4} {'frame':>6} {'sec':>7}  first phase / starts per phase")
    for name, row in T.event_table(trace).items():
        per_phase = ", ".join(f"{p} x{n}" for p, n in row["phases"].items())
        lines.append(f"  {name:<44} {row['created']:>6} {row['started']:>5} {row['stopped']:>4} {row['released']:>4} {row['first_frame']:>6} {row['first_s']:>7.2f}  "
                     f"{row['first_phase'] or '-'} / {per_phase or '-'}")
    params = T.parameter_table(trace)
    if params:
        lines += ["", "parameters set (owner, name):"]
        for (owner, name), row in params.items():
            lines.append(f"  {owner:<40} {name:<26} x{row['count']:<3} first {row['first_value']} last {row['last_value']} (frame {row['first_frame']})")
    mix = T.mix_table(trace)
    if mix:
        lines += ["", "bus and VCA commands:"]
        for (name, what), row in mix.items():
            lines.append(f"  {name:<40} {what:<10} x{row['count']:<3} last {row['last']} (frame {row['first_frame']})")
    phases = T.commands_by_phase(trace)
    if phases:
        lines += ["", "commands by phase (catalogue calls and queries left out):"]
        for phase, commands in phases.items():
            text = "; ".join(f"{fn} {name or ''}".strip() for fn, name in commands) or "none"
            lines.append(f"  {phase:<22} {text}")
    lines += ["", "calls by function (commands only; the rest is catalogue and queries):"]
    for fn, count in T.count_by_function(trace, commands_only=True).items():
        lines.append(f"  {count:>6}  {T.short_name(fn)}")
    return lines


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("trace", type=Path)
    ap.add_argument("--commands", action="store_true", help="print the canonical command sequence")
    ap.add_argument("--json", action="store_true", help="print the summary as JSON")
    args = ap.parse_args()
    trace = T.read_trace(args.trace)
    if args.commands:
        for frame, fn, name, arguments, outputs in T.canonical_commands(trace):
            print(frame, T.short_name(fn), name or "", json.dumps(arguments), json.dumps(outputs) if outputs else "")
        return 0
    if args.json:
        print(json.dumps({"events": T.event_table(trace), "parameters": {f"{o}|{n}": r for (o, n), r in T.parameter_table(trace).items()},
                          "mix": {f"{n}|{w}": r for (n, w), r in T.mix_table(trace).items()}, "functions": T.count_by_function(trace)}, indent=1))
        return 0
    print("\n".join(format_table(trace)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
