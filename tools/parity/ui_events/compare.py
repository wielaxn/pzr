#!/usr/bin/env python3
"""Compares the client events of the engine with the recorded runs of the stock client (harness ui_events; interface step U5).

    python3 tools/parity/ui_events/compare.py --engine DIR [--expected FILE] [--ui-runs DIR]
    python3 tools/parity/ui_events/compare.py --self-test

DIR is the folder `ui_options_probe` wrote (README): `mod_output.jsonl`, `client.log`, `client_options.ini` in the format of the stock probe mod. The stock side is the recorded
runs under `.local/ui` (never committed). Two checks:

1. the verdict of every rule of `tests/oracle/ui/check_C.py` in `RULES` (the names of the events, the dispatch rules E3 to E9, the error rule E7, the menu frame events B6 and
   B22m, the frame rate B20 and B22b) on the engine run against the verdict on the stock runs;
2. the rows of the probes that do not count frames or read the clock (`ROW_SCRIPTS`), tag by tag; the lists of event names are compared as sets (the order of the table is
   the engine's own hash order).

Exit status 0: no unexcused difference; 1: differences; 3: engine files or stock runs missing (blocked). Python 3.11+, standard library only.
"""
import argparse
import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OPTIONS_COMPARE = ROOT / "tools" / "parity" / "ui_options" / "compare.py"
BLOCKED = 3
RULES = (
    "E1", "E1b", "E2", "E3", "E3b", "E4a", "E4b", "E4c", "E5a", "E5b", "E7", "E8", "E9a", "E9b", "B6", "B22m", "B20", "B22b",
)
# The probes whose rows hold no frame numbers or clock times.
ROW_SCRIPTS = ("C_menu_event_names.lua", "C_event_dispatch.lua", "C_event_error_listener.lua", "C_event_trigger_overload.lua")
# The rows whose lists are sets: the names of the events.
SET_TAGS = ("event_names_1", "event_names_2", "event_names_3", "event_names_4")
# The rows that hold the text of an error with the stack of the host: only the beginning is compared.
ERROR_TEXT_TAGS = ("event_trigger_overload",)
ERROR_TEXT_PREFIX = 60


def load_options_compare():
    spec = importlib.util.spec_from_file_location("ui_options_compare", OPTIONS_COMPARE)
    module = importlib.util.module_from_spec(spec)
    sys.modules["ui_options_compare"] = module
    spec.loader.exec_module(module)
    return module


# The events the probes of the same Lua world made before this one (`PzrC_...`): they are in the stock's lists and in its count, not in the engine's.
PROBE_EVENT_PREFIX = "PzrC_"


def without_probe_events(rows):
    """The rows of the names probe with the events the probes made left out of the lists and the count."""
    rows = dict(rows)
    made = 0
    for tag in SET_TAGS:
        if isinstance(rows.get(tag), list):
            kept = [name for name in rows[tag] if not name.startswith(PROBE_EVENT_PREFIX)]
            made += len(rows[tag]) - len(kept)
            rows[tag] = kept
    if isinstance(rows.get("events_table"), dict):
        rows["events_table"] = {**rows["events_table"], "count": rows["events_table"]["count"] - made}
    return rows


def comparable(tag, data):
    if tag in SET_TAGS and isinstance(data, list):
        return sorted(data)
    if tag in ERROR_TEXT_TAGS and isinstance(data, dict):
        return {key: (value[:ERROR_TEXT_PREFIX] if isinstance(value, str) and key.startswith("err") else value) for key, value in data.items()}
    return data


def compare_rows(options, ours_file, stock_runs):
    differences = []
    for script in ROW_SCRIPTS:
        stock = {}
        for folder in stock_runs:
            stock = options.rows_of(folder / "mod_output.jsonl", script)
            if stock:
                break
        ours = options.rows_of(ours_file, script)
        if script == "C_menu_event_names.lua":
            stock, ours = without_probe_events(stock), without_probe_events(ours)
        if not stock:
            differences.append(f"rows {script}: the stock runs have no such script")
            continue
        for tag, want in stock.items():
            if tag not in ours:
                differences.append(f"rows {script} {tag}: the engine wrote none")
            elif not options.same_data(comparable(tag, want), comparable(tag, ours[tag])):
                differences.append(f"rows {script} {tag}: stock {json.dumps(want)[:150]} engine {json.dumps(ours[tag])[:150]}")
    return differences


def self_test(options):
    assert comparable("event_names_1", ["b", "a"]) == ["a", "b"]
    assert options.read_expected(Path(__file__).with_name("expected.txt")) == {}
    print("self-test ok")
    return 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--expected", type=Path, default=Path(__file__).with_name("expected.txt"))
    parser.add_argument("--ui-runs", type=Path, default=ROOT / ".local" / "ui")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    options = load_options_compare()
    if args.self_test:
        return self_test(options)
    if not args.engine or not (args.engine / "mod_output.jsonl").is_file():
        print(f"BLOCKED: the engine rows under {args.engine} are missing")
        return BLOCKED
    expected = options.read_expected(args.expected)
    stock = options.stock_verdicts(args.ui_runs)
    ours = options.run_checker(args.engine)
    differences, excused, stale = options.compare_rules(ours, stock, expected, rules=RULES)
    judged = sum(1 for rule in RULES if ours.get(rule, ("NOT-OBSERVED",))[0] != "NOT-OBSERVED")
    print(f"engine verdicts: {judged} of {len(RULES)} rules judged, {len(excused)} excused")
    stock_runs = sorted(args.ui_runs.glob("s1-probes-*"), reverse=True) + sorted(args.ui_runs.glob("s[2-9]*-probes-*"), reverse=True)
    differences += compare_rows(options, args.engine / "mod_output.jsonl", stock_runs)
    for line in differences[:40]:
        print("  " + line)
    for rule in sorted(excused):
        print(f"  EXCUSED {rule} {expected[rule]}")
    for rule in stale:
        print(f"  stale expected entry (the engine judges it as the stock does): {rule}")
    print(f"result: {len(differences)} differences")
    return 1 if differences or stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
