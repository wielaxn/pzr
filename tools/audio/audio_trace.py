#!/usr/bin/env python3
"""Reading, checking, summarising and canonicalising `pzr-audio-trace/1` files (format: docs/dev/tool-formats.md, "Audio call trace").

The stock client's trace is written by the preloaded shim (tools/audio/trace_shim); our side's `Recording` backend writes the same lines.
This module is the one place that knows the line shapes:

    trace = read_trace(path)                       # Trace: header, calls, infos, marks, end
    checks = validity(trace, required_marks=[...]) # the audio oracle validity checks of docs/design/audio.md section 6
    table = event_table(trace)                     # calls by event name
    seq = canonical_commands(trace)                # the sequence parity compares

Python 3.11+, standard library only.
"""
import json
from collections import OrderedDict
from dataclasses import dataclass, field
from pathlib import Path

FORMAT = "pzr-audio-trace/1"
EXPECTED_FMOD_VERSION = "2.03.09"
OUTPUT_NOSOUND = 2
EXPECTED_UPDATE_RATE_HZ = 60.0          # the game's default frame cap; the update thread of FMOD is driven once per frame
UPDATE_RATE_TOLERANCE = 0.20            # validity check 4 of docs/design/audio.md: within 20 percent
EXPECTED_ERROR_RESULTS = {74}           # event not found: the answer for a name the banks do not have, which is itself data
# (function, event, result) answers that are measured and harmless: the loading screen's click sets zero direction vectors on its first 3D call, FMOD
# answers invalid parameter (31) and the sound still plays (spec/audio/ui.md UA9).
EXPECTED_CALL_ERRORS = {("FMOD_Studio_EventInstance_Set3DAttributes", "event:/UI/ClickToStart", 31)}

# Calls that list or load the banks' catalogue at start-up: thousands of lines that carry no game behaviour.
CATALOGUE_NAMES = ("Bank_Get", "EventDescription_Get", "EventDescription_Has", "EventDescription_Load", "EventDescription_Unload", "VCA_GetPath", "Bus_GetPath",
                   "System_GetBankCount", "System_GetBankList", "System_GetParameterDescription", "System_GetBufferUsage", "System_GetRecord")
# Setters that the client repeats every frame with the same value: only a change counts as a command.
IDEMPOTENT_SETTERS = ("FMOD_Studio_System_SetNumListeners", "FMOD_Studio_System_SetListenerAttributes")
FRAME_KEY = "fr"                        # audio update count: the number of Studio updates finished before the call (the audio "tick")


@dataclass
class Trace:
    path: Path
    header: dict = field(default_factory=dict)
    calls: list = field(default_factory=list)
    infos: list = field(default_factory=list)
    marks: list = field(default_factory=list)
    threads: list = field(default_factory=list)
    end: dict | None = None
    rows: list = field(default_factory=list)

    def info(self, what):
        """The first info line with this `what`, or None."""
        return next((i for i in self.infos if i.get("what") == what), None)


def read_trace(path):
    """Reads a trace file. A line that is not JSON is a format error."""
    trace = Trace(Path(path))
    with open(path, encoding="utf-8") as handle:
        for number, line in enumerate(handle, 1):
            line = line.strip()
            if not line:
                continue
            try:
                row = json.loads(line)
            except json.JSONDecodeError as error:
                raise ValueError(f"{path}:{number}: not JSON ({error})") from error
            kind = row.get("k")
            trace.rows.append(row)
            if kind == "header":
                trace.header = row
            elif kind == "call":
                trace.calls.append(row)
            elif kind == "info":
                trace.infos.append(row)
            elif kind == "mark":
                trace.marks.append(row)
            elif kind == "thread":
                trace.threads.append(row)
            elif kind == "end":
                trace.end = row
    return trace


def short_name(fn):
    """`FMOD_Studio_EventInstance_Start` -> `EventInstance_Start`; core names lose only `FMOD_`."""
    name = fn[len("FMOD_"):] if fn.startswith("FMOD_") else fn
    return name[len("Studio_"):] if name.startswith("Studio_") else name


