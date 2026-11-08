#!/usr/bin/env python3
"""Compares the engine's Lua-visible sound surface with the stock server's (harness lua_audio_surface; spec
spec/audio/lua-audio-api.md; ledger rows audio.lua.surface.001, audio.lua.soundbank.001).

    python3 tools/parity/lua_audio_surface/compare.py --golden RUN_DIR [--engine FILE] [--signatures-golden RUN_DIR] [--show N]
    python3 tools/parity/lua_audio_surface/compare.py --self-test

The golden is the `api_dump` oracle run (names) and the `api_signatures` run (public method lists of the 13 sound classes).
The engine file is written by `cargo run -p pz-lua-api --release --example lua_audio_probe`: the surface lines of
lua_api_surface, one `implemented` line per hand-written class and a `loader` line. The report style is that of
lua_api_surface (`agreement` lines, then the differences, same functions for the name comparison).

Exact: the sound classes exist with the oracle's method names; the 23 sound global functions with their origin; the 6 events;
the class-table member names. Every signature the engine implements by hand for one of the 13 classes is one the oracle's
class has (the number implemented of the 284 public ones is reported, not required: the rest are placeholders). The shipped
Lua's sound bank loader leaves 14 voices and 2 footstep sets and raises no Lua error.

Not compared here, because they are bridge-wide and belong to lua_api_surface: the metatable keys (QUESTIONS
lua.bridge.metakeys.001) and the class-table members that are Java values (userdata, userdata-int, userdata-decimal), and
`getClass` in a method list.

Exit status 0: no difference; 1: differences; 2: bad golden; 3: cannot run here. Python 3.11+, standard library only.
"""
import argparse
import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
ENGINE = engine_out(ROOT) / "lua_audio_surface.jsonl"
GOLDEN_API_DUMP = ROOT / ".local" / "golden" / "api_dump"
GOLDEN_SIGNATURES = ROOT / ".local" / "golden" / "api_signatures"
BLOCKED = 3

# The 13 classes of the oracle's signature run that belong to the sound surface (spec S1, sound_signatures).
SIGNATURE_CLASSES = [
    "fmod.fmod.FMODDebugEventPlayer", "fmod.fmod.FMODSoundBank", "fmod.fmod.FMODSoundEmitter", "zombie.AmbientStreamManager",
    "zombie.GameSounds", "zombie.SoundManager", "zombie.WorldSoundManager", "zombie.audio.DummySoundBank",
    "zombie.audio.GameSound", "zombie.audio.MusicIntensityConfig", "zombie.audio.MusicIntensityEvents",
    "zombie.audio.MusicThreatConfig", "zombie.radio.ZomboidRadio",
]
# Related classes whose names are checked too (the emitter and ambient family, the handle and the kinds).
RELATED_CLASSES = [
    "fmod.fmod.EmitterType", "fmod.fmod.FMODAudio", "zombie.BaseAmbientStreamManager", "zombie.audio.BaseSoundEmitter",
    "zombie.audio.DummySoundEmitter", "zombie.audio.GameSoundClip", "zombie.characters.CharacterSoundEmitter",
    "zombie.characters.DummyCharacterSoundEmitter",
]
NAME_CLASSES = SIGNATURE_CLASSES + RELATED_CLASSES
GLOBAL_FUNCTIONS = [
    "getSoundManager", "getFMODSoundBank", "getBaseSoundBank", "getAmbientStreamManager", "getWorldSoundManager",
    "getZomboidRadio", "getRadioAPI", "getSLSoundManager", "getFMODEventPathList", "isSoundPlaying", "stopSound",
    "pauseSoundAndMusic", "resumeSoundAndMusic", "playServerSound", "sendPlaySound", "addSound", "AddWorldSound",
    "reloadSoundFiles", "testSound", "doLoadSoundbanks", "SadisticMusicDirectorTick", "getAllVoiceStyles",
    "getVoiceStylesInstance",
]
EVENTS = ["OnLoadSoundBanks", "OnAmbientSound", "OnThunderEvent", "OnWorldSound", "OnLoadRadioScripts", "OnRadioInteraction"]
# Facts of the pinned build the golden must show (spec S1, S4): 284 public signatures in the 13 classes.
EXPECTED_PUBLIC_SIGNATURES = 284
EXPECTED_LOADER = {"voices": 14, "footsteps": 2}
JAVA_VALUE_KINDS = ("userdata", "userdata-int", "userdata-decimal")


