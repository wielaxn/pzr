#!/usr/bin/env python3
"""Harness audio_trace: the FMOD call sequence of the stock client against ours, per named scenario.

    python3 tools/parity/audio_trace/compare.py [--scenario ui_menu_click] [--engine FILE] [--show N]
    python3 tools/parity/audio_trace/compare.py --self-test

Golden: the valid stock traces `.local/golden/audio/<scenario>-*/trace.jsonl` (made by tools/audio/trace_stock.py; at least two for a noise estimate).
Checks on the golden itself: every trace passes the validity checks of docs/design/audio.md section 6, and the stock runs agree with each other
on the commands of each phase of the scenario (the commands: no catalogue calls, no update pump, no queries; the listener count only when it changes).
Where they differ, that is the stock's own noise and the scenario's rule is not exact.

The timing tolerance comes from the stock runs, never from ours: for each event started in a phase, the delay in audio frames from the phase's start mark
to the start of the event; the spread of that delay over the stock runs (largest minus smallest, at least one frame) is the tolerance on each side of the
stock range.

Ours: the file our `Recording` backend writes in the same format (engine_output of the scenario in scenario.toml). It does not exist before task A9, so
the harness reports BLOCKED (exit 3) after checking the golden. Exit status: 0 pass; 1 difference; 2 bad golden; 3 cannot run here (no golden, or no engine trace).
Python 3.11+, standard library only.
"""
import argparse
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "audio"))
import audio_trace as T  # noqa: E402

SCENARIO_FILE = ROOT / "tools" / "parity" / "audio_trace" / "scenario.toml"
GOLDEN_ROOT = ROOT / ".local" / "golden" / "audio"
BLOCKED = 3
MIN_TOLERANCE_FRAMES = 1
# Commands that say how the client housekeeps, not what it plays; the comparison leaves them out.
HOUSEKEEPING = ("EventInstance_SetUserData", "EventInstance_SetCallback")


def load_scenario(name):
    return tomllib.loads(SCENARIO_FILE.read_text())["scenarios"][name]


def phase_commands(trace):
    """{phase: [(function, event name)]}: what the scenario made the client command, per phase, in order, without housekeeping."""
    return {phase: [c for c in commands if c[0] not in HOUSEKEEPING] for phase, commands in T.commands_by_phase(trace).items()}


def frames_at(trace, ms):
    """Audio updates finished by a wall-clock time."""
    return sum(1 for u in T.update_calls(trace) if u["ms"] <= ms)


def start_delays(trace):
    """{(phase, event): [frames from the phase's start mark to each start of the event in it]}."""
    delays = {}
    for name, start_ms, end_ms in T.phases_of(trace):
        base = frames_at(trace, start_ms)
        for call in trace.calls:
            if call["fn"] == "FMOD_Studio_EventInstance_Start" and start_ms <= call["ms"] <= end_ms and call.get("name"):
                delays.setdefault((name, call["name"]), []).append(frames_at(trace, call["ms"]) - base)
    return delays


def stock_window(runs):
    """{(phase, event): (low, high)}: the delay range over the stock runs, widened on each side by their spread (at least one frame)."""
    seen = {}
    for trace in runs:
        for key, values in start_delays(trace).items():
            seen.setdefault(key, []).extend(values)
    window = {}
    for key, values in seen.items():
        spread = max(max(values) - min(values), MIN_TOLERANCE_FRAMES)
        window[key] = (min(values) - spread, max(values) + spread)
    return window


def compare_commands(reference, other, label):
    """Differences between two {phase: commands} maps."""
    problems = []
    for phase in reference:
        if phase not in other:
            problems.append(f"{label}: phase {phase} missing")
        elif reference[phase] != other[phase]:
            problems.append(f"{label}: phase {phase}: expected {reference[phase]} got {other[phase]}")
    return problems


def compare_timing(window, trace, label):
    problems = []
    for key, values in start_delays(trace).items():
        if key not in window:
            continue
        low, high = window[key]
        problems += [f"{label}: {key[0]} / {key[1]}: start delay {v} frames outside the stock window {low}..{high}" for v in values if not low <= v <= high]
    return problems


