#!/usr/bin/env python3
"""Compares the client Lua boot of the engine with the recorded runs of the stock client (harness ui_boot_main_menu; interface step U0).

    python3 tools/parity/ui_boot_main_menu/compare.py --engine FILE [--expected FILE] [--ui-runs DIR] [--show N]
    python3 tools/parity/ui_boot_main_menu/compare.py --self-test

The engine file is written by `cargo run -p pz-lua-api --release --example ui_boot_probe` (README). The stock side is the recorded runs
under `.local/ui` (never committed): the globals probe, the census runs, the client log, the census tables and the menu tree probe. The checks:
the events fired, the load result, the names of `Events`, the globals, the engine names of the boot and menu-idle phases, the interface tree.

`--expected FILE` (kept under `.local/`, never committed) lists differences that wait for a later interface step, one per line:
`<key> | until <what closes it>`; `#` starts a comment; the key is the first two words of a difference line. A listed difference is excused and
counted; a listed entry that no longer differs is stale and fails the run. Exit status 0: no unexcused difference; 1: differences;
3: the engine file or a stock run is missing (blocked). Python 3.11+, standard library only.
"""
import argparse
import csv
import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402

ENGINE = engine_out(ROOT) / "ui_boot_main_menu.jsonl"
UI_RUNS = ROOT / ".local" / "ui"
BLOCKED = 3
# How many events fire before the main menu is idle (the first rows of the census `evseq`, spec/ui/boot-and-flow.md B6).
BOOT_EVENTS = 8
# The Events names of the stock at the main menu (spec/ui/events.md E1).
EVENT_NAMES_AT_MENU = 270
# Boot log lines of the stock between these two markers hold the warnings of the Lua load (spec/ui/boot-and-flow.md B2).
LOAD_START, LOAD_END = "Loading Lua", "Loading models and animations"
WARNING = re.compile(r'WARN : Lua\s+f:\d+ at Lua\(Vanilla\)\.(\S+)\s*> require\("([^"]+)"\) failed')
# Census phases whose names the boot must answer (spec/ui/call-census.md).
BOOT_PHASES = ("boot", "menu_idle")
# The step that owns a name, by class (the table of the roadmap entry; docs/plans/agent-queue.md "User interface").
STEP_BY_CLASS = [
    (("UIElement", "UITextBox2", "UI3DModel", "UIWorldMap", "UIWorldMapV3", "UIManager", "UITransition"), "U1/U2 element tree, frame and drawing"),
    (("TextManager", "AngelCodeFont", "Texture", "Translator", "Language", "ColorInfo", "Color", "ImmutableColor", "Colors", "Item"),
     "U3 textures, fonts and text"),
    (("Keyboard", "Mouse", "JoypadButton", "JoypadAxis1d", "JoypadAxis2d", "CharacterJoypadButtonBinding", "CharacterJoypadAxis2dBinding",
      "KeybindId", "CharacterInputBindingSet", "getKeyName", "isJoypadConnected", "getButtonCount"), "U4 input and focus"),
    (("Core", "SystemDisabler", "GameWindow", "SandboxOptions", "ServerOptions", "ServerSettingsManager", "BooleanSandboxOption",
      "DoubleSandboxOption", "EnumSandboxOption", "IntegerSandboxOption", "StringSandboxOption", "BooleanServerOption", "IntegerServerOption",
      "DoubleServerOption", "StringServerOption", "VoiceManager", "getFullSaveDirectoryTable", "getModDirectoryTable", "log"), "U5 options and events"),
    (("SurvivorFactory", "SurvivorDesc", "HumanVisual", "HairStyles", "HairStyle", "VoiceStyle", "CharacterTraitDefinition",
      "CharacterProfessionDefinition", "CharacterProfession", "ObservationFactory", "PerkFactory", "IsoSurvivor", "IsoPlayer", "MapGroups",
      "MainScreenState", "TermsOfServiceState", "CreditsRole", "CreditsRoleGroup", "CreditsName", "GameMode", "Hook", "MapSymbolDefinitions",
      "AttachedLocation", "MusicIntensityConfig", "MusicThreatConfig", "getAllHairStyles", "getAllBeardStyles", "getAllVoiceStyles",
      "getLatestSave"), "U6 game states and character creation"),
]


