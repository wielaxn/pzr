# Harness ui_options

Interface step U5: the client options (`options.ini`), the options through `getCore()`, the options files and the options screen of the shipped Lua, headless. Specs:
`spec/ui/options.md` (O1 to O20), `spec/ui/core-and-misc-api.md` (N1 to N6, N7 in part), `spec/ui/scaling.md` (S15), `spec/data/client-options.md`. Plan:
`docs/plans/agent-queue.md`, "User interface". The events are the harness `ui_events`.

```
python3 tools/parity.py run ui_options
cargo run -p pz-lua-api --release --example ui_options_probe -- --out /tmp/ui_options/rules
cargo run -p pz-client --release --example menu_input_probe -- --script tools/parity/ui_options/options_flow.jsonl --cache /tmp/ui_options/flow_cache --background stock --out /tmp/ui_options/flow
python3 tools/parity/ui_options/compare.py --engine /tmp/ui_options
python3 tools/parity/ui_options/compare.py --self-test
python3 tools/parity/ui_options/window_resize.py     # the window half of the resize (a private display)
```

## Engine side

`ui_options_probe` boots the client role of the Lua host to the main menu over a scratch cache folder that holds the profile the stock's oracle starts from (`options.ini` as
`tools/oracle/ui_oracle.py` writes it), reads the options from it and writes them back at once as the stock does (O4), then runs the oracle's option probes
(`C_options_roundtrip`, `C_options_ranges`, `C_options_side_effects`, `C_menu_files`, `C_core_options`, `C_options_misc`) frame by frame with the runner
`tests/oracle/ui/engine_runner.lua`. It writes `mod_output.jsonl`, `client.log` and `client_options.ini`, the three files `tests/oracle/ui/check_C.py` reads from a stock run.

`menu_input_probe --cache` plays one visit of the options screen from `options_flow.jsonl` through the window's input (`HostInput`): the OPTIONS button, the seven tabs, a tick box,
a choice list, a slider, the Vertical Sync and Pause on Focus Loss boxes, ACCEPT. The pictures are painted over the stock's own backdrop (`--background stock`: the
`options*-*/shots/*_background.png` of the newest stock visit), and the options file and the key file the screen wrote are copied out.

## Oracle side (recorded runs under `.local/ui`, never committed)

The probe runs `s1-probes-*`, `s5-probes-*` (the rows of `check_C.py`), the options screen visit `options*-*` (probe `tests/oracle/ui/probes/C_options_screen.lua`, taken with
`python3 tools/oracle/ui_oracle.py --accept-tos --label options --script tests/oracle/ui/probes/C_options_screen.lua --keep-scratch`; the run folder also holds `client_Lua/keysB42.ini`) and
`optionsmisc-*` (probe `C_options_misc.lua`: the small names of the step on a fresh profile).

## What is compared

1. the verdict of each rule of `RULES` of `check_C.py` on the engine run against the stock's;
2. the rows of `C_options_misc.lua`, tag by tag (paths by their last part, the random colour left out);
3. the `options.ini` after ACCEPT, line by line, but for the personal text colour (random in the stock, a fixed white here, D119), and `keysB42.ini` byte for byte (from nothing: the
   Lua writes the file the first time, so this is the key list of the shipped Lua through `addKeyBinding`);
4. the pictures of the seven tabs against the stock's, outside the logo (it fades in with the clock): limits in `compare.py`.

## The window half

`window_resize.py` starts `pz-client --menu --no-sound` on a private Xvfb through the helpers of `tools/parity/client_window/run_client.py` (no desktop window), changes the size of
the window with `xdotool` to 960 by 540 and to 1600 by 900, takes a picture of the window each time and compares it with the picture the headless menu draws when it is started at
that size.