def check_stock(runs, required_marks):
    """Problems with the golden itself: a failed validity check, or stock runs that disagree."""
    problems = []
    for trace in runs:
        problems += [f"{trace.path.parent.name}: {c['check']}: {c['message']}" for c in T.validity(trace, required_marks) if not c["ok"]]
    reference = phase_commands(runs[0])
    for trace in runs[1:]:
        problems += compare_commands(reference, phase_commands(trace), f"stock noise {trace.path.parent.name}")
    return problems


def compare_engine(runs, ours):
    reference = phase_commands(runs[0])
    problems = compare_commands(reference, phase_commands(ours), "ours")
    return problems + compare_timing(stock_window(runs), ours, "ours")


def golden_runs(scenario):
    return [T.read_trace(p) for p in sorted(GOLDEN_ROOT.glob(f"{scenario}-*/trace.jsonl"))]


def self_test():
    """The comparison on synthetic traces: equal runs pass, a missing command, a wrong event and a late start are found."""
    def synthetic(events, delay, update_ms=16):
        rows = [{"k": "header", "format": T.FORMAT, "start_unix_ms": 0}]
        rows += [{"k": "mark", "name": "click_start", "ms": 1000}, {"k": "mark", "name": "click_end", "ms": 3000}]
        for frame in range(200):
            rows.append({"k": "call", "fn": "FMOD_Studio_System_Update", "ms": frame * update_ms, "fr": frame, "a": ["studio#1"], "r": 0, "th": 1, "n": frame})
        start_ms = 1000 + delay * update_ms
        for index, event in enumerate(events):
            rows.append({"k": "call", "fn": "FMOD_Studio_EventInstance_Start", "ms": start_ms, "fr": 70, "a": [f"inst#{index + 1}"], "name": event, "r": 0, "th": 1, "n": 1000 + index})
        trace = T.Trace(Path("synthetic/trace.jsonl"))
        for row in rows:
            trace.rows.append(row)
            {"header": lambda r: trace.header.update(r), "call": trace.calls.append, "mark": trace.marks.append}[row["k"]](row)
        return trace
    stock = [synthetic(["event:/UI/Click"], 3), synthetic(["event:/UI/Click"], 4)]
    window = stock_window(stock)
    assert window[("click", "event:/UI/Click")] == (2, 5), window
    assert not compare_engine(stock, synthetic(["event:/UI/Click"], 5))
    assert compare_engine(stock, synthetic([], 3))
    assert compare_engine(stock, synthetic(["event:/UI/Highlight"], 3))
    assert compare_engine(stock, synthetic(["event:/UI/Click"], 9))
    print("self-test ok")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scenario", default="ui_menu_click")
    ap.add_argument("--engine", type=Path, help="our trace (default: engine_output of the scenario)")
    ap.add_argument("--show", type=int, default=20)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    scenario = load_scenario(args.scenario)
    runs = golden_runs(args.scenario)
    if not runs:
        print(f"no valid stock trace of {args.scenario} under {GOLDEN_ROOT}; run: python3 tools/audio/trace_stock.py --scenario {args.scenario} --runs 3")
        print("result: BLOCKED no stock golden")
        return BLOCKED
    problems = check_stock(runs, scenario["required_marks"])
    for p in problems[:args.show]:
        print(f"golden: {p}")
    if problems:
        print(f"result: bad stock golden ({len(problems)} problems)")
        return 2
    engine = args.engine or ROOT / scenario["engine_output"]
    window = stock_window(runs)
    note = f"{len(runs)} stock runs valid and in agreement, {len(window)} timed event starts"
    if not engine.exists():
        print(f"ours: no trace at {engine} (the audio driver of task A9 writes it)")
        print(f"result: BLOCKED {note}; ours not written yet")
        return BLOCKED
    problems = compare_engine(runs, T.read_trace(engine))
    for p in problems[:args.show]:
        print(f"difference: {p}")
    print(f"result: {'PASS' if not problems else 'FAIL'} {note}, {len(problems)} differences")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