def read_jsonl(path):
    rows = []
    for line in Path(path).read_text().splitlines():
        if line.strip():
            try:
                rows.append(json.loads(line))
            except ValueError:
                continue
    return rows


def newest(pattern, must_have=None):
    """The newest run folder under .local/ui matching `pattern` whose mod_output.jsonl holds a probe/row kind `must_have`."""
    for run in sorted(UI_RUNS.glob(pattern), reverse=True):
        out = run / "mod_output.jsonl"
        if not out.is_file():
            continue
        if must_have is None or any(must_have in line for line in out.read_text().splitlines()[:0] or open(out)):
            return run
    return None


def oracle_globals(run):
    rows = {}
    for row in read_jsonl(run / "mod_output.jsonl"):
        if row.get("kind") == "probe" and row.get("tag") == "globals_chunk":
            for entry in row["d"]["rows"]:
                name, kind, size, cls = (list(entry) + [None] * 4)[:4]
                rows[name] = {"type": kind, "size": None if size is None else str(size), "class": (cls or "").removeprefix("class ")}
    return rows


def oracle_events(run):
    for row in read_jsonl(run / "mod_output.jsonl"):
        if row.get("kind") == "evseq":
            return [name for name, _count, _frame in row["seq"]]
    return []


def oracle_load_warnings(run):
    inside, found = False, set()
    for line in (run / "client.log").read_text(errors="replace").splitlines():
        if LOAD_START in line and "General" in line:
            inside = True
        elif LOAD_END in line:
            break
        elif inside and (match := WARNING.search(line)):
            found.add((match.group(1), match.group(2)))
    return found


def oracle_tree(run):
    rows = []
    for row in read_jsonl(run / "mod_output.jsonl"):
        if row.get("kind") == "probe" and row.get("tag") == "tree_rows":
            rows += row["d"]["rows"]
    return rows


def census_names():
    """The engine names the stock called in the boot and menu-idle phases: set of (group, class, name)."""
    wanted = set()
    with open(UI_RUNS / "census-full.tsv", newline="") as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            if row["group"] in ("M", "S", "G") and any(float(row[p] or 0) > 0 for p in BOOT_PHASES):
                wanted.add((row["group"], row["class"].rsplit(".", 1)[-1], row["name"]))
    return wanted


def step_of(label):
    cls = label.split(".")[0]
    for classes, step in STEP_BY_CLASS:
        if cls in classes:
            return step
    return "unowned"


def by_kind(rows):
    out = {}
    for row in rows:
        out.setdefault(row["kind"], []).append(row)
    return out


def compare_events(ours, stock):
    got = ours.get("event_sequence", [{}])[0].get("names", [])
    want = stock[:BOOT_EVENTS]
    if got == want:
        return []
    return [f"events sequence: stock {want} engine {got}"]


def compare_load(ours, warnings):
    boot = ours["boot"][0]
    out = []
    if boot["failed"]:
        out.append(f"load failed: {boot['failed']} of {boot['files']} files failed: {[r['path'] for r in ours.get('file_error', [])][:5]}")
    got = {(Path(r["requirer"]).name, r["module"]) for r in ours.get("missing_require", [])}
    want = {(Path(name.replace(".lua", "")).name + ".lua" if False else name, module) for name, module in warnings}
    got_names = {(name.split("/")[-1], module) for name, module in got}
    for name, module in sorted(want - got_names):
        out.append(f"load missing_require: stock warns {name} requires {module}; engine does not")
    for name, module in sorted(got_names - want):
        out.append(f"load missing_require: engine warns {name} requires {module}; stock does not")
    return out


def compare_events_table(ours):
    count = ours.get("events_table", [{}])[0].get("names")
    return [] if count == EVENT_NAMES_AT_MENU else [f"events_table names: stock {EVENT_NAMES_AT_MENU} engine {count}"]