def is_query(call):
    last = call["fn"].rsplit("_", 1)[-1]
    return last.startswith(("Get", "Is", "Has", "Lookup"))


def is_catalogue(call):
    short = short_name(call["fn"])
    return any(short.startswith(name) for name in CATALOGUE_NAMES)


def is_pump(call):
    """The per-frame update of the Studio system: it advances time, it commands nothing."""
    return call["fn"] == "FMOD_Studio_System_Update"


def is_command(call):
    return not is_query(call) and not is_catalogue(call) and not is_pump(call)


# ---------------------------------------------------------------- marks and phases

def phases_of(trace):
    """[(name, start_ms, end_ms)] from the `<name>_start` and `<name>_end` marks."""
    open_marks, phases = {}, []
    for mark in trace.marks:
        name = mark["name"]
        if name.endswith("_start"):
            open_marks[name[:-6]] = mark["ms"]
        elif name.endswith("_end") and name[:-4] in open_marks:
            phases.append((name[:-4], open_marks.pop(name[:-4]), mark["ms"]))
    return phases


def phase_at(phases, ms):
    """The phase a wall-clock time falls in; calls made between phases belong to the phase that just ended, so a reaction that lands a frame late still counts."""
    for name, start, end in phases:
        if start <= ms <= end:
            return name
    return None


def state_marks(states, end_ms):
    """Marks `state_<name>_start` and `state_<name>_end` from the mod's `state` rows [(ms, game frame, name)] in time order: a state lasts until the next one
    (the last until `end_ms`). They cut a world scenario into its loading, in-game and later slices."""
    marks = []
    for index, (ms, frame, name) in enumerate(sorted(states)):
        following = sorted(states)[index + 1][0] if index + 1 < len(states) else end_ms
        marks += [{"name": f"state_{name}_start", "ms": ms, "gf": frame}, {"name": f"state_{name}_end", "ms": following, "gf": frame}]
    return marks


def add_marks(rows, marks, frames):
    """Merges mark lines (`{"k":"mark","name":..,"ms":..,"gf":..}`) into the rows before the first call at or after their time, and adds the game frame
    `gf` to every call after the first sample.

    `frames` is a list of (ms, game frame) samples taken from the run's Lua output; the game frame of a call is interpolated between the samples around it
    (the frame rate is steady, so the error is a frame or two). Calls before the first sample have no `gf`. Returns a new list."""
    frames = sorted(set(frames))
    pending = sorted(marks, key=lambda m: m["ms"])
    out, used = [], 0
    for row in rows:
        if row.get("k") == "call":
            while used < len(pending) and pending[used]["ms"] <= row["ms"]:
                out.append(mark_row(pending[used]))
                used += 1
            if frames and row["ms"] >= frames[0][0]:
                row = dict(row, gf=interpolate_frame(frames, row["ms"]))
        out.append(row)
    out.extend(mark_row(m) for m in pending[used:])
    return out


def mark_row(mark):
    return {"k": "mark", "name": mark["name"], "ms": mark["ms"], "gf": mark.get("gf")}


def interpolate_frame(frames, ms):
    before = frames[0]
    for sample in frames:
        if sample[0] > ms:
            if sample[0] == before[0]:
                return before[1]
            return int(before[1] + (sample[1] - before[1]) * (ms - before[0]) / (sample[0] - before[0]))
        before = sample
    return before[1]


# ---------------------------------------------------------------- validity

def check(name, ok, message):
    return {"check": name, "ok": bool(ok), "message": message}


def update_calls(trace):
    return [c for c in trace.calls if c["fn"] == "FMOD_Studio_System_Update"]


