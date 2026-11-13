#!/usr/bin/env python3
"""Compares the interface element tree and the frame of the engine with the recorded runs of the stock client (harness ui_tree; interface step U1).

    python3 tools/parity/ui_tree/compare.py --engine DIR [--menu FILE] [--expected FILE] [--ui-runs DIR]
    python3 tools/parity/ui_tree/compare.py --self-test

DIR is the folder `ui_tree_probe` wrote (README): `mod_output.jsonl` in the format of the stock probe mod. The stock side is the recorded runs under
`.local/ui` (never committed): the newest run that holds each probe script of the element tree, and the menu tree capture `u0-tree-*`. Three checks:

1. the verdict of every ledger row of `tests/oracle/ui/check_A.py` (tree and widget rows) on the engine run against the verdict on the stock runs;
2. the probe rows of every script the engine ran against the stock's rows (numbers as 32-bit floats; the counts that depend on the phase of the
   10 Hz tick may differ by one, and a tick-phase `update` entry may be missing from a list of callbacks);
3. with `--menu`, the element tree of the main menu (depth, name, children, visible of every element to depth 6) against the stock capture.

`--expected FILE` (default `expected.txt` beside this script) lists ledger rows the harness cannot judge yet, one per line: `<ledger id> | until <what>`.
A listed row that matches the stock now is stale and fails the run. Exit status 0: no unexcused difference; 1: differences; 3: engine files or stock runs
missing (blocked). Python 3.11+, standard library only.
"""
import argparse
import importlib.util
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
UI_RUNS = ROOT / ".local" / "ui"
CHECKER = ROOT / "tests" / "oracle" / "ui" / "check_A.py"
BLOCKED = 3
# The probe scripts the engine runs (the element tree and the frame).
SCRIPTS = (
    "A_tree_defaults.lua", "A_tree_float.lua", "A_tree_scroll.lua", "A_tree_anchors.lua", "A_tree_visibility.lua", "A_tree_maxdraw.lua",
    "A_tree_add_remove.lua", "A_tree_zorder.lua", "A_tree_backmost_flip.lua", "A_tree_update_order.lua", "A_tree_callbacks.lua",
    "A_tree_render_order.lua", "A_tree_resize_marks.lua",
)
# The ledger rows judged here: those the tree scripts feed (the checker's ids for the element tree).
ROW_PREFIX = "ui.tree."
# Tags whose numbers measure time (the stock's wall clock against the engine's fixed frame step): not compared.
TIMING_TAGS = {"update_gaps_ms", "totals", "render_rate"}
# A key that counts updates in a window of frames: it depends on where the 10 Hz tick phase falls, so a difference of one is the same run.
COUNT_SUFFIX = "_update"
# The entry a tick-phase frame adds to a list of callbacks.
TICK_ENTRY = "update"


def load_rows(path):
    """{script: [(tag, data)]} from a probe mod output file."""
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


def stock_runs(ui_runs):
    """The stock probe runs, newest first, with the scripts each holds."""
    runs = []
    for folder in sorted(ui_runs.glob("*-probes-*"), reverse=True):
        file = folder / "mod_output.jsonl"
        if file.is_file():
            runs.append((folder, load_rows(file)))
    return runs


def stock_rows_of(runs):
    """The rows of each script from the newest stock run that holds it."""
    found = {}
    for _folder, rows in runs:
        for script, data in rows.items():
            found.setdefault(script, data)
    return found


def as_float32(value):
    return struct.unpack("f", struct.pack("f", float(value)))[0]


def same_number(a, b):
    return as_float32(a) == as_float32(b)


def same_value(key, a, b):
    """Two probe values are the same: numbers as 32-bit floats, counts of ticks within one."""
    if isinstance(a, bool) or isinstance(b, bool) or not isinstance(a, (int, float)) or not isinstance(b, (int, float)):
        return same_data(a, b)
    if key.endswith(COUNT_SUFFIX):
        return abs(a - b) <= 1
    return same_number(a, b)