def compare_globals(ours, stock):
    got = {r["name"]: r for r in ours.get("global", [])}
    out = []
    for name in sorted(set(stock) - set(got)):
        out.append(f"global {name}: missing in engine (stock type {stock[name]['type']})")
    for name in sorted(set(got) - set(stock)):
        out.append(f"global {name}: extra in engine (type {got[name]['type']})")
    for name in sorted(set(stock) & set(got)):
        for field in ("type", "size", "class"):
            want, have = stock[name][field] or "", got[name].get(field) or ""
            if want != have and not (field == "size" and stock[name]["type"] != "table"):
                out.append(f"global {name}: {field} stock {want!r} engine {have!r}")
    return out, len(set(stock) & set(got)), len(stock)


def compare_names(ours):
    """(differences, table lines): the census names of the boot phases by how the engine answers them."""
    implemented = {}
    for row in ours.get("implemented_class", []):
        simple = row["class"].rsplit(".", 1)[-1]
        implemented[simple] = set(row["methods"]) | set(row["statics"])
    implemented["List"] = implemented.get("ArrayList", set())
    functions = set(ours.get("implemented_globals", [{"names": []}])[0]["names"])
    not_yet = {r["name"]: r for r in ours.get("not_yet", [])}
    out, counts, unanswered = [], Counter(), {}
    for placeholder in ours.get("placeholder", []):
        out.append(f"names placeholder {placeholder['name']}: called {placeholder['calls']} times and nobody answers it")
    for group, cls, name in sorted(census_names()):
        label = name if group == "G" else f"{cls}.{name}"
        if (group == "G" and name in functions) or (group != "G" and name in implemented.get(cls, ())):
            counts["answered by hand-written code"] += 1
        elif label in not_yet:
            counts["answered as not yet"] += 1
        else:
            counts["not called by the boot (placeholder or not-yet answer when called)"] += 1
            unanswered.setdefault(step_of(label), []).append(label)
    lines = [f"  {count:5d} {kind}" for kind, count in counts.items()]
    for step, labels in sorted(unanswered.items()):
        lines.append(f"  {len(labels):5d} census names not called by the boot, owned by {step}")
    by_step = Counter(step_of(name) for name in not_yet)
    for step, count in sorted(by_step.items()):
        lines.append(f"  {count:5d} not-yet names the boot called, owned by {step}")
    return out, lines


def compare_tree(ours, stock_rows):
    elements = ours.get("element", [])
    screen = ours.get("main_screen", [{}])[0]
    out = []
    if not screen.get("instance"):
        out.append("tree main_screen: the Lua global MainScreen.instance does not exist")
    if not stock_rows:
        return out, ["  no stock tree recorded (run tests/oracle/ui/probes/U0_menu_tree.lua)"]
    stock_main = [r for r in stock_rows if r["name"] == "MainScreen"]
    ours_main = [e for e in elements if e["name"] == "MainScreen"]
    lines = [f"  stock: {len(stock_rows)} elements to depth 6; MainScreen children {stock_main[0]['children'] if stock_main else '?'}",
             f"  engine: {len(elements)} elements to depth 6; MainScreen children {ours_main[0]['children'] if ours_main else '?'}"]
    want = [(r["depth"], r["name"], r["children"], r["visible"]) for r in stock_rows]
    got = [(e["depth"], e["name"], e["children"], e["visible"]) for e in elements]
    same = 0
    while same < min(len(want), len(got)) and want[same] == got[same]:
        same += 1
    lines.append(f"  the tree from the root list agrees (depth, name, children, visible) for the first {same} of {len(want)} stock elements")
    if same < len(want):
        out.append(f"tree subtree: the engine's tree stops agreeing at element {same} of {len(want)} (stock {want[same]}, engine {got[same] if same < len(got) else None})")
    if not ours.get("main_screen_element", [{}])[0].get("in_root_list"):
        out.append("tree root_list: MainScreen is not in the root list of the interface manager")
    return out, lines


# --- expected differences (the same scheme as the harness lua_boot_globals) ---

def difference_key(line):
    words = line.split()
    return " ".join(w.rstrip(":") for w in words[:2])


def read_expected(path):
    expected = {}
    if path is None or not Path(path).is_file():
        return expected
    for number, raw in enumerate(Path(path).read_text().splitlines(), 1):
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        key, bar, reason = (part.strip() for part in line.partition("|"))
        if not bar or not reason.startswith("until"):
            raise ValueError(f"{path}:{number}: expected `<key> | until <what>`, got {raw!r}")
        expected[key] = reason
    return expected