def validity(trace, required_marks=(), audio_streams=()):
    """The audio oracle validity checks (docs/design/audio.md, section 6). Returns a list of {check, ok, message}."""
    out = []
    out.append(check("format", trace.header.get("format") == FORMAT, f"header format {trace.header.get('format')!r}"))
    forced = trace.info("output_type")
    out.append(check("output_nosound", forced is not None and forced.get("output") == OUTPUT_NOSOUND and not audio_streams,
                     f"output type {forced and forced.get('output')}, audio streams of the process tree: {len(audio_streams)}"))
    version = (trace.info("output_forced") or {}).get("fmod_version")
    banks = [c for c in trace.calls if c["fn"] == "FMOD_Studio_System_LoadBankFile"]
    out.append(check("library_and_banks", version == EXPECTED_FMOD_VERSION and banks and all(c["r"] == 0 for c in banks),
                     f"FMOD {version}, {len(banks)} bank loads, failures {sum(1 for c in banks if c['r'] != 0)}"))
    have = {m["name"] for m in trace.marks}
    missing = [m for m in required_marks if m not in have]
    out.append(check("scenario_marks", not missing, f"{len(have)} marks, missing {missing}" if missing else f"all {len(required_marks)} marks present"))
    out.append(update_rate_check(trace))
    bad = sorted({(c["fn"], c["r"]) for c in trace.calls if is_unexpected_error(c)})
    out.append(check("no_unexpected_errors", not bad, f"unexpected results {bad[:6]}" if bad else "no unexpected FMOD error result"))
    return out


def is_unexpected_error(call):
    """A non-zero result that is neither an expected answer of any call nor one of the measured harmless answers of one call."""
    if call["r"] == 0 or call["r"] in EXPECTED_ERROR_RESULTS:
        return False
    return (call["fn"], call.get("name"), call["r"]) not in EXPECTED_CALL_ERRORS


def update_rate_check(trace):
    """Check 4: the update rate over the scenario (between its first and last mark; the whole run without marks) is within 20 percent of the frame cap."""
    updates = update_calls(trace)
    if len(updates) < 2:
        return check("update_rate", False, "fewer than two updates")
    if trace.marks:
        start, end = min(m["ms"] for m in trace.marks), max(m["ms"] for m in trace.marks)
        updates = [u for u in updates if start <= u["ms"] <= end]
    if len(updates) < 2:
        return check("update_rate", False, "fewer than two updates in the scenario")
    seconds = (updates[-1]["ms"] - updates[0]["ms"]) / 1000.0
    rate = (len(updates) - 1) / seconds if seconds > 0 else 0.0
    ok = abs(rate - EXPECTED_UPDATE_RATE_HZ) <= EXPECTED_UPDATE_RATE_HZ * UPDATE_RATE_TOLERANCE
    return check("update_rate", ok, f"{rate:.1f} updates per second over {seconds:.1f} s (expected {EXPECTED_UPDATE_RATE_HZ:.0f} within 20 percent)")


def all_valid(checks):
    return all(c["ok"] for c in checks)


# ---------------------------------------------------------------- tables

def seconds_since_start(trace, call):
    return (call["ms"] - trace.header.get("start_unix_ms", call["ms"])) / 1000.0


def event_table(trace):
    """Calls by event name: {name: {created, started, stopped, first_frame, first_s, first_phase, phases: {phase: starts}}}, in order of first use."""
    phases = phases_of(trace)
    table = OrderedDict()
    for call in trace.calls:
        name, short = call.get("name"), short_name(call["fn"])
        if not name or not short.startswith("EventInstance_") and short != "EventDescription_CreateInstance":
            continue
        row = table.setdefault(name, {"created": 0, "started": 0, "stopped": 0, "released": 0, "first_frame": call[FRAME_KEY],
                                      "first_s": round(seconds_since_start(trace, call), 3), "first_phase": phase_at(phases, call["ms"]), "phases": {}})
        if short == "EventDescription_CreateInstance":
            row["created"] += 1
        elif short == "EventInstance_Start":
            row["started"] += 1
            phase = phase_at(phases, call["ms"]) or "outside"
            row["phases"][phase] = row["phases"].get(phase, 0) + 1
        elif short == "EventInstance_Stop":
            row["stopped"] += 1
        elif short == "EventInstance_Release":
            row["released"] += 1
    return table