def same_data(a, b):
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same_value(k, a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        a, b = [x for x in a if x != TICK_ENTRY], [x for x in b if x != TICK_ENTRY]
        return len(a) == len(b) and all(same_data(x, y) for x, y in zip(a, b))
    if isinstance(a, (int, float)) and isinstance(b, (int, float)) and not isinstance(a, bool) and not isinstance(b, bool):
        return same_number(a, b)
    return a == b


def compare_rows(ours, stock):
    differences = []
    for script, rows in ours.items():
        if script not in stock:
            differences.append(f"rows {script}: the stock runs have no such script")
            continue
        want = dict(stock[script])
        for tag, data in rows:
            if tag in TIMING_TAGS:
                continue
            if tag not in want:
                differences.append(f"rows {script} {tag}: the stock has no such row")
            elif not same_data(want[tag], data):
                differences.append(f"rows {script} {tag}: stock {json.dumps(want[tag])[:200]} engine {json.dumps(data)[:200]}")
        for tag in want:
            if tag not in dict(rows) and tag not in TIMING_TAGS:
                differences.append(f"rows {script} {tag}: the engine wrote no such row")
    return differences


def load_checker():
    spec = importlib.util.spec_from_file_location("check_A", CHECKER)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def verdicts(checker, run_dir):
    """{ledger id: (status, message)} of the tree rows on a probe run folder."""
    run = checker.Run(str(run_dir))
    run.dir = str(run_dir)
    out = {}
    for ledger, _rule, check in checker.CHECKS:
        if not ledger.startswith(ROW_PREFIX):
            continue
        try:
            out[ledger] = check(run)
        except Exception as error:  # a malformed row is a check that sees nothing, as in the checker itself
            out[ledger] = ("NOT-OBSERVED", f"checker error {type(error).__name__}: {error}")
    return out


def merged_stock_folder(runs, scratch):
    """A folder with the rows of every script of the stock runs (the newest run of each), so the checker sees every probe."""
    out = Path(scratch)
    out.mkdir(parents=True, exist_ok=True)
    kept, seen = [], set()
    for folder, _rows in runs:
        current = None
        for line in (folder / "mod_output.jsonl").read_text().splitlines():
            row = json.loads(line)
            kind = row.get("kind")
            if kind == "script_start":
                current = row["script"] if row["script"] not in seen else None
                if current:
                    seen.add(current)
                    kept.append(line)
            elif kind in ("probe", "error") and current:
                kept.append(line)
            elif kind == "script_end":
                if current:
                    kept.append(line)
                current = None
    (out / "mod_output.jsonl").write_text("\n".join(kept) + "\n")
    return out


def compare_verdicts(ours, stock, expected):
    differences, excused_seen = [], set()
    for ledger, (status, message) in ours.items():
        want_status = stock.get(ledger, ("NOT-OBSERVED", ""))[0]
        if ledger in expected:
            excused_seen.add(ledger)
            continue
        if status != want_status:
            differences.append(f"verdict {ledger}: stock {want_status}, engine {status}: {message[:160]}")
    return differences, excused_seen


def read_expected(path):
    expected = {}
    for number, raw in enumerate(Path(path).read_text().splitlines(), 1):
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        key, bar, reason = (part.strip() for part in line.partition("|"))
        if not bar or not reason.startswith("until"):
            raise ValueError(f"{path}:{number}: expected `<ledger id> | until <what>`, got {raw!r}")
        expected[key] = reason
    return expected


def oracle_tree(ui_runs):
    runs = sorted(ui_runs.glob("u0-tree-*"), reverse=True)
    for run in runs:
        rows = []
        for line in (run / "mod_output.jsonl").read_text().splitlines():
            row = json.loads(line)
            if row.get("kind") == "probe" and row.get("tag") == "tree_rows":
                rows += row["d"]["rows"]
        if rows:
            return run.name, rows
    return None, []


def compare_menu_tree(menu_file, ui_runs):
    name, stock = oracle_tree(ui_runs)
    if not stock:
        return ["menu tree: no stock tree capture recorded"], "no stock capture"
    ours = [json.loads(line) for line in Path(menu_file).read_text().splitlines()]
    elements = [row for row in ours if row.get("kind") == "element"]
    want = [(r["depth"], r["name"], r["children"], r["visible"]) for r in stock]
    got = [(e["depth"], e["name"], e["children"], e["visible"]) for e in elements]
    same = 0
    while same < min(len(want), len(got)) and want[same] == got[same]:
        same += 1
    summary = f"menu tree {same} of {len(want)} elements agree with {name} (engine {len(got)})"
    if same < len(want) or len(got) != len(want):
        return [f"menu tree: stops agreeing at element {same} (stock {want[same] if same < len(want) else None}, engine {got[same] if same < len(got) else None})"], summary
    return [], summary


def self_test():
    assert same_data({"x": 0.1}, {"x": 0.10000000149011612})
    assert not same_data({"x": 0.1}, {"x": 0.2})
    assert same_data({"par_update": 6}, {"par_update": 7}) and not same_data({"par_update": 6}, {"par_update": 8})
    assert same_data(["update", "onResize:1x1"], ["onResize:1x1"])
    assert not same_data(["a"], ["b"])
    assert read_expected(Path(__file__).with_name("expected.txt"))
    print("self-test ok")
    return 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--menu", type=Path)
    parser.add_argument("--expected", type=Path, default=Path(__file__).with_name("expected.txt"))
    parser.add_argument("--ui-runs", type=Path, default=UI_RUNS)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    runs = stock_runs(args.ui_runs)
    engine_file = args.engine / "mod_output.jsonl" if args.engine else None
    if not engine_file or not engine_file.is_file() or not runs:
        print(f"BLOCKED: the engine rows {engine_file} or the stock runs under {args.ui_runs} are missing")
        return BLOCKED
    ours = load_rows(engine_file)
    stock = stock_rows_of(runs)
    missing = [script for script in SCRIPTS if script not in stock]
    if missing:
        print(f"BLOCKED: no stock run holds the scripts {missing}")
        return BLOCKED
    checker = load_checker()
    scratch = ROOT / ".local" / "parity-runner" / "ui_tree_stock"
    ours_verdicts = verdicts(checker, args.engine)
    stock_verdicts = verdicts(checker, merged_stock_folder(runs, scratch))
    try:
        expected = read_expected(args.expected)
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    differences, excused_seen = compare_verdicts(ours_verdicts, stock_verdicts, expected)
    counts = {}
    for status, _message in ours_verdicts.values():
        counts[status] = counts.get(status, 0) + 1
    print("engine verdicts of the tree rows: " + ", ".join(f"{k} {v}" for k, v in sorted(counts.items())))
    differences += compare_rows(ours, stock)
    menu_summary = ""
    if args.menu:
        menu_differences, menu_summary = compare_menu_tree(args.menu, args.ui_runs)
        differences += menu_differences
        print(menu_summary)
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
    print(f"result: {len(differences)} differences; {sum(counts.values())} rows judged; {menu_summary}")
    return 1 if differences or stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
