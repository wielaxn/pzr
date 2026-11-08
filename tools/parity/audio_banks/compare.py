#!/usr/bin/env python3
"""Comparison of the engine's view of the sound banks with the golden listing (harness audio_banks).

    python3 tools/parity/audio_banks/compare.py [--engine FILE] [--golden FILE] [--show N]
    python3 tools/parity/audio_banks/compare.py --self-test

Exact: the library version and output, five banks loaded, the counts of spec/audio/banks-and-events.md (4,620 events, 214 buses,
17 VCAs, 12 snapshots, 43 global parameters, 4,968 strings, 10 events without a path), every event path with its facts and its
parameter list, the bus and VCA paths, the global parameters in order, and the sound scripts' event names (3,403 of 3,439
resolve; the unresolved names equal the ones computed from the golden paths). The short silent play-through must show no
dropped command, no error and no unknown event. Exit status 0: no difference; 1: differences; 3: cannot run here (install,
libraries or golden missing). Python 3.11+, standard library only.
"""
import argparse
import copy
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
DEFAULT_ENGINE = engine_out(ROOT) / "audio_banks.jsonl"
DEFAULT_GOLDEN = ROOT / ".local" / "golden" / "audio" / "fmod_probe_events.json"
EVENT_PREFIX = "event:/"
BLOCKED = 3

# spec/audio/banks-and-events.md: F1, F2, M1, L2 and the pinned build (fmod-runtime V1).
SPEC = {
    "version": "2.03.09", "build": 155273, "banks_loaded": 5, "banks": 5, "events": 4620, "snapshots": 12,
    "pathless_events": 10, "buses": 214, "vcas": 17, "strings": 4968, "global_parameters": 43,
}
SPEC_SCRIPT_EVENTS = {"distinct": 3439, "resolved": 3403}
NO_SOUND_OUTPUT = "NoSoundNonRealTime"
PARAMETER_FLAG_BITS = {"readonly": 1, "automatic": 2, "global": 4, "discrete": 8, "labeled": 16}


def camel(snake):
    return "".join(word.title() for word in snake.split("_"))


def flag_bits(names):
    return sum(PARAMETER_FLAG_BITS[name] for name in names)


def golden_parameter(parameter):
    return {"name": parameter["name"], "kind": camel(parameter["type"]), "flags": flag_bits(parameter["flags"]),
            "min": parameter["min"], "max": parameter["max"], "default": parameter["default"]}


def golden_event(event):
    return {"is3d": event["is3d"], "oneshot": event["oneshot"], "snapshot": event["snapshot"], "stream": event["stream"],
            "sustain": event["sustain"], "length_ms": event["length_ms"], "min_distance": event.get("min_distance", 0.0),
            "max_distance": event.get("max_distance", 0.0),
            "parameters": [golden_parameter(p) for p in event["parameters"]]}


def engine_event(line):
    keys = ("is3d", "oneshot", "snapshot", "stream", "sustain", "length_ms", "min_distance", "max_distance", "parameters")
    return {key: line[key] for key in keys}


def read_engine(path):
    lines = [json.loads(text) for text in Path(path).read_text().splitlines() if text.strip()]
    kinds = {}
    for line in lines:
        kinds.setdefault(line["kind"], []).append(line)
    return kinds


def golden_summary(golden):
    banks = golden["banks"]
    events = [e for bank in banks for e in bank["event_list"]]
    return {
        "banks": len(banks), "events": len(events), "pathless_events": sum(1 for e in events if e["path"] is None),
        "snapshots": sum(1 for e in events if e["snapshot"]), "buses": sum(len(b["bus_paths"]) for b in banks),
        "vcas": sum(len(b["vca_paths"]) for b in banks), "strings": sum(b["strings"] or 0 for b in banks),
        "global_parameters": len(golden["global_parameters"]),
    }


def check_summary(engine, golden, problems):
    summary = engine["summary"][0]
    backend = summary["backend"]
    if backend["version"] != SPEC["version"] or backend["build"] != SPEC["build"]:
        problems.append(f"library {backend['version']} build {backend['build']}, expected {SPEC['version']} build {SPEC['build']}")
    if backend["output"] != NO_SOUND_OUTPUT:
        problems.append(f"output {backend['output']}, expected {NO_SOUND_OUTPUT}")
    if summary["banks_loaded"] != SPEC["banks_loaded"] or summary["bank_errors"]:
        problems.append(f"banks loaded {summary['banks_loaded']}, errors {summary['bank_errors']}")
    for key, expected in golden_summary(golden).items():
        if summary[key] != expected:
            problems.append(f"{key}: engine {summary[key]}, golden listing {expected}")
    for key in ("banks", "events", "snapshots", "pathless_events", "buses", "vcas", "strings", "global_parameters"):
        if summary[key] != SPEC[key]:
            problems.append(f"{key}: engine {summary[key]}, spec {SPEC[key]}")


