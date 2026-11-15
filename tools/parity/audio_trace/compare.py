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

What is compared, per phase of the scenario (the commands before the first mark are the phase `boot`): the commands as (function, name, the arguments
that carry the behaviour); the order of the commands inside one audio frame is free. `FMOD_Channel_SetPaused` and `FMOD_ChannelGroup_SetPaused` of one
group are one command (the stock pauses a group through the channel call and resumes it through the group call, spec/audio/ui.md UA22); the arguments
of `Set3DAttributes` are not compared (the first sound of a world sends zero vectors, UA9). Not compared (`UNCOMPARED`): housekeeping the stock sends
that ours does not need or cannot repeat (user data, flushes, the output type the shim forces), and the start-up commands whose contents the trace
does not show (advanced settings, the capture DSP, the reverb slots: spec/QUESTIONS.md audio.ui.boot.001). Instance lives are checked in
milliseconds against the sub-sound lengths of the event (UA34); start delays in audio frames against the stock's range widened by its spread (UA33).

Ours: the file the `Fmod` backend writes in the same format when `PZR_AUDIO_TRACE_FILE` is set (engine_output of the scenario in scenario.toml; made by
`python3 tools/parity/audio_trace/run_ours.py --scenario NAME`). Without it the harness reports BLOCKED (exit 3) after checking the golden.
Exit status: 0 pass; 1 difference; 2 bad golden; 3 cannot run here (no golden, or no engine trace).
Python 3.11+, standard library only.
"""
import argparse
import json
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
# Commands the comparison leaves out: housekeeping of the stock (user data of an instance, a flush after the banks), the output type the shim forces on
# the stock and ours sets itself, and the start-up commands whose arguments the trace does not show (spec/QUESTIONS.md audio.ui.boot.001).
UNCOMPARED = ("EventInstance_SetUserData", "System_FlushCommands", "Studio_System_FlushCommands", "System_SetOutput", "System_SetAdvancedSettings",
              "System_CreateDSP", "DSP_SetBypass", "ChannelGroup_AddDSP", "System_SetReverbProperties")
# One command under two names (the stock's pause goes through the channel call on a group's handle, its resume through the group call; the stock
# loads a bank from its file, ours maps the file and loads it in place so the samples are not copied into the heap, D380: the same bank, named by its path).
ALIASES = {"Channel_SetPaused": "ChannelGroup_SetPaused", "System_LoadBankMemory": "System_LoadBankFile"}
# The arguments that carry the behaviour of a command; the rest (handles, pointers, the arguments of Set3DAttributes) are not compared.
BOOT_PHASE = "boot"
# The sub-sound lengths of the one-shot events of the interface in milliseconds (shortest, longest), spec/audio/ui.md UA34 (probe EL).
SUBSOUND_MS = {"event:/UI/Highlight": (234, 490), "event:/UI/Click": (896, 1429), "event:/UI/ClickToStart": (7210, 9194),
               "event:/UI/PauseMenu/Enter": (6741, 7210), "event:/UI/PauseMenu/Exit": (4736, 4778), "event:/UI/ClickPlay": (7210, 9194)}
LIFE_EARLY_MS = 5          # UA34: an instance can end a few milliseconds before its shortest sample (the mixer step)
LIFE_LATE_MS = 100         # UA34: the sample loads (STARTING) and one frame


def load_scenario(name):
    return tomllib.loads(SCENARIO_FILE.read_text())["scenarios"][name]


def argument_key(call, short):
    """The arguments of a command that carry its behaviour, as a tuple; empty for the commands whose arguments are not compared."""
    a = call.get("a", [])
    number = lambda v: round(float(v), 6)  # noqa: E731
    if short == "VCA_SetVolume":
        return (number(a[1]),)
    if short == "System_SetParameterByID":
        return (call.get("param"), number(a[2]))
    if short in ("Bus_SetPaused", "ChannelGroup_SetPaused"):
        return (int(a[1]),)
    if short == "System_SetSoftwareFormat":
        return tuple(a[1:])
    if short == "System_Initialize":
        return tuple(a[1:4])
    if short == "System_Set3DSettings":
        return tuple(number(v) for v in a[1:])
    if short == "EventInstance_SetCallback":
        return (a[2],)
    if short == "EventInstance_Stop":
        return (a[1],)  # the stop mode: ALLOWFADEOUT or IMMEDIATE
    if short == "System_SetNumListeners":
        return (a[1],)
    return ()


def is_interface_command(call, short):
    """Whether a command belongs to the interface slice: the world's own sounds (ambience, objects, foley: events outside `event:/UI/` and `event:/Music/`,
    their parameters, the listener's pose) are the other slices of the audio pass and are left out of a world scenario's comparison."""
    name = call.get("name") or ""
    if short in ("System_SetListenerAttributes", "System_SetListenerWeight"):
        return False
    if name.startswith("event:/") and not name.startswith(("event:/UI/", "event:/Music/")):
        return False
    if short == "System_SetParameterByID" and not (call.get("param") or "").startswith("Music"):
        return False
    return True


def comparable(call, stopped=frozenset()):
    """(function, name, arguments) of a command, or None when the comparison leaves it out. The release of an instance that ran to its end is not a
    command of the scenario: it falls where the random sub-sound ends (the life is checked in milliseconds, UA34); only the release of an instance the
    client stopped is compared (it goes out in the frame of the stop, UA11)."""
    short = T.short_name(call["fn"])
    short = ALIASES.get(short, short)
    if short in UNCOMPARED or not is_interface_command(call, short):
        return None
    if short == "EventInstance_Release" and call["a"][0] not in stopped:
        return None
    return (short, call.get("name"), argument_key(call, short))


def stopped_instances(trace):
    """The labels of the instances the client stopped."""
    return {call["a"][0] for call in trace.calls if T.short_name(call["fn"]) == "EventInstance_Stop"}


def sorted_within_frames(calls, stopped):
    """The comparable commands of calls in file order, with the commands of one audio frame in a fixed order (the order inside a frame is free)."""
    out, frame, group = [], None, []
    for call in calls:
        key = comparable(call, stopped)
        if key is None:
            continue
        if call[T.FRAME_KEY] != frame:
            out += sorted(group, key=repr)
            frame, group = call[T.FRAME_KEY], []
        group.append(key)
    return out + sorted(group, key=repr)


def ordered_commands(calls, stopped):
    """The comparable commands of calls in file order, the listener count last: the stock sets it from the first update on, ours with the rest of its
    start-up (one listener either way)."""
    keys = [key for key in (comparable(call, stopped) for call in calls) if key is not None]
    return [k for k in keys if k[0] != "System_SetNumListeners"] + [k for k in keys if k[0] == "System_SetNumListeners"]


def phase_commands(trace):
    """{phase: [(function, name, arguments)]}: what the scenario made the client command, per phase (the commands before the first mark are `boot`)."""
    phases = T.phases_of(trace)
    first_mark = min((m["ms"] for m in trace.marks), default=None)
    by_phase = {BOOT_PHASE: []}
    by_phase.update({name: [] for name, _, _ in phases})
    for call in T.command_calls(trace):
        if first_mark is not None and call["ms"] < first_mark:
            phase = BOOT_PHASE
        else:
            phase = T.phase_at(phases, call["ms"])
        if phase is not None:
            by_phase[phase].append(call)
    # the start-up is compared in the order of its commands (the bank order is a rule); inside a phase of the scenario the order within a frame is free
    stopped = stopped_instances(trace)
    return {phase: ordered_commands(calls, stopped) if phase == BOOT_PHASE else sorted_within_frames(calls, stopped) for phase, calls in by_phase.items()}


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
    return [problem for _, problem in phase_differences(reference, other, label) if problem]


def phase_differences(reference, other, label):
    """[(phase, problem or None)] for every phase of the reference, in order."""
    rows = []
    for phase in reference:
        if phase not in other:
            rows.append((phase, f"{label}: phase {phase} missing"))
        elif reference[phase] != other[phase]:
            rows.append((phase, f"{label}: phase {phase}: expected {reference[phase]} got {other[phase]}"))
        else:
            rows.append((phase, None))
    return rows


def instance_lives(trace):
    """[(event, life in milliseconds)] of the instances that ran to their end: from the start call to the release call of one instance label, for the
    instances the client never stopped (a stopped one is released in the frame of the stop, UA11)."""
    started, stopped, lives = {}, set(), []
    for call in trace.calls:
        short = T.short_name(call["fn"])
        label = call.get("a", [None])[0] if call.get("a") else None
        if short == "EventInstance_Start" and call.get("name") in SUBSOUND_MS:
            started[label] = (call["name"], call["ms"])
        elif short == "EventInstance_Stop":
            stopped.add(label)
        elif short == "EventInstance_Release" and label in started:
            event, at = started.pop(label)
            if label not in stopped:
                lives.append((event, call["ms"] - at))
    return lives


def compare_lives(trace, label):
    """An instance lasts the length of one sub-sound of its event plus up to 100 ms (UA34): [shortest - 5 ms, longest + 100 ms]."""
    problems = []
    for event, life in instance_lives(trace):
        shortest, longest = SUBSOUND_MS[event]
        if not shortest - LIFE_EARLY_MS <= life <= longest + LIFE_LATE_MS:
            problems.append(f"{label}: {event} lived {life} ms, outside {shortest - LIFE_EARLY_MS}..{longest + LIFE_LATE_MS}")
    return problems


def compare_timing(window, trace, label):
    problems = []
    for key, values in start_delays(trace).items():
        if key not in window:
            continue
        _, high = window[key]
        # Ours has no runner between the mark and the input (the stock's pointer is moved by a program on a hidden display and acknowledged through a
        # file, UA33): the sound starts in the game frame that handles the input, so it may come earlier than the stock's range but not later.
        problems += [f"{label}: {key[0]} / {key[1]}: start delay {v} frames, later than the stock window's end {high}" for v in values if not 0 <= v <= high]
    return problems


def check_stock(runs, required_marks):
    """Problems with the golden itself: a failed validity check, a life outside the sub-sound window, or stock runs that disagree."""
    problems = []
    for trace in runs:
        problems += [f"{trace.path.parent.name}: {c['check']}: {c['message']}" for c in T.validity(trace, required_marks) if not c["ok"]]
        problems += compare_lives(trace, f"stock {trace.path.parent.name}")
    reference = phase_commands(runs[0])
    for trace in runs[1:]:
        problems += compare_commands(reference, phase_commands(trace), f"stock noise {trace.path.parent.name}")
    return problems


def compare_engine(runs, ours):
    reference = phase_commands(runs[0])
    problems = compare_commands(reference, phase_commands(ours), "ours")
    return problems + compare_lives(ours, "ours") + compare_timing(stock_window(runs), ours, "ours")


def phase_report(runs, ours):
    """One line per phase: whether the commands equal the stock's, and how many start delays and lives are outside their windows."""
    reference, theirs = phase_commands(runs[0]), phase_commands(ours)
    window = stock_window(runs)
    late = {}
    for problem in compare_timing(window, ours, "ours"):
        late[problem.split(": ")[1].split(" / ")[0]] = late.get(problem.split(": ")[1].split(" / ")[0], 0) + 1
    lines = []
    for phase, problem in phase_differences(reference, theirs, "ours"):
        verdict = "pass" if problem is None and not late.get(phase) else "FAIL"
        lines.append(f"  {phase:<28} {verdict}  ({len(reference[phase])} commands{', ' + str(late[phase]) + ' late' if late.get(phase) else ''})")
    return lines


