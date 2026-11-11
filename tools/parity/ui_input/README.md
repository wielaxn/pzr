# Harness ui_input

Interface step U4: the input and focus of the client role of the Lua host, headless. Spec: `spec/ui/input.md` (I1 to I32), `spec/ui/joypad.md`
(J1, J4, J12, J20), `spec/ui/element-tree.md` (T30 to T32). Plan: `docs/plans/agent-queue.md`, "User interface".

```
python3 tools/parity.py run ui_input
cargo run -p pz-lua-api --release --example ui_input_probe -- --out /tmp/ui_input      # the probe rows alone
python3 tests/oracle/ui/check_A.py /tmp/ui_input                                          # the checker on the engine's rows
python3 tools/parity/ui_input/compare.py --engine /tmp/ui_input
python3 tools/parity/ui_input/compare.py --self-test
```

## Engine side

`ui_input_probe` boots the client role to the main menu, runs 30 idle frames, then runs the oracle's input probe scripts (the twenty of `INPUT_SCRIPTS`:
`A_input_*.lua` that need no game world, `A_joypad_*.lua`, and `A_tree_callbacks.lua`) frame by frame with the runner `tests/oracle/ui/engine_runner.lua`.
The runner's `P.mouse`, `P.click`, `P.mousedown`, `P.key`, `P.keydown`, `P.type` and `P.wheel` call `PZR_INPUT`, which the example installs: it puts the
event into the host's devices (`HostInput`: the pointer, the buttons, the keys, the wheel, the typed characters) as the window plugin's resources would,
and the next frame samples them (spec/ui/input.md I1). The pointer row a script asks for is the host's row, so the interface reads one less (I2) and a
request below the last row stays on it. The frames are `LuaHost::run_menu_frame` at a fixed step of 1000/60 ms. The rows go to `mod_output.jsonl` in
the format of the stock probe mod.

## Oracle side (recorded runs under `.local/ui`, never committed)

The newest stock probe run that holds each script (`*-probes-*`).

## What is compared

1. The verdict of every ledger row of `check_A.py` that the scripts feed (`ui.input.*`, `ui.joypad.*`, the pointer rows `ui.tree.hit.*` and
   `ui.tree.callback.001`) on the engine run against the verdict on the stock runs. The rows that need a game world (a first player, picked objects)
   are listed in `expected.txt` with the step that closes each; a listed row that the engine judges as the stock does is stale and fails the run.
2. The probe rows of the scripts, row by row, in order (numbers as 32-bit floats). The four scripts whose rows hold frame numbers, counts of held
   frames or clock times (`TIMING_SCRIPTS`) are compared by verdict only: the stock's frames are wall time and its input comes through another process.

## The window half

`tools/parity/ui_input/window_menu.py` starts `pz-client --menu --no-sound` on a private Xvfb through the helpers of `tools/parity/client_window/run_client.py`
(no desktop window), moves the pointer onto OPTIONS, clicks, presses Escape and takes a picture of the display after each step (`import`): the path from
the window's events through `pz-input` and the menu window to the interface. The headless counterpart is `cargo run -p pz-client --example menu_input_probe -- --script FILE.jsonl`
(a JSON-lines input script: `move`, `down`, `up`, `wheel`, `key_down`, `key_up`, `type`, `lua`, `shot`, `report`), and the test
`crates/apps/client/tests/menu_input.rs`.