def parameter_table(trace):
    """Parameter commands: {(owner, parameter): {count, first_value, last_value}}; the owner is the event name or `global`."""
    table = OrderedDict()
    for call in trace.calls:
        short = short_name(call["fn"])
        if "SetParameterBy" not in short:
            continue
        owner = "global" if short.startswith("System_") else (call.get("name") or "?")
        args = call["a"]
        parameter = call.get("param") or (args[1] if isinstance(args[1], str) else str(args[1]))
        value = args[2]
        row = table.setdefault((owner, parameter), {"count": 0, "first_value": value, "last_value": value, "first_frame": call[FRAME_KEY]})
        row["count"] += 1
        row["last_value"] = value
    return table


def mix_table(trace):
    """Volume and mute commands on buses and VCAs: {name: {count, last}}."""
    table = OrderedDict()
    for call in trace.calls:
        short = short_name(call["fn"])
        if short.startswith(("VCA_Set", "Bus_Set")) and call.get("name"):
            row = table.setdefault((call["name"], short.split("_", 1)[1]), {"count": 0, "last": None, "first_frame": call[FRAME_KEY]})
            row["count"] += 1
            row["last"] = call["a"][1]
    return table


def count_by_function(trace, commands_only=False):
    counts = OrderedDict()
    for call in trace.calls:
        if commands_only and not is_command(call):
            continue
        counts[call["fn"]] = counts.get(call["fn"], 0) + 1
    return counts


# ---------------------------------------------------------------- canonical form

def _argument_key(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


def command_calls(trace, queries=False):
    """The calls that command the mixer, in file order: no catalogue calls, no update pump, no queries (they stay with `queries=True`), and an
    idempotent setter (the listener count the client repeats every frame) only when its value changes."""
    kept, last_value = [], {}
    for call in trace.calls:
        if is_catalogue(call) or is_pump(call) or (is_query(call) and not queries):
            continue
        key = (call["fn"], call.get("name"))
        if call["fn"] in IDEMPOTENT_SETTERS:
            value = _argument_key(call["a"][1:] if call["a"] and isinstance(call["a"][0], str) else call["a"])
            if last_value.get(key) == value:
                continue
            last_value[key] = value
        kept.append(call)
    return kept


def canonical_commands(trace, queries=False):
    """The comparable command sequence of a trace: [(frame, function, event name or None, arguments, outputs)].

    The calls of one frame are ordered by (function, name, arguments), and handle labels (`inst#7`) are renamed by first use so two runs with a
    different number of earlier instances still agree. Times, thread numbers, durations and results are not part of the form."""
    kept = command_calls(trace, queries)
    kept.sort(key=lambda c: (c[FRAME_KEY], c["fn"], c.get("name") or "", _argument_key(c.get("a", c.get("raw")))))
    relabel, out = {}, []
    for call in kept:
        arguments = [_relabel(a, relabel) for a in call.get("a", [])]
        outputs = [_relabel(a, relabel) for a in call.get("o", [])]
        out.append((call[FRAME_KEY], call["fn"], call.get("name"), arguments, outputs))
    return out


def _relabel(value, table):
    """`inst#7` -> `inst#1` by order of first appearance, per kind."""
    if isinstance(value, str) and "#" in value and value.split("#", 1)[0].isalpha() and value.split("#", 1)[1].isdigit():
        kind = value.split("#", 1)[0]
        return f"{kind}#{table.setdefault(value, 1 + sum(1 for k in table if k.startswith(kind + '#')))}"
    return value


def commands_by_phase(trace):
    """{phase: [(function, event name)]} of the commands (no catalogue, no queries) in each phase of the scenario, in order."""
    phases = phases_of(trace)
    out = OrderedDict((name, []) for name, _, _ in phases)
    for call in command_calls(trace):
        phase = phase_at(phases, call["ms"])
        if phase is not None:
            out[phase].append((short_name(call["fn"]), call.get("name")))
    return out
