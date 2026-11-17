#!/usr/bin/env python3
"""The inventory of the stock's Unit Tests (task UNIT-TESTS): checks that the catalog (catalog.py) covers exactly the tests the install's shipped Lua registers, and writes

    spec/ledger/unit_tests.tsv           one ledger row per test (ledger columns; machine fields in `notes` as key=value)
    docs/parity/stock-unit-tests.md      the inventory: how the stock defines and runs the tests, the groups, one table row per test

    python3 tools/parity/unit_tests/inventory.py --check     fail if the shipped file and the catalog differ (reads the install; never writes)
    python3 tools/parity/unit_tests/inventory.py --write     regenerate both files (statuses from the latest stock and our runs, `untested` when there is none)

`compare.py` calls `write_all` with the statuses of a comparison. Standard library only.
"""
import argparse
import re
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import catalog  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
TSV = ROOT / "spec" / "ledger" / "unit_tests.tsv"
DOC = ROOT / "docs" / "parity" / "stock-unit-tests.md"
SHIPPED_TESTS = Path("media/lua/client/Tests/TimedActionsTests.lua")
LEDGER_COLUMNS = ["id", "area", "behaviour", "tier", "status", "spec", "harness", "origin", "notes"]


def install_root():
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    return Path(cfg["install"]["oracle"])


def shipped_names():
    """The tests the shipped file registers, in file order (the identifiers only)."""
    text = (install_root() / SHIPPED_TESTS).read_text(errors="replace")
    return re.findall(r"^Tests\.([a-z0-9_]+)\s*=\s*\{", text, flags=re.M)


def check():
    shipped, known = shipped_names(), list(catalog.TESTS)
    missing = [n for n in shipped if n not in catalog.TESTS]
    extra = [n for n in known if n not in shipped]
    for name in missing:
        print(f"shipped test not in the catalog: {name}")
    for name in extra:
        print(f"catalog test the shipped file does not have: {name}")
    for name, (_, _, areas) in {**catalog.TESTS, **catalog.CONSOLE_TESTS}.items():
        for area in areas:
            if area not in catalog.AREAS:
                print(f"{name}: unknown area {area}")
                missing.append(name)
    print(f"{len(shipped)} shipped tests, {len(known)} in the catalog")
    return 0 if not missing and not extra else 1


def ledger_status(stock, ours):
    """verified: the stock passes it and ours does; otherwise specified (the stock's test defines the behaviour)."""
    return "verified" if stock == "pass" and ours == "pass" else "specified"


def tsv_rows(statuses):
    rows = []
    entries = [(n, "window", catalog.TESTS[n]) for n in catalog.TESTS] + [(n, "console", catalog.CONSOLE_TESTS[n]) for n in catalog.CONSOLE_TESTS]
    for name, kind, (group, what, areas) in entries:
        stock, ours = statuses.get(name, ("untested", "untested"))
        task = catalog.AREAS[areas[0]][1]
        notes = f"kind={kind}; group={group}; areas={','.join(areas)}; cause={areas[0]}; stock={stock}; ours={ours}; task={task}"
        rows.append([f"ui.unittests.{name}", "unit_tests", what[0].upper() + what[1:], "exact", ledger_status(stock, ours), "", "unit_tests", "clean", notes])
    return rows


def write_tsv(statuses):
    lines = ["\t".join(LEDGER_COLUMNS)] + ["\t".join(row) for row in tsv_rows(statuses)]
    TSV.write_text("\n".join(lines) + "\n")