def split_expected(differences, expected):
    unexcused, excused, seen = [], [], set()
    for line in differences:
        key = difference_key(line)
        if key in expected:
            excused.append((line, expected[key]))
            seen.add(key)
        else:
            unexcused.append(line)
    return unexcused, excused, sorted(set(expected) - seen)


def self_test():
    shown = ["global A: size stock '1' engine '2'", "events sequence: x", "global B: missing in engine (stock type table)"]
    assert [difference_key(line) for line in shown] == ["global A", "events sequence", "global B"]
    unexcused, excused, stale = split_expected(shown, {"global A": "until x", "global C": "until y"})
    assert unexcused == shown[1:] and [line for line, _ in excused] == shown[:1] and stale == ["global C"]
    assert WARNING.search('WARN : Lua          f:0 at Lua(Vanilla).corpseStorageCheck.lua > require("ISUI/ISContextMenu") failed').groups() == (
        "corpseStorageCheck.lua", "ISUI/ISContextMenu")
    assert step_of("TextManager.MeasureStringX").startswith("U3") and step_of("Nonsense.x") == "unowned"
    print("self-test ok")
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--engine", type=Path, default=ENGINE)
    ap.add_argument("--expected", type=Path)
    ap.add_argument("--show", type=int, default=25)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    if args.self_test:
        return self_test()
    probes, census, tree = newest("*-probes-*"), newest("*-census-*"), newest("u0-tree-*")
    probes = next((r for r in sorted(UI_RUNS.glob("*-probes-*"), reverse=True) if "globals_chunk" in (r / "mod_output.jsonl").read_text()), None)
    if not args.engine.is_file() or probes is None or census is None or not (UI_RUNS / "census-full.tsv").is_file():
        print(f"BLOCKED: engine file {args.engine} or the recorded stock runs under {UI_RUNS} are missing")
        return BLOCKED
    ours = by_kind(read_jsonl(args.engine))
    stock_events = oracle_events(next(r for r in sorted(UI_RUNS.glob("*-census-*"), reverse=True) if oracle_events(r)))
    differences = compare_events(ours, stock_events)
    differences += compare_load(ours, oracle_load_warnings(probes))
    differences += compare_events_table(ours)
    global_differences, agree, total = compare_globals(ours, oracle_globals(probes))
    differences += global_differences
    name_differences, name_lines = compare_names(ours)
    differences += name_differences
    tree_differences, tree_lines = compare_tree(ours, oracle_tree(tree) if tree else [])
    differences += tree_differences
    boot = ours["boot"][0]
    print(f"stock runs: globals {probes.name}, census {census.name}, tree {tree.name if tree else 'none'}")
    print(f"engine: {boot['files']} files run, {boot['failed']} failed; events {ours['event_sequence'][0]['names']}")
    print(f"globals: {agree} of {total} stock globals present in the engine")
    print("names (census boot and menu-idle phases):")
    print("\n".join(name_lines))
    print("tree:")
    print("\n".join(tree_lines))
    errors = ours.get("event_error", [])
    print(f"listener errors in the boot events: {len(errors)}" + "".join(f"\n  {e['event']}: {e['message']}" for e in errors))
    for error in errors:
        differences.append(f"listener {error['event']}: {error['message']}")
    frame_errors = ours.get("frame_error", [])
    print(f"errors of the menu frames: {len(frame_errors)}" + "".join(f"\n  {e['message'][:160]}" for e in frame_errors[:5]))
    for error in frame_errors:
        differences.append(f"frame error: {error['message'].splitlines()[0]}")
    try:
        expected = read_expected(args.expected)
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    unexcused, excused, stale = split_expected(differences, expected)
    summary = f"{len(unexcused)} differences" + (f" and {len(excused)} excused as expected" if excused else "")
    print(summary)
    for line in unexcused[: args.show]:
        print("  " + line)
    reasons = Counter(reason for _line, reason in excused)
    for reason, count in reasons.most_common():
        print(f"  EXCUSED {count:4d} {reason}")
    for key in stale:
        print(f"  stale expected entry (no longer differs, remove it): {key}")
    print(f"result: {summary}; boot {boot['loaded']} of {boot['files']} files loaded; globals {agree}/{total}")
    return 1 if unexcused or stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
