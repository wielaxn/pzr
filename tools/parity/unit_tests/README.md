# unit_tests: the stock's Debug Menu Unit Tests as a conformance suite (task UNIT-TESTS)

The shipped Debug Menu (debug mode, Dev tab) has a **Unit Tests** button. Its window runs 82 named tests of one category, "Timed Actions" (fire, traps, farming, fishing, doors, generators, graves, ...).
Each test sets a small scene up and queues one shipped timed action; it passes when the action queue drains without a Lua error. The owner wants every one of them to pass on our engine.
What they are and what they need: [docs/parity/stock-unit-tests.md](../../../docs/parity/stock-unit-tests.md). Counts and failures by cause: [docs/parity/unit-tests-status.md](../../../docs/parity/unit-tests-status.md).

## One command each

| What | Command | Output (gitignored) |
|---|---|---|
| The stock (debug mode, silent, scratch profile, resource guard, client lock; never Steam) | `python3 tools/parity/unit_tests/run_stock.py [--mode single\|all\|both] [--only a,b]` | `.local/golden/unit_tests/<run>/results.json`, `latest.json` |
| Ours (window client on a private display, `-nosound -debug`, client lock) | `python3 tools/parity/unit_tests/run_ours.py [--mode ...] [--only ...] [--binary PATH]` | `.local/engine/unit_tests/<run>/results.json`, `latest.json` |
| The comparison pages and ledger rows | `python3 tools/parity/unit_tests/compare.py` | `docs/parity/unit-tests-status.md`, `docs/parity/stock-unit-tests.md`, `spec/ledger/unit_tests.tsv` |
| The standing gate | `python3 tools/parity/unit_tests/check.py` (`--update` raises the baseline; it refuses to lower it without `--allow-lower REASON`) | exit 1 on a regression |
| The catalog against the install | `python3 tools/parity/unit_tests/inventory.py --check` | exit 1 when the shipped test list and `catalog.py` differ |

Wrap a cargo build or a long run in `systemd-run --user --scope -q -p MemoryMax=6G -p MemorySwapMax=0`; `run_ours.py` does not build (pass `--binary`).

## How it works

Both sides run the same Lua body, `tests/oracle/ui/unit_tests/unit_tests_body.lua`: it plays the creation screens, stands the player on the open grass field of the motion scripts (10628.5, 9278.5),
opens the Debug Menu, switches the Lua debugger's break on error off, presses the Unit Tests button, then presses every Run button in turn (pass `single`) and Run All Tests (pass `all`), reading
the result label of each test, and finally calls the five console tests (`MapObjectTestCampfire`, `MapObjectTestFarming`, `RecipeTestAvailableItems`, `RecipeTestNumberOfTimes`, `RecipeTestSelectedItem`).
The stock side is the probe mod of `tools/oracle/ui_oracle.py` (`tests/oracle/ui/unit_tests/unit_tests_stock.lua`); ours is the driver `ut_driver.lua` (`PZR_MENU_DRIVER`). `results.py` reads the rows and
the client log into `results.json`: per test the label, the result (`pass`, `fail`, `hang`, ...), the milliseconds, the arguments the engine gave the error hook and the error lines the log holds after the
`TEST: <name>` marker.

## What the stock run could not give / things to know

- **Break on error.** In debug mode a Lua error opens the Lua debugger and pauses the world until Resume is pressed (measured: the first run froze at the first failing test). The body switches it off
  (`UIManager.setShowLuaDebuggerOnError(false)`); a person using the window with it on would have to press Resume after every failing test.
- **Success means no error, not a right outcome.** Most tests check nothing after the action: an action that ends without a Lua error is "Success", whether or not the world changed. A Lua error
  in the engine's error path marks the running test "Fail" (the shipped window replaces the error hook; measured); only `take_generator` has a post-check of its own (it fails in the stock).
- **Run All stalled in the stock** at `remove_vine_knife` in the run of 2026-11-16 (that test takes 67 seconds alone; the pass was stopped by the 150 second limit with 36 tests untested). The per-test numbers
  of the single pass are the stock's results; the Run All numbers are kept as a cross-check only.
- **The stock fails 21 of 82 itself** (items that do not exist in this build, a class the Lua cannot see, a missing animal list, ...): see the status page. The gate's universe is the tests the stock passes.
- The hang limit (150 s) is ours; the stock window has none. The body sets the player's god mode (so a zombie cannot end a run) and puts it on the field; the shipped runner restores health before each test.

## Files

`catalog.py` (hand-written: group, what it exercises, engine areas, the milestone and task that builds each area), `results.py` (reader), `run_stock.py`, `run_ours.py`, `compare.py`, `check.py`,
`inventory.py`, `baseline.json` (the gate's baseline; test names only).

## Not done

The stock's single pass ran once (a second run for run-to-run noise waited a full 30 minutes for the client lock and was dropped; `compare.py` adds a "Run to run" section when a second complete run is in `.local/golden/unit_tests/`).
Run All Tests was run on the stock only (it stalled at `remove_vine_knife`) and not on ours (every test hangs as it stands). `RecipeTestAll` is not run.