def golden_runs(scenario):
    return [with_state_slices(T.read_trace(p)) for p in sorted(GOLDEN_ROOT.glob(f"{scenario}-*/trace.jsonl"))]


def with_state_slices(trace):
    """A world run taken before the state rows were merged into the marks gets its `state_<name>` phases (loading, ingame) from the mod output of
    its ui run (`meta.json` names it); a trace that has them, or has no ui run, is left as it is."""
    if any(m["name"].startswith("state_") for m in trace.marks):
        return trace
    meta_path = trace.path.parent / "meta.json"
    if not meta_path.exists() or not trace.marks:
        return trace
    mod_output = ROOT / json.loads(meta_path.read_text()).get("ui_run", "") / "mod_output.jsonl"
    if not mod_output.exists():
        return trace
    states = []
    for line in mod_output.read_text(errors="replace").splitlines():
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if row.get("kind") == "state":
            states.append((row["ms"], row["f"], row["state"]))
    for mark in T.state_marks(states, max(m["ms"] for m in trace.marks)):
        trace.marks.append({"k": "mark", **mark})
    trace.marks.sort(key=lambda m: m["ms"])
    return trace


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
    ap.add_argument("--phases", action="store_true", help="print the verdict of every phase even when all pass")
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
    ours = T.read_trace(engine)
    problems = compare_engine(runs, ours)
    for p in problems[:args.show]:
        print(f"difference: {p}")
    if args.phases or problems:
        print("phases:")
        print("\n".join(phase_report(runs, ours)))
    print(f"result: {'PASS' if not problems else 'FAIL'} {note}, {len(problems)} differences")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