def load_surface_compare():
    """The name comparison of lua_api_surface, loaded from its file (one copy of the functions)."""
    path = ROOT / "tools" / "parity" / "lua_api_surface" / "compare.py"
    spec = importlib.util.spec_from_file_location("lua_api_surface_compare", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


SURFACE = load_surface_compare()


def read_lines(path):
    return SURFACE.read_lines(path)


def sound_subset(rows):
    """The lines of the sound surface: its classes, their class tables, the sound globals and events."""
    wanted_classes = set(NAME_CLASSES)
    keep = []
    for row in rows:
        kind = row.get("kind")
        if kind == "class" and row["class"] in wanted_classes:
            keep.append(without_getclass(row))
        elif kind == "classtable" and row["class"] in wanted_classes:
            keep.append(without_java_values(row))
        elif kind == "global_function" and row["name"] in GLOBAL_FUNCTIONS:
            keep.append(row)
        elif kind == "event" and row["name"] in EVENTS:
            keep.append(row)
    return keep


def without_getclass(row):
    row = dict(row)
    row["methods"] = [name for name in row["methods"] if name != "getClass"]
    row["meta_keys"] = []
    return row


def without_java_values(row):
    row = dict(row)
    row["members"] = [m for m in row["members"] if m.split(":")[-1] not in JAVA_VALUE_KINDS]
    return row


def golden_problems(subset):
    want = {"class": len(NAME_CLASSES), "global_function": len(GLOBAL_FUNCTIONS), "event": len(EVENTS)}
    counts = {kind: sum(1 for r in subset if r["kind"] == kind) for kind in want}
    return [f"golden has {counts[k]} {k} lines for the sound surface, expected {n}" for k, n in want.items() if counts[k] != n]


def split_signature(sig):
    """(name, is_static) of a golden signature text such as `public static void a.B.name(int)`."""
    head = sig.split("(")[0]
    return head.split(".")[-1], " static " in f" {head} "


def golden_signatures(rows):
    """{class: set of (name, params)} of the public methods of the 13 classes."""
    found = {}
    for row in rows:
        if row.get("kind") == "signatures" and row["class"] in SIGNATURE_CLASSES:
            found[row["class"]] = {
                (split_signature(m["sig"])[0], tuple(m["p"])) for m in row["methods"] if m["sig"].startswith("public")
            }
    return found


def engine_signatures(rows):
    found = {}
    for row in rows:
        if row.get("kind") == "implemented":
            found[row["class"]] = {(o["name"], tuple(o["params"])) for o in row["overloads"]}
    return found


def compare_signatures(golden, engine):
    out, report = [], []
    for name in SIGNATURE_CLASSES:
        want, got = golden.get(name, set()), engine.get(name, set())
        report.append((name, len(got & want), len(want)))
        for method, params in sorted(got - want):
            out.append(f"signature {name}: the engine implements {method}({', '.join(params)}), which the oracle's class lacks")
    return out, report


def compare_loader(rows):
    loaders = [r for r in rows if r.get("kind") == "loader"]
    if not loaders:
        return ["loader: the engine file has no loader line"]
    loader = loaders[-1]
    if not loader["ran"]:
        return None
    out = []
    if loader["lua_error"]:
        out.append(f"loader: the shipped Lua's sound bank loader raised: {loader['lua_error']}")
    for key, want in EXPECTED_LOADER.items():
        if loader[key] != want:
            out.append(f"loader: {key} {loader[key]}, expected {want}")
    return out


def report_lines(golden_subset, engine_subset, signature_report, loader_problems):
    lines = list(SURFACE.agreement(golden_subset, engine_subset))
    implemented = sum(n for _, n, _ in signature_report)
    total = sum(t for _, _, t in signature_report)
    lines.append(f"agreement signatures: implemented by hand {implemented}/{total}, the rest are placeholders")
    for name, n, t in signature_report:
        lines.append(f"  {name.rsplit('.', 1)[-1]}: {n}/{t}")
    lines.append("agreement loader: " + ("not run (no installed Lua)" if loader_problems is None else "ran"))
    return lines


def self_test(golden_rows, signature_rows):
    golden = sound_subset(golden_rows)
    assert not SURFACE.compare_surface(golden, golden), "golden differs from itself"
    broken = json.loads(json.dumps(golden))
    victim = next(r for r in broken if r["kind"] == "class" and r["methods"])
    victim["methods"].pop()
    assert any("methods differ" in d for d in SURFACE.compare_surface(golden, broken)), "a removed method is not seen"
    golden_sigs = golden_signatures(signature_rows)
    assert sum(len(v) for v in golden_sigs.values()) == EXPECTED_PUBLIC_SIGNATURES
    assert not compare_signatures(golden_sigs, golden_sigs)[0]
    extra = {k: set(v) | {("noSuchMethod", ())} for k, v in golden_sigs.items()}
    assert compare_signatures(golden_sigs, extra)[0], "an extra signature is not seen"
    print("self-test ok")
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--golden", type=Path)
    ap.add_argument("--engine", type=Path, default=ENGINE)
    ap.add_argument("--signatures-golden", type=Path)
    ap.add_argument("--show", type=int, default=30)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    golden_dir = args.golden or SURFACE.latest_valid_run(GOLDEN_API_DUMP)
    signatures_dir = args.signatures_golden or SURFACE.latest_valid_run(GOLDEN_SIGNATURES)
    if golden_dir is None or signatures_dir is None:
        print("BLOCKED: no valid api_dump or api_signatures golden run")
        return BLOCKED
    golden_rows = read_lines(golden_dir / "snapshots.jsonl")
    signature_rows = read_lines(signatures_dir / "snapshots.jsonl")
    golden_subset = sound_subset(golden_rows)
    problems = golden_problems(golden_subset)
    golden_sigs = golden_signatures(signature_rows)
    total = sum(len(v) for v in golden_sigs.values())
    if total != EXPECTED_PUBLIC_SIGNATURES:
        problems.append(f"golden has {total} public sound signatures, expected {EXPECTED_PUBLIC_SIGNATURES}")
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 2
    if args.self_test:
        return self_test(golden_rows, signature_rows)
    if not args.engine.is_file():
        print(f"BLOCKED: {args.engine} does not exist; run the lua_audio_probe example")
        return BLOCKED
    engine_rows = read_lines(args.engine)
    engine_subset = sound_subset(engine_rows)
    differences = SURFACE.compare_surface(golden_subset, engine_subset)
    signature_differences, signature_report = compare_signatures(golden_sigs, engine_signatures(engine_rows))
    differences += signature_differences
    loader_problems = compare_loader(engine_rows)
    differences += loader_problems or []
    for line in report_lines(golden_subset, engine_subset, signature_report, loader_problems):
        print(line)
    implemented = sum(n for _, n, _ in signature_report)
    print(f"{len(differences)} differences")
    for line in differences[: args.show]:
        print("  " + line)
    print(f"result: {len(NAME_CLASSES)} classes, {len(GLOBAL_FUNCTIONS)} globals, {len(EVENTS)} events by name; "
          f"{implemented}/{total} signatures implemented; {len(differences)} differences")
    return 1 if differences else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
