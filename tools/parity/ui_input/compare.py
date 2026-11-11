#!/usr/bin/env python3
"""Compares the input and focus of the engine with the recorded runs of the stock client (harness ui_input; interface step U4).

    python3 tools/parity/ui_input/compare.py --engine DIR [--expected FILE] [--ui-runs DIR]
    python3 tools/parity/ui_input/compare.py --self-test

DIR is the folder `ui_input_probe` wrote (README): `mod_output.jsonl` in the format of the stock probe mod. The stock side is the recorded runs under
`.local/ui` (never committed): the newest run that holds each probe script. Two checks:

1. the verdict of every ledger row of `tests/oracle/ui/check_A.py` that the input scripts feed (`ui.input.*`, `ui.joypad.*` and the pointer rows of the
   element tree) on the engine run against the verdict on the stock runs;
2. the probe rows of every script the engine ran against the stock's rows, one by one (numbers as 32-bit floats); the scripts whose rows count frames
   or read the clock (the stock's frames are wall time and its input arrives through a separate process, the engine's are a fixed step) are compared by
   verdict only.

`--expected FILE` (default `expected.txt` beside this script) lists ledger rows the harness cannot judge yet, one per line:
`<ledger id> | until <what>`. A listed row that the engine judges as the stock does is stale and fails the run. Exit status 0: no unexcused
difference; 1: differences; 3: engine files or stock runs missing (blocked). Python 3.11+, standard library only.
"""
import argparse
import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TREE_COMPARE = ROOT / "tools" / "parity" / "ui_tree" / "compare.py"
BLOCKED = 3
# The ledger rows these scripts feed: the input rules, the controller rules and the element tree's pointer rules.
ROW_PREFIXES = ("ui.input.", "ui.joypad.", "ui.tree.hit.", "ui.tree.callback.001")
# The scripts the engine runs: the input and controller scripts that need no game world.
SCRIPTS = (
    "A_input_mouse_state.lua", "A_input_down_dispatch.lua", "A_input_outside.lua", "A_input_results.lua", "A_input_double_click.lua",
    "A_input_capture.lua", "A_input_move.lua", "A_input_mouseover.lua", "A_input_wheel.lua", "A_input_extra_buttons.lua",
    "A_input_keyboard_events.lua", "A_input_wantkeyevents.lua", "A_input_keybindings.lua", "A_input_keynames.lua", "A_input_textentry.lua",
    "A_input_text_gating.lua", "A_input_players.lua", "A_joypad_api_shape.lua", "A_joypad_character_bindings.lua", "A_tree_callbacks.lua",
)
# Scripts whose rows hold frame numbers, counts of held frames or clock times: the engine's frames are a fixed step and the stock's input comes through
# another process, so only the verdicts of their rows are compared.
TIMING_SCRIPTS = {
    "A_input_double_click.lua", "A_input_extra_buttons.lua", "A_input_keyboard_events.lua", "A_input_wantkeyevents.lua",
}


def load_tree_compare():
    spec = importlib.util.spec_from_file_location("tree_compare", TREE_COMPARE)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_rows_in_order(path):
    """{script: [(tag, data)]} with every row kept in order (a tag may repeat)."""
    rows, current = {}, None
    for line in Path(path).read_text().splitlines():
        row = json.loads(line)
        kind = row.get("kind")
        if kind == "script_start":
            current = row["script"]
            rows[current] = []
        elif kind == "probe" and current:
            rows[current].append((row["tag"], row["d"]))
        elif kind == "script_end":
            current = None
    return rows


def stock_rows_in_order(runs, tree):
    """The rows of each script from the newest stock run that holds it."""
    found = {}
    for folder, _ in runs:
        for script, data in load_rows_in_order(folder / "mod_output.jsonl").items():
            found.setdefault(script, data)
    return found


def compare_rows(tree, ours, stock):
    differences = []
    for script, rows in ours.items():
        if script in TIMING_SCRIPTS:
            continue
        if script not in stock:
            differences.append(f"rows {script}: the stock runs have no such script")
            continue
        want = stock[script]
        if len(want) != len(rows):
            differences.append(f"rows {script}: {len(rows)} rows, the stock has {len(want)}")
        for (tag, data), (want_tag, want_data) in zip(rows, want):
            if tag != want_tag or not tree.same_data(want_data, data):
                differences.append(f"rows {script} {tag}: stock {json.dumps(want_data)[:200]} engine {json.dumps(data)[:200]}")
    return differences


def verdicts(tree, checker, run_dir):
    run = checker.Run(str(run_dir))
    run.dir = str(run_dir)
    out = {}
    for ledger, _rule, check in checker.CHECKS:
        if not ledger.startswith(ROW_PREFIXES):
            continue
        try:
            out[ledger] = check(run)
        except Exception as error:  # a malformed row is a check that sees nothing, as in the checker itself
            out[ledger] = ("NOT-OBSERVED", f"checker error {type(error).__name__}: {error}")
    return out


def self_test(tree):
    assert tree.same_data({"x": 0.1}, {"x": 0.10000000149011612})
    assert tree.read_expected(Path(__file__).with_name("expected.txt"))
    print("self-test ok")
    return 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--expected", type=Path, default=Path(__file__).with_name("expected.txt"))
    parser.add_argument("--ui-runs", type=Path, default=ROOT / ".local" / "ui")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    tree = load_tree_compare()
    if args.self_test:
        return self_test(tree)
    runs = tree.stock_runs(args.ui_runs)
    engine_file = args.engine / "mod_output.jsonl" if args.engine else None
    if not engine_file or not engine_file.is_file() or not runs:
        print(f"BLOCKED: the engine rows {engine_file} or the stock runs under {args.ui_runs} are missing")
        return BLOCKED
    ours = load_rows_in_order(engine_file)
    stock = stock_rows_in_order(runs, tree)
    missing = [script for script in SCRIPTS if script not in stock]
    if missing:
        print(f"BLOCKED: no stock run holds the scripts {missing}")
        return BLOCKED
    checker = tree.load_checker()
    scratch = ROOT / ".local" / "parity-runner" / "ui_input_stock"
    ours_verdicts = verdicts(tree, checker, args.engine)
    stock_verdicts = verdicts(tree, checker, tree.merged_stock_folder(runs, scratch))
    try:
        expected = tree.read_expected(args.expected)
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    differences, excused_seen = tree.compare_verdicts(ours_verdicts, stock_verdicts, expected)
    counts = {}
    for status, _message in ours_verdicts.values():
        counts[status] = counts.get(status, 0) + 1
    print("engine verdicts of the input rows: " + ", ".join(f"{k} {v}" for k, v in sorted(counts.items())))
    differences += compare_rows(tree, ours, stock)
    print(f"{len(differences)} differences and {len(excused_seen)} rows excused as expected")
    for line in differences[:40]:
        print("  " + line)
    for ledger in sorted(excused_seen):
        print(f"  EXCUSED {ledger} {expected[ledger]}")
    stale = []
    for ledger in sorted(set(expected) - excused_seen):
        stale.append(ledger)
        print(f"  stale expected entry (the row is judged now, remove it): {ledger}")
    for ledger, (status, _m) in ours_verdicts.items():
        if ledger in expected and status != "NOT-OBSERVED" and stock_verdicts.get(ledger, ("", ""))[0] == status:
            print(f"  stale expected entry (the engine judges it as the stock does): {ledger}")
            stale.append(ledger)
    print(f"result: {len(differences)} differences; {sum(counts.values())} rows judged")
    return 1 if differences or stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
