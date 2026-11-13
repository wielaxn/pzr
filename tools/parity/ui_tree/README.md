# Harness ui_tree

Interface step U1: the element tree and the frame of the client role of the Lua host, headless. Spec: `spec/ui/element-tree.md` (T1 to T24, T30
to T33), `spec/ui/render-stage.md` (G7, G8), `spec/ui/boot-and-flow.md` (B6, B7). Plan: `docs/plans/agent-queue.md`, "User interface".

```
python3 tools/parity.py run ui_tree
cargo run -p pz-lua-api --release --example ui_tree_probe -- --out /tmp/ui_tree          # the probe rows alone
cargo run -p pz-lua-api --release --example ui_boot_probe -- --out /tmp/ui_menu.jsonl    # the menu tree alone
python3 tests/oracle/ui/check_A.py /tmp/ui_tree                                          # the checker on the engine's rows
python3 tools/parity/ui_tree/compare.py --engine /tmp/ui_tree --menu /tmp/ui_menu.jsonl
python3 tools/parity/ui_tree/compare.py --self-test
```

## Engine side

`ui_tree_probe` boots the client role to the main menu, runs 30 idle frames, then runs the oracle's probe scripts (`tests/oracle/ui/probes/A_tree_*.lua`,
the thirteen of `TREE_SCRIPTS`) frame by frame with the runner `tests/oracle/ui/engine_runner.lua`, which does what the stock probe mod does: one
coroutine per script, resumed once per frame from `OnRenderTick`, `P.wait(n)` yields n frames, `P.emit(tag, table)` writes a row, and the
elements a script added to the root list are removed when it ends. The frames are `LuaHost::run_menu_frame` (the interface update, `OnFETick`, the
interface render, `OnRenderTick`) at a fixed step of 1000/60 ms. The rows go to `<out>/mod_output.jsonl` in the format of the stock probe mod, so
the checker reads the folder as it reads a stock run. `ui_boot_probe` (the harness `ui_boot_main_menu`) also gives the menu's element tree.

## Oracle side (recorded runs under `.local/ui`, never committed)

The newest stock probe run that holds each script (`*-probes-*`) and the menu tree capture `u0-tree-*` (`tests/oracle/ui/probes/U0_menu_tree.lua`).

## What is compared

1. The verdict of every `ui.tree.*` ledger row of `check_A.py` on the engine run against the verdict on the stock runs. The rows that need input
   or pictures (the pointer probes, the stencil and draw geometry pictures, the call stack text) are listed in `expected.txt` with the step that
   closes each; a listed row that the engine judges as the stock does is stale and fails the run.
2. The probe rows of the thirteen scripts, row by row (numbers as 32-bit floats; the counts of `update` calls in a window of frames may differ by
   one, and a tick-phase `update` entry in a callback list may be missing: the stock's frame times are wall time, the engine's a fixed step).
3. The element tree of the main menu (depth, name, number of children and visibility of every element to depth 6) against the stock capture:
   863 of 863 elements.