INTRO = """# The stock's Unit Tests

Written by `python3 tools/parity/unit_tests/inventory.py --write` (and by `compare.py`); do not edit by hand. Status columns are those of the latest stock and our runs
([unit-tests-status](unit-tests-status.md) has the counts and the failures by cause). The same rows, machine readable: `spec/ledger/unit_tests.tsv`.
Found 2026-11-16 (owner): the shipped Debug Menu has a Unit Tests button; the owner wants every test of it to pass on our engine, so the suite is a built-in conformance suite.

## How the stock defines and runs them (observed from the shipped Lua; no code copied)

- **Where.** The Debug Menu (debug mode only, the Dev tab) has a **Unit Tests** button. It opens a window titled "Unit Tests" with a column of category buttons on the left, one list on the right
  and a Close button. The window registers **one category, "Timed Actions"**, so the left column has one button. (Spec: `spec/ui/debug-mode.md` DB71 to DB79.)
- **What the list is.** The category is a table of named tests, 82 of them. At the top of the list are "Run All Tests" and "Stop" buttons; below, each test has a label (its name), a **Run** button
  and a result label that starts "Untested". The list is in the order the tests were added to the table, which is the order of the shipped file (measured: the stock's list starts with
  `apply_bandage` and ends with `fishing_spear`, as the owner's screenshot shows at its end); the window's list on ours must show the same order.
- **What a test is.** Each test has a `run` step and, for one test only, a `validate` step. `run` puts the world in a known state and queues one timed action of the player: it takes a square near the player (mostly two east and two south of it; the window, door and
  fireplace tests two east and two north; the tree test two north), strips everything but the floor from it, builds the objects the test needs (a generator, a barbecue,
  a window with a frame, a trap, a plowed field...) through the engine's own object classes or through the shipped build placement, puts the items it needs in the inventory and hands, and then queues
  walking next to the object and the shipped timed action that does the thing (light, take, place, barricade, harvest...). Before each test the harness of the window restores the player's health,
  empties the inventory, takes off all clothes, empties both hands, makes the player say the test's name, and turns the build cheat off.
- **When it passes.** The runner polls the player's action queue every update. When the queue is empty the test is over: the optional `validate` step runs (only `take_generator` has one: the
  generator must be in the inventory), the window's next test starts after a pause of one second, and the player is walked back to the start square. **A test fails when the shipped Lua reports a Lua
  error while it runs** (the window replaces the global error hook the engine calls on a Lua error, which marks the running test "Fail"), or when `validate` answers false. A test passes
  ("Success (Ns)") when the queue drained and no error was reported. Most tests check nothing about the outcome: an action that ends without a Lua error is a pass, whether or not the world changed.
  A test whose action never ends stays "Started"; the window has no time limit (the Stop button empties the pending list but not the running action).
  **In debug mode the first Lua error also opens the Lua debugger and pauses the world** until Resume is pressed (measured), so the window's Run All stops at the first failing test unless that is switched off.
- **Statuses.** The result label shows `Untested` (grey), `Started` (yellow), `Success (N.Ns)` (the good colour) or `Fail (N.Ns)` (the bad colour); the seconds are the test's own time. Error text is not
  shown in the window; it is in the game's console and log, after the line `TEST: <name>` the runner prints at the start of each test.
- **Not in the window.** The same folder holds three more test files. Two global functions of the map-object test file (`MapObjectTestCampfire`, `MapObjectTestFarming`: a sprite placed in the world must
  become the shipped campfire or farming object with the right state and global object; they raise a Lua error on a wrong value), and the recipe test file's console functions (`RecipeTestAll`, `RecipeTestOne`
  walk every recipe through the crafting action and print `ERROR` lines; `RecipeTestAvailableItems`, `RecipeTestNumberOfTimes` and `RecipeTestSelectedItem` print PASSED or FAILED). They are called by hand from
  the debug console. Our harness runs the five quick ones as "console tests" (listed after the window tests); `RecipeTestAll` is not run (one crafting action per recipe, hours).

## How we run them

`python3 tools/parity/unit_tests/run_stock.py` (the stock, through `tools/oracle/ui_oracle.py`: debug mode, silent, scratch profile, resource guard, client lock; never Steam) and
`python3 tools/parity/unit_tests/run_ours.py` (our window client on a private display, `-nosound -debug`). Both run **the same Lua body** (`tests/oracle/ui/unit_tests/unit_tests_body.lua`): it plays the creation
screens, stands the player on an open grass square, opens the Debug Menu, presses **Unit Tests** and then presses every **Run** button in turn (pass `single`) and **Run All Tests** (pass `all`), reading the
result label. A test the harness has to stop after 150 seconds is recorded as `hang`. `python3 tools/parity/unit_tests/compare.py` writes the comparison page; `check.py` is the gate.

"""


def table(statuses):
    out = ["| Group | Test | What it exercises | Engine areas (first = cause) | Stock | Ours |", "|---|---|---|---|---|---|"]
    for name, (group, what, areas) in catalog.TESTS.items():
        stock, ours = statuses.get(name, ("untested", "untested"))
        out.append(f"| {group} | `{name}` | {what} | {', '.join(areas)} | {stock} | {ours} |")
    return "\n".join(out)


def console_table(statuses):
    out = ["| Group | Test | What it exercises | Engine areas | Stock | Ours |", "|---|---|---|---|---|---|"]
    for name, (group, what, areas) in catalog.CONSOLE_TESTS.items():
        stock, ours = statuses.get(name, ("untested", "untested"))
        out.append(f"| {group} | `{name}` | {what} | {', '.join(areas)} | {stock} | {ours} |")
    return "\n".join(out)


def areas_table():
    count = {}
    for _, _, areas in catalog.TESTS.values():
        count[areas[0]] = count.get(areas[0], 0) + 1
    out = ["| Cause (first area) | Tests | What it is | Milestone | Task that builds it |", "|---|---|---|---|---|"]
    for key, (what, milestone, task) in catalog.AREAS.items():
        if key in count:
            out.append(f"| {key} | {count[key]} | {what} | {milestone} | {task} |")
    return "\n".join(out)


def write_doc(statuses):
    groups = {}
    for _, (group, _, _) in catalog.TESTS.items():
        groups[group] = groups.get(group, 0) + 1
    text = INTRO
    text += f"## Category and counts\n\nOne category in the window: **{catalog.CATEGORY}**, {len(catalog.TESTS)} tests in {len(groups)} groups (our grouping; the window shows no groups): "
    text += ", ".join(f"{g} {n}" for g, n in groups.items()) + f". Plus {len(catalog.CONSOLE_TESTS)} console tests.\n\n"
    text += "## Tests by first cause\n\n" + areas_table() + "\n\n"
    text += "## The window's tests\n\n" + table(statuses) + "\n\n"
    text += "## The console tests (not in the window)\n\n" + console_table(statuses) + "\n"
    DOC.write_text(text)


def write_all(statuses):
    write_tsv(statuses)
    write_doc(statuses)


def latest_statuses():
    import compare
    return compare.statuses_from_latest()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    args = ap.parse_args()
    if args.check:
        return check()
    if args.write:
        write_all(latest_statuses())
        print(f"wrote {TSV.relative_to(ROOT)} and {DOC.relative_to(ROOT)}")
        return 0
    ap.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