def check_events(engine, golden, problems, show):
    wanted = {}
    for bank in golden["banks"]:
        for event in bank["event_list"]:
            if event["path"] is not None:
                wanted.setdefault(event["path"], []).append(golden_event(event))
    got = {line["path"]: engine_event(line) for line in engine.get("event", [])}
    if set(got) != set(wanted):
        problems.append(f"event paths differ: {len(set(got) - set(wanted))} extra, {len(set(wanted) - set(got))} missing")
    shown = 0
    for path in sorted(set(got) & set(wanted)):
        if got[path] not in wanted[path]:
            if shown < show:
                problems.append(f"event {path}: engine {got[path]} not among golden {wanted[path]}")
            shown += 1
    if shown > show:
        problems.append(f"... and {shown - show} more events differ")
    elif shown:
        problems.append(f"{shown} events differ in total")


def check_mix(engine, golden, problems):
    for kind, key in (("bus", "bus_paths"), ("vca", "vca_paths")):
        wanted = sorted({p for bank in golden["banks"] for p in bank[key]})
        got = sorted(line["path"] for line in engine.get(kind, []))
        if got != wanted:
            problems.append(f"{kind} paths differ: {len(got)} engine, {len(wanted)} golden")
    wanted_globals = [golden_parameter(p) for p in golden["global_parameters"]]
    got_globals = [{"name": g["name"], "kind": g["type"], "flags": g["flags"], "min": g["min"], "max": g["max"],
                    "default": g["default"]} for g in engine.get("global", [])]
    if got_globals != wanted_globals:
        problems.append("global parameters differ (names, kinds, flags, ranges or order)")


def check_script_events(engine, golden, problems):
    lines = engine.get("script_events")
    if not lines:
        problems.append("the probe did not report the sound scripts' event names")
        return
    line = lines[0]
    paths = {e["path"] for bank in golden["banks"] for e in bank["event_list"] if e["path"]}
    for key, expected in SPEC_SCRIPT_EVENTS.items():
        if line[key] != expected:
            problems.append(f"script events {key}: engine {line[key]}, spec {expected}")
    unresolved_by_golden = {name for name in line["unresolved"] if EVENT_PREFIX + name in paths}
    if unresolved_by_golden:
        problems.append(f"names the engine could not resolve but the golden paths hold: {sorted(unresolved_by_golden)[:5]}")
    if line["distinct"] - line["resolved"] != len(line["unresolved"]):
        problems.append("script events: resolved and unresolved counts disagree")


def check_session(engine, problems):
    sessions = engine.get("session")
    if not sessions:
        problems.append("the probe did not report its play-through")
        return
    session = sessions[0]
    if not session["stopped"]:
        problems.append("a stopped sound still reports playing")
    for key in ("dropped_commands", "command_errors", "unknown_events"):
        if session[key] != 0:
            problems.append(f"play-through: {key} is {session[key]}, expected 0 ({session.get('last_error')})")
    if session["updates"] != 5:
        problems.append(f"play-through: {session['updates']} updates, expected 5")


def compare(engine, golden, show):
    problems = []
    check_summary(engine, golden, problems)
    check_events(engine, golden, problems, show)
    check_mix(engine, golden, problems)
    check_script_events(engine, golden, problems)
    check_session(engine, problems)
    return problems


def self_test(engine, golden):
    """Hand-damaged copies must fail; the real data must pass."""
    if compare(engine, golden, 3):
        print("self-test: the undamaged data does not pass")
        return 1
    damaged = copy.deepcopy(engine)
    damaged["event"][0]["length_ms"] += 1
    damaged["bus"].pop()
    damaged["summary"][0]["events"] -= 1
    damaged["session"][0]["dropped_commands"] = 2
    problems = compare(damaged, golden, 3)
    expected = ("event ", "bus paths", "events:", "dropped_commands")
    missed = [text for text in expected if not any(text in p for p in problems)]
    if missed:
        print(f"self-test: damage not noticed: {missed}")
        return 1
    print("self-test: ok (4 kinds of damage noticed)")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--engine", default=str(DEFAULT_ENGINE))
    parser.add_argument("--golden", default=str(DEFAULT_GOLDEN))
    parser.add_argument("--show", type=int, default=10)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not Path(args.golden).exists():
        print(f"result: blocked (golden listing {args.golden} is missing; run tools/audio/fmod_probe.py --with-events)")
        return BLOCKED
    if not Path(args.engine).exists():
        print(f"result: blocked ({args.engine} is missing; run run_probe.py)")
        return BLOCKED
    engine = read_engine(args.engine)
    if "blocked" in engine:
        print(f"result: blocked ({engine['blocked'][0]['reason']})")
        return BLOCKED
    golden = json.loads(Path(args.golden).read_text())
    if args.self_test:
        return self_test(engine, golden)
    problems = compare(engine, golden, args.show)
    for problem in problems:
        print("DIFF", problem)
    summary = engine["summary"][0]
    script = (engine.get("script_events") or [{}])[0]
    print(f"result: {'PASS' if not problems else 'FAIL'}: {summary['banks_loaded']} banks, {summary['events']} events, "
          f"{summary['buses']} buses, {summary['vcas']} VCAs, {summary['global_parameters']} global parameters, "
          f"{script.get('resolved')} of {script.get('distinct')} script events resolve, "
          f"library {summary['backend']['version']}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
